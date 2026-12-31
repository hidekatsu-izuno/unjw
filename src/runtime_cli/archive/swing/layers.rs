use super::*;
use unjw_swing::panes::LayeredChildren;
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
struct Layers<'a, T: 'static> {
    caller: Caller<'a, T>,
    pane: Object,
    count: TypedFunc<Object, i32>,
    child: TypedFunc<(Object, i32), Object>,
    layer: TypedFunc<(Object, Object), i32>,
    explicit: TypedFunc<(Object, Object), Object>,
    int: TypedFunc<Object, i32>,
}
impl<T: 'static> LayeredChildren for Layers<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn count(&mut self) -> Result<i32> {
        self.count.call(&mut self.caller, self.pane)
    }
    fn child(&mut self, i: i32) -> Result<Node> {
        self.child
            .call(&mut self.caller, (self.pane, i))?
            .ok_or_else(|| wasmtime::Error::msg("missing layered child"))
    }
    fn layer(&mut self, v: Node) -> Result<i32> {
        self.layer.call(&mut self.caller, (self.pane, Some(v)))
    }
    fn explicit_layer(&mut self, v: Node) -> Result<Option<i32>> {
        let layer = self.explicit.call(&mut self.caller, (self.pane, Some(v)))?;
        if layer.is_none() {
            return Ok(None);
        }
        self.int.call(&mut self.caller, layer).map(Some)
    }
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.caller, &a, &b)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn query<T: 'static>(
    caller: Caller<'_, T>,
    pane: Object,
    op: i32,
    component: Object,
    layer: i32,
    position: i32,
    empty: Rooted<ArrayRef>,
    count: Option<Func>,
    child: Option<Func>,
    get: Option<Func>,
    explicit: Option<Func>,
    int: Option<Func>,
) -> Result<(i32, Object)> {
    let required =
        |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing layer callback"));
    let mut host = Layers {
        count: required(count)?.typed(&caller)?,
        child: required(child)?.typed(&caller)?,
        layer: required(get)?.typed(&caller)?,
        explicit: required(explicit)?.typed(&caller)?,
        int: required(int)?.typed(&caller)?,
        caller,
        pane,
    };
    let value = match op {
        0 => {
            if let Some(c) = component {
                host.index(c)?
            } else {
                -1
            }
        }
        1 => {
            if let Some(c) = component {
                host.position(c)?
            } else {
                -1
            }
        }
        2 | 3 => host.extreme(op == 2)?,
        4 => host.members(layer)?.len() as i32,
        5 => {
            let items: Vec<_> = host
                .members(layer)?
                .into_iter()
                .map(|v| Val::AnyRef(Some(v.to_anyref().into())))
                .collect();
            let ty = empty.ty(&host.caller)?;
            let pre = ArrayRefPre::new(&mut host.caller, ty);
            let a = ArrayRef::new_fixed(&mut host.caller, &pre, &items)?;
            return Ok((0, Some(a.to_eqref())));
        }
        6 => host.insert_index(component, layer, position)?,
        _ => i32::from(host.optimized()?),
    };
    Ok((value, None))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn change<T: 'static>(
    mut caller: Caller<'_, T>,
    pane: Object,
    child: Object,
    layer: i32,
    position: i32,
    value: Object,
    current: Option<Func>,
    existing: Option<Func>,
    assign: Option<Func>,
    parent: Option<Func>,
    index: Option<Func>,
    reorder: Option<Func>,
    bounds: Option<Func>,
    repaint: Option<Func>,
) -> Result<()> {
    let required =
        |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing layer update callback"));
    let current = required(current)?.typed::<(Object, Object), i32>(&caller)?;
    let existing = required(existing)?.typed::<(Object, Object), i32>(&caller)?;
    let assign = required(assign)?.typed::<(Object, Object, Object), ()>(&caller)?;
    let parent = required(parent)?.typed::<Object, Object>(&caller)?;
    let index = required(index)?.typed::<(Object, Object, i32, i32), i32>(&caller)?;
    let reorder = required(reorder)?.typed::<(Object, Object, i32), ()>(&caller)?;
    let bounds = required(bounds)?.typed::<Object, Object>(&caller)?;
    let repaint = required(repaint)?.typed::<(Object, Object), ()>(&caller)?;
    unjw_swing::panes::change_layer(
        &mut caller,
        layer,
        position,
        |c| current.call(c, (pane, child)),
        |c| existing.call(c, (pane, child)),
        |c| assign.call(c, (pane, child, value)),
        |c| match (pane, parent.call(&mut *c, child)?) {
            (Some(p), Some(v)) => Rooted::ref_eq(&*c, &p, &v),
            _ => Ok(false),
        },
        |c| index.call(c, (pane, child, layer, position)),
        |c, i| reorder.call(c, (pane, child, i)),
        |c| {
            let area = bounds.call(&mut *c, child)?;
            repaint.call(c, (pane, area))
        },
    )
}
