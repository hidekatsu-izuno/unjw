use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{
    border::Insets,
    desktop::{RootLayout, RootPart, RootParts},
    panes::Dimension,
};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
fn required(v: Option<Func>) -> Result<Func> {
    v.ok_or_else(|| wasmtime::Error::msg("missing root pane callback"))
}
struct Parts<'a, T: 'static> {
    caller: Caller<'a, T>,
    root: Node,
    container: Object,
    layer: Object,
    slot: usize,
    key: Object,
    parent: TypedFunc<Object, Object>,
    remove: TypedFunc<(Object, Object), ()>,
    visible: TypedFunc<Object, i32>,
    set_visible: TypedFunc<(Object, i32), ()>,
    insert: TypedFunc<(Object, Object, i32), Object>,
    add: TypedFunc<(Object, Object, Object), ()>,
    ui: TypedFunc<Object, ()>,
    paint: TypedFunc<Object, ()>,
    fire: TypedFunc<(Object, Object, Object, Object), ()>,
}
impl<T: 'static> RootParts for Parts<'_, T> {
    type Node = Node;
    type Error = wasmtime::Error;
    fn same(&mut self, a: Object, b: Object) -> Result<bool> {
        match (a, b) {
            (Some(x), Some(y)) => Rooted::ref_eq(&self.caller, &x, &y),
            _ => Ok(a.is_none() && b.is_none()),
        }
    }
    fn attached(&mut self, v: Node) -> Result<bool> {
        let parent = self.parent.call(&mut self.caller, Some(v))?;
        self.same(parent, self.container)
    }
    fn remove(&mut self, v: Node) -> Result<()> {
        self.remove
            .call(&mut self.caller, (self.container, Some(v)))
    }
    fn store(&mut self, v: Object) -> Result<()> {
        let obj = self.root.unwrap_rooted_struct(&mut self.caller)?;
        obj.set_payload_field(
            &mut self.caller,
            self.slot,
            Val::AnyRef(v.map(|n| n.to_anyref().into())),
        )
    }
    fn insert(&mut self, v: Node, index: Option<i32>) -> Result<()> {
        if let Some(i) = index {
            self.insert
                .call(&mut self.caller, (self.container, Some(v), i))?;
        } else {
            self.add
                .call(&mut self.caller, (self.container, Some(v), self.layer))?;
        }
        Ok(())
    }
    fn visible(&mut self, v: Node) -> Result<bool> {
        Ok(self.visible.call(&mut self.caller, Some(v))? != 0)
    }
    fn set_visible(&mut self, v: Node, b: bool) -> Result<()> {
        self.set_visible
            .call(&mut self.caller, (Some(v), i32::from(b)))
    }
    fn update_ui(&mut self, v: Node) -> Result<()> {
        self.ui.call(&mut self.caller, Some(v))
    }
    fn repaint(&mut self, v: Object) -> Result<()> {
        self.paint.call(&mut self.caller, v.or(Some(self.root)))
    }
    fn notify(&mut self, old: Object, new: Object) -> Result<()> {
        self.fire
            .call(&mut self.caller, (Some(self.root), self.key, old, new))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn replace<T: 'static>(
    mut caller: Caller<'_, T>,
    root: Object,
    container: Object,
    layer: Object,
    slot: i32,
    key: Object,
    op: i32,
    new: Object,
    parent: Option<Func>,
    remove: Option<Func>,
    visible: Option<Func>,
    set_visible: Option<Func>,
    insert: Option<Func>,
    add: Option<Func>,
    ui: Option<Func>,
    paint: Option<Func>,
    fire: Option<Func>,
) -> Result<()> {
    let root = root.ok_or_else(|| wasmtime::Error::msg("missing root pane"))?;
    let obj = root.unwrap_rooted_struct(&mut caller)?;
    let old = match obj
        .payload_field(&mut caller, slot as usize)?
        .anyref()
        .flatten()
    {
        Some(v) => v.rooted_eqref(&mut caller)?,
        None => None,
    };
    use RootPart::*;
    let part = match op {
        0 => Content,
        1 => Layered,
        2 => Glass,
        3 => LegacyMenu,
        4 => DefaultButton,
        _ => Menu,
    };
    Parts {
        root,
        container,
        layer,
        slot: slot as usize,
        key,
        parent: required(parent)?.typed(&caller)?,
        remove: required(remove)?.typed(&caller)?,
        visible: required(visible)?.typed(&caller)?,
        set_visible: required(set_visible)?.typed(&caller)?,
        insert: required(insert)?.typed(&caller)?,
        add: required(add)?.typed(&caller)?,
        ui: required(ui)?.typed(&caller)?,
        paint: required(paint)?.typed(&caller)?,
        fire: required(fire)?.typed(&caller)?,
        caller,
    }
    .replace(part, old, new)
}
#[allow(clippy::too_many_arguments)]
pub(super) fn layout<T: 'static>(
    mut caller: Caller<'_, T>,
    op: i32,
    content: Object,
    menu: Object,
    glass: Object,
    layer: Object,
    parent: Object,
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
    width: i32,
    height: i32,
    size: Option<Func>,
    measure: Option<Func>,
    visible: Option<Func>,
    bounds: Option<Func>,
) -> Result<(i32, i32)> {
    let size = required(size)?.typed::<Object, Object>(&caller)?;
    let measure = required(measure)?.typed::<Object, Object>(&caller)?;
    let visible = required(visible)?.typed::<Object, i32>(&caller)?;
    let bounds = required(bounds)?.typed::<(Object, i32, i32, i32, i32), ()>(&caller)?;
    let insets = Insets {
        top,
        left,
        bottom,
        right,
    };
    let read = |c: &mut Caller<'_, T>, v: Object| -> Result<Dimension> {
        let dim = v
            .ok_or_else(|| wasmtime::Error::msg("missing root layout dimension"))?
            .unwrap_rooted_struct(&mut *c)?;
        Ok(Dimension::new(
            dim.payload_field(&mut *c, width as usize)?.unwrap_i32(),
            dim.payload_field(c, height as usize)?.unwrap_i32(),
        ))
    };
    let menu_size = |c: &mut Caller<'_, T>| -> Result<Option<Dimension>> {
        if menu.is_some() && visible.call(&mut *c, menu)? != 0 {
            let v = measure.call(&mut *c, menu)?;
            Ok(Some(read(c, v)?))
        } else {
            Ok(None)
        }
    };
    if op == 3 {
        let v = size.call(&mut caller, parent)?;
        let dim = read(&mut caller, v)?;
        let frame = RootLayout::arrange(dim, insets, 0);
        for v in [layer, glass].into_iter().flatten() {
            let r = frame.layered;
            bounds.call(&mut caller, (Some(v), r.x, r.y, r.width, r.height))?;
        }
        let bar = menu_size(&mut caller)?;
        let layout = RootLayout::arrange(dim, insets, bar.map_or(0, |d| d.height));
        for (v, r) in [
            (menu.filter(|_| bar.is_some()), layout.menu),
            (content, layout.content),
        ] {
            if v.is_some() {
                bounds.call(&mut caller, (v, r.x, r.y, r.width, r.height))?;
            }
        }
        Ok((0, 0))
    } else {
        let mut bar = Dimension::default();
        if op == 2 {
            bar = menu_size(&mut caller)?.unwrap_or_default();
        }
        let dim = if content.is_some() {
            let v = measure.call(&mut caller, content)?;
            read(&mut caller, v)?
        } else if op == 2 {
            Dimension::new(
                i32::MAX,
                i32::MAX
                    .wrapping_sub(top)
                    .wrapping_sub(bottom)
                    .wrapping_sub(bar.height)
                    .wrapping_sub(1),
            )
        } else {
            let v = size.call(&mut caller, parent)?;
            read(&mut caller, v)?
        };
        if op != 2 {
            bar = menu_size(&mut caller)?.unwrap_or_default();
        }
        let d = RootLayout::content_size(dim, bar, insets);
        Ok((d.width, d.height))
    }
}
