use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::menu::access::{Kind, MenuAccess, Operation};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Getter = TypedFunc<Object, Object>;
type At = TypedFunc<(Object, i32), Object>;
struct Host<'a, T: 'static> {
    caller: Caller<'a, T>,
    owner: Node,
    manager: Object,
    model: Object,
    classes: [Object; 5],
    empty: Rooted<ArrayRef>,
    is: TypedFunc<(Object, Object), i32>,
    popup: Getter,
    invoker: Getter,
    parent: Getter,
    children: Getter,
    item: At,
    count: TypedFunc<Object, i32>,
    get: Getter,
    set: TypedFunc<(Object, Object), ()>,
    index: TypedFunc<Object, i32>,
    select: TypedFunc<(Object, i32), ()>,
    selected: TypedFunc<Object, i32>,
    child: At,
}
impl<T: 'static> Host<'_, T> {
    fn nodes(&mut self, a: Object) -> Result<Vec<Node>> {
        let mut nodes = vec![];
        if let Some(v) = a {
            let arr = v.to_anyref().unwrap_rooted_array(&mut self.caller)?;
            for i in 0..arr.len(&self.caller)? {
                if let Some(r) = arr.get(&mut self.caller, i)?.anyref().flatten()
                    && let Some(n) = r.rooted_eqref(&mut self.caller)?
                {
                    nodes.push(n)
                }
            }
        }
        Ok(nodes)
    }
}
impl<T: 'static> MenuAccess for Host<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn owner(&self) -> Node {
        self.owner
    }
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.caller, &a, &b)
    }
    fn is(&mut self, n: Node, k: Kind) -> Result<bool> {
        Ok(self
            .is
            .call(&mut self.caller, (self.classes[k as usize], Some(n)))?
            != 0)
    }
    fn popup(&mut self, n: Node) -> Result<Node> {
        self.popup
            .call(&mut self.caller, Some(n))?
            .ok_or_else(|| wasmtime::Error::msg("missing submenu popup"))
    }
    fn invoker(&mut self, n: Node) -> Result<Object> {
        self.invoker.call(&mut self.caller, Some(n))
    }
    fn parent(&mut self, n: Node) -> Result<Object> {
        self.parent.call(&mut self.caller, Some(n))
    }
    fn children(&mut self) -> Result<Vec<Node>> {
        let children = self.children.call(&mut self.caller, Some(self.owner))?;
        self.nodes(children)
    }
    fn item(&mut self, i: i32) -> Result<Object> {
        self.item.call(&mut self.caller, (Some(self.owner), i))
    }
    fn count(&mut self) -> Result<i32> {
        self.count.call(&mut self.caller, Some(self.owner))
    }
    fn path(&mut self) -> Result<Vec<Node>> {
        let path = self.get.call(&mut self.caller, self.manager)?;
        self.nodes(path)
    }
    fn set_path(&mut self, path: &[Node]) -> Result<()> {
        let values: Vec<_> = path
            .iter()
            .map(|v| Val::AnyRef(Some(v.to_anyref().into())))
            .collect();
        let ty = self.empty.ty(&self.caller)?;
        let pre = ArrayRefPre::new(&mut self.caller, ty);
        let path = ArrayRef::new_fixed(&mut self.caller, &pre, &values)?;
        self.set
            .call(&mut self.caller, (self.manager, Some(path.to_eqref())))
    }
    fn index(&mut self) -> Result<i32> {
        self.index.call(&mut self.caller, self.model)
    }
    fn select(&mut self, i: i32) -> Result<()> {
        self.select.call(&mut self.caller, (self.model, i))
    }
    fn selected(&mut self) -> Result<bool> {
        Ok(self.selected.call(&mut self.caller, Some(self.owner))? != 0)
    }
    fn bar_child(&mut self, i: i32) -> Result<Object> {
        self.child.call(&mut self.caller, (Some(self.owner), i))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn access<T: 'static>(
    mut caller: Caller<'_, T>,
    args: Rooted<ArrayRef>,
    op: i32,
    i: i32,
    is: Option<Func>,
    popup: Option<Func>,
    invoker: Option<Func>,
    parent: Option<Func>,
    children: Option<Func>,
    item: Option<Func>,
    count: Option<Func>,
    get: Option<Func>,
    set: Option<Func>,
    index: Option<Func>,
    select: Option<Func>,
    selected: Option<Func>,
    child: Option<Func>,
) -> Result<(i32, Object)> {
    let mut arg = |i| -> Result<Object> {
        match args.get(&mut caller, i)?.anyref().flatten() {
            Some(v) => v.rooted_eqref(&mut caller),
            None => Ok(None),
        }
    };
    let owner = arg(0)?.ok_or_else(|| wasmtime::Error::msg("missing menu owner"))?;
    let manager = arg(1)?;
    let model = arg(2)?;
    let classes = [arg(3)?, arg(4)?, arg(5)?, arg(6)?, arg(7)?];
    let empty = arg(8)?
        .ok_or_else(|| wasmtime::Error::msg("missing menu array type"))?
        .to_anyref()
        .unwrap_rooted_array(&mut caller)?;
    let f =
        |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing accessibility callback"));
    let mut host = Host {
        owner,
        manager,
        model,
        classes,
        empty,
        is: f(is)?.typed(&caller)?,
        popup: f(popup)?.typed(&caller)?,
        invoker: f(invoker)?.typed(&caller)?,
        parent: f(parent)?.typed(&caller)?,
        children: f(children)?.typed(&caller)?,
        item: f(item)?.typed(&caller)?,
        count: f(count)?.typed(&caller)?,
        get: f(get)?.typed(&caller)?,
        set: f(set)?.typed(&caller)?,
        index: f(index)?.typed(&caller)?,
        select: f(select)?.typed(&caller)?,
        selected: f(selected)?.typed(&caller)?,
        child: f(child)?.typed(&caller)?,
        caller,
    };
    use Operation::*;
    let operation = match op {
        0 => Click,
        1 => Count,
        2 => Selected,
        3 => IsSelected,
        4 => Add,
        5 => Remove,
        6 => Clear,
        7 => Children,
        8 => Child,
        _ => return Err(wasmtime::Error::msg("invalid menu operation")),
    };
    host.access(operation, i)
}

use super::super::object::Payload;
use unjw_swing::menu::access::{State, StateChanges};

struct Changes<'a, T: 'static> {
    c: Caller<'a, T>,
    context: Node,
    item: Object,
    slot: usize,
    manager: Object,
    properties: Vec<Object>,
    model: Getter,
    armed: TypedFunc<Object, i32>,
    focused: TypedFunc<Object, i32>,
    pressed: TypedFunc<Object, i32>,
    selected: TypedFunc<Object, i32>,
    path: Getter,
    fire: TypedFunc<(Object, Object, Object, Object), ()>,
}
impl<T: 'static> Changes<'_, T> {
    fn bits(&mut self) -> Result<i32> {
        self.context
            .unwrap_rooted_struct(&mut self.c)?
            .payload_field(&mut self.c, self.slot)
            .map(|v| v.unwrap_i32())
    }
}
impl<T: 'static> StateChanges for Changes<'_, T> {
    type Error = wasmtime::Error;
    fn visible_data(&mut self) -> Result<()> {
        self.fire.call(
            &mut self.c,
            (
                Some(self.context),
                self.properties[5],
                self.properties[6],
                self.properties[7],
            ),
        )
    }
    fn current(&mut self, state: State) -> Result<bool> {
        let item = if state == State::Focused {
            self.item
        } else {
            self.model.call(&mut self.c, self.item)?
        };
        let get = match state {
            State::Armed => &self.armed,
            State::Focused => &self.focused,
            State::Pressed => &self.pressed,
            State::Checked => &self.selected,
        };
        Ok(get.call(&mut self.c, item)? != 0)
    }
    fn previous(&mut self, state: State) -> Result<bool> {
        Ok(self.bits()? & (1 << state as u32) != 0)
    }
    fn remember(&mut self, state: State, b: bool) -> Result<()> {
        let old = self.bits()?;
        let mask = 1 << state as u32;
        let v = if b { old | mask } else { old & !mask };
        self.context
            .unwrap_rooted_struct(&mut self.c)?
            .set_payload_field(&mut self.c, self.slot, Val::I32(v))
    }
    fn announce(&mut self, state: State, b: bool) -> Result<()> {
        let value = self.properties[state as usize];
        self.fire.call(
            &mut self.c,
            (
                Some(self.context),
                self.properties[4],
                if b { None } else { value },
                if b { value } else { None },
            ),
        )
    }
    fn at_end_of_path(&mut self) -> Result<bool> {
        let Some(path) = self.path.call(&mut self.c, self.manager)? else {
            return Ok(false);
        };
        let arr = path.to_anyref().unwrap_rooted_array(&mut self.c)?;
        let n = arr.len(&self.c)?;
        if n > 0
            && let Some(item) = self.item
            && let Some(r) = arr.get(&mut self.c, n - 1)?.anyref().flatten()
            && let Some(last) = r.rooted_eqref(&mut self.c)?
        {
            return Rooted::ref_eq(&self.c, &last, &item);
        }
        Ok(false)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn state<T: 'static>(
    mut c: Caller<'_, T>,
    context: Object,
    item: Object,
    slot: i32,
    manager: Object,
    args: Rooted<ArrayRef>,
    model: Option<Func>,
    armed: Option<Func>,
    focused: Option<Func>,
    pressed: Option<Func>,
    selected: Option<Func>,
    path: Option<Func>,
    fire: Option<Func>,
) -> Result<()> {
    let f = |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing menu state callback"));
    let properties = (0..8)
        .map(|i| match args.get(&mut c, i)?.anyref().flatten() {
            Some(v) => v.rooted_eqref(&mut c),
            None => Ok(None),
        })
        .collect::<Result<Vec<_>>>()?;
    Changes {
        context: context.ok_or_else(|| wasmtime::Error::msg("missing menu context"))?,
        item,
        slot: slot as usize,
        manager,
        properties,
        model: f(model)?.typed(&c)?,
        armed: f(armed)?.typed(&c)?,
        focused: f(focused)?.typed(&c)?,
        pressed: f(pressed)?.typed(&c)?,
        selected: f(selected)?.typed(&c)?,
        path: f(path)?.typed(&c)?,
        fire: f(fire)?.typed(&c)?,
        c,
    }
    .state_changed()
}
