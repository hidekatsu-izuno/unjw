use super::*;
use unjw_swing::managers::{AncestorChange, AncestorHost, AncestorNotifier};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
struct Host<'a, T: 'static> {
    caller: Caller<'a, T>,
    observer: Object,
    window: Object,
    swing: Object,
    parent: TypedFunc<Object, Object>,
    visible: TypedFunc<Object, i32>,
    instance: TypedFunc<(Object, Object), i32>,
    component: [TypedFunc<(Object, Object), ()>; 2],
    property: [TypedFunc<(Object, Object), ()>; 2],
}
impl<T: 'static> AncestorHost for Host<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.caller, &a, &b)
    }
    fn parent(&mut self, node: Node) -> Result<Object> {
        self.parent.call(&mut self.caller, Some(node))
    }
    fn visible(&mut self, node: Node) -> Result<bool> {
        Ok(self.visible.call(&mut self.caller, Some(node))? != 0)
    }
    fn window(&mut self, node: Node) -> Result<bool> {
        Ok(self
            .instance
            .call(&mut self.caller, (self.window, Some(node)))?
            != 0)
    }
    fn listen(&mut self, node: Node, enable: bool) -> Result<()> {
        let index = usize::from(enable);
        self.component[index].call(&mut self.caller, (Some(node), self.observer))?;
        if self
            .instance
            .call(&mut self.caller, (self.swing, Some(node)))?
            != 0
        {
            self.property[index].call(&mut self.caller, (Some(node), self.observer))?;
        }
        Ok(())
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn observe<T: 'static>(
    caller: Caller<'_, T>,
    op: i32,
    observer: Object,
    node: Object,
    old_parent: Object,
    boundary: Object,
    window: Object,
    swing: Object,
    parent: Option<Func>,
    visible: Option<Func>,
    instance: Option<Func>,
    remove: Option<Func>,
    add: Option<Func>,
    unwatch: Option<Func>,
    watch: Option<Func>,
) -> Result<(Object, i32)> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing ancestor callback"));
    let mut host = Host {
        parent: required(parent)?.typed(&caller)?,
        visible: required(visible)?.typed(&caller)?,
        instance: required(instance)?.typed(&caller)?,
        component: [
            required(remove)?.typed(&caller)?,
            required(add)?.typed(&caller)?,
        ],
        property: [
            required(unwatch)?.typed(&caller)?,
            required(watch)?.typed(&caller)?,
        ],
        caller,
        observer,
        window,
        swing,
    };
    use AncestorChange::*;
    let change = match op {
        0 => Install,
        1 => Uninstall,
        2 => Show,
        3 => Hide,
        4 => Move,
        5 => Unparent,
        _ => wasmtime::bail!("invalid ancestor operation"),
    };
    let Some(node) = node else {
        return Ok((boundary, 0));
    };
    let (stop, kind) = AncestorNotifier::observe(&mut host, change, node, old_parent, boundary)?;
    Ok((stop, kind.map_or(0, |k| k as i32)))
}
