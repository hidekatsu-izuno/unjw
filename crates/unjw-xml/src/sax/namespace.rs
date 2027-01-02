//! NamespaceSupport's scope stack lives as long as its WasmGC owner.
use unjw_host_wasmtime::MutexExt;
use super::*;
use abi::namespace as op;
use std::sync::{Arc, Mutex};
use wasmtime::ExternRef;

use unjw_host_wasmtime::Handle;
const XML: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS: &str = "http://www.w3.org/xmlns/2000/";

#[derive(Default)]
struct State {
    contexts: Vec<ContextFrame>,
    declarations: bool,
}

#[derive(Default)]
struct ContextFrame {
    // Prefix order follows Java's HashMap bucket order. The reverse mapping
    // remembers the most recently bound prefix even on redeclaration.
    bindings: Arc<Vec<(String, String)>>,
    declared: Vec<String>,
}

pub(super) fn bucket_order(names: &mut [impl AsRef<str>]) {
    let mut cap = 16;
    while names.len() > cap * 3 / 4 {
        cap *= 2;
    }
    names.sort_by_key(|name| {
        let h = name
            .as_ref()
            .encode_utf16()
            .fold(0u32, |h, ch| h.wrapping_mul(31).wrapping_add(ch as u32));
        ((h ^ (h >> 16)) as usize) & (cap - 1)
    });
}

impl State {
    fn new() -> Self {
        let mut state = Self {
            contexts: vec![ContextFrame::default()],
            declarations: false,
        };
        state.bind("xml", XML);
        state
    }
    fn top(&self) -> &ContextFrame {
        self.contexts.last().unwrap()
    }
    fn bind(&mut self, prefix: &str, uri: &str) {
        let frame = self.contexts.last_mut().unwrap();
        Arc::make_mut(&mut frame.bindings).push((prefix.to_owned(), uri.to_owned()));
        frame.declared.push(prefix.to_owned());
    }
    fn edit(&mut self, operation: i32, key: &str, value: &str) -> bool {
        match operation {
            op::PUSH => self.contexts.push(ContextFrame {
                bindings: self.top().bindings.clone(),
                declared: Vec::new(),
            }),
            op::POP => {
                if self.contexts.len() == 1 {
                    return false;
                }
                self.contexts.pop();
            }
            op::DECLARE => {
                if matches!(key, "xml" | "xmlns") {
                    return false;
                }
                self.bind(key, value);
            }
            op::ENABLE | op::DISABLE => {
                if self.contexts.len() != 1 {
                    return false;
                }
                if self.declarations != (operation == op::ENABLE) {
                    if self.declarations {
                        *self = Self::new();
                    } else {
                        self.declarations = true;
                        self.bind("xmlns", XMLNS);
                    }
                }
            }
            op::ENABLED => return self.declarations,
            _ => return false,
        }
        true
    }
    fn uri(&self, prefix: &str) -> Option<&str> {
        self.top()
            .bindings
            .iter()
            .rev()
            .find(|(p, _)| p == prefix)
            .map(|(_, u)| u.as_str())
            .filter(|uri| !prefix.is_empty() || !uri.is_empty())
    }
    fn query(&self, operation: i32, key: &str) -> Option<Vec<String>> {
        let frame = self.top();
        Some(match operation {
            op::URI => vec![self.uri(key)?.into()],
            op::PREFIX => vec![
                frame
                    .bindings
                    .iter()
                    .rev()
                    .find(|(p, u)| !p.is_empty() && u == key)?
                    .0
                    .clone(),
            ],
            op::DECLARED => frame.declared.clone(),
            op::PREFIXES | op::FILTERED => {
                let mut seen = std::collections::HashSet::new();
                let mut names = frame
                    .bindings
                    .iter()
                    .filter_map(|(p, _)| (!p.is_empty() && seen.insert(p)).then_some(p.clone()))
                    .collect::<Vec<_>>();
                bucket_order(&mut names);
                if operation == op::FILTERED {
                    names.retain(|p| self.uri(p) == Some(key));
                }
                names
            }
            op::ELEMENT | op::ATTRIBUTE => {
                let (uri, local) = if let Some((prefix, local)) = key.split_once(':') {
                    if prefix == "xmlns" && operation == op::ELEMENT {
                        return None;
                    }
                    (self.uri(prefix)?, local)
                } else if operation == op::ATTRIBUTE {
                    (
                        if self.declarations && key == "xmlns" {
                            XMLNS
                        } else {
                            ""
                        },
                        key,
                    )
                } else {
                    (self.uri("").unwrap_or_default(), key)
                };
                vec![uri.into(), local.into(), key.into()]
            }
            _ => return None,
        })
    }
}
fn state<'a, T>(
    caller: &'a Caller<'_, T>,
    handle: &Handle,
) -> Result<std::sync::MutexGuard<'a, State>> {
    Ok(unjw_host_wasmtime::host_ref::<Mutex<State>, _>(caller, &handle, "invalid namespace context")?
        .lock_unpoisoned())
}
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::SaxNamespaceNew.name(),
        |mut caller: Caller<'_, T>| ExternRef::new(&mut caller, Mutex::new(State::new())),
    )?;
    linker.func_wrap(
        MODULE,
        Import::SaxNamespaceEdit.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         operation: i32,
         key: Option<GuestArray>,
         value: Option<GuestArray>|
         -> Result<i32> {
            let key = key
                .map(|a| string(&mut caller, &a))
                .transpose()?
                .unwrap_or_default();
            let value = value
                .map(|a| string(&mut caller, &a))
                .transpose()?
                .unwrap_or_default();
            Ok(i32::from(
                state(&caller, &handle)?.edit(operation, &key, &value),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::SaxNamespaceQuery.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         operation: i32,
         key: Option<GuestArray>,
         chars: GuestArray,
         text: Rooted<StructRef>,
         items: GuestArray|
         -> Result<Option<GuestArray>> {
            let key = key
                .map(|a| string(&mut caller, &a))
                .transpose()?
                .unwrap_or_default();
            let values = state(&caller, &handle)?.query(operation, &key);
            let Some(values) = values else {
                return Ok(None);
            };
            let ty = text.ty(&caller)?;
            let allocator = PayloadAllocator::new(&mut caller, ty);
            let mut entries = Vec::with_capacity(values.len());
            for value in values {
                let data = char_array(&mut caller, &chars, value.encode_utf16())?;
                let text = PayloadAllocator::allocate(
                    &mut caller,
                    &allocator,
                    &[Val::AnyRef(Some(data.into()))],
                )?;
                entries.push(Val::AnyRef(Some(text.into())));
            }
            let ty = items.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            Ok(Some(ArrayRef::new_fixed(&mut caller, &pre, &entries)?))
        },
    )?;
    Ok(())
}
