//! Keep selection state on the guest JComboBox across reentrant model callbacks.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::choice::combo::ComboRuntime;
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
struct Combo<'a, T: 'static> {
    c: Caller<'a, T>,
    target: Node,
    model: usize,
    reminder: usize,
    selecting: usize,
    size: TypedFunc<Object, i32>,
    at: TypedFunc<(Object, i32), Object>,
    equals: TypedFunc<(Object, Object), i32>,
    editable: TypedFunc<Object, i32>,
    editor: TypedFunc<(Object, Object), ()>,
    selection: TypedFunc<Object, Object>,
    select: TypedFunc<(Object, Object), ()>,
    changed: TypedFunc<Object, ()>,
    item: TypedFunc<(Object, Object, i32), ()>,
    action: TypedFunc<Object, ()>,
}
impl<T: 'static> Combo<'_, T> {
    fn read(&mut self, slot: usize) -> Result<Object> {
        let obj = self.target.unwrap_rooted_struct(&mut self.c)?;
        match obj.payload_field(&mut self.c, slot)?.anyref().flatten() {
            Some(v) => v.rooted_eqref(&mut self.c),
            None => Ok(None),
        }
    }
}
impl<T: 'static> ComboRuntime for Combo<'_, T> {
    type Item = Node;
    type Error = wasmtime::Error;
    fn model_size(&mut self) -> Result<i32> {
        let model = self.read(self.model)?;
        self.size.call(&mut self.c, model)
    }
    fn at(&mut self, i: i32) -> Result<Object> {
        let model = self.read(self.model)?;
        self.at.call(&mut self.c, (model, i))
    }
    fn equals(&mut self, a: Node, b: Object) -> Result<bool> {
        Ok(self.equals.call(&mut self.c, (Some(a), b))? != 0)
    }
    fn same(&mut self, a: Object, b: Object) -> Result<bool> {
        match (a, b) {
            (Some(a), Some(b)) => Rooted::ref_eq(&self.c, &a, &b),
            (None, None) => Ok(true),
            _ => Ok(false),
        }
    }
    fn editable(&mut self) -> Result<bool> {
        Ok(self.editable.call(&mut self.c, Some(self.target))? != 0)
    }
    fn editor_item(&mut self, value: Node) -> Result<()> {
        self.editor
            .call(&mut self.c, (Some(self.target), Some(value)))
    }
    fn selection(&mut self) -> Result<Object> {
        let model = self.read(self.model)?;
        self.selection.call(&mut self.c, model)
    }
    fn select(&mut self, value: Object) -> Result<()> {
        let model = self.read(self.model)?;
        self.select.call(&mut self.c, (model, value))
    }
    fn reminder(&mut self) -> Result<Object> {
        self.read(self.reminder)
    }
    fn remember(&mut self, v: Object) -> Result<()> {
        let obj = self.target.unwrap_rooted_struct(&mut self.c)?;
        obj.set_payload_field(
            &mut self.c,
            self.reminder,
            Val::AnyRef(v.map(|v| v.to_anyref().into())),
        )
    }
    fn selecting(&mut self) -> Result<bool> {
        let obj = self.target.unwrap_rooted_struct(&mut self.c)?;
        Ok(obj.payload_field(&mut self.c, self.selecting)?.unwrap_i32() != 0)
    }
    fn mark_selecting(&mut self, b: bool) -> Result<()> {
        let obj = self.target.unwrap_rooted_struct(&mut self.c)?;
        obj.set_payload_field(&mut self.c, self.selecting, Val::I32(i32::from(b)))
    }
    fn changed(&mut self) -> Result<()> {
        self.changed.call(&mut self.c, Some(self.target))
    }
    fn item_event(&mut self, item: Node, selected: bool) -> Result<()> {
        self.item.call(
            &mut self.c,
            (Some(self.target), Some(item), if selected { 1 } else { 2 }),
        )
    }
    fn action(&mut self) -> Result<()> {
        self.action.call(&mut self.c, Some(self.target))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn selection<T: 'static>(
    c: Caller<'_, T>,
    op: i32,
    target: Object,
    value: Object,
    model: i32,
    reminder: i32,
    selecting: i32,
    size: Option<Func>,
    at: Option<Func>,
    equals: Option<Func>,
    editable: Option<Func>,
    editor: Option<Func>,
    get: Option<Func>,
    set: Option<Func>,
    changed: Option<Func>,
    item: Option<Func>,
    action: Option<Func>,
) -> Result<i32> {
    macro_rules! callback {
        ($f:expr) => {
            $f.ok_or_else(|| wasmtime::Error::msg("missing combo callback"))?
                .typed(&c)?
        };
    }
    let mut host = Combo {
        target: target.ok_or_else(|| wasmtime::Error::msg("missing JComboBox"))?,
        model: model as usize,
        reminder: reminder as usize,
        selecting: selecting as usize,
        size: callback!(size),
        at: callback!(at),
        equals: callback!(equals),
        editable: callback!(editable),
        editor: callback!(editor),
        selection: callback!(get),
        select: callback!(set),
        changed: callback!(changed),
        item: callback!(item),
        action: callback!(action),
        c,
    };
    match op {
        0 => return host.selected_index(),
        1 => host.set_selected_item(value)?,
        2 => host.selected_item_changed()?,
        3 => host.interval_added()?,
        _ => host.contents_changed()?,
    }
    Ok(0)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn key<T: 'static>(
    mut c: Caller<'_, T>,
    model: Object,
    key: i32,
    selected: Object,
    size: i32,
    at: Option<Func>,
    string: Option<Func>,
    length: Option<Func>,
    char_at: Option<Func>,
) -> Result<i32> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing key selection callback"));
    let at = required(at)?.typed::<(Object, i32), Object>(&c)?;
    let string = required(string)?.typed::<Object, Object>(&c)?;
    let length = required(length)?.typed::<Object, i32>(&c)?;
    let char_at = required(char_at)?.typed::<(Object, i32), i32>(&c)?;
    let Some(ch) = char::from_u32(key as u32) else {
        return Ok(-1);
    };
    let mut current = None;
    if let Some(selected) = selected {
        for i in 0..size {
            if let Some(item) = at.call(&mut c, (model, i))?
                && Rooted::ref_eq(&c, &item, &selected)?
            {
                current = Some(i as usize);
                break;
            }
        }
    }
    let found = unjw_swing::choice::combo::key_index(
        size.max(0) as usize,
        current,
        ch,
        |i| -> Result<Option<char>> {
            let Some(item) = at.call(&mut c, (model, i as i32))? else {
                return Ok(None);
            };
            let text = string.call(&mut c, Some(item))?;
            if text.is_none() || length.call(&mut c, text)? == 0 {
                return Ok(None);
            }
            Ok(char::from_u32(char_at.call(&mut c, (text, 0))? as u32))
        },
    )?;
    Ok(found.map_or(-1, |i| i as i32))
}
