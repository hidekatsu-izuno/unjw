//! Retain the Java tag attributes, while Rust builds the tree in source order.
use super::super::{http::units, object::RootedGcExt};
use super::*;
use unjw_swing::{api::html, text::html::structure::Structure};
use wasmtime::{EqRef, Func};
type Obj = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(super) fn build<T: 'static>(
    mut c: Caller<'_, T>,
    doc: Obj,
    records: Obj,
    count: i32,
    len: i32,
    at: Option<Func>,
    integer: Option<Func>,
    name: Option<Func>,
    chars: Option<Func>,
    create: Option<Func>,
    inline: Option<Func>,
) -> Result<Obj> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing HTML tree callback"));
    let at = cb(at)?.typed::<(Obj, i32), Obj>(&c)?;
    let integer = cb(integer)?.typed::<Obj, i32>(&c)?;
    let name = cb(name)?.typed::<Obj, Obj>(&c)?;
    let chars = cb(chars)?.typed::<Obj, Obj>(&c)?;
    let create = cb(create)?.typed::<(Obj, Obj, Obj, i32, i32, i32, i32, i32, i32), Obj>(&c)?;
    let inline = cb(inline)?.typed::<(Obj, Obj, i32, Obj), ()>(&c)?;
    let mut tree = Structure::default();
    for i in (0..count).step_by(4) {
        let kind = at.call(&mut c, (records, i))?;
        let tag = at.call(&mut c, (records, i + 1))?;
        let attrs = at.call(&mut c, (records, i + 2))?;
        let offset = at.call(&mut c, (records, i + 3))?;
        let op = integer.call(&mut c, kind)?;
        let label = if op != 0 && tag.is_some() {
            let value = name.call(&mut c, tag)?;
            let raw = chars
                .call(&mut c, value)?
                .ok_or_else(|| wasmtime::Error::msg("missing HTML name"))?
                .unwrap_rooted_array(&mut c)?;
            String::from_utf16_lossy(&units(&mut c, &raw)?)
        } else {
            String::new()
        };
        tree.accept(op, &label, attrs, integer.call(&mut c, offset)?);
    }
    let keys: std::collections::HashMap<_, _> = html::keys(true)
        .enumerate()
        .map(|(i, k)| (html::label(k), i as i32))
        .collect();
    let mut nodes = vec![];
    for node in tree.finish(len) {
        let parent = node.parent.and_then(|i| nodes[i]);
        let key = keys.get(&node.name).copied().unwrap_or(keys["content"]);
        let obj = create.call(
            &mut c,
            (
                doc,
                parent,
                node.attrs,
                key,
                node.start,
                node.end,
                node.index as i32,
                node.children as i32,
                if node.closing { 2 } else { node.newline as i32 },
            ),
        )?;
        for (tag, attrs) in node.inline {
            if let Some(&key) = keys.get(&tag) {
                inline.call(&mut c, (doc, obj, key, attrs))?;
            }
        }
        nodes.push(obj);
    }
    Ok(nodes[0])
}
