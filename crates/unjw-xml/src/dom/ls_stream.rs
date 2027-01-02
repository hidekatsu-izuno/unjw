//! Drive fastxml synchronously. Java reads and filter calls happen outside
//! the arena lock, so callbacks can inspect and edit the partial document.
use super::super::xml_input::{self, Input, Mode, ReadGuest};
use super::*;
use unjw_host_wasmtime::object::Payload;
use std::{
    cell::RefCell,
    io::{self, Read},
};
use wasmtime::{EqRef, Func, OwnedRooted, RootScope, Rooted, StructRef, TypedFunc, error::Context};

use unjw_host_wasmtime::GuestRef as Guest;
type Event = TypedFunc<(Guest, i32, i32), Guest>;
const REJECT: i32 = 2;
const SKIP: i32 = 3;
const INTERRUPT: i32 = 4;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::DomLsParse.name(), parse::<T>)?;
    Ok(())
}

struct Bridge<'a, T: 'static> {
    caller: Caller<'a, T>,
    context: Rooted<StructRef>,
    read: ReadGuest,
    event: Option<Event>,
    scratch: GuestArray,
    characters: bool,
    registered: bool,
    interrupted: bool,
    failure: Option<Result<OwnedRooted<EqRef>>>,
}

impl<T: 'static> Bridge<'_, T> {
    fn chunk(&mut self) -> io::Result<Vec<u8>> {
        match xml_input::read_guest(
            &mut self.caller,
            self.context,
            &self.read,
            self.scratch,
            self.characters,
        ) {
            Ok((None, bytes)) => {
                self.registered = true;
                return Ok(bytes);
            }
            Ok((Some(error), _)) => self.failure = Some(Ok(error)),
            Err(error) => self.failure = Some(Err(error)),
        }
        Err(io::Error::other("DOM input failed"))
    }

    fn filter(&mut self, kind: i32, id: Id) -> fastxml::Result<i32> {
        let Some(event) = &self.event else {
            return Ok(1);
        };
        let result = (|| -> Result<_> {
            let mut scope = RootScope::new(&mut self.caller);
            if let Some(error) = event.call(
                &mut scope,
                (Some(self.context.to_eqref()), kind, i32::try_from(id)?),
            )? {
                return Ok(Err(error.to_owned_rooted(&mut scope)?));
            }
            let decision = self
                .context
                .payload_field(&mut scope, abi::sax::READ_COUNT)?
                .unwrap_i32();
            Ok(Ok(decision))
        })();
        match result {
            Ok(Ok(INTERRUPT)) => self.interrupted = true,
            Ok(Ok(decision)) => return Ok(decision),
            Ok(Err(error)) => self.failure = Some(Ok(error)),
            Err(error) => self.failure = Some(Err(error)),
        }
        Err(fastxml::Error::InvalidOperation(
            "DOM filter stopped".into(),
        ))
    }
}

// fastxml consumes the doctype internally. Keep only the decoded prolog
// until the first element, then discard even the input buffer's lookahead.
struct Prolog<'a, R>(R, &'a RefCell<Option<Vec<u8>>>);
impl<R: Read> Read for Prolog<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.0.read(buf)?;
        if let Some(bytes) = self.1.borrow_mut().as_mut() {
            bytes.extend_from_slice(&buf[..n]);
        }
        Ok(n)
    }
}

#[allow(clippy::too_many_arguments)]
fn parse<T: 'static>(
    mut caller: Caller<'_, T>,
    handle: Handle,
    context: Rooted<StructRef>,
    read: Option<Func>,
    event: Option<Func>,
    scratch: GuestArray,
    label: Option<GuestArray>,
    uri: Option<GuestArray>,
    chars: i32,
) -> Result<(i32, i32, Guest)> {
    let document = xml(&caller, &handle)?.clone();
    ensure!(document.kind() == doc::DOCUMENT, "expected LS document");
    let uri = uri
        .map(|v| super::super::string(&mut caller, &v))
        .transpose()?;
    let label = label
        .map(|v| super::super::string(&mut caller, &v))
        .transpose()?;
    let read = read.context("missing DOM input callback")?.typed(&caller)?;
    let event = event.map(|f| f.typed(&caller)).transpose()?;
    let characters = chars != 0;
    let bridge = RefCell::new(Bridge {
        caller,
        context,
        read,
        event,
        scratch,
        characters,
        registered: characters,
        interrupted: false,
        failure: None,
    });
    let result = (|| -> fastxml::Result<()> {
        let input = Input::new(Mode::Sax, characters, label.as_deref(), || {
            bridge.borrow_mut().chunk()
        })?;
        document.with_tree(|_, tree| {
            tree.metadata.uri = uri;
            tree.metadata.input_encoding = Some(
                if characters {
                    "UTF-16"
                } else {
                    input.encoding()
                }
                .to_owned(),
            );
        });
        let prolog = RefCell::new(Some(Vec::new()));
        let reader = io::BufReader::new(Prolog(input, &prolog));
        let mut builder = Builder::default();
        let mut parents = Vec::<(Id, Xml, bool)>::new();
        let mut rejected = 0usize;
        let mut pending_text = None;
        Parser::from_reader(reader).for_each_event(|event| {
            let start = matches!(event, XmlEvent::StartElement { .. });
            let end = matches!(event, XmlEvent::EndElement { .. });
            let text = matches!(event, XmlEvent::Text(_) | XmlEvent::CData(_));
            if rejected != 0 {
                if start {
                    rejected += 1;
                }
                if end {
                    rejected -= 1;
                }
                if rejected != 0 {
                    return Ok(());
                }
            }
            if !text && let Some(node) = pending_text.take() {
                finish(&document, node, &mut bridge.borrow_mut())?;
            }
            let parent = builder.stack.last().map_or(0, |entry| entry.0);
            let filtering = bridge.borrow().event.is_some();
            let new = document.with_tree(|at, tree| -> fastxml::Result<_> {
                if let Some((id, owner, _)) = parents.last()
                    && tree.nodes[*id].handle.as_ptr() != Arc::as_ptr(&owner.location)
                {
                    return Err(fastxml::Error::InvalidOperation(
                        "parent adopted during parsing".into(),
                    ));
                }
                if start
                    && let Some(bytes) = prolog.take()
                    && let Some((decl, position)) = dtd::parse(&bytes, false)
                        .map_err(|e| fastxml::Error::InvalidOperation(e.to_string()))?
                {
                    builder.declarations = Some(decl.attributes.clone());
                    let before = tree.children(0).nth(position);
                    let id = tree.add(Kind::Dtd(Box::new(decl)));
                    tree.insert(0, id, before);
                }
                builder.accept(
                    tree,
                    event,
                    doc::PARSE_NAMESPACES | doc::PARSE_COALESCE | doc::PARSE_LS,
                    !characters,
                )?;
                if !filtering {
                    return Ok(None);
                }
                if start
                    || (text && parent != 0)
                    || matches!(
                        event,
                        XmlEvent::Comment(_) | XmlEvent::ProcessingInstruction { .. }
                    )
                {
                    if let Some(id) = tree.nodes[parent].last {
                        if start && parent != 0 {
                            tree.unlink(id);
                        }
                        return Ok(Some((id, tree.handle(&at.tree, id))));
                    }
                }
                Ok(None)
            })?;
            if !filtering {
                return Ok(());
            }
            if end {
                if let Some((id, node, notify)) = parents.pop()
                    && notify
                {
                    finish(&document, (id, node), &mut bridge.borrow_mut())?;
                }
            } else if let Some((id, node)) = new {
                if start {
                    let decision = if parent == 0 {
                        1
                    } else {
                        bridge.borrow_mut().filter(-doc::ELEMENT, id)?
                    };
                    if matches!(decision, REJECT | SKIP) {
                        if decision == REJECT {
                            rejected = 1;
                        }
                        builder.stack.last_mut().unwrap().0 = parent;
                        // The listener may have adopted the parent into another
                        // document. Retain the original handle and let the next
                        // event check it before accessing the old arena slot.
                        let Some((_, owner, _)) = parents.last() else {
                            return Err(fastxml::Error::InvalidOperation(
                                "missing filter parent".into(),
                            ));
                        };
                        parents.push((parent, owner.clone(), false));
                    } else {
                        if parent != 0 {
                            document.with_tree(|_, tree| {
                                if tree.nodes[id].handle.as_ptr() != Arc::as_ptr(&node.location)
                                    || parents.last().is_none_or(|(_, owner, _)| {
                                        tree.nodes[parent].handle.as_ptr()
                                            != Arc::as_ptr(&owner.location)
                                    })
                                    || tree.nodes[id].parent.is_some()
                                    || tree
                                        .validate_child_edit(parent, doc::DOM_APPEND, id, None)
                                        .is_err()
                                {
                                    return Err(fastxml::Error::InvalidOperation(
                                        "invalid filter edit".into(),
                                    ));
                                }
                                tree.insert(parent, id, None);
                                Ok(())
                            })?;
                        }
                        parents.push((id, node, parent != 0));
                    }
                } else if text {
                    pending_text = Some((id, node));
                } else {
                    finish(&document, (id, node), &mut bridge.borrow_mut())?;
                }
            }
            Ok(())
        })
    })();
    let mut bridge = bridge.into_inner();
    let error = bridge
        .failure
        .transpose()?
        .map(|e| e.to_rooted(&mut bridge.caller));
    Ok((
        i32::from(result.is_ok() || bridge.interrupted),
        i32::from(bridge.registered),
        error,
    ))
}

fn finish<T: 'static>(
    document: &Xml,
    (id, node): (Id, Xml),
    bridge: &mut Bridge<'_, T>,
) -> fastxml::Result<()> {
    // A Java read between text chunks can move an earlier node. Do not
    // build a guest wrapper for a vacant or reused slot in this document.
    let kind = document.with_tree(|_, tree| {
        (tree.nodes[id].handle.as_ptr() == Arc::as_ptr(&node.location))
            .then(|| tree.nodes[id].code())
    });
    let Some(kind) = kind else { return Ok(()) };
    let decision = bridge.filter(kind, id)?;
    if matches!(decision, REJECT | SKIP) {
        document.with_tree(|_, tree| {
            if tree.nodes[id].handle.as_ptr() != Arc::as_ptr(&node.location) {
                return;
            }
            if let Some(parent) = tree.nodes[id].parent {
                if decision == SKIP {
                    while let Some(child) = tree.nodes[id].first {
                        tree.unlink(child);
                        tree.insert(parent, child, Some(id));
                    }
                }
                tree.unlink(id);
            }
        });
    }
    Ok(())
}
