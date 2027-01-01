use super::*;
use unjw_swing::api::basic_borders::strokes;
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SwingBasicBorder.name(), paint::<T>)?;
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn paint<T: 'static>(
    mut c: Caller<'_, T>,
    g: Object,
    mode: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    shadow: Object,
    dark: Object,
    highlight: Object,
    light: Object,
    set: Option<Func>,
    line: Option<Func>,
    rect: Option<Func>,
) -> Result<()> {
    let callback =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("Basic border graphics callback"));
    let set = callback(set)?.typed::<(Object, Object), ()>(&c)?;
    let draw = |f| callback(f)?.typed::<(Object, i32, i32, i32, i32), ()>(&c);
    let line = draw(line)?;
    let rect = draw(rect)?;
    let colors = [shadow, dark, highlight, light];
    let mut last = None;
    let mut render = |i: usize, rectangle: bool, [a, b, u, v]: [i32; 4]| -> Result<()> {
        if last != Some(i) {
            set.call(&mut c, (g, colors[i]))?;
            last = Some(i);
        }
        let (x, y) = if mode == strokes::LOWERED {
            (0, 0)
        } else {
            (x, y)
        };
        let (draw, u, v) = if rectangle {
            (&rect, u, v)
        } else {
            (&line, x.wrapping_add(u), y.wrapping_add(v))
        };
        draw.call(&mut c, (g, x.wrapping_add(a), y.wrapping_add(b), u, v))
    };
    let mut result = Ok(());
    strokes::paint(mode, w, h, |i, r, p| {
        if result.is_ok() {
            result = render(i, r, p)
        }
    });
    result
}
