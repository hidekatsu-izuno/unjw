use super::*;
use unjw_swing::tree_view::changes::{Change, Operation};
type Path = Rooted<EqRef>;
struct Event<'a, T: 'static> {
    c: Caller<'a, T>,
    tree: Object,
    table: Object,
    below: TypedFunc<(Object, Object), i32>,
    equal: TypedFunc<(Object, Object), i32>,
    remove: TypedFunc<(Object, Object), Object>,
    expanded: TypedFunc<(Object, Object), i32>,
    restore: TypedFunc<(Object, Object, i32, i32), ()>,
}
impl<T: 'static> Change for Event<'_, T> {
    type Path = Path;
    type Error = wasmtime::Error;
    fn equal(&mut self, a: Path, b: Path) -> Result<bool> {
        Ok(self.equal.call(&mut self.c, (Some(a), Some(b)))? != 0)
    }
    fn identical(&mut self, a: Path, b: Path) -> Result<bool> {
        Rooted::ref_eq(&self.c, &a, &b)
    }
    fn descendant(&mut self, a: Path, b: Path) -> Result<bool> {
        Ok(self.below.call(&mut self.c, (Some(a), Some(b)))? != 0)
    }
    fn expanded(&mut self, p: Path) -> Result<bool> {
        Ok(self.expanded.call(&mut self.c, (self.tree, Some(p)))? != 0)
    }
    fn forget(&mut self, p: Path) -> Result<()> {
        self.remove.call(&mut self.c, (self.table, Some(p)))?;
        Ok(())
    }
    fn restore_parent(&mut self, parent: Path, structure: bool, open: bool) -> Result<()> {
        self.restore.call(
            &mut self.c,
            (
                self.tree,
                Some(parent),
                i32::from(structure),
                i32::from(open),
            ),
        )
    }
}

#[allow(clippy::too_many_arguments)]
pub(in super::super) fn prune<T: 'static>(
    mut c: Caller<'_, T>,
    op: i32,
    tree: Object,
    parent: Object,
    children: Object,
    selection: Object,
    table: Object,
    keys: Object,
    has: Option<Func>,
    next: Option<Func>,
    append: Option<Func>,
    below: Option<Func>,
    equal: Option<Func>,
    remove: Option<Func>,
    expanded: Option<Func>,
    restore: Option<Func>,
    add: Option<Func>,
) -> Result<Object> {
    let op = *Operation::ALL
        .get(op as usize)
        .ok_or_else(|| wasmtime::Error::msg("invalid tree update"))?;
    let has = callback(has)?.typed::<Object, i32>(&c)?;
    let next = callback(next)?.typed::<Object, Object>(&c)?;
    let append = callback(append)?.typed::<(Object, Object), Object>(&c)?;
    let add = callback(add)?.typed::<(Object, Object), ()>(&c)?;
    let enumeration = |c: &mut Caller<'_, T>, values: Object| -> Result<Vec<Path>> {
        let mut out = vec![];
        if values.is_some() {
            while has.call(&mut *c, values)? != 0 {
                if let Some(path) = next.call(&mut *c, values)? {
                    out.push(path);
                }
            }
        }
        Ok(out)
    };
    // Read all keys before mutating the Hashtable. User callbacks can observe
    // the new state when the resulting selection update is dispatched.
    let toggled = enumeration(&mut c, keys)?;
    let mut removed = vec![];
    if op == Operation::RemoveToggled {
        removed = enumeration(&mut c, children)?;
    } else if let Some(children) = children {
        let children = children.unwrap_rooted_array(&mut c)?;
        for i in 0..children.len(&c)? {
            let child = path_at(&mut c, &children, i)?;
            if let Some(path) = append.call(&mut c, (parent, child))? {
                removed.push(path);
            }
        }
    }
    let listing = matches!(op, Operation::Expanded | Operation::Toggled);
    let mut chosen = vec![];
    let selected = if !listing && let Some(paths) = selection {
        let array = paths.unwrap_rooted_array(&mut c)?;
        for i in 0..array.len(&c)? {
            if let Some(path) = path_at(&mut c, &array, i)? {
                chosen.push(path);
            }
        }
        Some(array)
    } else {
        None
    };
    let mut event = Event {
        tree,
        table,
        below: callback(below)?.typed(&c)?,
        equal: callback(equal)?.typed(&c)?,
        remove: callback(remove)?.typed(&c)?,
        expanded: callback(expanded)?.typed(&c)?,
        restore: callback(restore)?.typed(&c)?,
        c,
    };
    let result = event.apply(op, parent, &removed, &toggled, &chosen)?;
    let c = &mut event.c;
    if listing {
        for path in result {
            add.call(&mut *c, (selection, Some(path)))?;
        }
        return Ok(selection);
    }
    if let Some(array) = selected
        && !result.is_empty()
    {
        let ty = array.ty(&*c)?;
        let pre = ArrayRefPre::new(&mut *c, ty);
        let values = result
            .into_iter()
            .map(|p| Val::AnyRef(Some(p.to_anyref().into())))
            .collect::<Vec<_>>();
        return Ok(Some(
            ArrayRef::new_fixed(&mut *c, &pre, &values)?.to_eqref(),
        ));
    }
    Ok(None)
}
