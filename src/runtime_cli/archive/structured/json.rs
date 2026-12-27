//! Ordered, immutable JSON-P values and the builders that produce them.

use crate::runtime_cli::MutexExt;
mod comparison;
mod generator;
mod merge_patch;
mod number;
mod parser;
mod patch;
mod pointer;
mod retained;

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

use indexmap::IndexMap;
use unjw::wasm::archive_runtime::{self as abi, Import, document as doc};
use serde::{Serialize, Serializer};
use sonic_rs::{JsonContainerTrait, JsonType, JsonValueTrait, RawNumber, Value};
use wasmtime::{Caller, ExternRef, Linker, Result, bail, error::Context};

use super::{Handle, Node, data};
use crate::runtime_cli::archive::http::{GuestArray, string};

#[derive(Clone)]
pub(super) enum Json {
    Parsed(Value),
    Object(Arc<IndexMap<String, Json>>),
    Array(Arc<Vec<Json>>),
    Retained(u64, i32),
}

impl Json {
    fn object_members(&self) -> IndexMap<String, Self> {
        let mut result = IndexMap::new();
        let _ = self.extend_object(&mut result);
        result
    }

    fn extend_object(&self, target: &mut IndexMap<String, Self>) -> Option<()> {
        match self {
            Self::Object(source) => {
                target.extend(
                    source
                        .iter()
                        .map(|(name, value)| (name.clone(), value.clone())),
                );
            }
            Self::Parsed(source) => {
                target.extend(
                    source
                        .as_object()?
                        .iter()
                        .map(|(name, value)| (name.to_owned(), Self::Parsed(value.clone()))),
                );
            }
            Self::Array(_) | Self::Retained(..) => return None,
        }
        Some(())
    }

    pub(super) fn kind(&self) -> i32 {
        match self {
            Self::Object(_) => doc::OBJECT,
            Self::Array(_) => doc::ARRAY,
            Self::Retained(_, kind) => *kind,
            Self::Parsed(value) => match value.get_type() {
                JsonType::Object => doc::OBJECT,
                JsonType::Array => doc::ARRAY,
                JsonType::String => doc::STRING,
                JsonType::Number => doc::NUMBER,
                JsonType::Boolean if value.as_bool() == Some(true) => doc::TRUE,
                JsonType::Boolean => doc::FALSE,
                JsonType::Null => doc::NULL,
            },
        }
    }

    // JSON-P keeps the first key position and the last value for duplicates.
    // Produce one alternating key/value array instead of scanning per key.
    pub(super) fn entries(&self) -> Option<Self> {
        let mut pairs = Vec::new();
        let mut append = |key: &str, value: &Self| {
            pairs.push(Self::Parsed(Value::from(key)));
            pairs.push(value.clone());
        };
        match self {
            Self::Object(object) => {
                for (key, value) in object.iter() {
                    append(key, value);
                }
            }
            Self::Parsed(value) if value.as_object().is_some() => {
                for (key, value) in self.object_members() {
                    append(&key, &value);
                }
            }
            _ => return None,
        }
        Some(Self::Array(Arc::new(pairs)))
    }

    pub(super) fn member(&self, name: &str) -> Option<Self> {
        match self {
            Self::Object(object) => object.get(name).cloned(),
            Self::Parsed(value) => value
                .as_object()?
                .iter()
                .filter(|(key, _)| *key == name)
                .last()
                .map(|(_, value)| Self::Parsed(value.clone())),
            Self::Array(_) | Self::Retained(..) => None,
        }
    }

    pub(super) fn item(&self, index: usize) -> Option<Self> {
        match self {
            Self::Array(array) => array.get(index).cloned(),
            Self::Parsed(value) => value.get(index).cloned().map(Self::Parsed),
            Self::Object(_) | Self::Retained(..) => None,
        }
    }

    pub(super) fn size(&self) -> usize {
        match self {
            Self::Array(array) => array.len(),
            Self::Object(object) => object.len(),
            Self::Retained(..) => 0,
            Self::Parsed(value) => {
                if let Some(object) = value.as_object() {
                    object
                        .iter()
                        .map(|(name, _)| name)
                        .collect::<HashSet<_>>()
                        .len()
                } else {
                    value.as_array().map_or(0, |array| array.len())
                }
            }
        }
    }

    pub(super) fn string(&self) -> Option<&str> {
        match self {
            Self::Parsed(value) => value.as_str(),
            _ => None,
        }
    }

    fn raw_number(&self) -> Option<RawNumber> {
        match self {
            Self::Parsed(value) => value.as_raw_number(),
            _ => None,
        }
    }

    fn integer(&self) -> Option<i64> {
        match self {
            Self::Parsed(value) => value.as_i64(),
            _ => None,
        }
    }

    pub(super) fn number(&self, op: i32) -> Option<i64> {
        let raw = self.raw_number();
        if let Some(raw) = &raw {
            return number::convert(raw.as_str(), op);
        }
        let integer = self.integer()?;
        match op {
            doc::LONG_VALUE | doc::LONG_EXACT => Some(integer),
            doc::INT_EXACT => i32::try_from(integer).ok().map(i64::from),
            doc::DOUBLE_VALUE => Some((integer as f64).to_bits() as i64),
            _ => None,
        }
    }

    pub(super) fn is_integral(&self) -> bool {
        self.raw_number().map_or_else(
            || self.integer().is_some(),
            |raw| number::is_integral(raw.as_str()),
        )
    }
}

impl Serialize for Json {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        match self {
            Self::Parsed(value) => value.serialize(serializer),
            Self::Object(object) => serializer.collect_map(object.iter()),
            Self::Array(array) => serializer.collect_seq(array.iter()),
            Self::Retained(..) => Err(serde::ser::Error::custom("unmaterialized Java JSON value")),
        }
    }
}

enum Builder {
    Object(IndexMap<String, Json>, i32),
    Array(Vec<Json>),
}

impl Builder {
    fn new(kind: i32) -> Result<Self> {
        let strategy = kind >> doc::BUILDER_STRATEGY_SHIFT;
        let kind = kind & ((1 << doc::BUILDER_STRATEGY_SHIFT) - 1);
        use abi::json_parser::{KEY_FIRST, KEY_LAST, KEY_NONE};
        match kind {
            doc::OBJECT if matches!(strategy, KEY_LAST | KEY_FIRST | KEY_NONE) => {
                Ok(Self::Object(IndexMap::new(), strategy))
            }
            doc::ARRAY if strategy == KEY_LAST => Ok(Self::Array(Vec::new())),
            _ => bail!("invalid JSON builder kind"),
        }
    }

    fn build(&mut self) -> Json {
        match self {
            Self::Object(values, _) => Json::Object(Arc::new(std::mem::take(values))),
            Self::Array(values) => Json::Array(Arc::new(std::mem::take(values))),
        }
    }

    fn merge(&mut self, source: &Json) -> Result<()> {
        match (self, source) {
            (Self::Object(target, _), source) => source
                .extend_object(target)
                .context("expected a JSON object")?,
            (Self::Array(target), Json::Array(source)) => target.extend(source.iter().cloned()),
            (Self::Array(target), Json::Parsed(source)) => {
                let source = source.as_array().context("expected a JSON array")?;
                target.extend(source.iter().cloned().map(Json::Parsed));
            }
            _ => bail!("incompatible JSON container"),
        }
        Ok(())
    }

    fn update(
        &mut self,
        op: i32,
        name: Option<String>,
        index: i32,
        payload: Option<Json>,
    ) -> Result<i32> {
        if op == doc::JSON_MERGE {
            self.merge(&payload.context("missing JSON container")?)?;
            return Ok(0);
        }
        match self {
            Self::Object(values, strategy) => {
                use abi::json_parser::{KEY_FIRST, KEY_LAST};
                let name = name.context("missing JSON member name")?;
                if op == doc::JSON_REMOVE {
                    values.shift_remove(&name);
                } else {
                    let value = payload.context("missing JSON value")?;
                    match values.entry(name) {
                        indexmap::map::Entry::Vacant(entry) => {
                            entry.insert(value);
                        }
                        indexmap::map::Entry::Occupied(mut entry) if *strategy == KEY_LAST => {
                            entry.insert(value);
                        }
                        indexmap::map::Entry::Occupied(_) if *strategy == KEY_FIRST => {}
                        indexmap::map::Entry::Occupied(_) => return Ok(doc::JSON_DUPLICATE_KEY),
                    }
                }
            }
            Self::Array(values) => {
                if op == doc::JSON_ADD {
                    values.push(payload.context("missing JSON value")?);
                    return Ok(0);
                }
                let Ok(index) = usize::try_from(index) else {
                    return Ok(doc::JSON_BAD_INDEX);
                };
                if index > values.len() || (index == values.len() && op != doc::JSON_INSERT) {
                    return Ok(doc::JSON_BAD_INDEX);
                }
                match op {
                    doc::JSON_INSERT => {
                        values.insert(index, payload.context("missing JSON value")?)
                    }
                    doc::JSON_SET => values[index] = payload.context("missing JSON value")?,
                    doc::JSON_REMOVE => {
                        values.remove(index);
                    }
                    _ => bail!("invalid JSON array operation"),
                }
            }
        }
        Ok(0)
    }
}

fn stored<'a, T>(caller: &'a Caller<'_, T>, handle: &Handle) -> Result<&'a Json> {
    match data::<Node, _>(caller, handle)? {
        Node::Json(value) => Ok(value),
        _ => bail!("expected a JSON value"),
    }
}

fn scalar<T>(
    caller: &mut Caller<'_, T>,
    kind: i32,
    bits: i64,
    text: Option<GuestArray>,
) -> Result<Option<Json>> {
    let value = match kind {
        doc::JSON_INTEGER => Value::from(bits),
        doc::JSON_DOUBLE | doc::JSON_LEGACY_DOUBLE => {
            let number = f64::from_bits(bits as u64);
            if !number.is_finite() {
                return Ok(None);
            }
            let text = if number == 0.0 {
                "0.0".to_owned()
            } else if kind == doc::JSON_LEGACY_DOUBLE {
                abi::legacy_floating_text(bits, true)
            } else {
                abi::floating_text(bits, true)
            };
            let text = if let Some((significand, exponent)) = text.split_once('E')
                && !exponent.starts_with(['-', '+'])
            {
                format!("{significand}E+{exponent}")
            } else {
                text
            };
            sonic_rs::from_str(&text).context("converting a Java double to JSON")?
        }
        doc::JSON_ARBITRARY_PRECISION => {
            let text = string(caller, &text.context("missing JSON number")?)?;
            match sonic_rs::from_str::<Value>(&text) {
                Ok(value) if value.is_number() => value,
                _ => return Ok(None),
            }
        }
        doc::JSON_BOOLEAN => Value::from(bits != 0),
        doc::JSON_STRING => Value::from(&string(caller, &text.context("missing JSON string")?)?),
        doc::JSON_NULL => Value::new_null(),
        doc::JSON_RETAINED => return retained::marker(bits as i32).map(Some),
        doc::JSON_EMPTY_OBJECT => return Ok(Some(Json::Object(Arc::default()))),
        doc::JSON_EMPTY_ARRAY => return Ok(Some(Json::Array(Arc::default()))),
        _ => bail!("invalid JSON scalar kind"),
    };
    Ok(Some(Json::Parsed(value)))
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    pointer::link(linker)?;
    merge_patch::link(linker)?;
    patch::link(linker)?;
    generator::link(linker)?;
    parser::link(linker)?;
    retained::link(linker)?;
    linker.func_wrap(
        abi::MODULE,
        Import::JsonValueNew.name(),
        |mut caller: Caller<'_, T>, kind: i32, bits: i64, chars: Option<GuestArray>| {
            scalar(&mut caller, kind, bits, chars)?
                .map(|value| ExternRef::new(&mut caller, Node::Json(value)))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::JsonBuilderNew.name(),
        |mut caller: Caller<'_, T>, kind: i32, source: Option<Handle>| {
            let mut builder = Builder::new(kind)?;
            if let Some(source) = source {
                builder.merge(stored(&caller, &source)?)?;
            }
            ExternRef::new(&mut caller, Mutex::new(builder))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::JsonBuilderUpdate.name(),
        |mut caller: Caller<'_, T>,
         receiver: Handle,
         op: i32,
         name: Option<GuestArray>,
         index: i32,
         kind: i32,
         bits: i64,
         chars: Option<GuestArray>,
         value: Option<Handle>| {
            let name = name.map(|name| string(&mut caller, &name)).transpose()?;
            let payload = if op == doc::JSON_REMOVE {
                None
            } else if kind == doc::JSON_REFERENCE {
                Some(stored(&caller, &value.context("missing JSON value")?)?.clone())
            } else {
                let Some(payload) = scalar(&mut caller, kind, bits, chars)? else {
                    return Ok(doc::JSON_BAD_NUMBER);
                };
                Some(payload)
            };
            data::<Mutex<Builder>, _>(&caller, &receiver)?
                .lock_unpoisoned()
                .update(op, name, index, payload)
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::JsonBuilderBuild.name(),
        |mut caller: Caller<'_, T>, handle: Handle| {
            let value = data::<Mutex<Builder>, _>(&caller, &handle)?
                .lock_unpoisoned()
                .build();
            ExternRef::new(&mut caller, Node::Json(value))
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_build_transfers_ordered_members_and_reuses_the_builder() -> Result<()> {
        let mut target = Builder::new(doc::OBJECT)?;
        for key in ["replace", "remove", "keep"] {
            target.update(
                doc::JSON_ADD,
                Some(key.into()),
                0,
                Some(Json::Parsed(Value::from(1))),
            )?;
        }
        target.update(doc::JSON_REMOVE, Some("remove".into()), 0, None)?;
        target.update(
            doc::JSON_ADD,
            Some("replace".into()),
            0,
            Some(Json::Parsed(Value::from(2))),
        )?;
        let built = target.build();
        assert_eq!(sonic_rs::to_string(&built)?, r#"{"replace":2,"keep":1}"#);
        assert_eq!(target.build().size(), 0);
        target.merge(&built)?;
        target.update(doc::JSON_REMOVE, Some("replace".into()), 0, None)?;
        assert_eq!(sonic_rs::to_string(&target.build())?, r#"{"keep":1}"#);
        assert_eq!(built.size(), 2);
        Ok(())
    }

    #[test]
    fn array_edits_validate_indices_before_mutating() -> Result<()> {
        let mut target = Builder::new(doc::ARRAY)?;
        assert_eq!(
            target.update(doc::JSON_REMOVE, None, -1, None)?,
            doc::JSON_BAD_INDEX
        );
        target.update(
            doc::JSON_INSERT,
            None,
            0,
            Some(Json::Parsed(Value::from(1))),
        )?;
        assert_eq!(
            target.update(
                doc::JSON_SET,
                None,
                1,
                Some(Json::Parsed(Value::new_null()))
            )?,
            doc::JSON_BAD_INDEX
        );
        target.update(
            doc::JSON_INSERT,
            None,
            1,
            Some(Json::Parsed(Value::new_null())),
        )?;
        assert_eq!(sonic_rs::to_string(&target.build())?, "[1,null]");
        assert_eq!(sonic_rs::to_string(&target.build())?, "[]");
        Ok(())
    }
}
