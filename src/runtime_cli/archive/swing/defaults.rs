use super::*;
use unjw_swing::defaults::runtime::DefaultTable;
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type ReadValue = TypedFunc<(Object, Object), Object>;
struct Table<'a, T: 'static> {
    c: Caller<'a, T>,
    table: Object,
    lazy: Object,
    active: Object,
    instance: TypedFunc<(Object, Object), i32>,
    get: ReadValue,
    put: TypedFunc<(Object, Object, Object), Object>,
    remove: ReadValue,
    create_lazy: ReadValue,
    create_active: ReadValue,
}
impl<T: 'static> DefaultTable for Table<'_, T> {
    type Object = Node;
    type Error = wasmtime::Error;
    fn raw_get(&mut self, key: Node) -> Result<Object> {
        self.get.call(&mut self.c, (self.table, Some(key)))
    }
    fn raw_put(&mut self, key: Node, value: Object) -> Result<Object> {
        if value.is_some() {
            self.put.call(&mut self.c, (self.table, Some(key), value))
        } else {
            self.remove.call(&mut self.c, (self.table, Some(key)))
        }
    }
    fn lazy(&mut self, v: Node) -> Result<bool> {
        Ok(self.instance.call(&mut self.c, (self.lazy, Some(v)))? != 0)
    }
    fn active(&mut self, v: Node) -> Result<bool> {
        Ok(self.instance.call(&mut self.c, (self.active, Some(v)))? != 0)
    }
    fn create(&mut self, v: Node, lazy: bool) -> Result<Object> {
        let f = if lazy {
            &self.create_lazy
        } else {
            &self.create_active
        };
        f.call(&mut self.c, (Some(v), self.table))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn get<T: 'static>(
    c: Caller<'_, T>,
    table: Object,
    key: Object,
    lazy: Object,
    active: Object,
    instance: Option<Func>,
    get: Option<Func>,
    put: Option<Func>,
    remove: Option<Func>,
    create_lazy: Option<Func>,
    create_active: Option<Func>,
) -> Result<Object> {
    let f = |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing UI default callback"));
    let mut host = Table {
        table,
        lazy,
        active,
        instance: f(instance)?.typed(&c)?,
        get: f(get)?.typed(&c)?,
        put: f(put)?.typed(&c)?,
        remove: f(remove)?.typed(&c)?,
        create_lazy: f(create_lazy)?.typed(&c)?,
        create_active: f(create_active)?.typed(&c)?,
        c,
    };
    if let Some(k) = key {
        host.get(k)
    } else {
        host.get.call(&mut host.c, (table, None))
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn lookup<T: 'static>(
    mut c: Caller<'_, T>,
    owner: Object,
    tables: Rooted<ArrayRef>,
    key: Object,
    locale: Object,
    op: i32,
    base: Option<Func>,
    lookup: Option<Func>,
) -> Result<Object> {
    use super::super::object::RootedGcExt;
    let callback =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing defaults layer callback"));
    let callbacks = [callback(base)?, callback(lookup)?];
    let count = tables.len(&c)? as usize;
    unjw_swing::defaults::runtime::layered(count, op == 2, |i| {
        let target = if i == 0 {
            owner
        } else {
            let value = tables.get(&mut c, (i - 1) as u32)?;
            let Some(v) = value.anyref().flatten() else {
                return Ok(None);
            };
            v.rooted_eqref(&mut c)?
        };
        let f = callbacks[usize::from(i != 0)];
        match op {
            1 => f
                .typed::<(Object, Object, Object), Object>(&c)?
                .call(&mut c, (target, key, locale)),
            3 => {
                f.typed::<Object, ()>(&c)?.call(&mut c, target)?;
                Ok(None)
            }
            _ => f
                .typed::<(Object, Object), Object>(&c)?
                .call(&mut c, (target, key)),
        }
    })
}
