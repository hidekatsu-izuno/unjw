//! Component navigation through public AWT callbacks.
use super::*;
use unjw_swing::{panes::Point, utilities::ComponentHierarchy};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
struct Hierarchy<'a, T: 'static> {
    caller: Caller<'a, T>,
    mode: i32,
    query: Object,
    window: Object,
    applet: Object,
    parent: TypedFunc<Object, Object>,
    instance: TypedFunc<(Object, Object), i32>,
    name: TypedFunc<Object, Object>,
    equals: TypedFunc<(Object, Object), i32>,
    x: TypedFunc<Object, i32>,
    y: TypedFunc<Object, i32>,
    screen: TypedFunc<Object, Object>,
    px: TypedFunc<Object, i32>,
    py: TypedFunc<Object, i32>,
}
impl<T: 'static> ComponentHierarchy for Hierarchy<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn parent(&mut self, node: Node) -> Result<Object> {
        self.parent.call(&mut self.caller, Some(node))
    }
    fn window(&mut self, node: Node) -> Result<bool> {
        Ok(self
            .instance
            .call(&mut self.caller, (self.window, Some(node)))?
            != 0)
    }
    fn applet(&mut self, node: Node) -> Result<bool> {
        Ok(self
            .instance
            .call(&mut self.caller, (self.applet, Some(node)))?
            != 0)
    }
    fn matches(&mut self, node: Node) -> Result<bool> {
        Ok(match self.mode {
            0 => {
                self.instance
                    .call(&mut self.caller, (self.query, Some(node)))?
                    != 0
            }
            1 => {
                let name = self.name.call(&mut self.caller, Some(node))?;
                self.equals.call(&mut self.caller, (self.query, name))? != 0
            }
            2 => match self.query {
                Some(other) => Rooted::ref_eq(&self.caller, &node, &other)?,
                None => false,
            },
            _ => self.window(node)?,
        })
    }
    fn location(&mut self, node: Node, top: bool) -> Result<Point> {
        if top {
            let p = self.screen.call(&mut self.caller, Some(node))?;
            if p.is_some() {
                return Ok(Point {
                    x: self.px.call(&mut self.caller, p)?,
                    y: self.py.call(&mut self.caller, p)?,
                });
            }
        }
        Ok(Point {
            x: self.x.call(&mut self.caller, Some(node))?,
            y: self.y.call(&mut self.caller, Some(node))?,
        })
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn hierarchy<T: 'static>(
    caller: Caller<'_, T>,
    mode: i32,
    node: Object,
    query: Object,
    window: Object,
    applet: Object,
    parent: Option<Func>,
    instance: Option<Func>,
    name: Option<Func>,
    equals: Option<Func>,
    x: Option<Func>,
    y: Option<Func>,
    screen: Option<Func>,
    px: Option<Func>,
    py: Option<Func>,
) -> Result<(Object, i32, i32)> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing hierarchy callback"));
    let mut tree = Hierarchy {
        parent: required(parent)?.typed(&caller)?,
        instance: required(instance)?.typed(&caller)?,
        name: required(name)?.typed(&caller)?,
        equals: required(equals)?.typed(&caller)?,
        x: required(x)?.typed(&caller)?,
        y: required(y)?.typed(&caller)?,
        screen: required(screen)?.typed(&caller)?,
        px: required(px)?.typed(&caller)?,
        py: required(py)?.typed(&caller)?,
        caller,
        mode,
        query,
        window,
        applet,
    };
    let Some(node) = node else {
        return Ok((None, 0, 0));
    };
    let found = match mode {
        0 | 1 if query.is_none() => None,
        4 => tree.root_component(Some(node))?,
        5 => {
            let p = tree.origin(Some(node))?;
            return Ok((None, p.x, p.y));
        }
        _ => tree.ancestor(node, mode == 2)?,
    };
    Ok((found, 0, 0))
}
pub(super) fn mouse(id: i32, button: i32, mods: i32, requested: i32) -> i32 {
    i32::from(unjw_swing::utilities::SwingUtilities::mouse_button(
        id, button, mods, requested,
    ))
}

struct Tree<'a, T: 'static> {
    caller: Caller<'a, T>,
    container: Object,
    swing: Object,
    instance: TypedFunc<(Object, Object), i32>,
    children: TypedFunc<Object, Object>,
    visible: TypedFunc<Object, i32>,
    contains: TypedFunc<(Object, i32, i32), i32>,
    location: TypedFunc<Object, Object>,
    at: TypedFunc<(Object, i32, i32), Object>,
    update: TypedFunc<Object, ()>,
    popup: TypedFunc<Object, Object>,
    refresh: TypedFunc<Object, ()>,
    px: TypedFunc<Object, i32>,
    py: TypedFunc<Object, i32>,
}
use unjw_swing::utilities::ComponentTree;
impl<T: 'static> ComponentTree for Tree<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn children(&mut self, c: Node) -> Result<Option<Vec<Node>>> {
        use super::super::object::RootedGcExt;
        if self
            .instance
            .call(&mut self.caller, (self.container, Some(c)))?
            == 0
        {
            return Ok(None);
        }
        let Some(array) = self.children.call(&mut self.caller, Some(c))? else {
            return Ok(None);
        };
        let array = array.to_anyref().unwrap_rooted_array(&mut self.caller)?;
        let mut nodes = vec![];
        for i in 0..array.len(&self.caller)? {
            if let Some(r) = array.get(&mut self.caller, i)?.anyref().flatten()
                && let Some(node) = r.rooted_eqref(&mut self.caller)?
            {
                nodes.push(node);
            }
        }
        Ok(Some(nodes))
    }
    fn visible(&mut self, c: Node) -> Result<bool> {
        Ok(self.visible.call(&mut self.caller, Some(c))? != 0)
    }
    fn contains(&mut self, c: Node, p: Point) -> Result<bool> {
        Ok(self.contains.call(&mut self.caller, (Some(c), p.x, p.y))? != 0)
    }
    fn location(&mut self, c: Node) -> Result<Point> {
        let p = self.location.call(&mut self.caller, Some(c))?;
        Ok(Point {
            x: self.px.call(&mut self.caller, p)?,
            y: self.py.call(&mut self.caller, p)?,
        })
    }
    fn component_at(&mut self, c: Node, p: Point) -> Result<Object> {
        if self
            .instance
            .call(&mut self.caller, (self.container, Some(c)))?
            != 0
        {
            self.deepest(c, p)
        } else {
            self.at.call(&mut self.caller, (Some(c), p.x, p.y))
        }
    }
    fn update(&mut self, c: Node) -> Result<Object> {
        if self
            .instance
            .call(&mut self.caller, (self.swing, Some(c)))?
            == 0
        {
            return Ok(None);
        }
        self.update.call(&mut self.caller, Some(c))?;
        self.popup.call(&mut self.caller, Some(c))
    }
    fn refresh(&mut self, c: Node) -> Result<()> {
        self.refresh.call(&mut self.caller, Some(c))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn tree<T: 'static>(
    caller: Caller<'_, T>,
    root: Object,
    update_tree: i32,
    x: i32,
    y: i32,
    container: Object,
    swing: Object,
    instance: Option<Func>,
    children: Option<Func>,
    visible: Option<Func>,
    contains: Option<Func>,
    location: Option<Func>,
    at: Option<Func>,
    update: Option<Func>,
    popup: Option<Func>,
    refresh: Option<Func>,
    px: Option<Func>,
    py: Option<Func>,
) -> Result<Object> {
    let required = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing tree callback"));
    let mut tree = Tree {
        instance: required(instance)?.typed(&caller)?,
        children: required(children)?.typed(&caller)?,
        visible: required(visible)?.typed(&caller)?,
        contains: required(contains)?.typed(&caller)?,
        location: required(location)?.typed(&caller)?,
        at: required(at)?.typed(&caller)?,
        update: required(update)?.typed(&caller)?,
        popup: required(popup)?.typed(&caller)?,
        refresh: required(refresh)?.typed(&caller)?,
        px: required(px)?.typed(&caller)?,
        py: required(py)?.typed(&caller)?,
        caller,
        container,
        swing,
    };
    let Some(root) = root else { return Ok(None) };
    if update_tree == 0 {
        tree.deepest(root, Point { x, y })
    } else {
        tree.update_tree(root, true)?;
        Ok(None)
    }
}
