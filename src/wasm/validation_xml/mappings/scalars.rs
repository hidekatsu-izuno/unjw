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
    Float,
    Double,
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
            "F" => Some(Self::Float),
            "D" => Some(Self::Double),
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
            Self::Float => crate::java::floating::parse(raw.trim(), false)? as i32,
            Self::Double | Self::Long | Self::Text => return None,
        })
    }
    fn wide(self) -> bool {
        matches!(self, Self::Double | Self::Text | Self::Long)
    }
}

#[derive(Default, PartialEq)]
pub(crate) struct Fields {
    pub members: BTreeMap<String, Kind>,
    // Enum members use a text slot restricted to the linked constant names.
    pub enums: BTreeMap<String, BTreeSet<String>>,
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
                Kind::Float => 'f',
                Kind::Double => 'd',
                Kind::Long => 'j',
            });
            text.push_str(name);
            if let Some(names) = fields.enums.get(name) {
                for constant in names {
                    text.push('|');
                    text.push_str(constant);
                }
            }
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
                    "f" => Kind::Float,
                    "d" => Kind::Double,
                    "j" => Kind::Long,
                    _ => return false,
                };
                let mut parts = name.split('|');
                let name = parts.next().unwrap();
                let mut constants = BTreeSet::new();
                for constant in parts {
                    if kind != Kind::Text
                        || constant.is_empty()
                        || !constants.insert(constant.to_owned())
                    {
                        return false;
                    }
                }
                if !constants.is_empty() {
                    entries.enums.insert(name.to_owned(), constants);
                }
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

impl Fields {
    fn parse<'a>(&self, key: &str, kind: Kind, inputs: &'a [Input]) -> Option<BoundValue<'a>> {
        let [Input::Text(value)] = inputs else {
            return None;
        };
        let mut value = value.as_str();
        if let Some(constants) = self.enums.get(key) {
            value = value.trim();
            if !constants.contains(value) {
                return None;
            }
        }
        Some(match kind {
            Kind::Text => BoundValue::Text {
                value,
                exclusive: false,
                flags: &[],
            },
            Kind::Long | Kind::Double => {
                let n = if kind == Kind::Double {
                    crate::java::floating::parse(value.trim(), true)? as i64
                } else {
                    value.trim().parse::<i64>().ok()?
                };
                BoundValue::Pair([n as i32, (n >> 32) as i32])
            }
            _ => BoundValue::Pair([kind.narrow(value)?, 0]),
        })
    }

    // Matching and combining candidates only need validity. Defer layout
    // and allocation until a selected rule needs its packed values.
    pub(super) fn accepts(&self, rule: &Rule) -> bool {
        let mut found = 0;
        for (name, input) in &rule.attributes {
            if let Some(kind) = self.members.get(name) {
                if self.parse(name, *kind, input).is_none() {
                    return false;
                }
                found += 1;
            }
        }
        found != 0 && (!self.required || found == self.members.len())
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
        let capacity = slots.last()?.2 / 8 + 1;
        let mut pairs = Vec::with_capacity(capacity);
        for (key, kind, offset) in slots {
            let value = fields.parse(key, kind, self.attributes.get(key)?)?;
            if offset % 8 == 0 {
                pairs.push(value);
            } else {
                let (Some(BoundValue::Pair(pair)), BoundValue::Pair([n, _])) =
                    (pairs.last_mut(), value)
                else {
                    return None;
                };
                pair[1] = n;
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
                ..Fields::default()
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
    fn enum_names_are_checked_per_member_and_trimmed() {
        let mut linked = document("0", "ON", "LEFT");
        let schema = b"example/Rule\tsactive|OFF|ON\tslabel|LEFT|RIGHT\tilimit\n";
        assert!(linked.set_scalar_schema(schema));
        assert_eq!(encode(&linked.scalars).as_bytes(), schema);
        let select = |linked: &mut MappingSet, active, label, text: &mut Vec<u8>| {
            linked.select_factory(
                &document("3", active, label),
                &mut [0; 26],
                CUSTOM_SCALARS | 4,
                text,
            )
        };
        let mut text = Vec::new();
        assert!(select(&mut linked, " OFF ", "RIGHT", &mut text));
        assert_eq!(text, b"OFFRIGHT");
        for (a, b) in [("on", "LEFT"), ("ON", "ON"), ("LEFT", "RIGHT")] {
            assert!(!select(&mut linked, a, b, &mut text));
        }
    }

    #[test]
    fn java_floating_literals_preserve_ieee_bits() {
        let mut linked = document("0", "false", "0");
        assert!(linked.set_scalar_schema(b"example/Rule\tzactive\tflabel\tdlimit\n"));
        let mut mask = [0; 18];
        let input = document("-0x1.8p2D", "true", "-0f");
        assert!(linked.select_factory(&input, &mut mask, CUSTOM_SCALARS | 4, &mut Vec::new()));
        assert_eq!(&mask[6..10], &(-0.0f32).to_le_bytes());
        assert_eq!(&mask[10..18], &(-6.0f64).to_le_bytes());
        assert_eq!(Kind::Float.narrow("NaN"), Some(f32::NAN.to_bits() as i32));
        assert_eq!(Kind::Float.narrow("inf"), None);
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
            "example/R\tsa|ONE|ONE",
            "example/R\tsa|",
            "example/R\tia|ONE",
            "example/R\tIa\tsb",
            "example/R\tsmessage",
            "example/R\tZx\nexample/R\tIy",
            "jakarta/validation/constraints/Size\tIx",
        ] {
            assert!(!MappingSet::default().set_scalar_schema(raw.as_bytes()));
        }
    }
}
