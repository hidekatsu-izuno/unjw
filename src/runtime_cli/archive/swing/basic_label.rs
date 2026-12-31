use super::*;
use unjw_swing::plaf::basic::{LabelPainter, UnderlinedText};
use wasmtime::{EqRef, Func, TypedFunc};
type Object = Option<Rooted<EqRef>>;
fn required(f: Option<Func>) -> Result<Func> {
    f.ok_or_else(|| wasmtime::Error::msg("missing label UI callback"))
}
type TextPaint = TypedFunc<(Object, Object, Object, Object, i32, i32), ()>;
struct Painter<'a, T: 'static> {
    caller: Caller<'a, T>,
    ui: Object,
    label: Object,
    g: Object,
    icon: Object,
    text: Object,
    metrics: Object,
    draw_icon: TypedFunc<(Object, Object, Object, i32, i32), ()>,
    enabled: TypedFunc<Object, i32>,
    ascent: TypedFunc<Object, i32>,
    paint: [TextPaint; 2],
}
impl<T: 'static> LabelPainter for Painter<'_, T> {
    type Error = wasmtime::Error;
    fn paint_icon(&mut self, x: i32, y: i32) -> Result<()> {
        self.draw_icon
            .call(&mut self.caller, (self.icon, self.label, self.g, x, y))
    }
    fn ascent(&mut self) -> Result<i32> {
        self.ascent.call(&mut self.caller, self.metrics)
    }
    fn enabled(&mut self) -> Result<bool> {
        Ok(self.enabled.call(&mut self.caller, self.label)? != 0)
    }
    fn paint_text(&mut self, enabled: bool, x: i32, y: i32) -> Result<()> {
        self.paint[usize::from(enabled)].call(
            &mut self.caller,
            (self.ui, self.label, self.g, self.text, x, y),
        )
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn paint<T: 'static>(
    caller: Caller<'_, T>,
    ui: Object,
    label: Object,
    g: Object,
    icon: Object,
    text: Object,
    metrics: Object,
    ix: i32,
    iy: i32,
    tx: i32,
    ty: i32,
    draw_icon: Option<Func>,
    enabled: Option<Func>,
    ascent: Option<Func>,
    disabled_text: Option<Func>,
    enabled_text: Option<Func>,
) -> Result<()> {
    use unjw_swing::Rectangle;
    Painter {
        ui,
        label,
        g,
        icon,
        text,
        metrics,
        draw_icon: required(draw_icon)?.typed(&caller)?,
        enabled: required(enabled)?.typed(&caller)?,
        ascent: required(ascent)?.typed(&caller)?,
        paint: [
            required(disabled_text)?.typed(&caller)?,
            required(enabled_text)?.typed(&caller)?,
        ],
        caller,
    }
    .paint(
        icon.map(|_| Rectangle::new(ix, iy, 0, 0)),
        text.map(|_| Rectangle::new(tx, ty, 0, 0)),
    )
}
struct Text<'a, T: 'static> {
    caller: Caller<'a, T>,
    g: Object,
    text: Object,
    metrics: Object,
    draw: TypedFunc<(Object, Object, i32, i32), ()>,
    substring: TypedFunc<(Object, i32, i32), Object>,
    char_at: TypedFunc<(Object, i32), i32>,
    width: TypedFunc<(Object, Object), i32>,
    advance: TypedFunc<(Object, i32), i32>,
    fill: TypedFunc<(Object, i32, i32, i32, i32), ()>,
}
impl<T: 'static> UnderlinedText for Text<'_, T> {
    type Error = wasmtime::Error;
    fn draw(&mut self, x: i32, y: i32) -> Result<()> {
        self.draw.call(&mut self.caller, (self.g, self.text, x, y))
    }
    fn prefix_width(&mut self, n: i32) -> Result<i32> {
        let s = self.substring.call(&mut self.caller, (self.text, 0, n))?;
        self.width.call(&mut self.caller, (self.metrics, s))
    }
    fn char_width(&mut self, index: i32) -> Result<i32> {
        let ch = self.char_at.call(&mut self.caller, (self.text, index))?;
        self.advance.call(&mut self.caller, (self.metrics, ch))
    }
    fn underline(&mut self, x: i32, y: i32, width: i32) -> Result<()> {
        self.fill.call(&mut self.caller, (self.g, x, y, width, 1))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn underline<T: 'static>(
    caller: Caller<'_, T>,
    g: Object,
    text: Object,
    metrics: Object,
    x: i32,
    y: i32,
    index: i32,
    length: i32,
    draw: Option<Func>,
    substring: Option<Func>,
    char_at: Option<Func>,
    width: Option<Func>,
    advance: Option<Func>,
    fill: Option<Func>,
) -> Result<()> {
    Text {
        g,
        text,
        metrics,
        draw: required(draw)?.typed(&caller)?,
        substring: required(substring)?.typed(&caller)?,
        char_at: required(char_at)?.typed(&caller)?,
        width: required(width)?.typed(&caller)?,
        advance: required(advance)?.typed(&caller)?,
        fill: required(fill)?.typed(&caller)?,
        caller,
    }
    .draw_with_mnemonic(x, y, index, length)
}
#[allow(clippy::too_many_arguments)]
pub(super) fn size(
    ix: i32,
    iy: i32,
    iw: i32,
    ih: i32,
    tx: i32,
    ty: i32,
    tw: i32,
    th: i32,
    dx: i32,
    dy: i32,
) -> (i32, i32) {
    use unjw_swing::{Rectangle, panes::Dimension};
    let size = unjw_swing::plaf::basic::label_preferred_size(
        Rectangle::new(ix, iy, iw, ih),
        Rectangle::new(tx, ty, tw, th),
        Dimension::new(dx, dy),
    );
    (size.width, size.height)
}
use unjw_swing::plaf::basic::LabelKeyboard;
struct Keys<'a, T: 'static> {
    caller: Caller<'a, T>,
    label: Object,
    target: Object,
    press: Object,
    release: Object,
    map: TypedFunc<(Object, i32, i32), Object>,
    clear: TypedFunc<Object, ()>,
    actions: TypedFunc<Object, ()>,
    stroke: TypedFunc<(i32, i32, i32), Object>,
    put: TypedFunc<(Object, Object, Object), ()>,
    remove: TypedFunc<(Object, Object), ()>,
    focus: TypedFunc<Object, ()>,
}
impl<T: 'static> LabelKeyboard for Keys<'_, T> {
    type Map = Rooted<EqRef>;
    type Error = wasmtime::Error;
    fn map(&mut self, window: bool, create: bool) -> Result<Object> {
        self.map.call(
            &mut self.caller,
            (self.label, if window { 2 } else { 0 }, i32::from(create)),
        )
    }
    fn clear(&mut self, map: Self::Map) -> Result<()> {
        self.clear.call(&mut self.caller, Some(map))
    }
    fn bind(
        &mut self,
        map: Self::Map,
        key: i32,
        mask: i32,
        release: bool,
        remove: bool,
    ) -> Result<()> {
        let stroke = self
            .stroke
            .call(&mut self.caller, (key, mask, i32::from(release)))?;
        if remove {
            self.remove.call(&mut self.caller, (Some(map), stroke))
        } else {
            self.put.call(
                &mut self.caller,
                (
                    Some(map),
                    stroke,
                    if release { self.release } else { self.press },
                ),
            )
        }
    }
    fn actions(&mut self) -> Result<()> {
        self.actions.call(&mut self.caller, self.label)
    }
    fn focus(&mut self, target: bool) -> Result<()> {
        self.focus.call(
            &mut self.caller,
            if target { self.target } else { self.label },
        )
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn keys<T: 'static>(
    mut caller: Caller<'_, T>,
    op: i32,
    label: Object,
    target: Object,
    code: i32,
    command: Object,
    press: Object,
    release: Object,
    map: Option<Func>,
    clear: Option<Func>,
    actions: Option<Func>,
    stroke: Option<Func>,
    put: Option<Func>,
    remove: Option<Func>,
    focus: Option<Func>,
    enabled: Option<Func>,
    focused: Option<Func>,
) -> Result<()> {
    if op != 0
        && (target.is_none()
            || required(enabled)?
                .typed::<Object, i32>(&caller)?
                .call(&mut caller, target)?
                == 0)
    {
        return Ok(());
    }
    let focused = op == 2
        && required(focused)?
            .typed::<Object, i32>(&caller)?
            .call(&mut caller, label)?
            != 0;
    let mut host = Keys {
        label,
        target,
        press,
        release,
        map: required(map)?.typed(&caller)?,
        clear: required(clear)?.typed(&caller)?,
        actions: required(actions)?.typed(&caller)?,
        stroke: required(stroke)?.typed(&caller)?,
        put: required(put)?.typed(&caller)?,
        remove: required(remove)?.typed(&caller)?,
        focus: required(focus)?.typed(&caller)?,
        caller,
    };
    match op {
        0 => host.install(code, target.is_some()),
        1 => host.press(code),
        _ => host.release(code, focused, command.is_some()),
    }
}
