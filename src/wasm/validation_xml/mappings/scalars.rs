//! The compiler supplies the names and types of application annotation
//! members. Only the linked catalogue carries this schema. A caller's XML
//! can supply values but cannot choose their interpretation or slot layout.
use super::*;

pub const CUSTOM_SCALARS: i32 = 1 << 12;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Byte,
    Short,
    Char,
    Int,
    Boolean,
    Long,
    Text,
}

impl Kind {
    pub(crate) fn descriptor(ty: &str) -> Option<Self> {
        match ty {
            "B" => Some(Self::Byte),
            "S" => Some(Self::Short),
            "C" => Some(Self::Char),
            "I" => Some(Self::Int),
            "Z" => Some(Self::Boolean),
            "J" => Some(Self::Long),
            "Ljava/lang/String;" => Some(Self::Text),
            _ => None,
        }
    }
    pub(crate) fn narrow(self, raw: &str) -> Option<i32> {
        Some(match self {
            Self::Byte => i32::from(raw.trim().parse::<i8>().ok()?),
            Self::Short => i32::from(raw.trim().parse::<i16>().ok()?),
            Self::Char => {
                let mut units = raw.encode_utf16();
                let ch = units.next()?;
                if units.next().is_some() {
                    return None;
                }
                i32::from(ch)
            }
            Self::Boolean => i32::from(raw.trim().eq_ignore_ascii_case("true")),
            Self::Int => raw.trim().parse().ok()?,
            Self::Long | Self::Text => return None,
        })
    }
    fn wide(self) -> bool {
        matches!(self, Self::Text | Self::Long)
    }
}

#[derive(Default, PartialEq)]
pub(crate) struct Fields {
    pub members: BTreeMap<String, Kind>,
    // Older catalogues required every named element to be present.
    pub required: bool,
}
pub(crate) type Scalars = BTreeMap<String, Fields>;

// Pack the narrow values in pairs, then use one pair per long or string.
// The same ordering drives the host encoder and Wasm attribute accessors.
pub(crate) fn layout<'a>(
    fields: impl Iterator<Item = (&'a str, Kind)>,
) -> Vec<(&'a str, Kind, usize)> {
    let mut fields: Vec<_> = fields.map(|(key, ty)| (key, ty, 0)).collect();
    fields.sort_unstable_by_key(|&(key, ty, _)| (ty.wide(), key));
    let mut next = 0usize;
    for (_, ty, offset) in &mut fields {
        let width = if ty.wide() { 8 } else { 4 };
        *offset = next.next_multiple_of(width);
        next = *offset + width;
    }
    fields
}

pub(crate) fn encode(schema: &Scalars) -> String {
    let mut text = String::new();
    for (owner, fields) in schema {
        text.push_str(owner);
        for (name, ty) in &fields.members {
            text.push('\t');
            text.push(match ty {
                Kind::Byte => 'b',
                Kind::Short => 'h',
                Kind::Char => 'c',
                Kind::Boolean => 'z',
                Kind::Int => 'i',
                Kind::Text => 's',
                Kind::Long => 'j',
            });
            text.push_str(name);
        }
        text.push('\n');
    }
    text
}

impl MappingSet {
    pub fn set_scalar_schema(&mut self, data: &[u8]) -> bool {
        let Ok(text) = std::str::from_utf8(data) else {
            return false;
        };
        let mut schema = Scalars::new();
        for line in text.lines() {
            let mut fields = line.split('\t');
            let Some(owner) = fields.next() else {
                return false;
            };
            if owner.is_empty() || owner.starts_with("jakarta/validation/") {
                return false;
            }
            let mut entries = Fields::default();
            for field in fields {
                let Some((ty, name)) = field.split_at_checked(1) else {
                    return false;
                };
                let legacy = matches!(ty, "I" | "Z");
                let kind = match ty {
                    "b" => Kind::Byte,
                    "h" => Kind::Short,
                    "c" => Kind::Char,
                    "i" | "I" => Kind::Int,
                    "z" | "Z" => Kind::Boolean,
                    "s" => Kind::Text,
                    "j" => Kind::Long,
                    _ => return false,
                };
                if name.is_empty()
                    || matches!(name, "message" | "groups" | "payload")
                    || (legacy && entries.members.len() >= 2)
                    || (!entries.members.is_empty() && legacy != entries.required)
                    || entries
                        .members
                        .last_key_value()
                        .is_some_and(|(k, _)| k.as_str() >= name)
                {
                    return false;
                }
                entries.required = legacy;
                entries.members.insert(name.to_owned(), kind);
            }
            if entries.members.is_empty() || schema.insert(owner.to_owned(), entries).is_some() {
                return false;
            }
        }
        self.scalars = schema;
        true
    }
}

impl Rule {
    pub(super) fn scalar_values(&self, kinds: BoundKinds) -> Option<Vec<BoundValue<'_>>> {
        let fields = kinds.scalars?.get(&self.name)?;
        let slots = layout(
            self.attributes
                .keys()
                .filter_map(|key| Some((key.as_str(), *fields.members.get(key)?))),
        );
        if slots.is_empty() || fields.required && slots.len() != fields.members.len() {
            return None;
        }
        let mut pairs = Vec::new();
        for (key, kind, offset) in slots {
            let [Input::Text(value)] = self.attributes.get(key)?.as_slice() else {
                return None;
            };
            match kind {
                Kind::Text => pairs.push(BoundValue::Text {
                    value,
                    exclusive: false,
                    flags: &[],
                }),
                Kind::Long => {
                    let n = value.trim().parse::<i64>().ok()?;
                    pairs.push(BoundValue::Pair([n as i32, (n >> 32) as i32]));
                }
                Kind::Boolean | Kind::Int | Kind::Byte | Kind::Short | Kind::Char => {
                    if offset % 8 == 0 {
                        pairs.push(BoundValue::Pair([0; 2]));
                    }
                    let Some(BoundValue::Pair(pair)) = pairs.last_mut() else {
                        return None;
                    };
                    pair[offset % 8 / 4] = kind.narrow(value)?;
                }
            }
        }
        Some(pairs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(limit: &str, active: &str, label: &str) -> MappingSet {
        let mut set = MappingSet::default();
        let xml = format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
           <bean class="example.Row"><field name="key"><constraint annotation="example.Rule">
             <element name="limit">{limit}</element>
             <element name="active">{active}</element>
             <element name="label">{label}</element>
           </constraint></field></bean>
        </constraint-mappings>"#
        );
        assert!(set.append(xml.as_bytes()));
        set
    }

    #[test]
    fn schema_controls_layout_and_leaves_strings_exact() {
        let schema = Scalars::from([(
            "example/Rule".into(),
            Fields {
                members: BTreeMap::from([
                    ("active".into(), Kind::Boolean),
                    ("limit".into(), Kind::Int),
                ]),
                required: false,
            },
        )]);
        let mut linked = document("0", "false", "true");
        let input = document("-2147483648", "TrUe", "true");
        let mut text = Vec::new();
        let mut mask = [0; 10];
        assert!(linked.set_scalar_schema(encode(&schema).as_bytes()));
        assert!(!linked.select_factory(&input, &mut [0; 2], 4, &mut text));
        let features = CUSTOM_SCALARS | 4;
        assert!(linked.select_factory(&input, &mut mask, features, &mut text));
        assert_eq!(&mask[2..6], &1i32.to_le_bytes());
        assert_eq!(&mask[6..], &i32::MIN.to_le_bytes());
        assert!(text.is_empty());
        // Reusing a populated mask would register the same bean twice.
        assert!(!linked.select_factory(&input, &mut mask, features, &mut text));
        for bad in [
            document("2147483648", "true", "true"),
            document("8", "true", "TRUE"),
        ] {
            assert!(!linked.select_factory(&bad, &mut [0; 10], features, &mut text));
        }
        let mut mask = [0; 10];
        assert!(linked.select_factory(
            &document("2147483647", "other", "true"),
            &mut mask,
            features,
            &mut text
        ));
        assert_eq!(&mask[2..6], &0i32.to_le_bytes());
        assert_eq!(&mask[6..], &i32::MAX.to_le_bytes());
    }

    #[test]
    fn mixed_widths_preserve_utf8_and_long_limits() {
        let mut linked = document("0", "false", "old");
        assert!(linked.set_scalar_schema(b"example/Rule\tzactive\tslabel\tjlimit\tioptional\n"));
        let features = CUSTOM_SCALARS | 4;
        for (n, label) in [(i64::MIN, "日本😀"), (i64::MAX, "new")] {
            let mut mask = [0; 26];
            let mut text = Vec::new();
            let input = document(&n.to_string(), "true", label);
            assert!(linked.select_factory(&input, &mut mask, features, &mut text));
            assert_eq!(&mask[2..10], &1i64.to_le_bytes());
            assert_eq!(&mask[10..14], &26i32.to_le_bytes());
            assert_eq!(&mask[14..18], &(label.len() as i32).to_le_bytes());
            assert_eq!(&mask[18..], &n.to_le_bytes());
            assert_eq!(text, label.as_bytes());
        }
        assert!(!linked.select_factory(
            &document("9223372036854775808", "true", "new"),
            &mut [0; 26],
            features,
            &mut Vec::new()
        ));
    }

    #[test]
    fn narrow_types_check_range_and_utf16_width() {
        assert_eq!(Kind::Byte.narrow("-128"), Some(-128));
        assert_eq!(Kind::Byte.narrow("128"), None);
        assert_eq!(Kind::Short.narrow("32767"), Some(32767));
        assert_eq!(Kind::Short.narrow("-32769"), None);
        assert_eq!(Kind::Char.narrow(" "), Some(32));
        assert_eq!(Kind::Char.narrow("字"), Some(0x5b57));
        for bad in ["", "ab", "😀"] {
            assert_eq!(Kind::Char.narrow(bad), None);
        }
    }

    #[test]
    fn narrow_fields_pack_before_aligned_wide_fields() {
        assert_eq!(
            layout(
                [
                    ("a", Kind::Text),
                    ("e", Kind::Boolean),
                    ("c", Kind::Int),
                    ("d", Kind::Int),
                    ("b", Kind::Long)
                ]
                .into_iter()
            ),
            [
                ("c", Kind::Int, 0),
                ("d", Kind::Int, 4),
                ("e", Kind::Boolean, 8),
                ("a", Kind::Text, 16),
                ("b", Kind::Long, 24)
            ]
        );
    }

    #[test]
    fn reject_ambiguous_or_oversized_scalar_layouts() {
        for raw in [
            "example/R\tIx\tZx",
            "example/R\tIx\tIy\tIz",
            "example/R\tSa",
            "example/R\tIa\tsb",
            "example/R\tsmessage",
            "example/R\tZx\nexample/R\tIy",
            "jakarta/validation/constraints/Size\tIx",
        ] {
            assert!(!MappingSet::default().set_scalar_schema(raw.as_bytes()));
        }
    }
}
