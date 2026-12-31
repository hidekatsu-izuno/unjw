//! Adapt editor components to the value policy in unjw_swing::cells.
use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::cells::editor::{Kind, ValueAccess, editable};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
fn kind(id: i32) -> Result<Kind> {
    Kind::ALL
        .get(id as usize)
        .copied()
        .ok_or_else(|| wasmtime::Error::msg("invalid cell editor kind"))
}

struct Value<'a, T: 'static> {
    c: Caller<'a, T>,
    component: Object,
    delegate: Object,
    slot: usize,
    empty: Object,
    yes: Object,
    no: Object,
    true_text: Object,
    string: TypedFunc<Object, Object>,
    equals: TypedFunc<(Object, Object), i32>,
    write: TypedFunc<(Object, Object), ()>,
    check: TypedFunc<(Object, i32), ()>,
    select: TypedFunc<(Object, Object), ()>,
    selected: TypedFunc<Object, Object>,
    editable: TypedFunc<Object, i32>,
}
impl<T: 'static> ValueAccess for Value<'_, T> {
    type Object = Node;
    type Error = wasmtime::Error;
    fn set_text(&mut self, text: Node) -> Result<()> {
        self.write.call(&mut self.c, (self.component, Some(text)))
    }
    fn text(&mut self, value: Object) -> Result<Node> {
        let text = if value.is_some() {
            self.string.call(&mut self.c, value)?
        } else {
            None
        };
        text.or(self.empty)
            .ok_or_else(|| wasmtime::Error::msg("missing empty text"))
    }
    fn as_boolean(&mut self, value: Node) -> Result<Option<bool>> {
        for (b, v) in [(true, self.yes), (false, self.no)] {
            if self.equals.call(&mut self.c, (v, Some(value)))? != 0 {
                return Ok(Some(b));
            }
        }
        Ok(None)
    }
    fn is_true_string(&mut self, value: Node) -> Result<bool> {
        Ok(self
            .equals
            .call(&mut self.c, (self.true_text, Some(value)))?
            != 0)
    }
    fn check(&mut self, b: bool) -> Result<()> {
        self.check.call(&mut self.c, (self.component, i32::from(b)))
    }
    fn select(&mut self, v: Object) -> Result<()> {
        self.select.call(&mut self.c, (self.component, v))
    }
    fn selected(&mut self) -> Result<Object> {
        self.selected.call(&mut self.c, self.component)
    }
    fn editable(&mut self) -> Result<bool> {
        Ok(self.editable.call(&mut self.c, self.component)? != 0)
    }
    fn equal(&mut self, a: Node, b: Node) -> Result<bool> {
        Ok(Rooted::ref_eq(&self.c, &a, &b)?
            || self.equals.call(&mut self.c, (Some(a), Some(b)))? != 0)
    }
    fn store(&mut self, v: Object) -> Result<()> {
        self.delegate
            .ok_or_else(|| wasmtime::Error::msg("missing editor delegate"))?
            .unwrap_rooted_struct(&mut self.c)?
            .set_payload_field(
                &mut self.c,
                self.slot,
                Val::AnyRef(v.map(|v| v.to_anyref().into())),
            )
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn set_value<T: 'static>(
    c: Caller<'_, T>,
    id: i32,
    component: Object,
    delegate: Object,
    slot: i32,
    item: Object,
    empty: Object,
    yes: Object,
    no: Object,
    true_text: Object,
    string: Option<Func>,
    equals: Option<Func>,
    write: Option<Func>,
    check: Option<Func>,
    select: Option<Func>,
    selected: Option<Func>,
    editable: Option<Func>,
) -> Result<()> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing editor callback"));
    Value {
        component,
        delegate,
        slot: slot as usize,
        empty,
        yes,
        no,
        true_text,
        string: cb(string)?.typed(&c)?,
        equals: cb(equals)?.typed(&c)?,
        write: cb(write)?.typed(&c)?,
        check: cb(check)?.typed(&c)?,
        select: cb(select)?.typed(&c)?,
        selected: cb(selected)?.typed(&c)?,
        editable: cb(editable)?.typed(&c)?,
        c,
    }
    .set_value(kind(id)?, item)
}

pub(super) fn event(id: i32, op: i32, minimum: i32, mouse: i32, detail: i32) -> Result<i32> {
    let kind = kind(id)?;
    Ok(i32::from(match op {
        0 => editable(minimum, (mouse != 0).then_some(detail)),
        1 => kind.should_select(mouse != 0 && detail == 506),
        2 => kind.accept_action(detail != 0),
        _ => wasmtime::bail!("unknown cell editor operation"),
    }))
}
