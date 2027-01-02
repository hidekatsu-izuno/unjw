//! WebRowSet XML codec. Slots follow rowset/xml.rs: properties, key count
//! and keys, type map, column count and definitions, flags and values for each
//! row. Edited cells use (original, update marker, current) so a same-value
//! write survives the round trip. Null is distinct from an empty string.
use fastxml::{Parser, event::XmlEvent};
use std::fmt::Write;
use unjw::wasm::archive_runtime::{self as abi, Import};
use unjw_host_wasmtime::{
    GuestArray, Handle, bytes_array, char_array, java_string, object::PayloadAllocator,
    string_units, take_bytes, take_chars,
};
use unjw_xml::xml_reader;
use wasmtime::{ArrayRef, ArrayRefPre, StructRef, Val};
use wasmtime::{Caller, Linker, Result, Rooted};

type Slots = Vec<Option<String>>;
const PROPS: [&str; 15] = [
    "command",
    "concurrency",
    "datasource",
    "escape-processing",
    "fetch-direction",
    "fetch-size",
    "isolation-level",
    "max-field-size",
    "max-rows",
    "query-timeout",
    "read-only",
    "rowset-type",
    "show-deleted",
    "table-name",
    "url",
];
const COLS: [&str; 16] = [
    "auto-increment",
    "case-sensitive",
    "currency",
    "nullable",
    "signed",
    "searchable",
    "column-display-size",
    "column-label",
    "column-name",
    "schema-name",
    "column-precision",
    "column-scale",
    "table-name",
    "catalog-name",
    "column-type",
    "column-type-name",
];
const TYPES: [&str; 3] = [
    "ResultSet.TYPE_FORWARD_ONLY",
    "ResultSet.TYPE_SCROLL_INSENSITIVE",
    "ResultSet.TYPE_SCROLL_SENSITIVE",
];
const HEAD: &str = r#"<?xml version="1.0"?>
<webRowSet xmlns="http://java.sun.com/xml/ns/jdbc" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
xsi:schemaLocation="http://java.sun.com/xml/ns/jdbc http://java.sun.com/xml/ns/jdbc/webrowset.xsd">
  <properties>
"#;
const PROVIDER: &str = "    <sync-provider>
      <sync-provider-name>com.sun.rowset.providers.RIOptimisticProvider</sync-provider-name>
      <sync-provider-vendor>Oracle Corporation</sync-provider-vendor>
      <sync-provider-version>1.0</sync-provider-version>
      <sync-provider-grade>2</sync-provider-grade>
      <data-source-lock>1</data-source-lock>
    </sync-provider>
  </properties>
  <metadata>
";

fn element(out: &mut String, name: &str, value: Option<&str>, cell: bool) {
    write!(out, "<{name}>").unwrap();
    match value {
        None => out.push_str("<null/>"),
        Some("") if cell => out.push_str("<emptyString/>"),
        Some(v) => {
            for ch in v.chars() {
                match ch {
                    '&' => out.push_str("&amp;"),
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    '\'' => out.push_str("&apos;"),
                    '"' => out.push_str("&quot;"),
                    _ => out.push(ch),
                }
            }
        }
    }
    writeln!(out, "</{name}>").unwrap();
}

fn encode(slots: &[Option<String>], legacy: bool) -> Option<String> {
    let mut out = String::from(HEAD);
    let (props, rest) = slots.split_at_checked(PROPS.len())?;
    let mut iter = rest.iter().map(Option::as_deref);
    for (i, (name, value)) in PROPS.into_iter().zip(props).enumerate() {
        let mut value = value.as_deref();
        if name == "rowset-type" {
            value = Some(*TYPES.get(value?.parse::<usize>().ok()?.checked_sub(1003)?)?);
        }
        if legacy && value.is_none() {
            writeln!(out, "  <{name}/>").ok()?;
        } else {
            out.push_str("    ");
            element(&mut out, name, value, false);
        }
        if i == 6 {
            out.push_str("    <key-columns>\n");
            for _ in 0..iter.next()??.parse::<usize>().ok()? {
                writeln!(out, "      <column>{}</column>", iter.next()??).ok()?;
            }
            out.push_str("    </key-columns>\n    <map>\n");
            for _ in 0..iter.next()??.parse::<usize>().ok()? {
                for tag in ["type", "class"] {
                    out.push_str("      ");
                    element(&mut out, tag, iter.next()?, false);
                }
            }
            out.push_str("    </map>\n");
        }
    }
    out.push_str(PROVIDER);
    let width = iter.next()??.parse::<usize>().ok()?;
    if width == 0 {
        return None;
    }
    writeln!(out, "    <column-count>{width}</column-count>").ok()?;
    for i in 1..=width {
        writeln!(
            out,
            "    <column-definition>\n      <column-index>{i}</column-index>"
        )
        .ok()?;
        for name in COLS {
            let value = iter.next()?;
            if legacy && value.is_none() {
                writeln!(out, "    <{name}/>").ok()?;
            } else {
                out.push_str("      ");
                element(&mut out, name, value, false);
            }
        }
        out.push_str("    </column-definition>\n");
    }
    out.push_str("  </metadata>\n  <data>\n");
    let mut rows = iter;
    while let Some(flag) = rows.next() {
        let flag = flag?.parse::<u32>().ok()?;
        let name = match flag & 5 {
            0 if legacy && flag & 2 != 0 => "modifyRow",
            1 => "insertRow",
            4 => "deleteRow",
            5 => "modifyRow",
            _ => "currentRow",
        };
        writeln!(out, "    <{name}>").ok()?;
        for _ in 0..width {
            let original = rows.next()?;
            out.push_str("      ");
            element(&mut out, "columnValue", original, true);
            let (changed, current) = if flag & 2 != 0 {
                (rows.next()?.is_some(), rows.next()?)
            } else {
                (false, original)
            };
            if changed {
                out.push_str("      ");
                element(
                    &mut out,
                    if legacy { "updateValue" } else { "updateRow" },
                    current,
                    true,
                );
            } else if legacy && flag & 6 != 0 {
                out.push_str("      <updateValue></updateValue>\n");
            }
        }
        writeln!(out, "    </{name}>").ok()?;
    }
    out.push_str("  </data>\n</webRowSet>\n");
    Some(out)
}

#[derive(Default)]
struct Node {
    name: String,
    text: String,
    children: Vec<Node>,
}
impl Node {
    fn child(&self, name: &str) -> Option<&Self> {
        self.children.iter().find(|n| n.name == name)
    }
    fn value(&self) -> Option<Option<String>> {
        match self.children.as_slice() {
            [] => Some(Some(self.text.clone())),
            [n] if n.name == "null" => Some(None),
            [n] if n.name == "emptyString" => Some(Some(String::new())),
            _ => None,
        }
    }
    fn field(&self, name: &str) -> Option<Option<String>> {
        self.child(name)?.value()
    }
}

fn decode(xml: &str) -> Option<Slots> {
    if xml.contains("<!DOCTYPE") {
        return None;
    }
    let mut stack = vec![Node::default()];
    let invalid = || std::io::Error::other("invalid WebRowSet XML");
    Parser::from_reader(xml.as_bytes())
        .for_each_event(|event| {
            match event {
                XmlEvent::StartElement { name, .. } => {
                    if stack.len() > 6 {
                        return Err(invalid().into());
                    }
                    stack.push(Node {
                        name: name.to_string(),
                        ..Default::default()
                    });
                }
                XmlEvent::EndElement { name, .. } => {
                    let node = stack.pop().ok_or_else(invalid)?;
                    if node.name != name.as_ref() {
                        return Err(invalid().into());
                    }
                    stack.last_mut().ok_or_else(invalid)?.children.push(node);
                }
                XmlEvent::Text(v) | XmlEvent::CData(v) => {
                    stack.last_mut().ok_or_else(invalid)?.text.push_str(&v)
                }
                _ => {}
            }
            Ok(())
        })
        .ok()?;
    let [doc] = stack.as_slice() else { return None };
    let [root] = doc.children.as_slice() else {
        return None;
    };
    if root.name != "webRowSet" {
        return None;
    }
    let props = root.child("properties")?;
    let meta = root.child("metadata")?;
    let mut slots = Vec::new();
    for name in PROPS {
        let mut value = props.field(name)?;
        if name == "rowset-type" {
            let kind = value.as_deref()?;
            value = Some((1003 + TYPES.iter().position(|&n| n == kind)?).to_string());
        }
        if matches!(name, "command" | "datasource" | "url" | "table-name")
            && value.as_deref() == Some("")
        {
            value = None;
        }
        slots.push(value);
    }
    let keys = &props.child("key-columns")?.children;
    slots.push(Some(keys.len().to_string()));
    for key in keys {
        if key.name != "column" {
            return None;
        }
        slots.push(key.value()?);
    }
    let map = props
        .child("map")
        .map_or(&[][..], |n| n.children.as_slice());
    if map.len() % 2 != 0 {
        return None;
    }
    slots.push(Some((map.len() / 2).to_string()));
    for pair in map.chunks_exact(2) {
        if pair[0].name != "type" || pair[1].name != "class" {
            return None;
        }
        slots.push(pair[0].value()?);
        slots.push(Some(pair[1].value()??));
    }
    let width = meta.field("column-count")??.parse::<usize>().ok()?;
    if width == 0 || width != meta.children.len().checked_sub(1)? {
        return None;
    }
    slots.push(Some(width.to_string()));
    for (i, col) in meta.children[1..].iter().enumerate() {
        if col.name != "column-definition"
            || col.field("column-index")??.parse::<usize>().ok()? != i + 1
        {
            return None;
        }
        for name in COLS {
            slots.push(col.field(name)?);
        }
    }
    for row in &root.child("data")?.children {
        let mut flag = match row.name.as_str() {
            "currentRow" => 0,
            "insertRow" => 1,
            "deleteRow" => 4,
            "modifyRow" if row.children.iter().any(|c| c.name == "updateValue") => 2,
            "modifyRow" => 5,
            _ => return None,
        };
        if row.children.iter().any(|n| {
            n.name == "updateRow"
                || (n.name == "updateValue" && (!n.text.is_empty() || !n.children.is_empty()))
        }) {
            flag |= 2
        }
        slots.push(Some(flag.to_string()));
        let mut cells = row.children.iter().peekable();
        for _ in 0..width {
            let cell = cells.next()?;
            if cell.name != "columnValue" {
                return None;
            }
            let v = cell.value()?;
            let changed = cells
                .next_if(|n| matches!(n.name.as_str(), "updateValue" | "updateRow"))
                .filter(|n| n.name == "updateRow" || !n.text.is_empty() || !n.children.is_empty());
            if flag & 2 != 0 {
                slots.push(v.clone());
                slots.push(changed.map(|_| "1".to_string()));
                slots.push(if let Some(update) = changed {
                    update.value()?
                } else {
                    v
                });
            } else {
                slots.push(v);
            }
        }
        if cells.next().is_some() {
            return None;
        }
    }
    Some(slots)
}

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::RowSetXmlStore.name(),
        |mut caller: Caller<'_, T>,
         array: GuestArray,
         chars: i32,
         template: GuestArray,
         release: i32| {
            let mut slots = Vec::new();
            for i in 0..array.len(&caller)? {
                let value = array.get(&mut caller, i)?;
                slots.push(if value.anyref().flatten().is_none() {
                    None
                } else {
                    Some(String::from_utf16_lossy(&string_units(
                        &mut caller,
                        &value,
                    )?))
                });
            }
            let Some(xml) = encode(&slots, release <= 17) else {
                return Ok(None);
            };
            Ok(Some(if chars != 0 {
                char_array(&mut caller, &template, xml.encode_utf16())?
            } else {
                bytes_array(&mut caller, &template, xml.as_bytes())?
            }))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::RowSetXmlLoad.name(),
        |mut caller: Caller<'_, T>,
         input: Handle,
         characters: i32,
         chars: GuestArray,
         text: Rooted<StructRef>,
         template: GuestArray| {
            let xml = if characters != 0 {
                String::from_utf16_lossy(&take_chars(&caller, &input)?)
            } else {
                let raw = take_bytes(&caller, &input)?;
                let Some(mut reader) = xml_reader(&raw) else {
                    return Ok(None);
                };
                let mut xml = String::new();
                if std::io::Read::read_to_string(&mut reader, &mut xml).is_err() {
                    return Ok(None);
                }
                xml
            };
            let Some(slots) = decode(&xml) else {
                return Ok(None);
            };
            let ty = text.ty(&caller)?;
            let string = PayloadAllocator::new(&mut caller, ty);
            let mut fields = Vec::with_capacity(slots.len());
            for value in slots {
                fields.push(match value {
                    Some(s) => {
                        java_string(&mut caller, &string, &chars, s.encode_utf16().collect())?
                    }
                    None => Val::AnyRef(None),
                });
            }
            let ty = template.ty(&caller)?;
            let array = ArrayRefPre::new(&mut caller, ty);
            Ok(Some(ArrayRef::new_fixed(&mut caller, &array, &fields)?))
        },
    )?;
    Ok(())
}

#[test]
fn round_trip_preserves_null_empty_and_same_value_updates() {
    let value = |s: &str| Some(s.to_owned());
    let mut slots: Slots = PROPS
        .iter()
        .map(|&name| {
            if name == "rowset-type" {
                value("1004")
            } else {
                None
            }
        })
        .collect();
    // No keys or mapped types, one column.
    slots.extend([value("0"), value("0"), value("1")]);
    slots.extend(vec![None; COLS.len()]);
    slots.extend([value("2"), None, value("1"), value("")]);
    slots.extend([value("2"), value("<&>"), value("1"), value("<&>")]);
    let xml = encode(&slots, false).unwrap();
    assert_eq!(decode(&xml).unwrap(), slots);
    slots.pop();
    assert!(encode(&slots, false).is_none());
}
