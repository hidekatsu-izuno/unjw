//! JSON-P materializes only the subtree requested at the current event.

use std::sync::Arc;

use indexmap::IndexMap;
use sonic_rs::Value;
use unjw::wasm::archive_runtime::json_parser as abi;

use super::{Json, Parser};

enum Container {
    Array(Vec<Json>),
    Object {
        members: IndexMap<String, Json>,
        key: Option<String>,
    },
}

impl Container {
    fn start(event: i32) -> Option<Self> {
        match event {
            abi::START_ARRAY => Some(Self::Array(Vec::new())),
            abi::START_OBJECT => Some(Self::Object {
                members: IndexMap::new(),
                key: None,
            }),
            _ => None,
        }
    }

    fn finish(self) -> Json {
        match self {
            Self::Array(items) => Json::Array(Arc::new(items)),
            Self::Object { members, .. } => Json::Object(Arc::new(members)),
        }
    }

    fn add(&mut self, value: Json, strategy: i32) -> Result<(), String> {
        match self {
            Self::Array(items) => items.push(value),
            Self::Object { members, key } => {
                let key = key.take().expect("object value follows its key");
                match members.entry(key) {
                    indexmap::map::Entry::Vacant(entry) => {
                        entry.insert(value);
                    }
                    indexmap::map::Entry::Occupied(mut entry) => match strategy {
                        abi::KEY_LAST => {
                            entry.insert(value);
                        }
                        abi::KEY_FIRST => {}
                        _ => return Err(entry.key().clone()),
                    },
                }
            }
        }
        Ok(())
    }

    fn key(&mut self, units: &[u16]) {
        if let Self::Object { key, .. } = self {
            *key = Some(String::from_utf16_lossy(units));
        }
    }
}

pub(super) struct Tree(Vec<Container>);

impl Parser {
    pub(super) fn materialize(
        &mut self,
        requested: i32,
        normalize: fn(&[u16]) -> Option<String>,
    ) -> Result<Json, i32> {
        if self.tree.is_none() {
            if requested != abi::ANY_VALUE && requested != self.current {
                return Err(abi::WRONG_STATE);
            }
            let Some(root) = Container::start(self.current) else {
                return self.scalar(normalize);
            };
            self.tree = Some(Tree(vec![root]));
        }

        loop {
            let event = self.next();
            if event <= abi::NONE {
                if event != abi::NEED_INPUT {
                    self.tree = None;
                }
                return Err(event);
            }
            match event {
                abi::START_ARRAY | abi::START_OBJECT => {
                    self.containers()
                        .push(Container::start(event).expect("opening event"));
                }
                abi::END_ARRAY | abi::END_OBJECT => {
                    let container = self
                        .containers()
                        .pop()
                        .expect("closing event has a container");
                    let value = container.finish();
                    if !self.containers().is_empty() {
                        self.add(value)?;
                    } else {
                        self.tree = None;
                        return Ok(value);
                    }
                }
                abi::KEY_NAME => {
                    let Tree(frames) = self.tree.as_mut().expect("materializing JSON subtree");
                    frames
                        .last_mut()
                        .expect("key has an object frame")
                        .key(&self.text);
                }
                _ => {
                    let value = match self.scalar(normalize) {
                        Ok(value) => value,
                        Err(error) => {
                            self.tree = None;
                            return Err(error);
                        }
                    };
                    self.add(value)?;
                }
            }
        }
    }

    fn containers(&mut self) -> &mut Vec<Container> {
        &mut self.tree.as_mut().expect("materializing JSON subtree").0
    }

    fn add(&mut self, value: Json) -> Result<(), i32> {
        let strategy = self.key_strategy;
        let parent = self.containers().last_mut().expect("value has a container");
        if let Err(key) = parent.add(value, strategy) {
            self.tree = None;
            return Err(self.duplicate_key(key));
        }
        Ok(())
    }

    fn scalar(&self, normalize: fn(&[u16]) -> Option<String>) -> Result<Json, i32> {
        let value = match self.current {
            abi::KEY_NAME | abi::VALUE_STRING => Value::from(&String::from_utf16_lossy(&self.text)),
            abi::VALUE_NUMBER => {
                let text = normalize(&self.text).ok_or(abi::BAD_NUMBER)?;
                sonic_rs::from_str(&text).map_err(|_| abi::BAD_NUMBER)?
            }
            abi::VALUE_TRUE => Value::from(true),
            abi::VALUE_FALSE => Value::from(false),
            abi::VALUE_NULL => Value::new_null(),
            _ => return Err(abi::WRONG_STATE),
        };
        Ok(Json::Parsed(value))
    }
}
