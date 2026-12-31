//! The pane owns the page array, visible child and property names. No guest
//! references are retained by Rust after a callback returns.
use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::choice::tabs::{Field, Operation, TabRuntime};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Array = Rooted<ArrayRef>;

fn value(o: Object) -> Val {
    Val::AnyRef(o.map(|n| n.to_anyref().into()))
}
fn element<T: 'static>(c: &mut Caller<'_, T>, a: Array, i: u32) -> Result<Object> {
    match a.get(&mut *c, i)?.anyref().flatten() {
        Some(v) => v.rooted_eqref(c),
        None => Ok(None),
    }
}
fn required(o: Object) -> Result<Node> {
    o.ok_or_else(|| wasmtime::Error::msg("missing tab record"))
}
struct Tabs<'a, T: 'static> {
    c: Caller<'a, T>,
    pane: Object,
    state: Array,
    pre: ArrayRefPre,
    equals: TypedFunc<(Object, Object), i32>,
    attach: TypedFunc<(Object, Object), ()>,
    detach: TypedFunc<(Object, Object), i32>,
    selected: TypedFunc<Object, i32>,
    select: TypedFunc<(Object, i32), ()>,
    changed: TypedFunc<Object, ()>,
    show: TypedFunc<(Object, i32), ()>,
    property: TypedFunc<(Object, Object, i32, i32), ()>,
    refresh: TypedFunc<Object, ()>,
}

impl<T: 'static> Tabs<'_, T> {
    fn pages(&mut self) -> Result<Array> {
        required(element(&mut self.c, self.state, 0)?)?
            .to_anyref()
            .unwrap_rooted_array(&mut self.c)
    }
    fn page(&mut self, index: i32) -> Result<Array> {
        let pages = self.pages()?;
        required(element(&mut self.c, pages, index as u32)?)?
            .to_anyref()
            .unwrap_rooted_array(&mut self.c)
    }
    fn splice(&mut self, index: i32, new: Object) -> Result<()> {
        let pages = self.pages()?;
        let count = pages.len(&self.c)?;
        if index < 0 || index as u32 > count || new.is_none() && index as u32 == count {
            wasmtime::bail!("tab index changed during model callback");
        }
        let mut records = Vec::with_capacity(count as usize + 1);
        for i in 0..count {
            records.push(value(element(&mut self.c, pages, i)?));
        }
        if new.is_some() {
            records.insert(index as usize, value(new));
        } else {
            records.remove(index as usize);
        }
        let updated = ArrayRef::new_fixed(&mut self.c, &self.pre, &records)?;
        self.state
            .set(&mut self.c, 0, value(Some(updated.to_eqref())))
    }
}

impl<T: 'static> TabRuntime for Tabs<'_, T> {
    type Object = Node;
    type Error = wasmtime::Error;
    fn count(&mut self) -> Result<i32> {
        Ok(self.pages()?.len(&self.c)? as i32)
    }
    fn get(&mut self, index: i32, field: Field) -> Result<Object> {
        let page = self.page(index)?;
        element(&mut self.c, page, field as u32)
    }
    fn put(&mut self, index: i32, field: Field, item: Object) -> Result<()> {
        let page = self.page(index)?;
        page.set(&mut self.c, field as u32, value(item))
    }
    fn same(&self, a: Object, b: Object) -> Result<bool> {
        match (a, b) {
            (Some(a), Some(b)) => Rooted::ref_eq(&self.c, &a, &b),
            (None, None) => Ok(true),
            _ => Ok(false),
        }
    }
    fn equals(&mut self, left: Node, right: Object) -> Result<bool> {
        Ok(self.equals.call(&mut self.c, (Some(left), right))? != 0)
    }
    fn insert_page(&mut self, index: i32, page: Node) -> Result<()> {
        self.splice(index, Some(page))
    }
    fn remove_page(&mut self, index: i32) -> Result<()> {
        self.splice(index, None)
    }
    fn attach(&mut self, c: Node) -> Result<()> {
        self.attach.call(&mut self.c, (self.pane, Some(c)))
    }
    fn detach(&mut self, c: Node) -> Result<bool> {
        Ok(self.detach.call(&mut self.c, (self.pane, Some(c)))? != 0)
    }
    fn selected(&mut self) -> Result<i32> {
        self.selected.call(&mut self.c, self.pane)
    }
    fn select(&mut self, i: i32) -> Result<()> {
        self.select.call(&mut self.c, (self.pane, i))
    }
    fn changed(&mut self) -> Result<()> {
        self.changed.call(&mut self.c, self.pane)
    }
    fn visible(&mut self) -> Result<Object> {
        element(&mut self.c, self.state, 1)
    }
    fn remember(&mut self, c: Object) -> Result<()> {
        self.state.set(&mut self.c, 1, value(c))
    }
    fn show(&mut self, c: Node, visible: bool) -> Result<()> {
        self.show.call(&mut self.c, (Some(c), i32::from(visible)))
    }
    fn property(&mut self, key: &'static str, index: i32) -> Result<()> {
        let slot = match key {
            "indexForNullComponent" => 2,
            "indexForRemovedNullComponent" => 3,
            "indexForTabComponent" => 4,
            _ => wasmtime::bail!("unknown tab property"),
        };
        let name = element(&mut self.c, self.state, slot)?;
        self.property
            .call(&mut self.c, (self.pane, name, -1, index))
    }
    fn refresh(&mut self) -> Result<()> {
        self.refresh.call(&mut self.c, self.pane)
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn edit<T: 'static>(
    mut c: Caller<'_, T>,
    pane: Object,
    state: Array,
    op: i32,
    index: i32,
    arg: Object,
    component: Object,
    equals: Option<Func>,
    attach: Option<Func>,
    detach: Option<Func>,
    selected: Option<Func>,
    select: Option<Func>,
    changed: Option<Func>,
    show: Option<Func>,
    property: Option<Func>,
    refresh: Option<Func>,
) -> Result<i32> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing tab callback"));
    let ty = state.ty(&c)?;
    let mut t = Tabs {
        pane,
        state,
        pre: ArrayRefPre::new(&mut c, ty),
        equals: cb(equals)?.typed(&c)?,
        attach: cb(attach)?.typed(&c)?,
        detach: cb(detach)?.typed(&c)?,
        selected: cb(selected)?.typed(&c)?,
        select: cb(select)?.typed(&c)?,
        changed: cb(changed)?.typed(&c)?,
        show: cb(show)?.typed(&c)?,
        property: cb(property)?.typed(&c)?,
        refresh: cb(refresh)?.typed(&c)?,
        c,
    };
    let Some(&op) = Operation::ALL.get(op as usize) else {
        wasmtime::bail!("invalid tab operation")
    };
    let n = t.count()?;
    if matches!(
        op,
        Operation::Insert | Operation::Remove | Operation::Replace | Operation::Header
    ) && (index < 0 || index > n || index == n && op != Operation::Insert)
    {
        return Ok(-2);
    }
    match op {
        Operation::Insert => t.insert(index, required(arg)?, component)?,
        Operation::Remove => t.remove(index)?,
        Operation::RemoveAll => {
            t.select(-1)?;
            for i in (0..t.count()?).rev() {
                t.remove(i)?;
            }
        }
        Operation::RemoveChild => {
            let i = t.find(Field::Component, arg)?;
            if i >= 0 {
                t.remove(i)?;
            } else if let Some(c) = arg {
                t.detach(c)?;
            }
        }
        Operation::Replace => t.replace(index, arg)?,
        Operation::Header => {
            if !t.set_header(index, arg)? {
                return Ok(-3);
            }
        }
        Operation::Sync => t.sync_visible()?,
        Operation::Find => {
            let field = Field::ALL
                .get(index as usize)
                .ok_or_else(|| wasmtime::Error::msg("unknown tab field"))?;
            return t.find(*field, arg);
        }
    }
    Ok(0)
}

pub(super) fn mnemonic<T: 'static>(mut c: Caller<'_, T>, text: Array, key: i32) -> Result<i32> {
    let units = super::super::http::units(&mut c, &text)?;
    Ok(
        unjw_swing::utilities::SwingUtilities::mnemonic_in_units(units, key)
            .map_or(-1, |i| i as i32),
    )
}
