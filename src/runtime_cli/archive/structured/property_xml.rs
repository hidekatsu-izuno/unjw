//! Stream Java XML properties using only the standard local DTD grammar.

pub(super) mod preferences;

use std::{
    fmt::Write,
    io::{self, BufReader, Cursor, Read},
};

use fastxml::{Parser, event::XmlEvent};
use unjw::wasm::archive_runtime::{Import, MODULE};
use wasmtime::{Caller, EqRef, Func, Linker, OwnedRooted, Result, Rooted, StructRef};

use super::{
    Encoding, GuestArray, char_array,
    xml_input::{self, Input, Mode, ReadGuest},
};
use crate::runtime_cli::{
    archive::properties::{as_guest, string_units},
    http_io::bytes_array,
};

const SYSTEM_ID: &str = "http://java.sun.com/dtd/properties.dtd";
const DOCTYPE: &str = "<!DOCTYPE properties SYSTEM \"http://java.sun.com/dtd/properties.dtd\">";
const REQUIRED: &str = "An XML properties document must contain the DOCTYPE declaration as defined by java.util.Properties.";
const ROOT_CONTENT: &str =
    "The content of element type \"properties\" must match \"(comment?,entry*)\"";
type Entry = (Vec<u16>, Vec<u16>);
type Loaded = (GuestArray, Option<Rooted<EqRef>>, Option<GuestArray>, i32);

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(MODULE, Import::PropertyXmlLoad.name(), load::<T, false>)?;
    linker.func_wrap(MODULE, Import::PreferencesXmlLoad.name(), load::<T, true>)?;
    linker.func_wrap(
        MODULE,
        Import::PreferencesXmlStore.name(),
        preferences::store::<T>,
    )?;
    linker.func_wrap(MODULE, Import::PropertyXmlStore.name(), store::<T>)?;
    Ok(())
}

fn load<T: 'static, const PREFS: bool>(
    caller: Caller<'_, T>,
    context: Rooted<StructRef>,
    read: Option<Func>,
    scratch: GuestArray,
    text: Rooted<StructRef>,
    chars: GuestArray,
    array: GuestArray,
    release: i32,
) -> Result<Loaded> {
    let read = read
        .ok_or_else(|| wasmtime::Error::msg("missing XML properties input callback"))?
        .typed(&caller)?;
    let mut reader = Reader {
        caller,
        context,
        scratch,
        read,
        failure: None,
    };
    let mut properties = Properties::new(release);
    let mut status = 1;
    let result = (|| {
        let mode = if PREFS { Mode::Sax } else { Mode::Properties };
        let mut input = BufReader::new(Input::new(mode, false, None, || reader.read())?);
        let prefix = prologue(&mut input, release, if PREFS { Some("preferences") } else { None }).map_err(|error| {
            if PREFS && error.kind() == io::ErrorKind::InvalidData {
                invalid("Expected the standard Java preferences DOCTYPE declaration")
            } else {
                error
            }
        })?;
        if PREFS {
            properties.entries = preferences::parse(Cursor::new(prefix).chain(input), &mut status)?;
            return Ok(());
        }
        properties.parse(prefix, input)
    })();
    if let Err(error) = &result {
        if error.kind() == io::ErrorKind::Unsupported && reader.failure.is_none() {
            let message = char_array(&mut reader.caller, &chars, error.to_string().encode_utf16())?;
            return Ok((array, None, Some(message), 2));
        }
        if release == 8 {
            properties.entries.clear();
        }
    }
    let entries = as_guest(&mut reader.caller, &chars, &text, array, properties.entries)?;
    match reader.failure {
        Some(Failure::Java(failure)) => Ok((
            entries,
            Some(failure.to_rooted(&mut reader.caller)),
            None,
            0,
        )),
        Some(Failure::Host(error)) => Err(error),
        None => match result {
            Ok(()) => Ok((entries, None, None, 0)),
            Err(message) => Ok((
                entries,
                None,
                Some(char_array(
                    &mut reader.caller,
                    &chars,
                    message.to_string().encode_utf16(),
                )?),
                status,
            )),
        },
    }
}

fn store<T>(
    mut caller: Caller<'_, T>,
    pairs: GuestArray,
    comment: Option<GuestArray>,
    label: Option<GuestArray>,
    template: GuestArray,
    release: i32,
) -> Result<Option<GuestArray>> {
    let label = label
        .map(|label| super::string(&mut caller, &label))
        .transpose()?;
    let encoding = if let Some(label) = &label {
        let Some(encoding) = Encoding::open(label) else {
            return Ok(None);
        };
        encoding
    } else {
        Encoding::Utf8
    };
    // The empty array distinguishes invalid XML text from an unknown encoding
    // (null). A successfully serialized document always has a declaration.
    let mut output = String::new();
    let standalone = if release == 8 {
        " standalone=\"no\""
    } else {
        ""
    };
    let declaration = if release == 8 && !matches!(encoding, Encoding::Utf8) {
        label.as_deref().unwrap_or(encoding.name())
    } else {
        encoding.name()
    };
    writeln!(
        output,
        "<?xml version=\"1.0\" encoding=\"{declaration}\"{standalone}?>"
    )
    .expect("write XML declaration to a String");
    output.push_str(DOCTYPE);
    output.push('\n');
    let fields = crate::runtime_cli::archive::object::rooted_elems(&pairs, &mut caller)?;
    if release == 8 && comment.is_none() && fields.is_empty() {
        output.push_str("<properties/>\n");
        return bytes_array(&mut caller, &template, &encoding.encode(&output)).map(Some);
    }
    output.push_str("<properties>\n");
    if let Some(comment) = comment {
        let comment = super::units(&mut caller, &comment)?;
        if comment.is_empty() {
            if release == 8 {
                output.push_str("<comment/>\n");
            }
        } else {
            output.push_str("<comment>");
            if !escape(&mut output, &comment, false, encoding, release) {
                return Ok(Some(template));
            }
            output.push_str("</comment>\n");
        }
    }
    for entry in fields.chunks_exact(2) {
        output.push_str("<entry key=\"");
        if !escape(
            &mut output,
            &string_units(&mut caller, &entry[0])?,
            true,
            encoding,
            release,
        ) {
            return Ok(Some(template));
        }
        let value = string_units(&mut caller, &entry[1])?;
        if release == 8 && value.is_empty() {
            output.push_str("\"/>\n");
        } else {
            output.push_str("\">");
            if !escape(&mut output, &value, false, encoding, release) {
                return Ok(Some(template));
            }
            output.push_str("</entry>\n");
        }
    }
    output.push_str("</properties>\n");
    bytes_array(&mut caller, &template, &encoding.encode(&output)).map(Some)
}

fn escape(
    output: &mut String,
    units: &[u16],
    attribute: bool,
    encoding: Encoding,
    release: i32,
) -> bool {
    for value in char::decode_utf16(units.iter().copied()) {
        match value {
            Ok('&') => output.push_str("&amp;"),
            Ok('<') => output.push_str("&lt;"),
            Ok('>') => output.push_str("&gt;"),
            Ok('"') if attribute => output.push_str("&quot;"),
            // XML normalizes literal CR in text and whitespace in attributes.
            // Character references preserve these units through loadFromXML.
            Ok('\r') => escape_number(output, 13, release),
            Ok(ch) if attribute && matches!(ch, '\t' | '\n') => {
                escape_number(output, ch.into(), release)
            }
            // XML 1.0 forbids these even as numeric character references.
            Err(_)
            | Ok('\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}') => {
                return false;
            }
            Ok(ch) if encoding.can_encode(ch) => output.push(ch),
            Ok(ch) => escape_number(output, ch.into(), release),
        }
    }
    true
}

fn escape_number(output: &mut String, value: u32, release: i32) {
    if release == 8 {
        write!(output, "&#{value};").expect("write character reference to a String");
    } else {
        write!(output, "&#x{value:x};").expect("write character reference to a String");
    }
}

enum Failure {
    Java(OwnedRooted<EqRef>),
    Host(wasmtime::Error),
}

struct Reader<'a, T: 'static> {
    caller: Caller<'a, T>,
    context: Rooted<StructRef>,
    scratch: GuestArray,
    read: ReadGuest,
    failure: Option<Failure>,
}

impl<T: 'static> Reader<'_, T> {
    fn read(&mut self) -> io::Result<Vec<u8>> {
        match xml_input::read_guest(
            &mut self.caller,
            self.context,
            &self.read,
            self.scratch,
            false,
        ) {
            Ok((None, bytes)) => Ok(bytes),
            failure => {
                self.failure = Some(match failure {
                    Ok((Some(error), _)) => Failure::Java(error),
                    Err(error) => Failure::Host(error),
                    _ => unreachable!(),
                });
                Err(io::Error::other("XML properties input failed"))
            }
        }
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn prologue(reader: &mut impl Read, release: i32, prefs: Option<&str>) -> io::Result<Vec<u8>> {
    let mut bytes = reader.bytes();
    let mut prefix = Vec::new();
    let mut found = false;
    loop {
        let value = copy_byte(&mut bytes, &mut prefix)?;
        if value.is_ascii_whitespace() {
            continue;
        }
        if value != b'<' {
            return Err(invalid(REQUIRED));
        }
        match copy_byte(&mut bytes, &mut prefix)? {
            b'?' => copy_through(&mut bytes, &mut prefix, b"?>")?,
            b'!' => match copy_byte(&mut bytes, &mut prefix)? {
                b'-' => {
                    if copy_byte(&mut bytes, &mut prefix)? != b'-' {
                        return Err(invalid(REQUIRED));
                    }
                    copy_through(&mut bytes, &mut prefix, b"-->")?;
                }
                b'D' if !found => {
                    let start = prefix.len();
                    copy_doctype(&mut bytes, &mut prefix, prefs.is_none() && release == 8)?;
                    let (name, id) = if let Some(name) = prefs {
                        (name, preferences::SYSTEM_ID)
                    } else {
                        ("properties", SYSTEM_ID)
                    };
                    check_doctype(&prefix[start..], name, id)?;
                    found = true;
                }
                _ => return Err(invalid(REQUIRED)),
            },
            _ if found => return Ok(prefix),
            _ => return Err(invalid(REQUIRED)),
        }
    }
}

fn copy_byte(
    bytes: &mut impl Iterator<Item = io::Result<u8>>,
    prefix: &mut Vec<u8>,
) -> io::Result<u8> {
    let byte = bytes.next().transpose()?.ok_or_else(|| invalid(REQUIRED))?;
    prefix.push(byte);
    Ok(byte)
}

fn copy_through(
    bytes: &mut impl Iterator<Item = io::Result<u8>>,
    prefix: &mut Vec<u8>,
    end: &[u8],
) -> io::Result<()> {
    loop {
        copy_byte(bytes, prefix)?;
        if prefix.ends_with(end) {
            return Ok(());
        }
    }
}

fn copy_doctype(
    bytes: &mut impl Iterator<Item = io::Result<u8>>,
    prefix: &mut Vec<u8>,
    allow_subset: bool,
) -> io::Result<()> {
    let mut quote = None;
    let mut subset = false;
    loop {
        let byte = copy_byte(bytes, prefix)?;
        if let Some(quoted) = quote {
            if byte == quoted {
                quote = None;
            }
        } else {
            match byte {
                b'\'' | b'"' => quote = Some(byte),
                b'[' if !allow_subset => {
                    return Err(invalid(format!(
                        "Internal DTD subset is not allowed. The Properties XML document must have the following DOCTYPE declaration: \n{DOCTYPE}"
                    )));
                }
                b'[' => subset = true,
                b']' => subset = false,
                b'>' if !subset => return Ok(()),
                _ => (),
            }
        }
    }
}

fn check_doctype(input: &[u8], name: &str, id: &str) -> io::Result<()> {
    let text = std::str::from_utf8(input).map_err(|_| invalid(REQUIRED))?;
    let text = text
        .strip_prefix("OCTYPE")
        .and_then(|text| text.strip_suffix('>'))
        .filter(|text| text.starts_with(char::is_whitespace))
        .ok_or_else(|| invalid(REQUIRED))?;
    let header = text.split_once('[').map_or(text, |(header, _)| header);
    let fields: Vec<_> = header.split_ascii_whitespace().collect();
    let [root, "SYSTEM", url] = fields.as_slice() else {
        return Err(invalid(REQUIRED));
    };
    if *root != name {
        return Err(invalid(REQUIRED));
    }
    if url.strip_prefix('"').and_then(|url| url.strip_suffix('"')) == Some(id)
        || url
            .strip_prefix('\'')
            .and_then(|url| url.strip_suffix('\''))
            == Some(id)
    {
        Ok(())
    } else {
        Err(invalid(REQUIRED))
    }
}

struct Properties {
    release: i32,
    entries: Vec<Entry>,
    element: Element,
    seen_comment: bool,
    failure: Option<String>,
}

enum Element {
    Outside,
    Properties,
    Comment,
    Entry(Entry),
    Ended,
}

impl Properties {
    fn new(release: i32) -> Self {
        Self {
            release,
            entries: Vec::new(),
            element: Element::Outside,
            seen_comment: false,
            failure: None,
        }
    }

    fn parse(&mut self, prefix: Vec<u8>, input: impl Read) -> io::Result<()> {
        Parser::from_reader(BufReader::new(Cursor::new(prefix).chain(input)))
            .for_each_event(|event| self.accept(event))
            .map_err(|_| invalid(self.failure.take().unwrap_or_default()))
    }

    fn accept(&mut self, event: &XmlEvent) -> fastxml::error::Result<()> {
        let result = match event {
            XmlEvent::StartElement {
                name,
                prefix,
                attributes,
                ..
            } => {
                if prefix.is_some() {
                    Err(format!("Element type \"{name}\" must be declared."))
                } else if self.release == 8
                    && let Some((attribute, _)) =
                        attributes
                            .iter()
                            .find(|(attribute, _)| match name.as_ref() {
                                "properties" => attribute.as_str() != "version",
                                "entry" => attribute.as_str() != "key",
                                "comment" => true,
                                _ => false,
                            })
                {
                    Err(format!(
                        "Attribute \"{attribute}\" must be declared for element type \"{name}\"."
                    ))
                } else {
                    let attribute = |key| {
                        attributes
                            .iter()
                            .find(|(name, _)| name.as_str() == key)
                            .map(|(_, value)| value.as_str())
                    };
                    let version = attribute("version");
                    let key = attribute("key");
                    self.start(name, version, key)
                }
            }
            XmlEvent::EndElement { .. } => {
                self.element = match std::mem::replace(&mut self.element, Element::Ended) {
                    Element::Entry(entry) => {
                        self.entries.push(entry);
                        Element::Properties
                    }
                    Element::Comment => Element::Properties,
                    Element::Properties => Element::Ended,
                    _ => return Err(invalid("Invalid properties document").into()),
                };
                Ok(())
            }
            XmlEvent::Text(text) | XmlEvent::CData(text) => {
                if let Element::Entry((_, value)) = &mut self.element {
                    value.extend(text.encode_utf16());
                }
                if self.release == 8
                    && matches!(self.element, Element::Properties)
                    && (matches!(event, XmlEvent::CData(_))
                        || text
                            .bytes()
                            .any(|value| !matches!(value, b' ' | b'\t' | b'\r' | b'\n')))
                {
                    Err(format!("{ROOT_CONTENT}."))
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        };
        result.map_err(|message| {
            self.failure = Some(message.clone());
            invalid(message).into()
        })
    }

    fn start(
        &mut self,
        name: &str,
        version: Option<&str>,
        key: Option<&str>,
    ) -> std::result::Result<(), String> {
        self.element = match (&self.element, name) {
            (Element::Outside, "properties") => {
                if self.release == 8
                    && let Some(version) = version
                    && version != "1.0"
                {
                    return Err(format!(
                        "Attribute \"version\" with value \"{version}\" must have a value of \"1.0\"."
                    ));
                }
                Element::Properties
            }
            (Element::Properties, "comment") => {
                if self.release == 8 && (self.seen_comment || !self.entries.is_empty()) {
                    return Err(format!("{ROOT_CONTENT}."));
                }
                if self.seen_comment {
                    return Err(format!(
                        "Only one comment element may be allowed. {ROOT_CONTENT}"
                    ));
                }
                self.seen_comment = true;
                Element::Comment
            }
            (Element::Properties, "entry") => {
                let key = key.ok_or_else(|| "Attribute \"key\" is required and must be specified for element type \"entry\"".to_owned())?;
                Element::Entry((key.encode_utf16().collect(), Vec::new()))
            }
            _ => return Err(format!("Element type \"{name}\" must be declared.")),
        };
        Ok(())
    }
}
