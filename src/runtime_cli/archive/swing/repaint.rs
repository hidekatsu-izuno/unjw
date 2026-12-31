use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::managers::RepaintHierarchy;
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
fn callback(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing repaint callback"))
}
struct Hierarchy<'a, T: 'static> {
    caller: Caller<'a, T>,
    parent: TypedFunc<Object, Object>,
    displayable: TypedFunc<Object, i32>,
    visible: TypedFunc<Object, i32>,
    root: TypedFunc<Object, i32>,
    state: TypedFunc<Object, i32>,
    instance: TypedFunc<(Object, Object), i32>,
    window: Object,
    applet: Object,
    frame: Object,
    renderer: Object,
}
impl<T: 'static> RepaintHierarchy for Hierarchy<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn parent(&mut self, n: Node) -> Result<Object> {
        self.parent.call(&mut self.caller, Some(n))
    }
    fn displayable(&mut self, n: Node) -> Result<bool> {
        Ok(self.displayable.call(&mut self.caller, Some(n))? != 0)
    }
    fn visible(&mut self, n: Node) -> Result<bool> {
        Ok(self.visible.call(&mut self.caller, Some(n))? != 0)
    }
    fn top_level(&mut self, n: Node) -> Result<bool> {
        Ok(self
            .instance
            .call(&mut self.caller, (self.window, Some(n)))?
            != 0
            || self
                .instance
                .call(&mut self.caller, (self.applet, Some(n)))?
                != 0)
    }
    fn iconified(&mut self, n: Node) -> Result<bool> {
        Ok(self
            .instance
            .call(&mut self.caller, (self.frame, Some(n)))?
            != 0
            && self.state.call(&mut self.caller, Some(n))? & 1 != 0)
    }
    fn renderer_pane(&mut self, n: Node) -> Result<bool> {
        Ok(self
            .instance
            .call(&mut self.caller, (self.renderer, Some(n)))?
            != 0)
    }
    fn validate_root(&mut self, n: Node) -> Result<bool> {
        Ok(self.root.call(&mut self.caller, Some(n))? != 0)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn target<T: 'static>(
    caller: Caller<'_, T>,
    n: Object,
    validate: i32,
    window: Object,
    applet: Object,
    frame: Object,
    renderer: Object,
    parent: Option<Func>,
    displayable: Option<Func>,
    visible: Option<Func>,
    root: Option<Func>,
    state: Option<Func>,
    instance: Option<Func>,
) -> Result<Object> {
    let Some(n) = n else { return Ok(None) };
    let mut host = Hierarchy {
        parent: callback(parent)?.typed(&caller)?,
        displayable: callback(displayable)?.typed(&caller)?,
        visible: callback(visible)?.typed(&caller)?,
        root: callback(root)?.typed(&caller)?,
        state: callback(state)?.typed(&caller)?,
        instance: callback(instance)?.typed(&caller)?,
        window,
        applet,
        frame,
        renderer,
        caller,
    };
    if validate != 0 {
        host.validation_target(n)
    } else {
        Ok(host.can_paint(n)?.then_some(n))
    }
}

fn index<T: 'static>(caller: &Caller<'_, T>, nodes: &mut Vec<Node>, node: Node) -> Result<usize> {
    for (id, other) in nodes.iter().enumerate() {
        if Rooted::ref_eq(caller, &node, other)? {
            return Ok(id);
        }
    }
    nodes.push(node);
    Ok(nodes.len() - 1)
}
fn rectangle<T: 'static>(
    caller: &mut Caller<'_, T>,
    obj: Object,
    slots: [i32; 4],
) -> Result<unjw_swing::Rectangle> {
    let rect = obj
        .ok_or_else(|| wasmtime::Error::msg("missing paint bounds"))?
        .unwrap_rooted_struct(&mut *caller)?;
    let mut values = [0; 4];
    for (slot, v) in slots.into_iter().zip(&mut values) {
        *v = rect
            .payload_field(&mut *caller, slot as usize)?
            .i32()
            .ok_or_else(|| wasmtime::Error::msg("invalid paint bounds"))?;
    }
    let [x, y, w, h] = values;
    Ok(unjw_swing::Rectangle::new(x, y, w, h))
}
#[allow(clippy::too_many_arguments)]
pub(super) fn paint<T: 'static>(
    mut caller: Caller<'_, T>,
    map: Object,
    keys: Rooted<ArrayRef>,
    swing: Object,
    get: Option<Func>,
    parent: Option<Func>,
    bounds: Option<Func>,
    instance: Option<Func>,
    paint: Option<Func>,
    direct: Option<Func>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Result<()> {
    use unjw_swing::managers::{PaintNode, RepaintManager};
    let get = callback(get)?.typed::<(Object, Object), Object>(&caller)?;
    let parent = callback(parent)?.typed::<Object, Object>(&caller)?;
    let bounds = callback(bounds)?.typed::<Object, Object>(&caller)?;
    let instance = callback(instance)?.typed::<(Object, Object), i32>(&caller)?;
    let paint = callback(paint)?.typed::<(Object, i32, i32, i32, i32), ()>(&caller)?;
    let direct = callback(direct)?.typed::<(Object, i32, i32, i32, i32), ()>(&caller)?;
    let mut nodes = vec![];
    let mut tree = std::collections::HashMap::new();
    let mut queue = RepaintManager::default();
    let slots = [x, y, w, h];
    for i in 0..keys.len(&caller)? {
        let item = keys.get(&mut caller, i)?;
        let Some(key) = item.anyref().flatten() else {
            continue;
        };
        let Some(key) = key.rooted_eqref(&mut caller)? else {
            continue;
        };
        let id = index(&caller, &mut nodes, key)?;
        let region = get.call(&mut caller, (map, Some(key)))?;
        queue.add_dirty_region(id, rectangle(&mut caller, region, slots)?);
    }
    let mut id = 0;
    while id < nodes.len() {
        let n = Some(nodes[id]);
        let b = bounds.call(&mut caller, n)?;
        let b = rectangle(&mut caller, b, slots)?;
        let p = if instance.call(&mut caller, (swing, n))? != 0 {
            match parent.call(&mut caller, n)? {
                Some(p) if instance.call(&mut caller, (swing, Some(p)))? != 0 => {
                    Some(index(&caller, &mut nodes, p)?)
                }
                _ => None,
            }
        } else {
            None
        };
        tree.insert(
            id,
            PaintNode {
                parent: p,
                bounds: b,
                visible: true,
                validate_root: false,
            },
        );
        id += 1;
    }
    let mut roots = vec![];
    queue.paint_dirty_regions(&tree, |id, r| roots.push((id, r)));
    for (id, r) in roots {
        let n = Some(nodes[id]);
        let dispatch = if instance.call(&mut caller, (swing, n))? != 0 {
            &paint
        } else {
            &direct
        };
        dispatch.call(&mut caller, (n, r.x, r.y, r.width, r.height))?;
    }
    Ok(())
}

use unjw_swing::{Rectangle, managers::ImmediatePaint};
type RegionCall = TypedFunc<(Object, i32, i32, i32, i32), ()>;
struct Immediate<'a, T: 'static> {
    caller: Caller<'a, T>,
    swing: Object,
    instance: TypedFunc<(Object, Object), i32>,
    parent: TypedFunc<Object, Object>,
    origin: TypedFunc<Object, i32>,
    opaque: TypedFunc<Object, i32>,
    x: TypedFunc<Object, i32>,
    y: TypedFunc<Object, i32>,
    delegate: RegionCall,
    schedule: RegionCall,
    draw: RegionCall,
}
impl<T: 'static> ImmediatePaint for Immediate<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn parent(&mut self, n: Node) -> Result<Object> {
        self.parent.call(&mut self.caller, Some(n))
    }
    fn is_swing(&mut self, n: Node) -> Result<bool> {
        Ok(self
            .instance
            .call(&mut self.caller, (self.swing, Some(n)))?
            != 0)
    }
    fn painting_origin(&mut self, n: Node) -> Result<bool> {
        Ok(self.origin.call(&mut self.caller, Some(n))? != 0)
    }
    fn opaque(&mut self, n: Node) -> Result<bool> {
        Ok(self.opaque.call(&mut self.caller, Some(n))? != 0)
    }
    fn offset(&mut self, n: Node) -> Result<(i32, i32)> {
        Ok((
            self.x.call(&mut self.caller, Some(n))?,
            self.y.call(&mut self.caller, Some(n))?,
        ))
    }
    fn delegate(&mut self, n: Node, r: Rectangle) -> Result<()> {
        self.delegate
            .call(&mut self.caller, (Some(n), r.x, r.y, r.width, r.height))
    }
    fn schedule(&mut self, n: Node, r: Rectangle) -> Result<()> {
        self.schedule
            .call(&mut self.caller, (Some(n), r.x, r.y, r.width, r.height))
    }
    fn draw(&mut self, n: Node, r: Rectangle) -> Result<()> {
        self.draw
            .call(&mut self.caller, (Some(n), r.x, r.y, r.width, r.height))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn immediate<T: 'static>(
    caller: Caller<'_, T>,
    node: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    swing: Object,
    instance: Option<Func>,
    parent: Option<Func>,
    origin: Option<Func>,
    opaque: Option<Func>,
    get_x: Option<Func>,
    get_y: Option<Func>,
    delegate: Option<Func>,
    schedule: Option<Func>,
    draw: Option<Func>,
) -> Result<()> {
    let node = node.ok_or_else(|| wasmtime::Error::msg("missing node"))?;
    Immediate {
        swing,
        instance: callback(instance)?.typed(&caller)?,
        parent: callback(parent)?.typed(&caller)?,
        origin: callback(origin)?.typed(&caller)?,
        opaque: callback(opaque)?.typed(&caller)?,
        x: callback(get_x)?.typed(&caller)?,
        y: callback(get_y)?.typed(&caller)?,
        delegate: callback(delegate)?.typed(&caller)?,
        schedule: callback(schedule)?.typed(&caller)?,
        draw: callback(draw)?.typed(&caller)?,
        caller,
    }
    .immediate(node, Rectangle::new(x, y, w, h))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn region<T: 'static>(
    mut caller: Caller<'_, T>,
    node: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    showing: Option<Func>,
    graphics: Option<Func>,
    clip: Option<Func>,
    paint: Option<Func>,
    dispose: Option<Func>,
) -> Result<()> {
    let showing = callback(showing)?.typed::<Object, i32>(&caller)?;
    let graphics = callback(graphics)?.typed::<Object, Object>(&caller)?;
    let clip = callback(clip)?.typed::<(Object, i32, i32, i32, i32), ()>(&caller)?;
    let paint = callback(paint)?.typed::<(Object, Object), ()>(&caller)?;
    let dispose = callback(dispose)?.typed::<Object, ()>(&caller)?;
    if showing.call(&mut caller, node)? == 0 {
        return Ok(());
    }
    let Some(g) = graphics.call(&mut caller, node)? else {
        return Ok(());
    };
    let result = clip
        .call(&mut caller, (Some(g), x, y, w, h))
        .and_then(|()| paint.call(&mut caller, (node, Some(g))));
    dispose.call(&mut caller, Some(g))?;
    result
}
