//! Evaluate the mutable ContentModel graph without caching guest object
//! references between calls. Element equality is by identity.
use super::super::{
    http::{char_array_from_slice, units},
    object::{Payload, RootedGcExt},
};
use super::*;
use wasmtime::{EqRef, Func, TypedFunc};
type Obj = Option<Rooted<EqRef>>;
fn required(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing DTD callback"))
}
pub(super) fn number<T: 'static>(
    mut c: Caller<'_, T>,
    input: Rooted<ArrayRef>,
    kind: i32,
) -> Result<i32> {
    use unjw_swing::api::dtd::*;
    let name = String::from_utf16_lossy(&units(&mut c, &input)?);
    Ok(type_number(
        match kind {
            0 => ATTR,
            1 => ENTITY,
            _ => ELEMENT,
        },
        &name,
    ))
}
#[derive(Default)]
struct Match {
    empty: bool,
    accepts: bool,
    first: Obj,
}
struct Grammar<'a, T: 'static> {
    c: Caller<'a, T>,
    op: i32,
    token: Obj,
    slots: [usize; 3],
    text: Vec<u16>,
    add: TypedFunc<(Obj, Obj), ()>,
    string: TypedFunc<Obj, Obj>,
    chars: TypedFunc<Obj, Obj>,
}
impl<T: 'static> Grammar<'_, T> {
    fn reference(&mut self, node: Rooted<EqRef>, index: usize) -> Result<Obj> {
        let obj = node.unwrap_rooted_struct(&mut self.c)?;
        match obj
            .payload_field(&mut self.c, self.slots[index])?
            .anyref()
            .flatten()
        {
            Some(v) => v.rooted_eqref(&mut self.c),
            None => Ok(None),
        }
    }
    fn visit(&mut self, node: Rooted<EqRef>, depth: usize) -> Result<Match> {
        if depth > 256 {
            return Err(wasmtime::Error::msg(
                "cyclic or deeply nested HTML content model",
            ));
        }
        let ty = node
            .unwrap_rooted_struct(&mut self.c)?
            .payload_field(&mut self.c, self.slots[0])?
            .unwrap_i32();
        let content = self.reference(node, 1)?;
        let symbol = char::from_u32(ty as u32).unwrap_or_default();
        let group = matches!(symbol, ',' | '|' | '&');
        if !group && !matches!(symbol, '*' | '+' | '?') {
            if self.op == 3 {
                self.add.call(&mut self.c, (self.token, content))?;
            }
            if self.op == 4 {
                let text = self.string.call(&mut self.c, content)?;
                let v = self
                    .chars
                    .call(&mut self.c, text)?
                    .ok_or_else(|| wasmtime::Error::msg("missing element label"))?
                    .unwrap_rooted_array(&mut self.c)?;
                self.text.extend(units(&mut self.c, &v)?);
            }
            let accepts = match (content, self.token) {
                (Some(a), Some(b)) => Rooted::ref_eq(&self.c, &a, &b)?,
                (a, b) => a.is_none() && b.is_none(),
            };
            return Ok(Match {
                empty: false,
                accepts,
                first: content,
            });
        }
        let mut cursor = content;
        let all = matches!(symbol, ',' | '&');
        let mut result = Match {
            empty: all,
            ..Match::default()
        };
        if self.op == 4 && group {
            self.text.push(40);
        }
        let mut pos = 0;
        let mut slow = cursor;
        while let Some(item) = cursor {
            if self.op == 4 && pos != 0 {
                self.text.extend([32, symbol as u16, 32]);
            }
            let sub = self.visit(item, depth + 1)?;
            if pos == 0 && matches!(symbol, '+' | ',') {
                result.first = sub.first;
            }
            if symbol != ',' || result.empty {
                result.accepts |= sub.accepts;
            }
            if all {
                result.empty &= sub.empty;
            } else {
                result.empty |= sub.empty;
            }
            pos += 1;
            if !group && !(self.op == 0 && symbol == '+') {
                break;
            }
            cursor = self.reference(item, 2)?;
            if pos % 2 == 0
                && let Some(n) = slow
            {
                slow = self.reference(n, 2)?;
            }
            if let (Some(a), Some(b)) = (cursor, slow)
                && Rooted::ref_eq(&self.c, &a, &b)?
            {
                return Err(wasmtime::Error::msg("cyclic HTML model chain"));
            }
        }
        if matches!(symbol, '*' | '?') {
            result.empty = true;
        }
        if self.op == 4 {
            self.text.push(if group { 41 } else { symbol as u16 });
        }
        Ok(result)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn model<T: 'static>(
    c: Caller<'_, T>,
    node: Obj,
    token: Obj,
    op: i32,
    kind: i32,
    content: i32,
    next: i32,
    buffer: Rooted<ArrayRef>,
    add: Option<Func>,
    string: Option<Func>,
    chars: Option<Func>,
) -> Result<(i32, Obj)> {
    let mut grammar = Grammar {
        add: required(add)?.typed(&c)?,
        string: required(string)?.typed(&c)?,
        chars: required(chars)?.typed(&c)?,
        c,
        op,
        token,
        slots: [kind as usize, content as usize, next as usize],
        text: vec![],
    };
    let result = grammar.visit(
        node.ok_or_else(|| wasmtime::Error::msg("missing HTML model"))?,
        0,
    )?;
    let obj = if op == 4 {
        Some(char_array_from_slice(&mut grammar.c, &buffer, &grammar.text)?.to_eqref())
    } else {
        result.first
    };
    Ok((
        if op == 0 {
            result.empty
        } else {
            result.accepts
        } as i32,
        obj,
    ))
}

// A binary DTD stores a prefix traversal, with a sibling following each child.
// Use an explicit stack so a long list won't consume the host call stack.
enum Pending {
    Child(i32),
    Sibling(i32, Obj),
}
pub(super) fn read<T: 'static>(
    mut c: Caller<'_, T>,
    doc: Obj,
    input: Obj,
    int: Option<Func>,
    byte: Option<Func>,
    short: Option<Func>,
    utf: Option<Func>,
    entity: Option<Func>,
    element: Option<Func>,
    model: Option<Func>,
    define: Option<Func>,
    attribute: Option<Func>,
    names: Option<Func>,
    vector: Option<Func>,
    add: Option<Func>,
) -> Result<i32> {
    let byte = required(byte)?.typed::<Obj, i32>(&c)?;
    let short = required(short)?.typed::<Obj, i32>(&c)?;
    let utf = required(utf)?.typed::<Obj, Obj>(&c)?;
    let entity = required(entity)?.typed::<(Obj, Obj, i32, Obj), Obj>(&c)?;
    let element = required(element)?.typed::<(Obj, Obj), Obj>(&c)?;
    let model = required(model)?.typed::<(Obj, i32, Obj, Obj), Obj>(&c)?;
    let define =
        required(define)?.typed::<(Obj, Obj, i32, i32, i32, Obj, Obj, Obj, Obj), Obj>(&c)?;
    let attribute = required(attribute)?.typed::<(Obj, Obj, i32, i32, Obj, Obj, Obj), Obj>(&c)?;
    let names = required(names)?.typed::<(Obj, i32), Obj>(&c)?;
    let vector = required(vector)?.typed::<Obj, Obj>(&c)?;
    let add = required(add)?.typed::<(Obj, Obj), ()>(&c)?;
    required(int)?.typed::<Obj, i32>(&c)?.call(&mut c, input)?;
    let mut pool = Vec::new();
    for _ in 0..short.call(&mut c, input)? {
        pool.push(utf.call(&mut c, input)?);
    }
    macro_rules! name {
        ($i:expr) => {
            match pool.get($i as usize) {
                Some(name) => *name,
                None => return Ok(0),
            }
        };
        () => {
            name!(short.call(&mut c, input)?)
        };
    }
    for _ in 0..short.call(&mut c, input)? {
        let key = name!();
        let ty = byte.call(&mut c, input)?;
        let value = utf.call(&mut c, input)?;
        entity.call(&mut c, (doc, key, ty | 65536, value))?;
    }
    for _ in 0..short.call(&mut c, input)? {
        let key = name!();
        let ty = byte.call(&mut c, input)?;
        let flags = byte.call(&mut c, input)?;
        let mut pending = Vec::new();
        let content = 'parse: loop {
            match byte.call(&mut c, input)? {
                0 => {}
                1 => {
                    pending.push(Pending::Child(byte.call(&mut c, input)?));
                    continue;
                }
                2 => {
                    let op = byte.call(&mut c, input)?;
                    let label = name!();
                    let el = element.call(&mut c, (doc, label))?;
                    pending.push(Pending::Sibling(op, el));
                    continue;
                }
                _ => return Ok(0),
            }
            let mut result = None;
            loop {
                match pending.pop() {
                    None => break 'parse result,
                    Some(Pending::Child(op)) => {
                        pending.push(Pending::Sibling(op, result));
                        break;
                    }
                    Some(Pending::Sibling(op, item)) => {
                        result = model.call(&mut c, (doc, op, item, result))?
                    }
                }
            }
        };
        let mut lists = [None; 2];
        for list in &mut lists {
            let len = short.call(&mut c, input)?;
            if len == 0 {
                continue;
            }
            if len < 0 {
                return Ok(0);
            }
            *list = names.call(&mut c, (doc, len))?;
            let Some(value) = *list else { return Ok(0) };
            let array = value.unwrap_rooted_array(&mut c)?;
            for i in 0..len {
                let label = name!();
                array.set(
                    &mut c,
                    i as u32,
                    wasmtime::Val::AnyRef(label.map(|e| e.to_anyref().into())),
                )?;
            }
        }
        let mut attrs = None;
        for _ in 0..byte.call(&mut c, input)? {
            let label = name!();
            let kind = byte.call(&mut c, input)?;
            let modifier = byte.call(&mut c, input)?;
            let index = short.call(&mut c, input)?;
            let value = if index == -1 { None } else { name!(index) };
            let count = short.call(&mut c, input)?;
            let mut values = None;
            if count > 0 {
                values = vector.call(&mut c, doc)?;
                for _ in 0..count {
                    let item = name!();
                    add.call(&mut c, (values, item))?;
                }
            }
            attrs = attribute.call(&mut c, (doc, label, kind, modifier, value, values, attrs))?;
        }
        define.call(
            &mut c,
            (
                doc,
                key,
                ty,
                flags & 1,
                (flags >> 1) & 1,
                content,
                lists[0],
                lists[1],
                attrs,
            ),
        )?;
    }
    Ok(1)
}
