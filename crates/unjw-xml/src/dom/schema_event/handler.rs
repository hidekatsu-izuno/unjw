//! Snapshot the PSVI for one SAX callback. A saved TypeInfo must not keep
//! the source tree or the validator alive.
use unjw_host_wasmtime::MutexExt;
use super::super::super::validation::{self, Diagnostic, Grammar, checked};
use super::*;
use schema::{Info, Phase};

#[derive(Default)]
pub(super) struct Events {
    pub(super) attributes: Vec<Id>,
    stack: Vec<OpenElement>,
    reported: Vec<u8>,
}

struct OpenElement {
    index: usize,
    model: Option<content::Model>,
    content: content::Content,
}

struct AttributeInfo {
    ty: Option<Arc<Info>>,
    id: bool,
    default: Option<[String; 4]>,
}
struct Frame {
    ty: Option<Arc<Info>>,
    attrs: Vec<AttributeInfo>,
    text: Option<Vec<u16>>,
}
impl Frame {
    fn info(&self, i: i32) -> Option<&Info> {
        if i < 0 {
            self.ty.as_deref()
        } else {
            self.attrs.get(i as usize)?.ty.as_deref()
        }
    }
}

impl Builder {
    fn step(&mut self, grammar: &Arc<Grammar>, flags: i32) -> Option<(Frame, Vec<Diagnostic>)> {
        let start = flags & 1 != 0;
        let t = &mut self.tree;
        let state = &mut self.events;
        let (id, index) = if start {
            let index = state.reported.len();
            state.reported.push(0);
            (self.current, index)
        } else {
            (t.nodes[self.current].last?, state.stack.last()?.index)
        };
        let empty = t.nodes[id].first.is_none();
        let mut spans = std::mem::take(&mut t.schema_locations);
        let span = spans.get(index);
        let mut errors = Vec::new();
        let parent = t.event_parent(id, grammar);
        let decl = t.annotate_element(
            id,
            parent,
            grammar,
            &mut errors,
            span,
            if start { Phase::Start } else { Phase::End },
        );
        let nil = decl.is_some_and(|d| d.nil);
        let ty = decl.and_then(|d| d.ty);
        if nil || errors.iter().any(|e| e.message.starts_with("cvc-elt.3.")) {
            state.reported[index] |= checked::NIL;
        }
        let name = t.nodes[id].name()?;
        let java8 = flags & 4 != 0;
        let message = if start {
            let mut message = None;
            if let Some(parent) = state.stack.last_mut() {
                if parent.content.excludes_children() {
                    state.reported[index] |= checked::CHILD;
                    if matches!(parent.content, content::Content::MixedEmpty) {
                        message = Some(format!(
                            "cvc-complex-type.2.4.d: Invalid content was found starting with element '{}'. No child element is expected at this point.",
                            name.qualified
                        ));
                        parent.content = content::Content::MixedFailed;
                    }
                } else if let Some(model) = &mut parent.model {
                    message = model.step(name, java8, grammar);
                    if model.failed {
                        state.reported[index] |= checked::CHILD;
                        state.reported[parent.index] |= checked::MINIMUM;
                    }
                }
            }
            let info = t.nodes[id].schema_type.as_deref();
            state.stack.push(OpenElement {
                index,
                model: content::Model::new(grammar, info, if nil { None } else { ty }),
                content: if nil {
                    content::Content::Free
                } else {
                    content::Content::of(info, ty)
                },
            });
            message
        } else {
            let OpenElement { model, content, .. } = state.stack.pop()?;
            if let Some(message) = content.end_error(t, id, &name.qualified) {
                state.reported[index] |= checked::CONTENT;
                errors.push(Diagnostic {
                    message: message.into(),
                    position: span.map_or((-1, -1), |s| s.end),
                    ids: span.and_then(|s| s.ids(true)),
                });
            }
            // A wholly absent optional xs:all group satisfies its own
            // minimum, even when its members are individually required.
            let message = model.as_ref().and_then(|m| m.finish(&name.qualified));
            if message.is_some() || model.as_ref().is_some_and(content::Model::unordered) {
                state.reported[index] |= checked::MINIMUM;
            }
            message
        };
        if let Some(message) = message {
            errors.push(Diagnostic {
                message: message.into(),
                position: span.map_or((-1, -1), |s| if start { s.start } else { s.end }),
                ids: span.and_then(|s| s.ids(!start)),
            });
        }
        let mut frame = Frame {
            ty: t.nodes[id].schema_type.clone(),
            attrs: Vec::new(),
            text: None,
        };
        if start {
            if decl.is_none()
                && let Some(message) = t.missing_declaration(id, parent, grammar, java8)
            {
                state.reported[index] |= checked::DECLARATION;
                errors.push(Diagnostic {
                    message: message.into(),
                    position: span.map_or((-1, -1), |s| s.start),
                    ids: span.and_then(|s| s.ids(false)),
                });
            }
            if errors
                .iter()
                .any(|e| e.message.starts_with("cvc-complex-type.4:"))
            {
                state.reported[index] |= checked::ATTRIBUTE;
            }
            let defaults = t.nodes[id]
                .attributes()
                .iter()
                .copied()
                .filter(|&a| !t.attribute(a).specified);
            for a in state.attributes.iter().copied().chain(defaults) {
                let attr = t.attribute(a);
                let name = &attr.name;
                frame.attrs.push(AttributeInfo {
                    ty: t.nodes[a].schema_type.clone(),
                    id: attr.is_id,
                    default: (!attr.specified).then(|| {
                        [
                            name.namespace.as_deref().unwrap_or("").to_string(),
                            name.local().unwrap_or(&name.qualified).to_string(),
                            name.qualified.to_string(),
                            String::from_utf16_lossy(&t.attribute_value(a)),
                        ]
                    }),
                });
            }
        } else {
            if empty && t.nodes[id].first.is_some() {
                frame.text = t.text(id);
            }
            if !nil
                && let Some((value, kind)) = t.invalid_value(id, grammar, ty)
                && let Kind::Element(name, _) = &t.nodes[id].kind
            {
                state.reported[index] |= checked::VALUE;
                let kind = match kind.as_str() {
                    "int" | "long" | "short" | "byte" | "unsignedInt" | "unsignedLong"
                    | "unsignedShort" | "unsignedByte" => "integer",
                    k => k,
                };
                for message in [
                    format!(
                        "cvc-datatype-valid.1.2.1: '{value}' is not a valid value for '{kind}'."
                    ),
                    format!(
                        "cvc-type.3.1.3: The value '{value}' of element '{}' is not valid.",
                        name.qualified
                    ),
                ] {
                    errors.push(Diagnostic {
                        message: message.into(),
                        position: span.map_or((-1, -1), |s| s.end),
                        ids: span.and_then(|s| s.ids(true)),
                    });
                }
            }
        }
        t.schema_locations = std::mem::take(&mut spans);
        if !start && self.current == 0 {
            // Run document-wide constraints once, including content models
            // and identity constraints which need more than a single tag.
            let input = transform::schema_input(t, id)?;
            errors.extend(validation::remaining(
                input.as_bytes(),
                grammar,
                &t.schema_locations,
                &state.reported,
            )?);
        }
        Some((frame, errors))
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaStep.name(),
        |mut caller: Caller<'_, T>,
         sink: Handle,
         schema: Handle,
         flags: i32|
         -> Result<(Option<Handle>, i32, Option<Handle>, i32)> {
            let grammar = data::<Arc<Grammar>, _>(&caller, &schema)?;
            let result = data::<Mutex<Option<Builder>>, _>(&caller, &sink)?
                .lock_unpoisoned()
                .as_mut()
                .and_then(|b| b.step(grammar, flags));
            let Some((frame, errors)) = result else {
                return Ok((None, 0, None, -1));
            };
            let n = i32::try_from(frame.attrs.len())?;
            let count = i32::try_from(errors.len())?;
            Ok((
                Some(ExternRef::new(&mut caller, frame)?),
                n,
                if count == 0 {
                    None
                } else {
                    Some(ExternRef::new(&mut caller, errors)?)
                },
                count,
            ))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaFlag.name(),
        |caller: Caller<'_, T>, frame: Handle, index: i32, op: i32| -> Result<i32> {
            let f = data::<Frame, _>(&caller, &frame)?;
            Ok(i32::from(match op {
                2 => f.attrs[index as usize].id,
                3 => f.attrs[index as usize].default.is_none(),
                _ => f.info(index).is_some(),
            }))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaItem.name(),
        |mut caller: Caller<'_, T>,
         frame: Handle,
         index: i32,
         op: i32,
         template: GuestArray|
         -> Result<Option<GuestArray>> {
            let f = data::<Frame, _>(&caller, &frame)?;
            let value = match op {
                0 | 1 => f.info(index).and_then(|info| {
                    let s = if op == 0 {
                        &info.name.local_name
                    } else {
                        &info.name.namespace_uri
                    };
                    (!s.is_empty()).then(|| s.encode_utf16().collect::<Vec<_>>())
                }),
                2..=5 => f.attrs[index as usize]
                    .default
                    .as_ref()
                    .map(|a| a[(op - 2) as usize].encode_utf16().collect()),
                _ => f.text.clone(),
            };
            value
                .map(|v| char_array(&mut caller, &template, v.into_iter()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlSchemaDerived.name(),
        |mut caller: Caller<'_, T>,
         frame: Handle,
         index: i32,
         ns: Option<GuestArray>,
         name: Option<GuestArray>,
         mask: i32|
         -> Result<i32> {
            let ns = input(&mut caller, ns)?.and_then(|v| String::from_utf16(&v).ok());
            let name = input(&mut caller, name)?.and_then(|v| String::from_utf16(&v).ok());
            Ok(i32::from(
                data::<Frame, _>(&caller, &frame)?
                    .info(index)
                    .is_some_and(|i| i.derived(ns.as_deref().unwrap_or(""), name.as_deref(), mask)),
            ))
        },
    )?;
    Ok(())
}
