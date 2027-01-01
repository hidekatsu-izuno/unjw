use super::*;
use unjw_swing::tree_view::dynamic::{self, Children, Source};
struct Input<'a, T: 'static> {
    c: Caller<'a, T>,
    parent: Object,
    children: Object,
    size: TypedFunc<Object, i32>,
    at: TypedFunc<(Object, i32), Object>,
    keys: TypedFunc<Object, Object>,
    more: TypedFunc<Object, i32>,
    next: TypedFunc<Object, Object>,
    get: TypedFunc<(Object, Object), Object>,
    add: TypedFunc<(Object, Object, Object), ()>,
}
impl<T: 'static> Children for Input<'_, T> {
    type Value = Object;
    type Error = wasmtime::Error;
    fn len(&mut self, source: Source) -> Result<i32> {
        if matches!(source, Source::Array) {
            let array = self
                .children
                .ok_or_else(|| wasmtime::Error::msg("null tree array"))?
                .unwrap_rooted_array(&mut self.c)?;
            Ok(array.len(&self.c)? as i32)
        } else {
            self.size.call(&mut self.c, self.children)
        }
    }
    fn at(&mut self, source: Source, i: i32) -> Result<Object> {
        if matches!(source, Source::Array) {
            let array = self
                .children
                .ok_or_else(|| wasmtime::Error::msg("null tree array"))?
                .unwrap_rooted_array(&mut self.c)?;
            path_at(&mut self.c, &array, i as u32)
        } else {
            self.at.call(&mut self.c, (self.children, i))
        }
    }
    fn keys(&mut self) -> Result<Object> {
        self.keys.call(&mut self.c, self.children)
    }
    fn has_more(&mut self, keys: Object) -> Result<bool> {
        Ok(self.more.call(&mut self.c, keys)? != 0)
    }
    fn next_key(&mut self, keys: Object) -> Result<Object> {
        self.next.call(&mut self.c, keys)
    }
    fn get(&mut self, key: Object) -> Result<Object> {
        self.get.call(&mut self.c, (self.children, key))
    }
    fn add(&mut self, label: Object, children: Object) -> Result<()> {
        self.add.call(&mut self.c, (self.parent, label, children))
    }
}
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn children<T: 'static>(
    c: Caller<'_, T>,
    parent: Object,
    children: Object,
    kind: i32,
    size: Option<Func>,
    at: Option<Func>,
    keys: Option<Func>,
    more: Option<Func>,
    next: Option<Func>,
    get: Option<Func>,
    add: Option<Func>,
) -> Result<()> {
    let mut input = Input {
        parent,
        children,
        size: callback(size)?.typed(&c)?,
        at: callback(at)?.typed(&c)?,
        keys: callback(keys)?.typed(&c)?,
        more: callback(more)?.typed(&c)?,
        next: callback(next)?.typed(&c)?,
        get: callback(get)?.typed(&c)?,
        add: callback(add)?.typed(&c)?,
        c,
    };
    dynamic::create(&mut input, kind)
}
