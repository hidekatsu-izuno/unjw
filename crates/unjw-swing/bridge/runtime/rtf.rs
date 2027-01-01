//! Use the same Rust RTF parser and emitter as the standalone editor. Keep
//! guest objects on the Java side and transfer only UTF-16 and style values.
use super::super::http::{char_array_from_slice, units};
use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::{
    api::rtf::{PARAGRAPH, PROPS},
    text::{
        rtf::RTFEditorKit,
        style::{AttributeSet, MutableAttributeSet, SimpleAttributeSet, Value as Attr},
        styled::DefaultStyledDocument,
    },
};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
fn cb(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing RTF callback"))
}
#[allow(clippy::too_many_arguments)]
pub(super) fn read<T: 'static>(
    mut c: Caller<'_, T>,
    kit: Obj,
    stream: Obj,
    document: Obj,
    mut pos: i32,
    reader: i32,
    buffer: Rooted<ArrayRef>,
    chars: Rooted<ArrayRef>,
    read: Option<Func>,
    make: Option<Func>,
    set: Option<Func>,
    string: Option<Func>,
    insert: Option<Func>,
    paragraph: Option<Func>,
    length: Option<Func>,
) -> Result<()> {
    let read = cb(read)?.typed::<(Obj, Obj, i32, i32), i32>(&c)?;
    let make = cb(make)?.typed::<Obj, Obj>(&c)?;
    let set = cb(set)?.typed::<(Obj, Obj, i32, i32, Obj), ()>(&c)?;
    let string = cb(string)?.typed::<Obj, Obj>(&c)?;
    let insert = cb(insert)?.typed::<(Obj, i32, Obj, Obj), ()>(&c)?;
    let paragraph = cb(paragraph)?.typed::<(Obj, i32, i32, Obj, i32), ()>(&c)?;
    let length = cb(length)?.typed::<Obj, i32>(&c)?;
    let mut data = Vec::new();
    let cap = buffer.len(&c)? as i32;
    loop {
        let n = read.call(&mut c, (stream, Some(buffer.to_eqref()), 0, cap))?;
        if n < 0 {
            break;
        }
        if n > cap {
            return Err(wasmtime::Error::msg("invalid RTF stream read length"));
        }
        let n = n as usize;
        if reader == 0 {
            let old = data.len();
            data.resize(old + n, 0);
            buffer.copy_i8_range_to_slice(&mut c, 0, &mut data[old..])?;
        } else {
            let mut text = vec![0; n];
            buffer.copy_i16_range_to_slice(&mut c, 0, &mut text)?;
            for u in text {
                if u < 256 {
                    data.push(u as u8);
                } else {
                    data.extend_from_slice(format!("\\u{}?", u as i16).as_bytes());
                }
            }
        }
    }
    let parsed = RTFEditorKit::read(&data)
        .map_err(|_| wasmtime::Error::msg("invalid RTF document offset"))?;
    let text = parsed
        .get_text(0..parsed.length())
        .map_err(|_| wasmtime::Error::msg("invalid RTF document"))?;
    let build = |c: &mut Caller<'_, T>, a: &SimpleAttributeSet, para: bool| -> Result<Obj> {
        let target = make.call(&mut *c, kit)?;
        for (i, (_, _, key)) in PROPS.iter().enumerate() {
            if (i >= PARAGRAPH) != para {
                continue;
            }
            let Some(v) = a.get_attribute(key) else {
                continue;
            };
            let mut name = None;
            let value = match v {
                Attr::Bool(v) => v as i32,
                Attr::Int(v) => v,
                Attr::Color(v) => v as i32,
                Attr::Float(v) => v.to_bits() as i32,
                Attr::Text(s) => {
                    name = Some(
                        char_array_from_slice(
                            &mut *c,
                            &chars,
                            &s.encode_utf16().collect::<Vec<_>>(),
                        )?
                        .to_eqref(),
                    );
                    0
                }
                _ => continue,
            };
            set.call(&mut *c, (kit, target, i as i32, value, name))?;
        }
        Ok(target)
    };
    let mut before = length.call(&mut c, document)?;
    for run in parsed.runs() {
        let start = run.range.start;
        let end = run.range.end.min(text.len());
        if start >= end {
            continue;
        }
        let attrs = build(&mut c, &run.attributes, false)?;
        let value = char_array_from_slice(&mut c, &chars, &text[start..end])?;
        let s = string.call(&mut c, Some(value.to_eqref()))?;
        insert.call(&mut c, (document, pos, s, attrs))?;
        let after = length.call(&mut c, document)?;
        pos = pos.wrapping_add(after.wrapping_sub(before));
        if after > before && text[end - 1] == 10 {
            let a = build(&mut c, &parsed.paragraph_element(end - 1).attributes, true)?;
            paragraph.call(&mut c, (document, pos - 1, 1, a, 1))?;
        }
        before = after;
    }
    if !text.is_empty() && text.last() != Some(&10) {
        let at = text.len() - 1;
        let attrs = build(&mut c, &parsed.character_element(at).attributes, false)?;
        let newline = char_array_from_slice(&mut c, &chars, &[10])?;
        let s = string.call(&mut c, Some(newline.to_eqref()))?;
        insert.call(&mut c, (document, pos, s, attrs))?;
        if length.call(&mut c, document)? > before {
            let a = build(&mut c, &parsed.paragraph_element(at).attributes, true)?;
            paragraph.call(&mut c, (document, pos, 1, a, 1))?;
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub(super) fn write<T: 'static>(
    mut c: Caller<'_, T>,
    kit: Obj,
    out: Obj,
    source: Obj,
    styled: i32,
    chars: Rooted<ArrayRef>,
    bytes: Rooted<ArrayRef>,
    element: Option<Func>,
    paragraph: Option<Func>,
    end: Option<Func>,
    attributes: Option<Func>,
    query: Option<Func>,
    family: Option<Func>,
    write: Option<Func>,
) -> Result<()> {
    let text = units(&mut c, &chars)?;
    let element = cb(element)?.typed::<(Obj, i32), Obj>(&c)?;
    let paragraph = cb(paragraph)?.typed::<(Obj, i32), Obj>(&c)?;
    let end = cb(end)?.typed::<Obj, i32>(&c)?;
    let attributes = cb(attributes)?.typed::<Obj, Obj>(&c)?;
    let query = cb(query)?.typed::<(Obj, Obj, i32), i32>(&c)?;
    let family = cb(family)?.typed::<(Obj, Obj), Obj>(&c)?;
    let write = cb(write)?.typed::<(Obj, Obj, i32, i32), ()>(&c)?;
    let mut doc = DefaultStyledDocument::default();
    doc.set_history_limit(Some(0));
    let mut start = 0;
    while start < text.len() {
        let mut limit = text.len();
        let mut ch = SimpleAttributeSet::default();
        let mut p = SimpleAttributeSet::default();
        if styled != 0 {
            let run = element.call(&mut c, (source, start as i32))?;
            let parent = paragraph.call(&mut c, (source, start as i32))?;
            limit = limit.min(end.call(&mut c, run)?.max(start as i32 + 1) as usize);
            let a = attributes.call(&mut c, run)?;
            let b = attributes.call(&mut c, parent)?;
            if let Some(name) = family.call(&mut c, (kit, a))? {
                let array = name.unwrap_rooted_array(&mut c)?;
                ch.add_attribute(
                    PROPS[0].2.clone(),
                    Attr::Text(String::from_utf16_lossy(&units(&mut c, &array)?)),
                );
            }
            for (i, (_, kind, key)) in PROPS.iter().enumerate().skip(1) {
                let v = query.call(&mut c, (kit, if i < PARAGRAPH { a } else { b }, i as i32))?;
                let value = match *kind {
                    "I" => Attr::Int(v),
                    "F" => Attr::Float(f32::from_bits(v as u32)),
                    "Z" => Attr::Bool(v != 0),
                    _ => Attr::Color(v as u32),
                };
                let attrs = if i < PARAGRAPH { &mut ch } else { &mut p };
                attrs.add_attribute(key.clone(), value);
            }
        }
        doc.insert_string(start, &text[start..limit], &ch)
            .map_err(|_| wasmtime::Error::msg("invalid RTF run"))?;
        if styled != 0 {
            doc.set_paragraph_attributes(start..limit, &p, true);
        }
        start = limit;
    }
    let data = RTFEditorKit::write(&doc).map_err(|_| wasmtime::Error::msg("RTF output bounds"))?;
    for block in data.chunks(bytes.len(&c)? as usize) {
        bytes.copy_i8_range_from_slice(&mut c, 0, block)?;
        write.call(&mut c, (out, Some(bytes.to_eqref()), 0, block.len() as i32))?;
    }
    Ok(())
}
