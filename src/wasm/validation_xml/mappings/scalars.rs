//! The compiler supplies the names and types of application annotation
//! members. Only the linked catalogue carries this schema. A caller's XML
//! can supply values but cannot choose their interpretation or slot layout.
use super::*;

pub const CUSTOM_SCALARS: i32 = 1 << 12;
pub(crate) type Scalars = BTreeMap<String, Vec<(String, bool)>>;

pub(crate) fn encode(schema: &Scalars) -> String {
    let mut text = String::new();
    for (owner, members) in schema {
        text.push_str(owner);
        for (name, boolean) in members {
            text.push('\t');
            text.push(if *boolean { 'Z' } else { 'I' });
            text.push_str(name);
        }
        text.push('\n');
    }
    text
}

impl MappingSet {
    pub fn set_scalar_schema(&mut self, data: &[u8]) -> bool {
        let Ok(text) = std::str::from_utf8(data) else { return false };
        let mut schema = Scalars::new();
        for line in text.lines() {
            let mut fields = line.split('\t');
            let Some(owner) = fields.next() else {return false};
            if owner.is_empty() || owner.starts_with("jakarta/validation/") {return false;}
            let mut entries = Vec::new();
            for field in fields {
                let Some((ty, name)) = field.split_at_checked(1) else {return false};
                if !matches!(ty, "I" | "Z") || name.is_empty() || entries.len() >= 2
                    || entries.last().is_some_and(|(key, _): &(String, bool)| key.as_str() >= name)
                {return false;}
                entries.push((name.to_owned(), ty == "Z"));
            }
            if entries.is_empty() || schema.insert(owner.to_owned(), entries).is_some() {
                return false;
            }
        }
        self.scalars = schema;
        true
    }
}

impl Rule {
    pub(super) fn scalar_pair(&self, kinds: BoundKinds) -> Option<[i32; 2]> {
        let fields = kinds.scalars?.get(&self.name)?;
        let mut pair = [0; 2];
        for (slot, (key, boolean)) in pair.iter_mut().zip(fields) {
            let [Input::Text(value)] = self.attributes.get(key)?.as_slice() else {return None};
            *slot = if *boolean {
                i32::from(value.trim().eq_ignore_ascii_case("true"))
            } else {
                value.trim().parse().ok()?
            };
        }
        Some(pair)
    }

    pub(super) fn variable_key(&self, kinds: BoundKinds, key: &str) -> bool {
        self.keys(kinds).is_some_and(|keys| keys.contains(&key))
            || kinds.scalars.and_then(|schema| schema.get(&self.name))
                .is_some_and(|fields| fields.iter().any(|(name, _)| name == key))
    }
}
