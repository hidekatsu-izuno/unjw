//! Preferences has a fixed, local DTD. Stage the entire document before
//! invoking any Java mutation or listener, including when the input fails.
use super::*;

pub(super) const SYSTEM_ID: &str = "http://java.sun.com/dtd/preferences.dtd";

// A node starts with (name, entry count), then its key/value pairs and
// children, then ("", ""). The root name is its type on input, or its
// absolute path on output. Empty keys are legal and need no escaping here.
fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

enum State {
    Start,
    Preferences,
    NeedMap,
    Map,
    Entry,
    Children,
    RootDone,
    Done,
}

pub(super) fn parse(input: impl Read, status: &mut i32) -> io::Result<Vec<Entry>> {
    parse_document(input, status, false)
}

pub(in crate::runtime_cli::archive) fn read_map(mut input: &[u8]) -> io::Result<Vec<Entry>> {
    let prefix = prologue(&mut input, 25, Some("map"))?;
    if !input.windows(2).any(|w| w == b"&#") {
        return parse_document(Cursor::new(prefix).chain(input), &mut 0, true);
    }

    // The XML parser validates character references against XML 1.0.
    // Protect XML 1.1 controls in local maps, including old files written
    // with a 1.0 declaration. Double literal ampersands to avoid collisions.
    let body = std::str::from_utf8(input).map_err(|_| invalid("Invalid map encoding"))?;
    let mut parts = body.split('&');
    let mut protected = String::from(parts.next().unwrap());
    for part in parts {
        let reference = part.split_once(';').and_then(|(entity, rest)| {
            let value = if entity == "amp" {
                38
            } else if let Some(hex) = entity.strip_prefix("#x") {
                u16::from_str_radix(hex, 16).ok()?
            } else {
                entity.strip_prefix('#')?.parse::<u16>().ok()?
            };
            Some((value, rest))
        });
        match reference {
            Some((38, rest)) => {
                protected.push_str("&amp;&amp;");
                protected.push_str(rest);
            }
            Some((n, rest)) if restricted(n) => {
                protected.push_str("&amp;");
                protected.push(char::from(64 + n as u8));
                protected.push_str(rest);
            }
            _ => {
                protected.push('&');
                protected.push_str(part);
            }
        }
    }
    let mut entries = parse_document(Cursor::new(prefix).chain(protected.as_bytes()), &mut 0, true)?;
    for (key, value) in &mut entries {
        for text in [key, value] {
            let mut chars = text.iter().copied();
            let mut decoded = Vec::with_capacity(text.len());
            while let Some(c) = chars.next() {
                decoded.push(if c == 38 {
                    match chars.next() {
                        Some(38) => 38,
                        Some(n @ 65..=95) => n - 64,
                        _ => return Err(invalid("Invalid map escape")),
                    }
                } else {
                    c
                });
            }
            *text = decoded;
        }
    }
    Ok(entries)
}

fn restricted(n: u16) -> bool {
    matches!(n, 1..=8 | 11..=12 | 14..=31)
}

pub(in crate::runtime_cli::archive) fn write_map(entries: &[Entry]) -> Vec<u8> {
    let version = if entries.iter().any(|(k, v)| k.iter().chain(v).any(|&n| restricted(n))) {
        "1.1"
    } else {
        "1.0"
    };
    let mut out = format!(
        "<?xml version=\"{version}\" encoding=\"UTF-8\" standalone=\"no\"?>\n<!DOCTYPE map SYSTEM \"{SYSTEM_ID}\">\n<map MAP_XML_VERSION=\"1.0\">\n"
    );
    for (key, value) in entries {
        out.push_str("  <entry key=\"");
        attribute(&mut out, key);
        out.push_str("\" value=\"");
        attribute(&mut out, value);
        out.push_str("\"/>\n");
    }
    out.push_str("</map>\n");
    out.into_bytes()
}

fn parse_document(input: impl Read, status: &mut i32, standalone: bool) -> io::Result<Vec<Entry>> {
    use State::*;
    let mut state = if standalone { NeedMap } else { Start };
    let mut entries = Vec::<super::Entry>::new();
    let mut header = 0;
    let mut depth = 0usize;
    let mut version = String::new();
    let error = || invalid("Invalid preferences XML");
    Parser::from_reader(BufReader::new(input))
        .for_each_event(|event| {
            match event {
                XmlEvent::StartElement {
                    name,
                    attributes,
                    prefix,
                    namespace_decls,
                    ..
                } => {
                    if prefix.is_some() || !namespace_decls.is_empty() {
                        return Err(error().into());
                    }
                    let attr = |key: &str| {
                        attributes
                            .iter()
                            .find(|(k, _)| k == key)
                            .map(|(_, v)| v.as_str())
                    };
                    let n = attributes.len();
                    match (&state, name.as_ref()) {
                        (Start, "preferences")
                            if n == 0 || n == 1 && attr("EXTERNAL_XML_VERSION").is_some() =>
                        {
                            version = attr("EXTERNAL_XML_VERSION").unwrap_or("0.0").to_owned();
                            state = Preferences;
                        }
                        (Preferences, "root") | (Children, "node") if n == 1 => {
                            let label = if depth == 0 {
                                attr("type")
                                    .map(str::trim)
                                    .filter(|v| matches!(*v, "system" | "user"))
                            } else {
                                attr("name")
                            }
                            .ok_or_else(error)?;
                            header = entries.len();
                            entries.push((units(label), Vec::new()));
                            depth += 1;
                            state = NeedMap;
                        }
                        (NeedMap, "map")
                            if n == 0 || n == 1 && attr("MAP_XML_VERSION").is_some() =>
                        {
                            if standalone {
                                version = attr("MAP_XML_VERSION").unwrap_or("0.0").to_owned();
                            }
                            state = Map
                        }
                        (Map, "entry") if n == 2 => {
                            entries.push((
                                units(attr("key").ok_or_else(error)?),
                                units(attr("value").ok_or_else(error)?),
                            ));
                            state = Entry;
                        }
                        _ => return Err(error().into()),
                    }
                }
                XmlEvent::EndElement { .. } => match state {
                    Entry => state = Map,
                    Map if standalone => state = Done,
                    Map => {
                        entries[header].1 = units(&(entries.len() - header - 1).to_string());
                        state = Children;
                    }
                    Children => {
                        entries.push((Vec::new(), Vec::new()));
                        depth -= 1;
                        state = if depth == 0 { RootDone } else { Children };
                    }
                    RootDone => state = Done,
                    _ => return Err(error().into()),
                },
                XmlEvent::Text(s) | XmlEvent::CData(s) => {
                    if matches!(state, Entry)
                        || !s.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
                    {
                        return Err(error().into());
                    }
                }
                _ => {}
            }
            Ok(())
        })
        .map_err(|_| error())?;
    if !matches!(state, Done) {
        return Err(error());
    }
    if version.as_str() > "1.0" {
        *status = 3;
        return Err(invalid(format!(
            "Exported preferences file format version {version} is not supported. This java installation can read versions 1.0 or older. You may need to install a newer version of JDK."
        )));
    }
    Ok(entries)
}

fn attribute(out: &mut String, value: &[u16]) {
    for c in char::decode_utf16(value.iter().copied()) {
        match c {
            Ok('&') => out.push_str("&amp;"),
            Ok('<') => out.push_str("&lt;"),
            Ok('>') => out.push_str("&gt;"),
            Ok('"') => out.push_str("&quot;"),
            Ok(c) if c.is_control() || c as u32 > 65535 => escape_number(out, c as u32, 8),
            Ok(c) => out.push(c),
            Err(e) => escape_number(out, e.unpaired_surrogate().into(), 8),
        }
    }
}

fn indent(out: &mut String, depth: usize) {
    out.extend(std::iter::repeat_n(' ', depth * 2));
}

fn start_node(out: &mut String, depth: usize, name: &[u16]) {
    indent(out, depth);
    out.push_str("<node name=\"");
    attribute(out, name);
    out.push_str("\">\n");
}

pub(super) fn store<T>(
    mut caller: Caller<'_, T>,
    data: GuestArray,
    user: i32,
    template: GuestArray,
) -> Result<GuestArray> {
    let fields = crate::runtime_cli::archive::object::rooted_elems(&data, &mut caller)?;
    let mut iter = fields.iter();
    let mut next = || {
        string_units(
            &mut caller,
            iter.next()
                .ok_or_else(|| wasmtime::Error::msg("incomplete preferences tree"))?,
        )
    };
    let kind = if user != 0 { "user" } else { "system" };
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>\n<!DOCTYPE preferences SYSTEM \"{SYSTEM_ID}\">\n<preferences EXTERNAL_XML_VERSION=\"1.0\">\n  <root type=\"{kind}\">\n"
    );
    let mut depth = 1;
    let mut open = 0usize;
    loop {
        let name = next()?;
        let count = next()?;
        if count.is_empty() {
            open = open
                .checked_sub(1)
                .ok_or_else(|| wasmtime::Error::msg("unbalanced preferences tree"))?;
            if open == 0 {
                break;
            }
            indent(&mut out, depth);
            out.push_str("</node>\n");
            depth -= 1;
            continue;
        }
        if open == 0 {
            for part in name.split(|&b| b == 47).skip(1).filter(|s| !s.is_empty()) {
                depth += 1;
                indent(&mut out, depth);
                out.push_str("<map/>\n");
                start_node(&mut out, depth, part);
            }
        } else {
            depth += 1;
            start_node(&mut out, depth, &name);
        }
        open += 1;
        let n = String::from_utf16(&count)?.parse::<usize>()?;
        indent(&mut out, depth + 1);
        if n == 0 {
            out.push_str("<map/>\n");
        } else {
            out.push_str("<map>\n");
            for _ in 0..n {
                indent(&mut out, depth + 2);
                out.push_str("<entry key=\"");
                attribute(&mut out, &next()?);
                out.push_str("\" value=\"");
                attribute(&mut out, &next()?);
                out.push_str("\"/>\n");
            }
            indent(&mut out, depth + 1);
            out.push_str("</map>\n");
        }
    }
    for i in (2..=depth).rev() {
        indent(&mut out, i);
        out.push_str("</node>\n");
    }
    out.push_str("  </root>\n</preferences>\n");
    bytes_array(&mut caller, &template, out.as_bytes())
}
