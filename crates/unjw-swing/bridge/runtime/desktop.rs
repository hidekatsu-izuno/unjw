use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::desktop::frames::{Child, Hierarchy, Order, collect, next_index};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
struct Desktop<'a, T: 'static> {
    c: Caller<'a, T>,
    count: TypedFunc<Object, i32>,
    child: TypedFunc<(Object, i32), Object>,
    kind: TypedFunc<Object, i32>,
    unwrap: TypedFunc<Object, Object>,
    layer: TypedFunc<Object, i32>,
}
impl<T: 'static> Hierarchy for Desktop<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn count(&mut self, parent: Node) -> Result<i32> {
        self.count.call(&mut self.c, Some(parent))
    }
    fn child(&mut self, parent: Node, index: i32) -> Result<Child<Node>> {
        let Some(item) = self.child.call(&mut self.c, (Some(parent), index))? else {
            return Ok(Child::Other);
        };
        Ok(match self.kind.call(&mut self.c, Some(item))? {
            1 => Child::Frame(item),
            2 => self
                .unwrap
                .call(&mut self.c, Some(item))?
                .map(Child::Frame)
                .unwrap_or(Child::Other),
            3 => Child::Container(item),
            _ => Child::Other,
        })
    }
    fn same(&mut self, a: Node, b: Node) -> Result<bool> {
        Rooted::ref_eq(&self.c, &a, &b)
    }
    fn layer(&mut self, f: Node) -> Result<i32> {
        self.layer.call(&mut self.c, Some(f))
    }
}

type Object = Option<Rooted<EqRef>>;
#[allow(clippy::too_many_arguments)]
pub(super) fn frames<T: 'static>(
    mut c: Caller<'_, T>,
    pane: Object,
    selected: Object,
    op: i32,
    arg: i32,
    array: Rooted<ArrayRef>,
    count: Option<Func>,
    child: Option<Func>,
    kind: Option<Func>,
    unwrap: Option<Func>,
    layer: Option<Func>,
) -> Result<Object> {
    let req = |v: Option<Func>| v.ok_or_else(|| wasmtime::Error::msg("missing desktop callback"));
    // Cached traversal uses a fixed frame order, even when selecting a frame
    // moves another frame to the back of its layer.
    if op == 3 {
        let n = array.len(&c)?;
        if n == 0 {
            return Ok(None);
        }
        let mut selected_index = None;
        if let Some(s) = selected {
            if n == 1 {
                return Ok(None);
            }
            let mut found = false;
            for i in 0..n {
                let entry = array.get(&mut c, i)?;
                let Some(val) = entry.anyref().flatten() else {
                    continue;
                };
                let Some(v) = val.rooted_eqref(&mut c)? else {
                    continue;
                };
                if Rooted::ref_eq(&c, &v, &s)? {
                    selected_index = Some(i as usize);
                    found = true;
                    break;
                }
            }
            if !found {
                return Ok(None);
            }
        }
        let Some(index) = next_index(n as usize, selected_index, arg != 0) else {
            return Ok(None);
        };
        let entry = array.get(&mut c, index as u32)?;
        let Some(v) = entry.anyref().flatten() else {
            return Ok(None);
        };
        return v.rooted_eqref(&mut c);
    }
    let count = req(count)?.typed::<Object, i32>(&c)?;
    let child = req(child)?.typed::<(Object, i32), Object>(&c)?;
    let kind = req(kind)?.typed::<Object, i32>(&c)?;
    let unwrap = req(unwrap)?.typed::<Object, Object>(&c)?;
    let layer = req(layer)?.typed::<Object, i32>(&c)?;
    let mut host = Desktop {
        c,
        count,
        child,
        kind,
        unwrap,
        layer,
    };
    let Some(pane) = pane else { return Ok(None) };
    let order = match op {
        0 => Order::All,
        1 => Order::Layer(arg),
        _ => Order::Traversal,
    };
    let items: Vec<_> = collect(&mut host, pane, order)?
        .into_iter()
        .map(|v| Val::AnyRef(Some(v.to_anyref().into())))
        .collect();
    let mut c = host.c;
    let ty = array.ty(&c)?;
    let pre = ArrayRefPre::new(&mut c, ty);
    Ok(Some(ArrayRef::new_fixed(&mut c, &pre, &items)?.to_eqref()))
}
