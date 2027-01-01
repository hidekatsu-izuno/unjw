//! Adapt live model, path and selection objects to the Rust JTree algorithms.
use super::super::object::RootedGcExt;
mod changes;
mod dynamic;
mod editing;
mod geometry;
mod renderer;
use super::*;
pub(super) use changes::prune;
pub(super) use dynamic::children;
pub(super) use editing::edit;
pub(super) use geometry::{bounds, geometry};
pub(super) use renderer::render;
use unjw_swing::tree_view::paths::{Expansion, Model, Query, States};
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing tree callback"))
}
fn same<T: 'static>(c: &Caller<'_, T>, a: Object, b: Object) -> Result<bool> {
    match (a, b) {
        (Some(a), Some(b)) => Rooted::ref_eq(c, &a, &b),
        (None, None) => Ok(true),
        _ => Ok(false),
    }
}

struct Paths<'a, T: 'static> {
    c: Caller<'a, T>,
    model: Object,
    table: Object,
    yes: Object,
    root: TypedFunc<Object, Object>,
    count: TypedFunc<(Object, Object), i32>,
    child: TypedFunc<(Object, Object, i32), Object>,
    get: TypedFunc<(Object, Object), Object>,
    equals: TypedFunc<(Object, Object), i32>,
    new: TypedFunc<Object, Object>,
    append: TypedFunc<(Object, Object), Object>,
}
impl<T: 'static> Model for Paths<'_, T> {
    type Node = Object;
    type Path = Object;
    type Error = wasmtime::Error;
    fn root(&mut self) -> Result<Option<Object>> {
        if self.model.is_none() {
            return Ok(None);
        }
        Ok(self.root.call(&mut self.c, self.model)?.map(Some))
    }
    fn root_path(&mut self, node: Object) -> Result<Object> {
        self.new.call(&mut self.c, node)
    }
    fn child_count(&mut self, node: Object) -> Result<i32> {
        self.count.call(&mut self.c, (self.model, node))
    }
    fn child(&mut self, node: Object, index: i32) -> Result<Object> {
        self.child.call(&mut self.c, (self.model, node, index))
    }
    fn append(&mut self, path: Object, node: Object) -> Result<Object> {
        self.append.call(&mut self.c, (path, node))
    }
    fn expanded(&mut self, path: Object) -> Result<bool> {
        let state = self.get.call(&mut self.c, (self.table, path))?;
        same(&self.c, state, self.yes)
    }
    fn equal(&mut self, a: Object, b: Object) -> Result<bool> {
        Ok(self.equals.call(&mut self.c, (a, b))? != 0)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn rows<T: 'static>(
    c: Caller<'_, T>,
    model: Object,
    table: Object,
    yes: Object,
    visible: i32,
    mode: i32,
    index: i32,
    path: Object,
    root: Option<Func>,
    count: Option<Func>,
    child: Option<Func>,
    get: Option<Func>,
    equals: Option<Func>,
    new: Option<Func>,
    append: Option<Func>,
) -> Result<(Object, i32)> {
    let mut paths = Paths {
        root: callback(root)?.typed(&c)?,
        count: callback(count)?.typed(&c)?,
        child: callback(child)?.typed(&c)?,
        get: callback(get)?.typed(&c)?,
        equals: callback(equals)?.typed(&c)?,
        new: callback(new)?.typed(&c)?,
        append: callback(append)?.typed(&c)?,
        model,
        table,
        yes,
        c,
    };
    let query = match mode {
        0 => Query::Count,
        1 => Query::Path,
        2 => Query::Row,
        _ => wasmtime::bail!("invalid tree row request"),
    };
    let (p, row) = paths.lookup(visible != 0, query, index, path.map(Some))?;
    Ok((p.flatten(), row))
}

struct State<'a, T: 'static> {
    c: Caller<'a, T>,
    tree: Object,
    table: Object,
    yes: Object,
    no: Object,
    parent: TypedFunc<Object, Object>,
    get: TypedFunc<(Object, Object), Object>,
    put: TypedFunc<(Object, Object, Object), Object>,
    before: TypedFunc<(Object, Object, i32), i32>,
    after: TypedFunc<(Object, Object, i32), ()>,
}
impl<T: 'static> States for State<'_, T> {
    type Path = Rooted<EqRef>;
    type Error = wasmtime::Error;
    fn parent(&mut self, path: Self::Path) -> Result<Object> {
        self.parent.call(&mut self.c, Some(path))
    }
    fn state(&mut self, path: Self::Path) -> Result<Option<bool>> {
        let state = self.get.call(&mut self.c, (self.table, Some(path)))?;
        if state.is_none() {
            return Ok(None);
        }
        Ok(Some(same(&self.c, state, self.yes)?))
    }
    fn set(&mut self, path: Self::Path, open: bool) -> Result<()> {
        self.put.call(
            &mut self.c,
            (
                self.table,
                Some(path),
                if open { self.yes } else { self.no },
            ),
        )?;
        Ok(())
    }
    fn will_change(&mut self, path: Self::Path, open: bool) -> Result<bool> {
        Ok(self
            .before
            .call(&mut self.c, (self.tree, Some(path), i32::from(open)))?
            != 0)
    }
    fn changed(&mut self, path: Self::Path, open: bool) -> Result<()> {
        self.after
            .call(&mut self.c, (self.tree, Some(path), i32::from(open)))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn expansion<T: 'static>(
    c: Caller<'_, T>,
    tree: Object,
    table: Object,
    yes: Object,
    no: Object,
    path: Object,
    op: i32,
    parent: Option<Func>,
    get: Option<Func>,
    put: Option<Func>,
    before: Option<Func>,
    after: Option<Func>,
) -> Result<i32> {
    let op = match op {
        0 => Expansion::Expanded,
        1 => Expansion::Visible,
        2 => Expansion::Toggled,
        3 => Expansion::Open,
        4 => Expansion::Close,
        _ => wasmtime::bail!("invalid expansion operation"),
    };
    State {
        parent: callback(parent)?.typed(&c)?,
        get: callback(get)?.typed(&c)?,
        put: callback(put)?.typed(&c)?,
        before: callback(before)?.typed(&c)?,
        after: callback(after)?.typed(&c)?,
        tree,
        table,
        yes,
        no,
        c,
    }
    .apply(path, op)
    .map(i32::from)
}

fn path_at<T: 'static>(c: &mut Caller<'_, T>, a: &Rooted<ArrayRef>, i: u32) -> Result<Object> {
    if let Some(value) = a.get(&mut *c, i)?.anyref().flatten() {
        value.rooted_eqref(c)
    } else {
        Ok(None)
    }
}
pub(super) fn map<T: 'static>(
    mut c: Caller<'_, T>,
    receiver: Object,
    input: Object,
    output: Object,
    op: i32,
    f: Option<Func>,
) -> Result<()> {
    let f = callback(f)?;
    let array = |c: &mut Caller<'_, T>, v: Object| {
        v.ok_or_else(|| wasmtime::Error::msg("missing tree array"))?
            .unwrap_rooted_array(c)
    };
    if op == 3 {
        if input.is_none() {
            return Ok(());
        }
        let input = array(&mut c, input)?;
        let show = f.typed::<(Object, Object), ()>(&c)?;
        for i in (0..input.len(&c)?).rev() {
            let path = path_at(&mut c, &input, i)?;
            if path.is_some() {
                show.call(&mut c, (receiver, path))?;
            }
        }
        return Ok(());
    }
    let out = array(&mut c, output)?;
    let count = out.len(&c)?;
    if op == 0 {
        let paths = array(&mut c, input)?;
        let row = f.typed::<(Object, Object), i32>(&c)?;
        for i in 0..count {
            let path = path_at(&mut c, &paths, i)?;
            let value = row.call(&mut c, (receiver, path))?;
            out.set(&mut c, i, Val::I32(value))?;
        }
    } else {
        let path = f.typed::<(Object, i32), Object>(&c)?;
        let rows = if op == 1 {
            Some(array(&mut c, input)?)
        } else {
            None
        };
        for i in 0..count {
            let row = if let Some(rows) = rows {
                rows.get(&mut c, i)?.unwrap_i32()
            } else {
                op - 4 + i as i32
            };
            let value = path.call(&mut c, (receiver, row))?;
            out.set(&mut c, i, Val::AnyRef(value.map(|p| p.to_anyref().into())))?;
        }
    }
    Ok(())
}
