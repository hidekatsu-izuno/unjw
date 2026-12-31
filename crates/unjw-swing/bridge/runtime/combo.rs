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
    fn configure_editor(&mut self, value: Object) -> Result<()> {
        self.editor.call(&mut self.c, (Some(self.target), value))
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
        _ => host.model_changed(op == 3)?,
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

use unjw_swing::choice::combo::{AccessibleCombo, AccessibleRequest};
struct Access<'a, T: 'static> {
    c: Caller<'a, T>,
    target: Object,
    item: TypedFunc<Object, Object>,
    index: TypedFunc<Object, i32>,
    select: TypedFunc<(Object, i32), ()>,
    visible: TypedFunc<Object, i32>,
    show: TypedFunc<(Object, i32), ()>,
}
impl<T: 'static> AccessibleCombo for Access<'_, T> {
    type Error = wasmtime::Error;
    fn has_value(&mut self) -> Result<bool> {
        Ok(self.item.call(&mut self.c, self.target)?.is_some())
    }
    fn index(&mut self) -> Result<i32> {
        self.index.call(&mut self.c, self.target)
    }
    fn set_index(&mut self, index: i32) -> Result<()> {
        self.select.call(&mut self.c, (self.target, index))
    }
    fn popup_visible(&mut self) -> Result<bool> {
        Ok(self.visible.call(&mut self.c, self.target)? != 0)
    }
    fn set_visible(&mut self, visible: bool) -> Result<()> {
        self.show
            .call(&mut self.c, (self.target, i32::from(visible)))
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn access<T: 'static>(
    c: Caller<'_, T>,
    target: Object,
    op: i32,
    index: i32,
    item: Option<Func>,
    current: Option<Func>,
    select: Option<Func>,
    visible: Option<Func>,
    show: Option<Func>,
) -> Result<i32> {
    let callback = |f: Option<Func>| {
        f.ok_or_else(|| wasmtime::Error::msg("missing combo accessibility callback"))
    };
    let request = AccessibleRequest::METHODS
        .iter()
        .find(|(_, r)| *r as i32 == op)
        .ok_or_else(|| wasmtime::Error::msg("unknown combo accessibility operation"))?
        .1;
    let mut host = Access {
        target,
        item: callback(item)?.typed(&c)?,
        index: callback(current)?.typed(&c)?,
        select: callback(select)?.typed(&c)?,
        visible: callback(visible)?.typed(&c)?,
        show: callback(show)?.typed(&c)?,
        c,
    };
    Ok(i32::from(host.request(request, index)?))
}

use unjw_swing::choice::combo::PopupSelection;
struct Popup<'a, T: 'static> {
    c: Caller<'a, T>,
    target: Object,
    list: Object,
    index: TypedFunc<Object, i32>,
    value: TypedFunc<Object, Object>,
    show: TypedFunc<(Object, i32), ()>,
    count: TypedFunc<Object, i32>,
    at: TypedFunc<(Object, i32), Object>,
    equal: TypedFunc<(Object, Object), i32>,
    current: TypedFunc<Object, i32>,
    editor: TypedFunc<Object, Object>,
    edit: TypedFunc<(Object, Object), ()>,
    select: TypedFunc<(Object, i32), ()>,
}
impl<T: 'static> PopupSelection for Popup<'_, T> {
    type Item = Object;
    type Error = wasmtime::Error;
    fn highlighted(&mut self) -> Result<i32> {
        self.index.call(&mut self.c, self.list)
    }
    fn highlighted_value(&mut self) -> Result<Object> {
        self.value.call(&mut self.c, self.list)
    }
    fn hide(&mut self) -> Result<()> {
        self.show.call(&mut self.c, (self.target, 0))
    }
    fn count(&mut self) -> Result<i32> {
        self.count.call(&mut self.c, self.target)
    }
    fn matches(&mut self, i: i32, value: Object) -> Result<bool> {
        let item = self.at.call(&mut self.c, (self.target, i))?;
        Ok(self.equal.call(&mut self.c, (item, value))? != 0)
    }
    fn current(&mut self) -> Result<i32> {
        self.current.call(&mut self.c, self.target)
    }
    fn configure_editor(&mut self, value: Object) -> Result<()> {
        let editor = self.editor.call(&mut self.c, self.target)?;
        if editor.is_some() {
            self.edit.call(&mut self.c, (editor, value))?;
        }
        Ok(())
    }
    fn select(&mut self, i: i32) -> Result<()> {
        self.select.call(&mut self.c, (self.target, i))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn finish<T: 'static>(
    c: Caller<'_, T>,
    target: Object,
    list: Object,
    commit: i32,
    index: Option<Func>,
    value: Option<Func>,
    show: Option<Func>,
    count: Option<Func>,
    at: Option<Func>,
    equal: Option<Func>,
    current: Option<Func>,
    editor: Option<Func>,
    edit: Option<Func>,
    select: Option<Func>,
) -> Result<()> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing popup callback"));
    let mut popup = Popup {
        target,
        list,
        index: cb(index)?.typed(&c)?,
        value: cb(value)?.typed(&c)?,
        show: cb(show)?.typed(&c)?,
        count: cb(count)?.typed(&c)?,
        at: cb(at)?.typed(&c)?,
        equal: cb(equal)?.typed(&c)?,
        current: cb(current)?.typed(&c)?,
        editor: cb(editor)?.typed(&c)?,
        edit: cb(edit)?.typed(&c)?,
        select: cb(select)?.typed(&c)?,
        c,
    };
    popup.finish(commit != 0)
}
