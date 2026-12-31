//! MediaTracker and Image callbacks remain in the guest's AWT implementation.
use super::*;
use unjw_swing::{
    graphics::{ImageIcon, ImageTracker},
    panes::Dimension,
};
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
struct Tracker<'a, T: 'static> {
    caller: Caller<'a, T>,
    tracker: Object,
    image: Object,
    observer: Object,
    add: TypedFunc<(Object, Object, i32), ()>,
    wait: TypedFunc<(Object, i32, i64), i32>,
    status: TypedFunc<(Object, i32, i32), i32>,
    remove: TypedFunc<(Object, Object, i32), ()>,
    width: TypedFunc<(Object, Object), i32>,
    height: TypedFunc<(Object, Object), i32>,
}
impl<T: 'static> ImageTracker for Tracker<'_, T> {
    type Error = wasmtime::Error;
    fn add(&mut self) -> Result<()> {
        self.add
            .call(&mut self.caller, (self.tracker, self.image, 1))
    }
    fn wait(&mut self) -> Result<()> {
        self.wait.call(&mut self.caller, (self.tracker, 1, 0))?;
        Ok(())
    }
    fn status(&mut self) -> Result<i32> {
        self.status.call(&mut self.caller, (self.tracker, 1, 0))
    }
    fn remove(&mut self) -> Result<()> {
        self.remove
            .call(&mut self.caller, (self.tracker, self.image, 1))
    }
    fn size(&mut self) -> Result<Dimension> {
        let args = (self.image, self.observer);
        Ok(Dimension::new(
            self.width.call(&mut self.caller, args)?,
            self.height.call(&mut self.caller, args)?,
        ))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn track<T: 'static>(
    caller: Caller<'_, T>,
    tracker: Object,
    image: Object,
    observer: Object,
    add: Option<Func>,
    wait: Option<Func>,
    status: Option<Func>,
    remove: Option<Func>,
    width: Option<Func>,
    height: Option<Func>,
) -> Result<(i32, i32, i32)> {
    let cb = |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing image callback"));
    let mut host = Tracker {
        add: cb(add)?.typed(&caller)?,
        wait: cb(wait)?.typed(&caller)?,
        status: cb(status)?.typed(&caller)?,
        remove: cb(remove)?.typed(&caller)?,
        width: cb(width)?.typed(&caller)?,
        height: cb(height)?.typed(&caller)?,
        caller,
        tracker,
        image,
        observer,
    };
    let (status, size) = ImageIcon::track(&mut host)?;
    Ok((status, size.width, size.height))
}
pub(super) fn gray_pixel(brighter: i32, percent: i32, rgb: i32) -> i32 {
    unjw_swing::colorchooser::GrayFilter {
        brighter: brighter != 0,
        percent,
    }
    .filter_rgb(rgb as u32) as i32
}
pub(super) fn gray_variants<T: 'static>(
    mut caller: Caller<'_, T>,
    list: Object,
    images: Rooted<ArrayRef>,
    get: Option<Func>,
    filter: Option<Func>,
) -> Result<()> {
    let get = get
        .ok_or_else(|| wasmtime::Error::msg("missing resolution variant accessor"))?
        .typed::<(Object, i32), Object>(&caller)?;
    let filter = filter
        .ok_or_else(|| wasmtime::Error::msg("missing image converter"))?
        .typed::<Object, Object>(&caller)?;
    for i in 0..images.len(&caller)? {
        let image = get.call(&mut caller, (list, i as i32))?;
        let result = filter.call(&mut caller, image)?;
        images.set(
            &mut caller,
            i,
            Val::AnyRef(result.map(|v| v.to_anyref().into())),
        )?;
    }
    Ok(())
}
