use super::super::object::{Payload, RootedGcExt};
mod keys;
mod legs;
pub(super) use legs::segment;
mod mouse;
mod search;
mod transfer;
use super::*;
pub(super) use keys::key;
pub(super) use mouse::mouse;
pub(super) use search::{find, prefix};
pub(super) use transfer::transfer;
use unjw_swing::{
    Rectangle,
    tree_view::ui::{self, Rows},
};
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
type Draw = (Object, Object, Object, Object, Object, i32);
struct Tree<'a, T: 'static> {
    c: Caller<'a, T>,
    ui: Object,
    tree: Object,
    g: Object,
    clip: Object,
    row: Object,
    slots: [usize; 4],
    path: TypedFunc<(Object, i32), Object>,
    bounds: TypedFunc<(Object, i32), Object>,
    draw: TypedFunc<Draw, ()>,
}
impl<T: 'static> Tree<'_, T> {
    fn rect(&mut self, o: Object) -> Result<Option<Rectangle>> {
        let Some(o) = o else { return Ok(None) };
        let o = o.unwrap_rooted_struct(&mut self.c)?;
        let mut a = [0; 4];
        for (n, ix) in a.iter_mut().zip(self.slots) {
            *n = o.payload_field(&mut self.c, ix)?.unwrap_i32();
        }
        Ok(Some(Rectangle::new(a[0], a[1], a[2], a[3])))
    }
}
impl<T: 'static> Rows for Tree<'_, T> {
    type Error = wasmtime::Error;
    fn bounds(&mut self, row: i32) -> Result<Option<Rectangle>> {
        self.row = self.bounds.call(&mut self.c, (self.tree, row))?;
        self.rect(self.row)
    }
    fn draw(&mut self, row: i32) -> Result<()> {
        let path = self.path.call(&mut self.c, (self.tree, row))?;
        if path.is_some() {
            self.draw.call(
                &mut self.c,
                (self.ui, self.g, self.clip, self.row, path, row),
            )?;
        }
        Ok(())
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn paint<T: 'static>(
    mut c: Caller<'_, T>,
    ui: Object,
    tree: Object,
    g: Object,
    clip: Object,
    indices: Rooted<ArrayRef>,
    count: i32,
    path: Option<Func>,
    bounds: Option<Func>,
    draw: Option<Func>,
) -> Result<(i32, i32)> {
    let mut slots = [0; 4];
    for (i, slot) in slots.iter_mut().enumerate() {
        *slot = indices.get(&mut c, i as u32)?.unwrap_i32() as usize;
    }
    let callback =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing tree row callback"));
    let mut tree = Tree {
        ui,
        tree,
        g,
        clip,
        row: None,
        slots,
        path: callback(path)?.typed(&c)?,
        bounds: callback(bounds)?.typed(&c)?,
        draw: callback(draw)?.typed(&c)?,
        c,
    };
    let clip = tree.rect(clip)?;
    ui::traverse(&mut tree, count, g.is_some(), clip)
}
