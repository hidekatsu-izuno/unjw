//! Stream fastxml events into the owning Java SAX reader.

use crate::runtime_cli::archive::object::RootedGcExt as _;
mod bindings;
mod external;
pub(super) use external::{doctype, markup};
pub(super) mod lexical;
pub(super) mod locations;
mod namespace;
mod scope;
mod validation;

use std::{cell::RefCell, io};

use fastxml::Parser;
use unjw::wasm::archive_runtime::{Import, MODULE, sax as abi};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, EqRef, Func, Linker, OwnedRooted, Result, RootScope, Rooted,
    StructRef, TypedFunc, Val, error::Context,
};

use super::{
    GuestArray, char_array, string,
    xml_input::{self, Input, Mode, ReadGuest},
};
use crate::runtime_cli::archive::object::{Payload, PayloadAllocator};

use crate::runtime_cli::archive::GuestRef;
type EventGuest = TypedFunc<(GuestRef, i32, GuestRef, i32, i32), GuestRef>;

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    namespace::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::SaxParseResolved.name(),
        external::parse::<T>,
    )?;
    linker.func_wrap(MODULE, Import::SaxParse.name(), parse::<T>)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn parse<T: 'static>(
    caller: Caller<'_, T>,
    context: Rooted<StructRef>,
    read: Option<Func>,
    event: Option<Func>,
    scratch: GuestArray,
    chars: GuestArray,
    text: Rooted<StructRef>,
    items: GuestArray,
    encoding: Option<GuestArray>,
    flags: i32,
) -> Result<GuestRef> {
    parse_input(
        caller, context, read, event, scratch, chars, text, items, encoding, flags, None,
    )
}

#[allow(clippy::too_many_arguments)]
fn parse_input<T: 'static>(
    mut caller: Caller<'_, T>,
    context: Rooted<StructRef>,
    read: Option<Func>,
    event: Option<Func>,
    scratch: GuestArray,
    chars: GuestArray,
    text: Rooted<StructRef>,
    items: GuestArray,
    encoding: Option<GuestArray>,
    flags: i32,
    resolver: Option<super::dom::SaxResolver>,
) -> Result<GuestRef> {
    let label = encoding
        .map(|array| string(&mut caller, &array))
        .transpose()?;
    let read = read
        .ok_or_else(|| wasmtime::Error::msg("missing SAX input callback"))?
        .typed(&caller)?;
    let event = event
        .ok_or_else(|| wasmtime::Error::msg("missing SAX event callback"))?
        .typed(&caller)?;
    let reader = context
        .payload_field(&mut caller, abi::READER_SLOT)?
        .anyref()
        .flatten()
        .context("missing SAX reader")?
        .rooted_struct(&mut caller)?
        .context("invalid SAX reader")?;
    let bridge = RefCell::new(Bridge {
        caller,
        context,
        reader,
        scratch,
        chars,
        text,
        items,
        read,
        event,
        failure: None,
    });
    let mut cursor = scope::Events::new(flags);
    let validation = flags & abi::VALIDATION != 0;
    let mut validator = validation.then(|| validation::Validator::new(flags));

    let result = (|| {
        bridge.borrow_mut().send(abi::START_DOCUMENT, &[], 1, 1)?;
        let characters = flags & abi::CHARACTERS != 0;
        let input = Input::new(Mode::Sax, characters, label.as_deref(), || {
            bridge.borrow_mut().read_chunk(characters)
        })
        .inspect_err(|error| {
            let event = if error.kind() == io::ErrorKind::Unsupported {
                abi::UNSUPPORTED_ENCODING
            } else if flags & abi::LEGACY_BYTE_ERRORS != 0
                && error
                    .get_ref()
                    .is_some_and(|e| e.is::<xml_input::MalformedBytes>())
            {
                abi::MALFORMED_BYTES
            } else {
                return;
            };
            let _ = bridge.borrow_mut().send(event, &[error.to_string()], 0, 0);
        })?;
        if !characters {
            bridge.borrow_mut().send(
                abi::LOCATOR_ENCODING,
                &[input.encoding().to_owned()],
                0,
                0,
            )?;
        }
        use std::io::Read;
        let mut input = io::BufReader::new(input);
        let mut prefix = Vec::new();
        let mut defaults = None;
        let mut entities = None;
        let lexical =
            (flags & abi::LEXICAL_EVENTS != 0).then_some(flags & abi::LEGACY_BYTE_ERRORS != 0);
        let doctype = external::prolog(&mut input, &mut prefix, resolver.is_some())?;
        let has_dtd = doctype.is_some();
        let locations = RefCell::new(locations::Locations::default());
        if has_dtd {
            locations.borrow_mut().main.advance(&prefix);
        }
        let mut replayed = 0;
        let resolved = has_dtd && resolver.is_some();
        let mut element_only = Default::default();
        let declarations = |subset: &str| {
            (defaults, element_only) = super::dom::dtd::sax_declarations(subset, |kind, args| {
                bridge.borrow_mut().send(kind, args, 0, 0)
            })?;
            Ok(())
        };
        if let Some(start) = doctype {
            if lexical.is_some() {
                if start > 0 {
                    // Replay the original prolog for offsets and XML checks,
                    // but notify Java of preceding PIs/comments before the DTD.
                    let head = (&prefix[..start]).chain(&b"<r/>"[..]);
                    Parser::from_reader(head).for_each_event(|event| {
                        if lexical::preamble(event) {
                            cursor.accept(
                                event,
                                0,
                                validation::Event::Unchanged,
                                || bridge.borrow_mut().options(),
                                |kind, values, line, column| {
                                    bridge.borrow_mut().send(kind, values, line, column)
                                },
                            )?;
                            replayed += 1;
                        }
                        Ok(())
                    })?;
                }
                let fields = super::dom::dtd::identifiers(&prefix)
                    .ok_or_else(|| io::Error::other("Invalid SAX DOCTYPE"))?;
                bridge.borrow_mut().send(abi::START_DTD, &fields, 0, 0)?;
            }
            let notify = |start: bool, name: &str| {
                if lexical.is_none() {
                    return Some(());
                }
                let kind = if start {
                    abi::START_ENTITY
                } else {
                    abi::END_ENTITY
                };
                bridge
                    .borrow_mut()
                    .send(kind, &[name.to_owned()], 0, 0)
                    .ok()
            };
            if let Some(resolver) = resolver {
                let read = bridge.borrow().read.clone();
                let result = resolver.open(
                    || std::cell::RefMut::map(bridge.borrow_mut(), |b| &mut b.caller),
                    read,
                    chars,
                    &mut prefix,
                    declarations,
                    None,
                    lexical.map(|_| notify),
                );
                entities = external::extract(&mut bridge.borrow_mut(), result)?;
            } else {
                entities = Some(super::dom::dtd::SaxEntities::local(
                    &mut prefix,
                    declarations,
                    notify,
                )?);
            }
            if lexical.is_some() {
                bridge.borrow_mut().send(abi::END_DTD, &[], 0, 0)?;
            }
            if let Some(validator) = &mut validator {
                validator.load(&prefix, resolved)?;
            }
        } else if let Some(resolver) = resolver
            && let Some(root) = external::root(&mut input, &mut prefix)?
        {
            let read = bridge.borrow().read.clone();
            let result = resolver.open(
                || std::cell::RefMut::map(bridge.borrow_mut(), |b| &mut b.caller),
                read,
                chars,
                &mut prefix,
                declarations,
                Some(root),
                None::<fn(bool, &str) -> Option<()>>,
            );
            entities = external::extract(&mut bridge.borrow_mut(), result)?;
        }
        cursor.element_only = element_only;
        let expand = entities.is_some() || lexical.is_some();
        let mut replace = |raw: Option<&str>| {
            let Some(entities) = entities.as_mut() else {
                let raw = raw.ok_or_else(|| io::Error::other("Missing entity reference"))?;
                let name = raw
                    .strip_prefix('&')
                    .and_then(|s| s.strip_suffix(';'))
                    .ok_or_else(|| io::Error::other("Invalid entity"))?;
                if !matches!(name, "amp" | "lt" | "gt" | "apos" | "quot") && !name.starts_with('#')
                {
                    return Ok((raw.to_string(), false));
                }
                let mut out = String::new();
                if !name.starts_with('#') {
                    let mut positions = locations.borrow_mut();
                    let at = positions.main.at;
                    positions.predefined(at);
                }
                lexical::reference(&mut out, name, lexical.unwrap());
                return Ok((out, false));
            };
            let mut b = bridge.borrow_mut();
            let result = entities.replace(
                &mut b.caller, raw, lexical, flags & abi::SKIP_EXTERNAL_GENERAL != 0,
                &mut locations.borrow_mut(),
            );
            external::extract(&mut b, result)
        };
        let bindings = bindings::Bindings::new(&defaults);
        let expanded;
        let mut original;
        let mut buffered;
        let mut bound;
        let mut replay;
        // An ordinary document already starts at the root (or XML declaration)
        // in the original BufReader. Only replay a prolog we actually consumed.
        let stream: &mut dyn io::BufRead = if prefix.is_empty() && !expand {
            &mut input
        } else {
            let body: &mut dyn io::BufRead = if expand {
                let source: &mut dyn io::BufRead = if !has_dtd && !prefix.is_empty() {
                    original = io::Cursor::new(std::mem::take(&mut prefix)).chain(input);
                    &mut original
                } else {
                    &mut input
                };
                expanded = external::Body::new(source, Some(&mut replace), None, Some(&locations));
                buffered = io::BufReader::new(expanded);
                &mut buffered
            } else {
                &mut input
            };
            let body: &mut dyn Read = if let Some(bindings) = &bindings {
                bound = external::Body::new(
                    body,
                    None,
                    Some(bindings),
                    (!expand).then_some(&locations),
                );
                &mut bound
            } else {
                body
            };
            replay = io::BufReader::new(io::Cursor::new(prefix).chain(body));
            &mut replay
        };
        use super::stax::position::{Positioned, Tracker};
        use fastxml::event::XmlEvent;
        let tracker = Tracker::new();
        let rewritten = expand || bindings.is_some();
        let mut tracked;
        let stream: &mut dyn io::BufRead = if rewritten {
            stream
        } else {
            tracked = Positioned::new(stream, &tracker);
            &mut tracked
        };
        Parser::from_reader(stream).for_each_event(|event| {
            let tag = matches!(
                event,
                XmlEvent::StartElement { .. } | XmlEvent::EndElement { .. }
            );
            let at = if !rewritten {
                Some(tracker.position(matches!(event, XmlEvent::Text(_)), true))
            } else if tag {
                locations.borrow_mut().element()
            } else {
                None
            };
            let mut send = |kind, values: &[String], line, column| {
                let point = if matches!(kind, abi::START_ENTITY | abi::END_ENTITY) {
                    locations.borrow_mut().entities.pop_front()
                } else {
                    at
                };
                let (line, column) = point.map_or((line, column), |p| (p.line, p.column));
                bridge.borrow_mut().send(kind, values, line, column)
            };
            if replayed > 0 && lexical::preamble(event) {
                replayed -= 1;
                return Ok(());
            }
            if expand && cursor.inside() && lexical::dispatch(event, &mut send)? {
                return Ok(());
            }
            let injected = bindings.as_ref().map_or(Ok(0), |b| b.count(event))?;
            let validity = if let Some(validator) = &mut validator {
                validator.accept(event, injected, &mut send)?
            } else {
                external::attributes(event, injected, &defaults)
            };
            cursor.accept(
                event,
                injected,
                validity,
                || bridge.borrow_mut().options(),
                send,
            )
        })
    })();

    let mut bridge = bridge.into_inner();
    if let Err(error) = result
        && bridge.failure.is_none()
    {
        let _ = bridge.send(abi::FATAL, &[error.to_string()], 0, 0);
    }
    match bridge.failure {
        Some(Failure::Java(exception)) => Ok(Some(exception.to_rooted(&mut bridge.caller))),
        Some(Failure::Host(error)) => Err(error),
        None => Ok(None),
    }
}

enum Failure {
    Java(OwnedRooted<EqRef>),
    Host(wasmtime::Error),
}

struct Bridge<'a, T: 'static> {
    caller: Caller<'a, T>,
    context: Rooted<StructRef>,
    reader: Rooted<StructRef>,
    scratch: GuestArray,
    chars: GuestArray,
    text: Rooted<StructRef>,
    items: GuestArray,
    read: ReadGuest,
    event: EventGuest,
    failure: Option<Failure>,
}

impl<T: 'static> Bridge<'_, T> {
    fn read_chunk(&mut self, characters: bool) -> io::Result<Vec<u8>> {
        match xml_input::read_guest(
            &mut self.caller,
            self.context,
            &self.read,
            self.scratch,
            characters,
        ) {
            Ok((None, bytes)) => Ok(bytes),
            Ok((Some(failure), _)) => {
                self.failure = Some(Failure::Java(failure));
                Err(io::Error::other("SAX input read failed"))
            }
            Err(error) => {
                self.failure = Some(Failure::Host(error));
                Err(io::Error::other("SAX input read failed"))
            }
        }
    }

    fn options(&mut self) -> io::Result<i32> {
        match self.reader.payload_field(&mut self.caller, abi::OPTIONS) {
            Ok(value) => Ok(value.unwrap_i32()),
            Err(error) => {
                self.failure = Some(Failure::Host(error));
                Err(io::Error::other("Could not read SAX features"))
            }
        }
    }

    fn send(&mut self, kind: i32, values: &[String], line: i32, column: i32) -> io::Result<()> {
        let result = self.send_event(kind, values, line, column);
        self.finish(result)
    }

    fn finish(&mut self, result: Result<Option<OwnedRooted<EqRef>>>) -> io::Result<()> {
        let failure = match result {
            Ok(None) => return Ok(()),
            Ok(Some(exception)) => Failure::Java(exception),
            Err(error) => Failure::Host(error),
        };
        self.failure = Some(failure);
        Err(io::Error::other("SAX callback failed"))
    }

    fn send_event(
        &mut self,
        kind: i32,
        values: &[String],
        line: i32,
        column: i32,
    ) -> Result<Option<OwnedRooted<EqRef>>> {
        let mut scope = RootScope::new(&mut self.caller);
        let ty = self.text.ty(&scope)?;
        let allocator = PayloadAllocator::new(&mut scope, ty);
        let mut entries = Vec::with_capacity(values.len());
        for (index, value) in values.iter().enumerate() {
            // Keep a literal empty default distinct from a missing default.
            let optional = match kind {
                abi::XML_DECLARATION | abi::START_DTD | abi::NOTATION_DECL
                | abi::EXTERNAL_ENTITY_DECL | abi::UNPARSED_ENTITY_DECL => true,
                abi::ATTRIBUTE_DECL => index == 3 || (index == 4 && matches!(values[3].as_str(), "#REQUIRED" | "#IMPLIED")),
                _ => false,
            };
            if optional && value.is_empty() {
                entries.push(Val::AnyRef(None));
                continue;
            }
            let array = char_array(&mut scope, &self.chars, value.encode_utf16())?;
            let string = PayloadAllocator::allocate(
                &mut scope,
                &allocator,
                &[Val::AnyRef(Some(array.into()))],
            )?;
            entries.push(Val::AnyRef(Some(string.into())));
        }
        let ty = self.items.ty(&scope)?;
        let array = ArrayRefPre::new(&mut scope, ty);
        let array = ArrayRef::new_fixed(&mut scope, &array, &entries)?;
        let exception = self.event.call(
            &mut scope,
            (
                Some(self.context.to_eqref()),
                kind,
                Some(array.to_eqref()),
                line,
                column,
            ),
        )?;
        exception
            .map(|error| error.to_owned_rooted(&mut scope))
            .transpose()
    }
}
