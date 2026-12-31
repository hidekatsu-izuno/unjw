use super::super::object::RootedGcExt;
use super::*;
use unjw_swing::{managers::OffscreenImages, panes::Dimension};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
type Query = TypedFunc<Object, i32>;
fn required(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing offscreen image callback"))
}
struct Images<'a, T: 'static> {
    caller: Caller<'a, T>,
    cache: Object,
    key: Object,
    owner: Object,
    state: Rooted<ArrayRef>,
    cacheable: bool,
    volatile: bool,
    get: TypedFunc<(Object, Object), Object>,
    put: TypedFunc<(Object, Object, Object), Object>,
    flush: TypedFunc<Object, ()>,
    width: Query,
    height: Query,
    allocate: TypedFunc<(Object, i32, i32), Object>,
}
impl<T: 'static> OffscreenImages for Images<'_, T> {
    type Image = Node;
    type Error = wasmtime::Error;
    fn cached(&mut self) -> Result<Object> {
        self.get.call(&mut self.caller, (self.cache, self.key))
    }
    fn dimensions(&mut self, image: Node) -> Result<Dimension> {
        if self.volatile {
            Ok(Dimension::new(
                self.width.call(&mut self.caller, Some(image))?,
                self.height.call(&mut self.caller, Some(image))?,
            ))
        } else {
            Ok(Dimension::new(
                self.state.get(&mut self.caller, 0)?.unwrap_i32(),
                self.state.get(&mut self.caller, 1)?.unwrap_i32(),
            ))
        }
    }
    fn flush(&mut self, image: Node) -> Result<()> {
        self.flush.call(&mut self.caller, Some(image))
    }
    fn create(&mut self, size: Dimension) -> Result<Object> {
        self.allocate
            .call(&mut self.caller, (self.owner, size.width, size.height))
    }
    fn store(&mut self, image: Object, size: Dimension) -> Result<()> {
        if self.cacheable || image.is_none() {
            self.put
                .call(&mut self.caller, (self.cache, self.key, image))?;
        }
        if !self.volatile {
            for (i, value) in [size.width, size.height, 0].into_iter().enumerate() {
                self.state
                    .set(&mut self.caller, i as u32, Val::I32(value))?;
            }
        }
        Ok(())
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn buffer<T: 'static>(
    mut caller: Caller<'_, T>,
    cache: Object,
    key: Object,
    owner: Object,
    state: Rooted<ArrayRef>,
    kind: i32,
    max_width: i32,
    max_height: i32,
    w: i32,
    h: i32,
    get: Option<Func>,
    put: Option<Func>,
    flush: Option<Func>,
    width: Option<Func>,
    height: Option<Func>,
    allocate: Option<Func>,
) -> Result<Object> {
    let volatile = kind == 2;
    let reset = !volatile && state.get(&mut caller, 2)?.unwrap_i32() != 0;
    let mut images = Images {
        cache,
        key,
        owner,
        state,
        cacheable: kind != 0,
        volatile,
        get: required(get)?.typed(&caller)?,
        put: required(put)?.typed(&caller)?,
        flush: required(flush)?.typed(&caller)?,
        width: required(width)?.typed(&caller)?,
        height: required(height)?.typed(&caller)?,
        allocate: required(allocate)?.typed(&caller)?,
        caller,
    };
    images.request(
        Dimension::new(max_width, max_height),
        Dimension::new(w, h),
        reset,
        volatile,
    )
}
#[allow(clippy::too_many_arguments)]
pub(super) fn trim<T: 'static>(
    mut caller: Caller<'_, T>,
    cache: Object,
    standard: Object,
    keys: Rooted<ArrayRef>,
    w: i32,
    h: i32,
    get: Option<Func>,
    remove: Option<Func>,
    flush: Option<Func>,
    image_width: Option<Func>,
    image_height: Option<Func>,
    volatile_width: Option<Func>,
    volatile_height: Option<Func>,
) -> Result<()> {
    let standard = standard.ok_or_else(|| wasmtime::Error::msg("missing standard"))?;
    let get = required(get)?.typed::<(Object, Object), Object>(&caller)?;
    let remove = required(remove)?.typed::<(Object, Object), Object>(&caller)?;
    let flush = required(flush)?.typed::<Object, ()>(&caller)?;
    let width = required(image_width)?.typed::<(Object, Object), i32>(&caller)?;
    let height = required(image_height)?.typed::<(Object, Object), i32>(&caller)?;
    let vw: Query = required(volatile_width)?.typed(&caller)?;
    let vh: Query = required(volatile_height)?.typed(&caller)?;
    for i in 0..keys.len(&caller)? {
        let value = keys.get(&mut caller, i)?;
        let Some(key) = value.anyref().flatten() else {
            continue;
        };
        let Some(key) = key.rooted_eqref(&mut caller)? else {
            continue;
        };
        let img = get.call(&mut caller, (cache, Some(key)))?;
        let too_large = if img.is_none() {
            true
        } else if Rooted::ref_eq(&caller, &key, &standard)? {
            width.call(&mut caller, (img, None))? > w || height.call(&mut caller, (img, None))? > h
        } else {
            vw.call(&mut caller, img)? > w || vh.call(&mut caller, img)? > h
        };
        if too_large {
            if img.is_some() {
                flush.call(&mut caller, img)?;
            }
            remove.call(&mut caller, (cache, Some(key)))?;
        }
    }
    Ok(())
}
