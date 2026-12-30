//! The compiler supplies the names and types of application annotation
//! members. Only the linked catalogue carries this schema. A caller's XML
//! can supply values but cannot choose their interpretation or slot layout.
use super::*;

pub(crate) const FLAG_ARRAY: &str = "[Ljakarta/validation/constraints/Pattern$Flag;";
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
    Class,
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
            "Ljava/lang/Class;" => Some(Self::Class),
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
            Self::Double | Self::Long | Self::Text | Self::Class => return None,
        })
    }
    fn wide(self) -> bool {
        matches!(self, Self::Double | Self::Text | Self::Long | Self::Class)
    }
}

#[derive(Default, PartialEq)]
pub(crate) struct Fields {
    pub members: BTreeMap<String, Kind>,
    pub arrays: BTreeMap<String, String>,
    pub nested: BTreeMap<String, String>,
    pub optional: BTreeSet<String>,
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
            if fields.optional.contains(name) {
                text.push('?');
            }
            if let Some(desc) = fields.nested.get(name) {
                text.push('n');
                text.push_str(desc);
                text.push(':');
            } else if let Some(desc) = fields.arrays.get(name) {
                text.push('a');
                text.push_str(desc);
                text.push(':');
            } else {
                text.push(match ty {
                    Kind::Byte => 'b',
                    Kind::Short => 'h',
                    Kind::Char => 'c',
                    Kind::Boolean => 'z',
                    Kind::Int => 'i',
                    Kind::Class => 'k',
                    Kind::Text => 's',
                    Kind::Float => 'f',
                    Kind::Double => 'd',
                    Kind::Long => 'j',
                });
            }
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
            let nested_type = owner.starts_with('@');
            for field in fields {
                let optional = field.starts_with('?');
                let field = field.strip_prefix('?').unwrap_or(field);
                let Some((ty, name)) = field.split_at_checked(1) else {
                    return false;
                };
                let legacy = matches!(ty, "I" | "Z");
                let (array, name) = if matches!(ty, "a" | "n") {
                    let Some((desc, name)) = name.split_once(':') else {
                        return false;
                    };
                    (Some(desc), name)
                } else {
                    (None, name)
                };
                let kind = match ty {
                    "b" => Kind::Byte,
                    "h" => Kind::Short,
                    "c" => Kind::Char,
                    "i" | "I" => Kind::Int,
                    "z" | "Z" => Kind::Boolean,
                    "k" => Kind::Class,
                    "s" | "a" | "n" => Kind::Text,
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
                if optional {
                    if !nested_type {
                        return false;
                    }
                    entries.optional.insert(name.to_owned());
                }
                if let Some(desc) = array {
                    if ty == "n" {
                        if !constants.is_empty() || nested_owner(desc).is_none() {
                            return false;
                        }
                        entries.nested.insert(name.to_owned(), desc.to_owned());
                    } else {
                        if array_kind(desc, !constants.is_empty()).is_none() {
                            return false;
                        }
                        entries.arrays.insert(name.to_owned(), desc.to_owned());
                    }
                }
                if !constants.is_empty() {
                    entries.enums.insert(name.to_owned(), constants);
                }
                if name.is_empty()
                    || (!nested_type && matches!(name, "message" | "groups" | "payload"))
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
            if (!nested_type && entries.members.is_empty())
                || schema.insert(owner.to_owned(), entries).is_some()
            {
                return false;
            }
        }
        if schema.values().flat_map(|f| f.nested.values()).any(|desc| {
            nested_owner(desc).is_none_or(|name| !schema.contains_key(&format!("@{name}")))
        }) {
            return false;
        }
        self.scalars = schema;
        true
    }
}

pub(crate) fn nested_owner(desc: &str) -> Option<&str> {
    let name = desc
        .strip_prefix('[')
        .unwrap_or(desc)
        .strip_prefix('L')?
        .strip_suffix(';')?;
    (!name.is_empty() && !name.contains([';', '[', ':', '|'])).then_some(name)
}

fn array_kind(desc: &str, is_enum: bool) -> Option<Kind> {
    let item = desc.strip_prefix('[')?;
    if is_enum {
        let name = item.strip_prefix('L')?.strip_suffix(';')?;
        return (!name.is_empty() && !matches!(name, "java/lang/String" | "java/lang/Class"))
            .then_some(Kind::Text);
    }
    Kind::descriptor(item)
}

impl Fields {
    pub(crate) fn uses_classes(&self) -> bool {
        self.members.values().any(|k| *k == Kind::Class)
            || self.arrays.values().any(|d| d == "[Ljava/lang/Class;")
    }
}

// Class.getName uses dotted binary names, including in array descriptors.
pub(crate) fn class_name(package: &str, raw: &str) -> Option<String> {
    let name = raw.trim();
    let item = name.trim_start_matches('[');
    let dims = name.len() - item.len();
    if dims > 255 {
        return None;
    }
    if dims > 0 && matches!(item, "B" | "C" | "D" | "F" | "I" | "J" | "S" | "Z") {
        return Some(name.to_owned());
    }
    let component = if dims == 0 {
        item
    } else {
        item.strip_prefix('L')?.strip_suffix(';')?
    };
    if component.split('.').any(str::is_empty)
        || component.contains(['/', ';', '[', ']'])
        || component.contains(char::is_whitespace)
    {
        return None;
    }
    let binary = class_attribute(package, component);
    Some(if dims == 0 {
        binary
    } else {
        format!("{}L{binary};", &name[..dims])
    })
}

fn parse_one<'a>(kind: Kind, value: &'a str, package: &str) -> Option<BoundValue<'a>> {
    Some(match kind {
        Kind::Class => BoundValue::Class(class_name(package, value)?),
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

// An annotation array stores a vector of pointers. Each record follows the
// schema's sorted member order. Presence is explicit so omitted defaults
// remain distinct from zero, an empty string or an empty array.
pub(super) fn pack_nested(
    array: bool,
    records: Vec<Vec<Option<BoundValue<'_>>>>,
    base: usize,
    data: &mut Vec<u8>,
    classes: &mut ClassSlots,
) -> Option<[i32; 2]> {
    let start = data.len();
    let count = records.len();
    let end = start.checked_add(if array { count.checked_mul(8)? } else { 0 })?;
    i32::try_from(base.checked_add(end)?).ok()?;
    data.resize(end, 0);
    for (i, record) in records.into_iter().enumerate() {
        let at = data.len();
        let end = at.checked_add(record.len().checked_mul(12)?)?;
        i32::try_from(base.checked_add(end)?).ok()?;
        data.resize(end, 0);
        if array {
            let entry = start + i * 8;
            data[entry..entry + 4].copy_from_slice(&((base + at) as i32).to_le_bytes());
        }
        for (j, value) in record.into_iter().enumerate() {
            if let Some(value) = value {
                let [lo, hi] = value.pack(base, data, classes)?;
                let slot = at + j * 12;
                data[slot] = 1;
                data[slot + 4..slot + 8].copy_from_slice(&lo.to_le_bytes());
                data[slot + 8..slot + 12].copy_from_slice(&hi.to_le_bytes());
            }
        }
    }
    Some([(base + start) as i32, count as i32])
}

// Each array has one fixed slot (absolute offset, length). Keep its words
// contiguous so the Wasm loop can read them with the scalar accessors.
pub(super) fn pack_array(
    kind: Kind,
    inputs: &[Input],
    is_enum: bool,
    package: &str,
    classes: &mut ClassSlots,
    base: usize,
    data: &mut Vec<u8>,
) -> Option<[i32; 2]> {
    let start = data.len();
    let width = if kind.wide() { 8 } else { 4 };
    let end = start.checked_add(inputs.len().checked_mul(width)?)?;
    i32::try_from(base.checked_add(end)?).ok()?;
    data.resize(end, 0);
    for (i, input) in inputs.iter().enumerate() {
        let Input::Text(value) = input else {
            return None;
        };
        let value = if is_enum { value.trim() } else { value };
        let [lo, hi] = parse_one(kind, value, package)?.pack(base, data, classes)?;
        let at = start + i * width;
        data[at..at + 4].copy_from_slice(&lo.to_le_bytes());
        if width == 8 {
            data[at + 4..at + 8].copy_from_slice(&hi.to_le_bytes());
        }
    }
    Some([(base + start) as i32, inputs.len() as i32])
}

impl Fields {
    fn parse<'a, const MATERIALIZE: bool>(
        &self,
        key: &str,
        kind: Kind,
        inputs: &'a [Input],
        package: &'a str,
        schema: &Scalars,
    ) -> Option<BoundValue<'a>> {
        if let Some(desc) = self.nested.get(key) {
            let array = desc.starts_with('[');
            if !array && inputs.len() != 1 {
                return None;
            }
            let fields = schema.get(&format!("@{}", nested_owner(desc)?))?;
            let mut records = Vec::with_capacity(if MATERIALIZE { inputs.len() } else { 0 });
            for input in inputs {
                let Input::Annotation(attrs) = input else {
                    return None;
                };
                if attrs.keys().any(|k| !fields.members.contains_key(k)) {
                    return None;
                }
                let mut record =
                    Vec::with_capacity(if MATERIALIZE { fields.members.len() } else { 0 });
                for (name, kind) in &fields.members {
                    let value = match attrs.get(name) {
                        Some(v) => {
                            Some(fields.parse::<MATERIALIZE>(name, *kind, v, package, schema)?)
                        }
                        None if fields.optional.contains(name) => None,
                        _ => return None,
                    };
                    if MATERIALIZE {
                        record.push(value);
                    }
                }
                if MATERIALIZE {
                    records.push(record);
                }
            }
            return Some(BoundValue::Nested { array, records });
        }
        let names = self.enums.get(key);
        if let Some(desc) = self.arrays.get(key) {
            let item = array_kind(desc, names.is_some())?;
            for input in inputs {
                let Input::Text(value) = input else {
                    return None;
                };
                let value = if let Some(names) = names {
                    if !names.contains(value.trim()) {
                        return None;
                    }
                    value.trim()
                } else {
                    value.as_str()
                };
                parse_one(item, value, package)?;
            }
            // Reuse the ordered ordinals and bit mask of a direct Pattern
            // declaration. The empty string takes no space in the tail.
            if desc == FLAG_ARRAY {
                return Some(BoundValue::Text {
                    value: "",
                    exclusive: false,
                    flags: inputs,
                });
            }
            return Some(BoundValue::Array(item, inputs, names.is_some(), package));
        }
        let mut value = match inputs {
            [] => "",
            [Input::Text(value)] => value.as_str(),
            _ => return None,
        };
        if let Some(names) = names {
            value = value.trim();
            if !names.contains(value) {
                return None;
            }
        }
        parse_one(kind, value, package)
    }
    // Matching and combining candidates only need validity. Defer layout
    // and allocation until a selected rule needs its packed values.
    pub(super) fn accepts(&self, rule: &Rule, schema: &Scalars) -> bool {
        let mut found = 0;
        for (name, input) in &rule.attributes {
            if let Some(kind) = self.members.get(name) {
                if self
                    .parse::<false>(name, *kind, input, &rule.package, schema)
                    .is_none()
                {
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
            let value = fields.parse::<true>(
                key,
                kind,
                self.attributes.get(key)?,
                &self.package,
                kinds.scalars?,
            )?;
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
    fn nested_records_validate_and_preserve_presence() {
        let one = "<annotation><element name='n'>0</element></annotation>";
        let two = "<annotation><element name='n'>42</element><element name='word'>ok</element></annotation>";
        let mut linked = document("0", "true", one);
        let mut data = Vec::new();
        let select = |linked: &mut MappingSet, label: &str, data: &mut Vec<u8>| {
            // Each factory has its own bean registration mask.
            let mut mask = [0; 10];
            linked.select_factory(
                &document("0", "true", label),
                &mut mask,
                CUSTOM_SCALARS | 4,
                data,
            )
        };
        assert!(linked.set_scalar_schema(
            b"@example/Part\tin\t?sword\nexample/Rule\tn[Lexample/Part;:label\n"
        ));
        assert!(select(&mut linked, &format!("{one}{two}"), &mut data));
        assert_eq!(&data[..4], &26i32.to_le_bytes());
        assert_eq!(&data[8..12], &50i32.to_le_bytes());
        assert_eq!(data[16], 1);
        assert_eq!(data[28], 0);
        assert_eq!(data[44], 42);
        assert_eq!(data[52], 1);
        for bad in [
            "<annotation/>",
            "<annotation><element name='n'>x</element></annotation>",
            "<annotation><element name='unknown'>1</element></annotation>",
            "text",
        ] {
            assert!(!select(&mut linked, bad, &mut data));
        }
        assert!(linked.set_scalar_schema(
            b"@example/Part\tin\t?sword\nexample/Rule\tnLexample/Part;:label\n"
        ));
        assert!(select(&mut linked, two, &mut data));
        assert!(!select(&mut linked, &format!("{one}{two}"), &mut data));
    }

    #[test]
    fn class_names_and_factory_references() {
        assert_eq!(
            class_name("a/b", " Outer$Inner ").as_deref(),
            Some("a.b.Outer$Inner")
        );
        assert_eq!(class_name("a/b", "[[I").as_deref(), Some("[[I"));
        assert_eq!(
            class_name("a/b", "[Ljava.lang.String;").as_deref(),
            Some("[Ljava.lang.String;")
        );
        for bad in ["", "[", "[V", "int[]", "[Ljava/lang/String;", "a..B", "[L;"] {
            assert!(class_name("pkg", bad).is_none());
        }
        let mut linked = document("java.lang.Object", "true", "java.lang.Object");
        let input = document("example.Row", "true", "example.Row");
        assert!(linked.set_scalar_schema(b"example/Rule\ta[Ljava/lang/Class;:label\tklimit\n"));
        let mut text = Vec::new();
        let mut mask = [0; 18];
        assert!(linked.select_factory(&input, &mut mask, CUSTOM_SCALARS | 4, &mut text));
        assert_eq!(&text[..8], &mask[10..]);
        assert_eq!(&text[8..19], b"example.Row");
        assert_eq!(&text[19..27], &mask[10..]);
        assert_eq!(&text[27..], &1i32.to_le_bytes());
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
    fn array_slots_keep_lengths_and_order_independent_of_the_template() {
        let schema = b"example/Rule\tzactive\ta[Ljava/lang/String;:label\ta[I:limit\n";
        let mut linked = document("0", "false", "");
        assert!(linked.set_scalar_schema(schema));
        assert_eq!(encode(&linked.scalars).as_bytes(), schema);
        let features = CUSTOM_SCALARS | 4;
        let mut mask = [0; 26];
        let mut data = vec![];
        let input = document(
            "<value>3</value><value>-4</value><value>3</value>",
            "true",
            "<value>abc</value><value>字</value>",
        );
        assert!(linked.select_factory(&input, &mut mask, features, &mut data));
        assert_eq!(&mask[10..18], &[26, 0, 0, 0, 2, 0, 0, 0]);
        assert_eq!(&mask[18..26], &[48, 0, 0, 0, 3, 0, 0, 0]);
        assert_eq!(
            &data[..16],
            &[42, 0, 0, 0, 3, 0, 0, 0, 45, 0, 0, 0, 3, 0, 0, 0]
        );
        assert_eq!(&data[16..22], "abc字".as_bytes());
        assert_eq!(&data[22..], &[3, 0, 0, 0, 252, 255, 255, 255, 3, 0, 0, 0]);
        let bad = document("<value>3</value><value>2147483648</value>", "true", "x");
        assert!(!linked.select_factory(&bad, &mut [0; 26], features, &mut data));
    }

    #[test]
    fn empty_array_and_single_empty_string_use_distinct_lengths() {
        let mut linked = document("0", "true", "");
        assert!(linked.set_scalar_schema(b"example/Rule\ta[Ljava/lang/String;:label\n"));
        for (raw, n) in [("", 0i32), ("<value/>", 1), ("<value></value><value/>", 2)] {
            let mut mask = [0; 10];
            let mut data = vec![];
            assert!(linked.select_factory(
                &document("0", "true", raw),
                &mut mask,
                CUSTOM_SCALARS | 4,
                &mut data
            ));
            assert_eq!(&mask[6..], &n.to_le_bytes());
            assert_eq!(data.len(), 8 * n as usize);
        }
    }

    #[test]
    fn forwarded_flags_preserve_ordinals_and_share_a_match_mask() {
        let mut linked = document("0", "false", "DOTALL");
        let schema = format!("example/Rule\ta{FLAG_ARRAY}:label|CASE_INSENSITIVE|DOTALL\n");
        assert!(linked.set_scalar_schema(schema.as_bytes()));
        let mut text = Vec::new();
        let mut mask = [0; 10];
        let flags = "<value>DOTALL</value><value>CASE_INSENSITIVE</value><value>DOTALL</value>";
        assert!(linked.select_factory(
            &document("0", "false", flags),
            &mut mask,
            CUSTOM_SCALARS | 4,
            &mut text
        ));
        assert_eq!(text, [4, 1, 4, 3, 0, 0, 0, 0x22]);
        assert_eq!(&mask[2..6], &18i32.to_le_bytes());
        assert_eq!(&mask[6..], &i32::MIN.to_le_bytes());
        assert!(linked.select_factory(
            &document("0", "false", ""),
            &mut [0; 10],
            CUSTOM_SCALARS | 4,
            &mut text
        ));
        assert!(text.is_empty());
        assert!(!linked.select_factory(
            &document("0", "false", "LITERAL"),
            &mut [0; 10],
            CUSTOM_SCALARS | 4,
            &mut text
        ));
    }

    #[test]
    fn enum_arrays_validate_every_name() {
        let mut linked = document("0", "false", "BLUE");
        assert!(linked.set_scalar_schema(b"example/Rule\ta[Lexample/Mode;:label|BLUE|RED\n"));
        for (name, ok) in [("RED", true), ("BLUE", true), ("Blue", false)] {
            let value = format!("<value>BLUE</value><value>{name}</value>");
            let input = document("0", "false", &value);
            assert_eq!(
                linked.select_factory(&input, &mut [0; 10], CUSTOM_SCALARS | 4, &mut vec![]),
                ok
            );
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
            "example/R\ta[[I:num",
            "example/R\ta[Lexample/Mode;:item",
            "example/R\ta[I:num|ONE",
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
