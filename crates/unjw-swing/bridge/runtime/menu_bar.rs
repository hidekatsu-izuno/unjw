use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::menu::MenuChildren;
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
struct Children<'a, T: 'static> {
    caller: Caller<'a, T>,
    bar: Object,
    ty: Object,
    count: TypedFunc<Object, i32>,
    child: TypedFunc<(Object, i32), Object>,
    accepts: TypedFunc<(Object, Object), i32>,
}
impl<T: 'static> MenuChildren for Children<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn count(&mut self) -> Result<i32> {
        self.count.call(&mut self.caller, self.bar)
    }
    fn child(&mut self, i: i32) -> Result<Node> {
        self.child
            .call(&mut self.caller, (self.bar, i))?
            .ok_or_else(|| wasmtime::Error::msg("missing menu child"))
    }
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.caller, &a, &b)
    }
    fn accepts(&mut self, node: Node) -> Result<bool> {
        Ok(self.accepts.call(&mut self.caller, (self.ty, Some(node)))? != 0)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn children<T: 'static>(
    caller: Caller<'_, T>,
    bar: Object,
    op: i32,
    node: Object,
    index: i32,
    ty: Object,
    empty: Rooted<ArrayRef>,
    count: Option<Func>,
    child: Option<Func>,
    accepts: Option<Func>,
) -> Result<(i32, Object)> {
    let required = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing menu callback"));
    let mut host = Children {
        count: required(count)?.typed(&caller)?,
        child: required(child)?.typed(&caller)?,
        accepts: required(accepts)?.typed(&caller)?,
        caller,
        bar,
        ty,
    };
    match op {
        0 => Ok((
            if let Some(n) = node {
                host.index(n)?
            } else {
                -1
            },
            None,
        )),
        1 | 2 => Ok((0, host.at(index, op == 2)?)),
        _ => {
            let values: Vec<_> = host
                .elements()?
                .into_iter()
                .map(|v| Val::AnyRef(Some(v.to_anyref().into())))
                .collect();
            let ty = empty.ty(&host.caller)?;
            let pre = ArrayRefPre::new(&mut host.caller, ty);
            Ok((
                0,
                Some(ArrayRef::new_fixed(&mut host.caller, &pre, &values)?.to_eqref()),
            ))
        }
    }
}
use unjw_swing::menu::MenuBarProperty;
struct Property<'a, T: 'static> {
    caller: Caller<'a, T>,
    bar: Node,
    slot: usize,
    key: Object,
    equal: TypedFunc<(Object, Object), i32>,
    fire: TypedFunc<(Object, Object, Object, Object), ()>,
    validate: TypedFunc<Object, ()>,
    repaint: TypedFunc<Object, ()>,
}
impl<T: 'static> MenuBarProperty for Property<'_, T> {
    type Object = Object;
    type Error = wasmtime::Error;
    fn write(&mut self, v: Object) -> Result<()> {
        let obj = self.bar.unwrap_rooted_struct(&mut self.caller)?;
        obj.set_payload_field(
            &mut self.caller,
            self.slot,
            Val::AnyRef(v.map(|n| n.to_anyref().into())),
        )
    }
    fn notify(&mut self, old: Object, new: Object) -> Result<()> {
        self.fire
            .call(&mut self.caller, (Some(self.bar), self.key, old, new))
    }
    fn equal(&mut self, old: Object, new: Object) -> Result<bool> {
        Ok(old.is_some() && self.equal.call(&mut self.caller, (old, new))? != 0)
    }
    fn refresh(&mut self) -> Result<()> {
        self.validate.call(&mut self.caller, Some(self.bar))?;
        self.repaint.call(&mut self.caller, Some(self.bar))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn property<T: 'static>(
    caller: Caller<'_, T>,
    bar: Object,
    slot: i32,
    key: Object,
    old: Object,
    new: Object,
    margin: i32,
    equal: Option<Func>,
    fire: Option<Func>,
    validate: Option<Func>,
    repaint: Option<Func>,
) -> Result<()> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing menu property callback"));
    Property {
        equal: required(equal)?.typed(&caller)?,
        fire: required(fire)?.typed(&caller)?,
        validate: required(validate)?.typed(&caller)?,
        repaint: required(repaint)?.typed(&caller)?,
        caller,
        bar: bar.ok_or_else(|| wasmtime::Error::msg("null menu bar"))?,
        slot: slot as usize,
        key,
    }
    .replace(old, new, margin != 0)
}

use unjw_swing::menu::ItemInput;
pub(super) fn route(id: i32, mouse: i32, dragged: i32) -> (i32, i32) {
    let mut state = dragged != 0;
    let input = if mouse != 0 {
        ItemInput::mouse(id, &mut state)
    } else {
        ItemInput::key(id)
    };
    let route = match input {
        Some(ItemInput::Entered | ItemInput::KeyPressed) => 1,
        Some(ItemInput::Exited | ItemInput::KeyReleased) => 2,
        Some(ItemInput::Dragged | ItemInput::KeyTyped) => 3,
        Some(ItemInput::Released) => 4,
        None => 0,
    };
    (route, i32::from(state))
}
pub(super) fn dispatch<T: 'static>(
    mut caller: Caller<'_, T>,
    listeners: Object,
    event: Object,
    length: Option<Func>,
    get: Option<Func>,
    send: Option<Func>,
) -> Result<()> {
    dispatch_listeners(&mut caller, listeners, event, length, get, send)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn combo_opening<T: 'static>(
    mut caller: Caller<'_, T>,
    listeners: Object,
    event: Object,
    length: Option<Func>,
    get: Option<Func>,
    send: Option<Func>,
    combo: Object,
    slot: i32,
) -> Result<()> {
    let box_ref = combo
        .ok_or_else(|| wasmtime::Error::msg("missing combo box"))?
        .unwrap_rooted_struct(&mut caller)?;
    let previous = box_ref.payload_field(&mut caller, slot as usize)?;
    box_ref.set_payload_field(&mut caller, slot as usize, Val::I32(1))?;
    let result = dispatch_listeners(&mut caller, listeners, event, length, get, send);
    box_ref.set_payload_field(&mut caller, slot as usize, previous)?;
    result
}

fn dispatch_listeners<T: 'static>(
    mut caller: &mut Caller<'_, T>,
    listeners: Object,
    event: Object,
    length: Option<Func>,
    get: Option<Func>,
    send: Option<Func>,
) -> Result<()> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing menu listener callback"));
    let count = required(length)?
        .typed::<Object, i32>(&caller)?
        .call(&mut caller, listeners)?;
    let get = required(get)?.typed::<(Object, i32), Object>(&caller)?;
    let send = required(send)?.typed::<(Object, Object), ()>(&caller)?;
    ItemInput::dispatch(count, |i| {
        let listener = get.call(&mut caller, (listeners, i))?;
        send.call(&mut caller, (listener, event))
    })
}

use unjw_swing::menu::PopupEdits;
struct Edits<'a, T: 'static> {
    caller: Caller<'a, T>,
    popup: Object,
    length: TypedFunc<Object, i32>,
    get: TypedFunc<(Object, i32), Object>,
    remove: TypedFunc<(Object, i32), ()>,
    add: TypedFunc<(Object, Object), Object>,
}
impl<T: 'static> PopupEdits for Edits<'_, T> {
    type Child = Object;
    type Error = wasmtime::Error;
    fn length(&mut self) -> Result<i32> {
        self.length.call(&mut self.caller, self.popup)
    }
    fn get(&mut self, i: i32) -> Result<Object> {
        self.get.call(&mut self.caller, (self.popup, i))
    }
    fn remove(&mut self, i: i32) -> Result<()> {
        self.remove.call(&mut self.caller, (self.popup, i))
    }
    fn add(&mut self, child: Object) -> Result<()> {
        self.add.call(&mut self.caller, (self.popup, child))?;
        Ok(())
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn insert<T: 'static>(
    caller: Caller<'_, T>,
    popup: Object,
    child: Object,
    index: i32,
    length: Option<Func>,
    get: Option<Func>,
    remove: Option<Func>,
    add: Option<Func>,
) -> Result<i32> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing popup callback"));
    let mut host = Edits {
        length: required(length)?.typed(&caller)?,
        get: required(get)?.typed(&caller)?,
        remove: required(remove)?.typed(&caller)?,
        add: required(add)?.typed(&caller)?,
        caller,
        popup,
    };
    Ok(i32::from(host.insert(index, child)?))
}
use unjw_swing::menu::MenuHierarchy;
struct Hierarchy<'a, T: 'static> {
    caller: Caller<'a, T>,
    menu: Node,
    popup: Object,
    menu_class: Object,
    popup_class: Object,
    create: TypedFunc<Object, Object>,
    attach: TypedFunc<(Object, Object), ()>,
    invoker: TypedFunc<Object, Object>,
    set_invoker: TypedFunc<(Object, Object), ()>,
    visible: TypedFunc<Object, i32>,
    select: TypedFunc<(Object, i32), ()>,
    instance: TypedFunc<(Object, Object), i32>,
    children: TypedFunc<Object, Object>,
    contains: TypedFunc<(Object, Object), i32>,
}
impl<T: 'static> MenuHierarchy for Hierarchy<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.caller, &a, &b)
    }
    fn popup(&mut self) -> Result<Object> {
        Ok(self.popup)
    }
    fn create_popup(&mut self) -> Result<Node> {
        self.popup = self.create.call(&mut self.caller, Some(self.menu))?;
        self.popup
            .ok_or_else(|| wasmtime::Error::msg("missing menu popup"))
    }
    fn attach_listener(&mut self, p: Node) -> Result<()> {
        self.attach
            .call(&mut self.caller, (Some(self.menu), Some(p)))
    }
    fn set_invoker(&mut self, p: Node) -> Result<()> {
        self.set_invoker
            .call(&mut self.caller, (Some(p), Some(self.menu)))
    }
    fn is_invoker(&mut self, p: Node) -> Result<bool> {
        let node = self.invoker.call(&mut self.caller, Some(p))?;
        match node {
            Some(v) => self.same(v, self.menu),
            None => Ok(false),
        }
    }
    fn visible(&mut self, p: Node) -> Result<bool> {
        Ok(self.visible.call(&mut self.caller, Some(p))? != 0)
    }
    fn select(&mut self, v: bool) -> Result<()> {
        self.select
            .call(&mut self.caller, (Some(self.menu), i32::from(v)))
    }
    fn is_menu(&mut self, n: Node) -> Result<bool> {
        Ok(self
            .instance
            .call(&mut self.caller, (self.menu_class, Some(n)))?
            != 0)
    }
    fn is_popup(&mut self, n: Node) -> Result<bool> {
        Ok(self
            .instance
            .call(&mut self.caller, (self.popup_class, Some(n)))?
            != 0)
    }
    fn children(&mut self) -> Result<Vec<Node>> {
        let mut nodes = vec![];
        if let Some(array) = self.children.call(&mut self.caller, Some(self.menu))? {
            let array = array.to_anyref().unwrap_rooted_array(&mut self.caller)?;
            for i in 0..array.len(&self.caller)? {
                if let Some(r) = array.get(&mut self.caller, i)?.anyref().flatten()
                    && let Some(n) = r.rooted_eqref(&mut self.caller)?
                {
                    nodes.push(n);
                }
            }
        }
        Ok(nodes)
    }
    fn contains_child(&mut self, m: Node, n: Node) -> Result<bool> {
        Ok(self.contains.call(&mut self.caller, (Some(m), Some(n)))? != 0)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn hierarchy<T: 'static>(
    caller: Caller<'_, T>,
    menu: Object,
    popup: Object,
    op: i32,
    child: Object,
    menu_class: Object,
    popup_class: Object,
    create: Option<Func>,
    attach: Option<Func>,
    invoker: Option<Func>,
    set_invoker: Option<Func>,
    visible: Option<Func>,
    select: Option<Func>,
    instance: Option<Func>,
    children: Option<Func>,
    contains: Option<Func>,
) -> Result<(i32, Object)> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing menu hierarchy callback"));
    let menu = menu.ok_or_else(|| wasmtime::Error::msg("missing menu"))?;
    let mut host = Hierarchy {
        create: required(create)?.typed(&caller)?,
        attach: required(attach)?.typed(&caller)?,
        invoker: required(invoker)?.typed(&caller)?,
        set_invoker: required(set_invoker)?.typed(&caller)?,
        visible: required(visible)?.typed(&caller)?,
        select: required(select)?.typed(&caller)?,
        instance: required(instance)?.typed(&caller)?,
        children: required(children)?.typed(&caller)?,
        contains: required(contains)?.typed(&caller)?,
        caller,
        menu,
        popup,
        menu_class,
        popup_class,
    };
    match op {
        0 => Ok((0, Some(host.ensure_popup()?))),
        1 => Ok((
            i32::from(if let Some(node) = child {
                host.contains(menu, node)?
            } else {
                false
            }),
            None,
        )),
        _ => {
            host.selection_changed(op == 3)?;
            Ok((0, None))
        }
    }
}

pub(super) fn drag(id: i32, enabled: i32, x: i32, y: i32, width: i32, height: i32) -> i32 {
    use unjw_swing::plaf::basic::DragAction;
    match DragAction::for_event(id, enabled != 0, x, y, width, height) {
        DragAction::Ignore => 0,
        DragAction::SelectPath => 1,
        DragAction::ClearPath => 2,
        DragAction::Click => 3,
    }
}
