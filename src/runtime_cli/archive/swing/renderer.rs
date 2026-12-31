//! Guest callbacks for reusable Swing cell renderers.
use super::*;
use unjw_swing::{
    Rectangle,
    cells::{CellRendererPane, RendererHost},
};
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
type BoxArgs = (Object, i32, i32, i32, i32);
struct Cell<'a, T: 'static> {
    caller: Caller<'a, T>,
    pane: Object,
    g: Object,
    child: Object,
    swing: bool,
    bounds: TypedFunc<BoxArgs, ()>,
    validate: TypedFunc<Object, ()>,
    buffered: TypedFunc<Object, i32>,
    set_buffered: TypedFunc<(Object, i32), ()>,
    create: TypedFunc<BoxArgs, Object>,
    paint: TypedFunc<(Object, Object), ()>,
    dispose: TypedFunc<Object, ()>,
    attach: TypedFunc<(Object, Object), ()>,
}
impl<T: 'static> RendererHost for Cell<'_, T> {
    type Error = wasmtime::Error;
    type Graphics = Object;
    fn attach(&mut self) -> Result<()> {
        self.attach.call(&mut self.caller, (self.pane, self.child))
    }
    fn set_bounds(&mut self, r: Rectangle) -> Result<()> {
        self.bounds
            .call(&mut self.caller, (self.child, r.x, r.y, r.width, r.height))
    }
    fn validate(&mut self) -> Result<()> {
        self.validate.call(&mut self.caller, self.child)
    }
    fn buffered(&mut self) -> Result<bool> {
        Ok(self.swing && self.buffered.call(&mut self.caller, self.child)? != 0)
    }
    fn set_buffered(&mut self, value: bool) -> Result<()> {
        self.set_buffered
            .call(&mut self.caller, (self.child, i32::from(value)))
    }
    fn create(&mut self, r: Rectangle) -> Result<Object> {
        self.create
            .call(&mut self.caller, (self.g, r.x, r.y, r.width, r.height))
    }
    fn paint(&mut self, g: Object) -> Result<()> {
        self.paint.call(&mut self.caller, (self.child, g))
    }
    fn dispose(&mut self, g: Object) -> Result<()> {
        self.dispose.call(&mut self.caller, g)
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn render<T: 'static>(
    caller: Caller<'_, T>,
    pane: Object,
    g: Object,
    child: Object,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    check: i32,
    swing: i32,
    bounds: Option<Func>,
    validate: Option<Func>,
    buffered: Option<Func>,
    set_buffered: Option<Func>,
    create: Option<Func>,
    paint: Option<Func>,
    dispose: Option<Func>,
    attach: Option<Func>,
) -> Result<()> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing cell renderer callback"));
    let mut host = Cell {
        bounds: required(bounds)?.typed(&caller)?,
        validate: required(validate)?.typed(&caller)?,
        buffered: required(buffered)?.typed(&caller)?,
        set_buffered: required(set_buffered)?.typed(&caller)?,
        create: required(create)?.typed(&caller)?,
        paint: required(paint)?.typed(&caller)?,
        dispose: required(dispose)?.typed(&caller)?,
        attach: required(attach)?.typed(&caller)?,
        caller,
        pane,
        g,
        child,
        swing: swing != 0,
    };
    CellRendererPane::render(&mut host, Rectangle::new(x, y, w, h), check != 0)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn scroll<T: 'static>(
    mut caller: Caller<'_, T>,
    node: Object,
    rect: Object,
    x: i32,
    y: i32,
    swing: Object,
    renderer: Object,
    parent: Option<Func>,
    instance: Option<Func>,
    bounds: Option<Func>,
    sx: i32,
    sy: i32,
    forward: Option<Func>,
) -> Result<i32> {
    use super::super::object::{Payload, RootedGcExt};
    use unjw_swing::utilities::{ScrollStep, scroll_target};
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing scroll callback"));
    let parent = required(parent)?.typed::<Object, Object>(&caller)?;
    let instance = required(instance)?.typed::<(Object, Object), i32>(&caller)?;
    let bounds = required(bounds)?.typed::<Object, Object>(&caller)?;
    let forward = required(forward)?.typed::<(Object, Object), ()>(&caller)?;
    let target = scroll_target(parent.call(&mut caller, node)?, x, y, |p| -> Result<_> {
        if instance.call(&mut caller, (swing, Some(p)))? != 0 {
            return Ok(ScrollStep::Swing);
        }
        if instance.call(&mut caller, (renderer, Some(p)))? != 0 {
            return Ok(ScrollStep::Renderer);
        }
        let r = bounds
            .call(&mut caller, Some(p))?
            .ok_or_else(|| wasmtime::Error::msg("missing bounds"))?
            .unwrap_rooted_struct(&mut caller)?;
        let mut read = |slot: i32| {
            r.payload_field(&mut caller, slot as usize)?
                .i32()
                .ok_or_else(|| wasmtime::Error::msg("invalid rectangle"))
        };
        let (dx, dy) = (read(sx)?, read(sy)?);
        Ok(ScrollStep::Container(
            parent.call(&mut caller, Some(p))?,
            dx,
            dy,
        ))
    })?;
    if let Some((p, dx, dy)) = target {
        let Some(reference) = rect else { return Ok(1) };
        let r = reference.unwrap_rooted_struct(&mut caller)?;
        for restore in [false, true] {
            for (slot, delta) in [(sx, dx), (sy, dy)] {
                let value = r
                    .payload_field(&mut caller, slot as usize)?
                    .i32()
                    .ok_or_else(|| wasmtime::Error::msg("invalid coordinate"))?;
                let adjusted = if restore {
                    value.wrapping_sub(delta)
                } else {
                    value.wrapping_add(delta)
                };
                r.set_payload_field(&mut caller, slot as usize, Val::I32(adjusted))?;
            }
            if !restore {
                forward.call(&mut caller, (Some(p), rect))?;
            }
        }
    }
    Ok(0)
}
