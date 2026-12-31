use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::menu::routing::{Routing, Selection};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Array = Rooted<ArrayRef>;
fn required(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing menu callback"))
}
fn node(n: Object) -> Result<Node> {
    n.ok_or_else(|| wasmtime::Error::msg("missing menu path element"))
}
fn element<T: 'static>(c: &mut Caller<'_, T>, array: &Array, i: u32) -> Result<Object> {
    match array.get(&mut *c, i)?.anyref().flatten() {
        Some(v) => v.rooted_eqref(c),
        None => Ok(None),
    }
}
fn nodes<T: 'static>(c: &mut Caller<'_, T>, array: Object) -> Result<Vec<Node>> {
    let arr = node(array)?.to_anyref().unwrap_rooted_array(&mut *c)?;
    let mut out = Vec::new();
    for i in 0..arr.len(&*c)? {
        if let Some(v) = element(c, &arr, i)? {
            out.push(v)
        }
    }
    Ok(out)
}
fn array<T: 'static>(
    c: &mut Caller<'_, T>,
    empty: Array,
    prefix: &[Node],
    extra: bool,
) -> Result<Array> {
    let mut values: Vec<_> = prefix
        .iter()
        .map(|v| Val::AnyRef(Some(v.to_anyref().into())))
        .collect();
    if extra {
        values.push(Val::AnyRef(None))
    }
    let ty = empty.ty(&*c)?;
    let pre = ArrayRefPre::new(&mut *c, ty);
    ArrayRef::new_fixed(c, &pre, &values)
}
struct Path<'a, T: 'static> {
    c: Caller<'a, T>,
    manager: Object,
    selection: Object,
    requested: Option<Array>,
    size: TypedFunc<Object, i32>,
    get: TypedFunc<(Object, i32), Object>,
    remove: TypedFunc<(Object, i32), Object>,
    add: TypedFunc<(Object, Object), ()>,
    changed: TypedFunc<(Object, i32), ()>,
    notify: TypedFunc<Object, ()>,
}
impl<T: 'static> Selection for Path<'_, T> {
    type Element = Node;
    type Error = wasmtime::Error;
    fn len(&mut self) -> Result<i32> {
        self.size.call(&mut self.c, self.selection)
    }
    fn element(&mut self, i: i32) -> Result<Node> {
        node(self.get.call(&mut self.c, (self.selection, i))?)
    }
    fn requested(&mut self, i: i32) -> Result<Object> {
        match self.requested {
            Some(a) => element(&mut self.c, &a, i as u32),
            None => Ok(None),
        }
    }
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.c, &a, &b)
    }
    fn remove(&mut self, i: i32) -> Result<Node> {
        node(self.remove.call(&mut self.c, (self.selection, i))?)
    }
    fn add(&mut self, n: Node) -> Result<()> {
        self.add.call(&mut self.c, (self.selection, Some(n)))
    }
    fn changed(&mut self, n: Node, v: bool) -> Result<()> {
        self.changed.call(&mut self.c, (Some(n), i32::from(v)))
    }
    fn notify(&mut self) -> Result<()> {
        self.notify.call(&mut self.c, self.manager)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn path<T: 'static>(
    mut c: Caller<'_, T>,
    manager: Object,
    selection: Object,
    input: Object,
    empty: Array,
    set: i32,
    size: Option<Func>,
    get: Option<Func>,
    remove: Option<Func>,
    add: Option<Func>,
    changed: Option<Func>,
    notify: Option<Func>,
) -> Result<Object> {
    let requested = input
        .map(|v| v.to_anyref().unwrap_rooted_array(&mut c))
        .transpose()?;
    let count = match requested {
        Some(a) => a.len(&c)? as i32,
        None => 0,
    };
    let mut host = Path {
        size: required(size)?.typed(&c)?,
        get: required(get)?.typed(&c)?,
        remove: required(remove)?.typed(&c)?,
        add: required(add)?.typed(&c)?,
        changed: required(changed)?.typed(&c)?,
        notify: required(notify)?.typed(&c)?,
        c,
        manager,
        selection,
        requested,
    };
    if set != 0 {
        host.replace(count)?;
        Ok(None)
    } else {
        let entries = host.snapshot()?;
        Ok(Some(array(&mut host.c, empty, &entries, false)?.to_eqref()))
    }
}

struct Events<'a, T: 'static> {
    c: Caller<'a, T>,
    manager: Object,
    event: Object,
    empty: Array,
    component: TypedFunc<Object, Object>,
    children: TypedFunc<Object, Object>,
    showing: TypedFunc<Object, i32>,
    enabled: TypedFunc<Object, i32>,
    send: TypedFunc<(Object, Object, Object, Object), ()>,
    consumed: TypedFunc<Object, i32>,
}
impl<T: 'static> Routing for Events<'_, T> {
    type Node = Node;
    type Path = Array;
    type Error = wasmtime::Error;
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.c, &a, &b)
    }
    fn component(&mut self, n: Node) -> Result<Object> {
        self.component.call(&mut self.c, Some(n))
    }
    fn children(&mut self, n: Node) -> Result<Vec<Node>> {
        let a = self.children.call(&mut self.c, Some(n))?;
        nodes(&mut self.c, a)
    }
    fn showing(&mut self, n: Node) -> Result<bool> {
        Ok(self.showing.call(&mut self.c, Some(n))? != 0)
    }
    fn enabled(&mut self, n: Node) -> Result<bool> {
        Ok(self.enabled.call(&mut self.c, Some(n))? != 0)
    }
    fn path(&mut self, prefix: &[Node], extra: bool) -> Result<Array> {
        array(&mut self.c, self.empty, prefix, extra)
    }
    fn send(&mut self, n: Node, path: Array, append: bool) -> Result<bool> {
        if append {
            let last = path.len(&self.c)? - 1;
            path.set(&mut self.c, last, Val::AnyRef(Some(n.to_anyref().into())))?;
        }
        self.send.call(
            &mut self.c,
            (Some(n), self.event, Some(path.to_eqref()), self.manager),
        )?;
        Ok(self.consumed.call(&mut self.c, self.event)? != 0)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn route<T: 'static>(
    mut c: Caller<'_, T>,
    manager: Object,
    event: Object,
    selection: Object,
    empty: Array,
    query: i32,
    component: Option<Func>,
    children: Option<Func>,
    showing: Option<Func>,
    enabled: Option<Func>,
    send: Option<Func>,
    consumed: Option<Func>,
) -> Result<i32> {
    let entries = nodes(&mut c, selection)?;
    let mut host = Events {
        component: required(component)?.typed(&c)?,
        children: required(children)?.typed(&c)?,
        showing: required(showing)?.typed(&c)?,
        enabled: required(enabled)?.typed(&c)?,
        send: required(send)?.typed(&c)?,
        consumed: required(consumed)?.typed(&c)?,
        c,
        manager,
        event,
        empty,
    };
    if query != 0 {
        return Ok(i32::from(match entries.first() {
            Some(&n) => host.contains(n, event)?,
            None => false,
        }));
    }
    host.route(&entries)?;
    Ok(0)
}

use unjw_swing::menu::routing::MenuBindings;
struct Bindings<'a, T: 'static> {
    c: Caller<'a, T>,
    key: Object,
    event: Object,
    condition: i32,
    pressed: i32,
    popup: Object,
    swing: Object,
    component: TypedFunc<Object, Object>,
    children: TypedFunc<Object, Object>,
    visible: TypedFunc<Object, i32>,
    enabled: TypedFunc<Object, i32>,
    instance: TypedFunc<(Object, Object), i32>,
    process: TypedFunc<(Object, Object, Object, i32, i32), i32>,
}
impl<T: 'static> MenuBindings for Bindings<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn children(&mut self, n: Node) -> Result<Vec<Node>> {
        let a = self.children.call(&mut self.c, Some(n))?;
        nodes(&mut self.c, a)
    }
    fn component(&mut self, n: Node) -> Result<Object> {
        self.component.call(&mut self.c, Some(n))
    }
    fn visible(&mut self, n: Node) -> Result<bool> {
        Ok(self.visible.call(&mut self.c, Some(n))? != 0)
    }
    fn enabled(&mut self, n: Node) -> Result<bool> {
        Ok(self.enabled.call(&mut self.c, Some(n))? != 0)
    }
    fn popup(&mut self, n: Node) -> Result<bool> {
        Ok(self.instance.call(&mut self.c, (self.popup, Some(n)))? != 0)
    }
    fn swing(&mut self, n: Node) -> Result<bool> {
        Ok(self.instance.call(&mut self.c, (self.swing, Some(n)))? != 0)
    }
    fn process(&mut self, n: Node) -> Result<bool> {
        Ok(self.process.call(
            &mut self.c,
            (Some(n), self.key, self.event, self.condition, self.pressed),
        )? != 0)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn bindings<T: 'static>(
    c: Caller<'_, T>,
    bar: Object,
    key: Object,
    event: Object,
    condition: i32,
    pressed: i32,
    popup: Object,
    swing: Object,
    component: Option<Func>,
    children: Option<Func>,
    visible: Option<Func>,
    enabled: Option<Func>,
    instance: Option<Func>,
    process: Option<Func>,
) -> Result<i32> {
    let mut host = Bindings {
        component: required(component)?.typed(&c)?,
        children: required(children)?.typed(&c)?,
        visible: required(visible)?.typed(&c)?,
        enabled: required(enabled)?.typed(&c)?,
        instance: required(instance)?.typed(&c)?,
        process: required(process)?.typed(&c)?,
        c,
        key,
        event,
        condition,
        pressed,
        popup,
        swing,
    };
    Ok(i32::from(host.search(node(bar)?)?))
}

use super::super::object::Payload;
use unjw_swing::menu::routing::MouseRouting;
struct MouseHost<'a, T: 'static> {
    c: Caller<'a, T>,
    manager: Object,
    event: Object,
    point: Node,
    empty: Array,
    x: usize,
    y: usize,
    path: TypedFunc<Object, Object>,
    children: TypedFunc<Object, Object>,
    component: TypedFunc<Object, Object>,
    showing: TypedFunc<Object, i32>,
    dimensions: TypedFunc<(Object, Object), i64>,
    screen: TypedFunc<(Object, Object), ()>,
    local: TypedFunc<(Object, Object), ()>,
    send: TypedFunc<(Object, Object, Object, Object, i32, Object, i32, i32), ()>,
    consume: TypedFunc<Object, ()>,
}
impl<T: 'static> MouseHost<'_, T> {
    fn position(&mut self) -> Result<(i32, i32)> {
        let point = self.point.unwrap_rooted_struct(&mut self.c)?;
        Ok((
            point.payload_field(&mut self.c, self.x)?.unwrap_i32(),
            point.payload_field(&mut self.c, self.y)?.unwrap_i32(),
        ))
    }
}
impl<T: 'static> MouseRouting for MouseHost<'_, T> {
    type Node = Node;
    type Path = Array;
    type Error = wasmtime::Error;
    fn path(&mut self) -> Result<Vec<Node>> {
        let a = self.path.call(&mut self.c, self.manager)?;
        nodes(&mut self.c, a)
    }
    fn children(&mut self, n: Node) -> Result<Vec<Node>> {
        let a = self.children.call(&mut self.c, Some(n))?;
        nodes(&mut self.c, a)
    }
    fn component(&mut self, n: Node) -> Result<Node> {
        node(self.component.call(&mut self.c, Some(n))?)
    }
    fn showing(&mut self, n: Node) -> Result<bool> {
        Ok(self.showing.call(&mut self.c, Some(n))? != 0)
    }
    fn dimensions(&mut self, n: Node) -> Result<(i32, i32)> {
        let v = self.dimensions.call(&mut self.c, (self.manager, Some(n)))?;
        Ok(((v >> 32) as i32, v as i32))
    }
    fn screen(&mut self, source: Object) -> Result<(i32, i32)> {
        if source.is_some() || self.event.is_none() {
            self.screen.call(&mut self.c, (Some(self.point), source))?;
        }
        self.position()
    }
    fn local(&mut self, n: Node, p: (i32, i32)) -> Result<(i32, i32)> {
        let point = self.point.unwrap_rooted_struct(&mut self.c)?;
        point.set_payload_field(&mut self.c, self.x, Val::I32(p.0))?;
        point.set_payload_field(&mut self.c, self.y, Val::I32(p.1))?;
        self.local.call(&mut self.c, (Some(self.point), Some(n)))?;
        self.position()
    }
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.c, &a, &b)
    }
    fn make_path(&mut self, parents: &[Node], n: Node) -> Result<Array> {
        let mut path = parents.to_vec();
        path.push(n);
        array(&mut self.c, self.empty, &path, false)
    }
    fn send(&mut self, n: Node, c: Node, id: i32, path: Array, p: (i32, i32)) -> Result<()> {
        self.send.call(
            &mut self.c,
            (
                self.manager,
                self.event,
                Some(n),
                Some(c),
                id,
                Some(path.to_eqref()),
                p.0,
                p.1,
            ),
        )
    }
    fn consume(&mut self) -> Result<()> {
        self.consume.call(&mut self.c, self.event)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn mouse<T: 'static>(
    mut c: Caller<'_, T>,
    args: Array,
    id: i32,
    modifiers: i32,
    x: i32,
    y: i32,
    path: Option<Func>,
    children: Option<Func>,
    component: Option<Func>,
    showing: Option<Func>,
    dimensions: Option<Func>,
    screen: Option<Func>,
    local: Option<Func>,
    send: Option<Func>,
    consume: Option<Func>,
) -> Result<Object> {
    let manager = element(&mut c, &args, 0)?;
    let event = element(&mut c, &args, 1)?;
    let source = element(&mut c, &args, 2)?;
    let point = node(element(&mut c, &args, 3)?)?;
    let empty = node(element(&mut c, &args, 4)?)?
        .to_anyref()
        .unwrap_rooted_array(&mut c)?;
    let mut host = MouseHost {
        path: required(path)?.typed(&c)?,
        children: required(children)?.typed(&c)?,
        component: required(component)?.typed(&c)?,
        showing: required(showing)?.typed(&c)?,
        dimensions: required(dimensions)?.typed(&c)?,
        screen: required(screen)?.typed(&c)?,
        local: required(local)?.typed(&c)?,
        send: required(send)?.typed(&c)?,
        consume: required(consume)?.typed(&c)?,
        c,
        manager,
        event,
        point,
        empty,
        x: x as usize,
        y: y as usize,
    };
    host.hit(source, event.map(|_| (id, modifiers)))
}
