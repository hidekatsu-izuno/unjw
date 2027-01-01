//! Typed calls to renderer, formatter and table methods supplied by the VM.
use super::*;
use unjw_swing::table_view::renderers::{self, Checkbox, Registry};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Callback = Option<Func>;
fn required(f: Callback) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing renderer callback"))
}
fn node(v: Object) -> Result<Node> {
    v.ok_or_else(|| wasmtime::Error::msg("missing renderer dependency"))
}
struct Map<'a, T: 'static> {
    c: Caller<'a, T>,
    table: Object,
    map: Object,
    get: TypedFunc<(Object, Object), Object>,
    put: TypedFunc<(Object, Object, Object), Object>,
    parent: TypedFunc<Object, Object>,
    make: TypedFunc<(Object, Object), Object>,
    fallback: TypedFunc<(Object, Object), Object>,
}
impl<T: 'static> Registry for Map<'_, T> {
    type Handle = Node;
    type Error = wasmtime::Error;
    fn equal(&self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.c, &a, &b)
    }
    fn get(&mut self, class: Node) -> Result<Object> {
        self.get.call(&mut self.c, (self.map, Some(class)))
    }
    fn materialize(&mut self, class: Node) -> Result<Node> {
        node(self.make.call(&mut self.c, (self.table, Some(class)))?)
    }
    fn put(&mut self, class: Node, value: Node) -> Result<()> {
        self.put
            .call(&mut self.c, (self.map, Some(class), Some(value)))?;
        Ok(())
    }
    fn parent(&mut self, class: Node) -> Result<Object> {
        self.parent.call(&mut self.c, Some(class))
    }
    fn fallback(&mut self, class: Object) -> Result<Object> {
        self.fallback.call(&mut self.c, (self.table, class))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn lookup<T: 'static>(
    c: Caller<'_, T>,
    table: Object,
    map: Object,
    class: Object,
    object: Object,
    get: Callback,
    put: Callback,
    parent: Callback,
    make: Callback,
    fallback: Callback,
) -> Result<Object> {
    Map {
        table,
        map,
        get: required(get)?.typed(&c)?,
        put: required(put)?.typed(&c)?,
        parent: required(parent)?.typed(&c)?,
        make: required(make)?.typed(&c)?,
        fallback: required(fallback)?.typed(&c)?,
        c,
    }
    .lookup(class, node(object)?)
}
pub(super) fn label<T: 'static>(
    c: Caller<'_, T>,
    renderer: Object,
    value: Object,
    formatter: Object,
    empty: Object,
    make: Callback,
    format: Callback,
    text: Callback,
) -> Result<Object> {
    let make = required(make)?.typed::<(), Object>(&c)?;
    let format = required(format)?.typed::<(Object, Object), Object>(&c)?;
    let text = required(text)?.typed::<(Object, Object), ()>(&c)?;
    let c = std::cell::RefCell::new(c);
    let (formatter, value) = renderers::formatted(
        formatter,
        value,
        empty,
        || node(make.call(&mut *c.borrow_mut(), ())?),
        |formatter, value| format.call(&mut *c.borrow_mut(), (Some(formatter), Some(value))),
    )?;
    text.call(&mut *c.borrow_mut(), (renderer, value))?;
    Ok(Some(formatter))
}
struct Check<'a, T: 'static> {
    c: Caller<'a, T>,
    renderer: Object,
    table: Object,
    plain: Object,
    key: Object,
    fg: [TypedFunc<Object, Object>; 2],
    bg: [TypedFunc<Object, Object>; 2],
    set_fg: TypedFunc<(Object, Object), ()>,
    set_bg: TypedFunc<(Object, Object), ()>,
    boolean: TypedFunc<Object, i32>,
    set_selected: TypedFunc<(Object, i32), ()>,
    focus: TypedFunc<Object, Object>,
    set_border: TypedFunc<(Object, Object), ()>,
}
impl<T: 'static> Checkbox for Check<'_, T> {
    type Value = Node;
    type Error = wasmtime::Error;
    fn colors(&mut self, selected: bool) -> Result<()> {
        let fg = self.fg[selected as usize].call(&mut self.c, self.table)?;
        self.set_fg.call(&mut self.c, (self.renderer, fg))?;
        let bg = self.bg[selected as usize].call(&mut self.c, self.table)?;
        self.set_bg.call(&mut self.c, (self.renderer, bg))
    }
    fn checked(&mut self, value: Object) -> Result<()> {
        let selected = if value.is_some() {
            self.boolean.call(&mut self.c, value)?
        } else {
            0
        };
        self.set_selected
            .call(&mut self.c, (self.renderer, selected))
    }
    fn border(&mut self, focus: bool) -> Result<()> {
        let border = if focus {
            self.focus.call(&mut self.c, self.key)?
        } else {
            self.plain
        };
        self.set_border.call(&mut self.c, (self.renderer, border))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn check<T: 'static>(
    c: Caller<'_, T>,
    renderer: Object,
    table: Object,
    value: Object,
    selected: i32,
    focus: i32,
    plain: Object,
    key: Object,
    fg: Callback,
    sel_fg: Callback,
    bg: Callback,
    sel_bg: Callback,
    set_fg: Callback,
    set_bg: Callback,
    boolean: Callback,
    set_selected: Callback,
    get_border: Callback,
    set_border: Callback,
) -> Result<()> {
    Check {
        renderer,
        table,
        plain,
        key,
        fg: [required(fg)?.typed(&c)?, required(sel_fg)?.typed(&c)?],
        bg: [required(bg)?.typed(&c)?, required(sel_bg)?.typed(&c)?],
        set_fg: required(set_fg)?.typed(&c)?,
        set_bg: required(set_bg)?.typed(&c)?,
        boolean: required(boolean)?.typed(&c)?,
        set_selected: required(set_selected)?.typed(&c)?,
        focus: required(get_border)?.typed(&c)?,
        set_border: required(set_border)?.typed(&c)?,
        c,
    }
    .render(value, selected != 0, focus != 0)
}
