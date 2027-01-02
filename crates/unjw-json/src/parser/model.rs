//! Pull events from an immutable JSON object or array without serializing it.

use std::sync::Arc;

use unjw::wasm::archive_runtime::{document as doc, json_parser as abi};
use wasmtime::{Caller, EqRef, Result, Rooted, error::Context};

use super::{GuestArray, Json};
use crate::pointer::retained::View;

struct Carrier {
    marker: Json,
    parent: Option<Arc<Carrier>>,
}

enum Members {
    Array {
        value: Json,
        index: usize,
    },
    Object {
        entries: indexmap::map::IntoIter<String, Json>,
        value: Option<Json>,
    },
}

struct Scope {
    members: Members,
    carrier: Option<Arc<Carrier>>,
}

impl Scope {
    fn array(&self) -> bool {
        matches!(self.members, Members::Array { .. })
    }
}

pub(super) struct Cursor {
    root: Option<Json>,
    stack: Vec<Scope>,
    ended: bool,
}

pub(super) struct Next {
    event: i32,
    text: Vec<u16>,
    value: Option<Json>,
    carrier: Option<Arc<Carrier>>,
}

impl Next {
    fn event(event: i32, text: Vec<u16>) -> Self {
        Self {
            event,
            text,
            value: None,
            carrier: None,
        }
    }

    fn value(value: Json, carrier: Option<Arc<Carrier>>) -> Self {
        Self {
            event: abi::NONE,
            text: Vec::new(),
            value: Some(value),
            carrier,
        }
    }

    pub fn resolve<T>(
        &mut self,
        caller: &mut Caller<'_, T>,
        mut cells: Option<GuestArray>,
    ) -> Result<Option<Rooted<EqRef>>> {
        let Some(marker @ Json::Retained(..)) = self.value.as_ref() else {
            return Ok(None);
        };
        let mut parents = Vec::new();
        let mut carrier = self.carrier.as_deref();
        while let Some(current) = carrier {
            parents.push(&current.marker);
            carrier = current.parent.as_deref();
        }
        for parent in parents.into_iter().rev() {
            cells = View {
                native: parent.clone(),
                cells,
            }
            .container(caller)?
            .cells;
        }
        let view = View {
            native: marker.clone(),
            cells,
        };
        if marker.kind() == doc::NUMBER {
            return view.alias(caller);
        }
        self.carrier = Some(Arc::new(Carrier {
            marker: marker.clone(),
            parent: self.carrier.take(),
        }));
        self.value = Some(view.container(caller)?.native);
        Ok(None)
    }
}

impl Cursor {
    pub fn new(root: Json) -> Self {
        Self {
            root: Some(root),
            stack: Vec::new(),
            ended: false,
        }
    }

    pub fn has_next(&self) -> bool {
        self.root.is_some() || self.stack.len() > usize::from(self.ended)
    }

    pub fn pull(&mut self) -> Next {
        if let Some(root) = self.root.take() {
            return Next::value(root, None);
        }
        if !self.has_next() {
            return Next::event(abi::NONE, Vec::new());
        }
        if self.ended {
            self.stack.pop();
            self.ended = false;
        }
        let scope = self.stack.last_mut().expect("active JSON model scope");
        match &mut scope.members {
            Members::Array { value, index } => {
                if let Some(item) = value.item(*index) {
                    *index += 1;
                    return Next::value(item, scope.carrier.clone());
                }
            }
            Members::Object { entries, value } => {
                if let Some(item) = value.take() {
                    return Next::value(item, scope.carrier.clone());
                }
                if let Some((name, entry)) = entries.next() {
                    *value = Some(entry);
                    return Next::event(abi::KEY_NAME, name.encode_utf16().collect());
                }
            }
        }
        self.ended = true;
        Next::event(end(scope.array()), Vec::new())
    }

    pub fn finish(&mut self, next: Next) -> Result<(i32, Vec<u16>)> {
        let Next {
            event,
            text,
            value,
            carrier,
        } = next;
        let Some(value) = value else {
            return Ok((event, text));
        };
        let event = match value.kind() {
            doc::ARRAY => {
                self.stack.push(Scope {
                    members: Members::Array { value, index: 0 },
                    carrier,
                });
                abi::START_ARRAY
            }
            doc::OBJECT => {
                self.stack.push(Scope {
                    members: Members::Object {
                        entries: value.object_members().into_iter(),
                        value: None,
                    },
                    carrier,
                });
                abi::START_OBJECT
            }
            doc::STRING => {
                return Ok((
                    abi::VALUE_STRING,
                    value
                        .string()
                        .context("JSON model string is unavailable")?
                        .encode_utf16()
                        .collect(),
                ));
            }
            doc::NUMBER => {
                let text = if matches!(value, Json::Retained(..)) {
                    Vec::new()
                } else {
                    sonic_rs::to_string(&value)?.encode_utf16().collect()
                };
                return Ok((abi::VALUE_NUMBER, text));
            }
            doc::TRUE => abi::VALUE_TRUE,
            doc::FALSE => abi::VALUE_FALSE,
            _ => abi::VALUE_NULL,
        };
        Ok((event, Vec::new()))
    }

    pub fn skip(&mut self, array: bool) -> Option<i32> {
        if self.ended {
            return None;
        }
        if let Some(root) = &self.root {
            if (root.kind() == doc::ARRAY) != array {
                return None;
            }
            self.root = None;
        } else {
            let scope = self.stack.last_mut()?;
            if scope.array() != array {
                return None;
            }
            // An ended nested scope remains current until next() advances its parent.
            self.ended = true;
        }
        Some(end(array))
    }
}

fn end(array: bool) -> i32 {
    if array {
        abi::END_ARRAY
    } else {
        abi::END_OBJECT
    }
}
