//! Drive the native Metal border painters against the guest Graphics.
use super::*;
use unjw_swing::{
    ButtonState, Rectangle,
    api::metal_borders as b,
    border::{Border, Graphics},
    plaf::metal::{MetalBorderKind as Kind, MetalBorders, OCEAN_THEME},
};
use wasmtime::{EqRef, Func};
type Object = Option<Rooted<EqRef>>;
pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(abi::MODULE, Import::SwingMetalBorder.name(), paint::<T, 0>)?;
    linker.func_wrap(abi::MODULE, Import::SwingFactoryIcon.name(), paint::<T, 1>)?;
    linker.func_wrap(abi::MODULE, Import::SwingMetalScroll.name(), paint::<T, 2>)?;
    linker.func_wrap(abi::MODULE, Import::SwingMetalInsets.name(), insets)?;
    Ok(())
}
fn border(id: i32, flags: i32) -> Result<MetalBorders> {
    let has = |bit| flags & bit != 0;
    let n = *b::KINDS
        .get(id as usize)
        .ok_or_else(|| wasmtime::Error::msg("Invalid Metal border kind"))?;
    let kind = match n {
        b::BUTTON | b::TOGGLE | b::ROLLOVER => Kind::Button {
            state: ButtonState {
                enabled: has(b::ENABLED),
                armed: has(b::ARMED),
                pressed: has(b::PRESSED),
                selected: has(b::SELECTED),
                rollover: has(b::HOVER),
                mnemonic: 0,
            },
            default: has(b::DEFAULT),
            toggle: n == b::TOGGLE,
            toolbar: has(b::IN_TOOLBAR),
            rollover_only: n == b::ROLLOVER,
        },
        b::FLUSH => Kind::Flush {
            enabled: has(b::ENABLED),
        },
        b::FIELD => Kind::TextField {
            enabled: has(b::ENABLED),
            editable: has(b::EDITABLE),
        },
        b::FRAME => Kind::Frame {
            active: has(b::SELECTED),
            resizable: has(b::RESIZABLE),
        },
        b::PALETTE => Kind::Palette,
        b::OPTION => Kind::OptionDialog {
            color: (flags != 0).then_some(flags as u32),
        },
        b::BAR => Kind::MenuBar {
            adjacent_toolbar: has(b::ADJACENT),
        },
        b::ITEM => Kind::MenuItem {
            active: has(b::ARMED) || (has(b::TOP | b::MENU) && has(b::SELECTED)),
            top_level: has(b::TOP),
        },
        b::POPUP => Kind::PopupMenu,
        b::TOOLBAR => Kind::ToolBar {
            horizontal: has(b::HORIZONTAL),
            floatable: has(b::FLOATABLE),
            rtl: has(b::RTL),
        },
        b::HEADER => Kind::TableHeader,
        _ => unreachable!(),
    };
    Ok(MetalBorders::new(OCEAN_THEME, kind))
}
fn insets(id: i32, flags: i32) -> Result<(i32, i32, i32, i32)> {
    let i = border(id, flags)?.insets();
    Ok((i.top, i.left, i.bottom, i.right))
}
struct Surface<F>(F);
impl<F: FnMut(usize, u32, [i32; 4])> Graphics for Surface<F> {
    fn line(&mut self, color: u32, x: i32, y: i32, u: i32, v: i32) {
        (self.0)(0, color, [x, y, u, v])
    }
    fn fill(&mut self, color: u32, r: Rectangle) {
        (self.0)(1, color, [r.x, r.y, r.width, r.height])
    }
    fn stroke(&mut self, color: u32, r: Rectangle, _: f32, _: i32) {
        (self.0)(2, color, [r.x, r.y, r.width - 1, r.height - 1])
    }
    fn tile(&mut self, _: usize, _: Rectangle, _: (i32, i32)) {
        unreachable!("Metal borders do not tile images")
    }
    fn exclude(&mut self, _: Rectangle) {
        unreachable!("Metal borders do not change the clip")
    }
    fn restore_clip(&mut self) {
        unreachable!("Metal borders do not change the clip")
    }
    fn label(&mut self, _: &str, _: u32, _: Rectangle) {
        unreachable!("Metal borders contain no text")
    }
}
#[allow(clippy::too_many_arguments)]
fn paint<T: 'static, const KIND: u8>(
    mut c: Caller<'_, T>,
    g: Object,
    id: i32,
    flags: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    color: Option<Func>,
    set: Option<Func>,
    line: Option<Func>,
    fill: Option<Func>,
    rect: Option<Func>,
) -> Result<()> {
    let callback =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("Metal border graphics callback"));
    let color = callback(color)?.typed::<i32, Object>(&c)?;
    let set = callback(set)?.typed::<(Object, Object), ()>(&c)?;
    let draw = |f| callback(f)?.typed::<(Object, i32, i32, i32, i32), ()>(&c);
    let draws = [draw(line)?, draw(fill)?, draw(rect)?];
    let mut last = None;
    let mut error = None;
    let mut render = |op: usize, rgb: u32, [x, y, u, v]: [i32; 4]| -> Result<()> {
        if last != Some(rgb) {
            let value = color.call(&mut c, rgb as i32)?;
            set.call(&mut c, (g, value))?;
            last = Some(rgb);
        }
        draws[op].call(&mut c, (g, x, y, u, v))
    };
    let mut g = Surface(|op, rgb, args| {
        if error.is_none() {
            error = render(op, rgb, args).err();
        }
    });
    if KIND != 0 {
        use unjw_swing::{api::icon_factory as icons, graphics::Icon, plaf::metal::MetalTheme};
        let has = |bit| flags & bit != 0;
        let theme = if has(icons::STEEL) {
            MetalTheme::steel()
        } else {
            OCEAN_THEME
        };
        let state = ButtonState {
            enabled: has(b::ENABLED),
            armed: has(b::ARMED),
            pressed: has(b::PRESSED),
            selected: has(b::SELECTED),
            rollover: has(b::HOVER),
            mnemonic: 0,
        };
        if KIND == 2 {
            use unjw_swing::{
                api::scrollbar_ui as u,
                plaf::metal::{MetalScrollBarUI, MetalScrollButton},
            };
            let free = has(u::FREE_STANDING);
            let r = Rectangle::new(x, y, w, h);
            if has(u::TRACK_PART | u::THUMB_PART) {
                let ui = MetalScrollBarUI::new(theme, free);
                if has(u::TRACK_PART) {
                    ui.paint_track(
                        &mut g,
                        r,
                        has(b::HORIZONTAL),
                        has(b::RTL),
                        state.enabled,
                        (id != i32::MIN).then_some(id),
                    );
                } else {
                    ui.paint_thumb(&mut g, r, has(b::HORIZONTAL), has(b::RTL), state.enabled);
                }
            } else {
                MetalScrollButton {
                    theme,
                    direction: id,
                    width: w.max(h),
                    free_standing: free,
                }
                .paint(&mut g, r, state.enabled, state.pressed);
            }
        } else if let Some(kind) = icons::basic(id) {
            kind.icon(state.selected, h as u32)
                .paint_icon(None, &mut g, x, y);
        } else if id == icons::DOWN {
            let color = if state.enabled {
                theme.black
            } else {
                theme.secondary[1]
            };
            for j in 0..5 {
                g.line(color, x + j, y + j, x + w - 1 - j, y + j);
            }
        } else if id == icons::DRAW_CHECK {
            let ink = h as u32;
            g.fill(ink, Rectangle::new(x + 3, y + 5, 2, w - 8));
            for row in 0..2 {
                g.line(ink, x + w - 4, y + 3 + row, x + 5, y + w - 6 + row);
            }
        } else if let Some(kind) = icons::metal(id, w) {
            kind.icon(theme, state, has(b::RTL))
                .paint_icon(None, &mut g, x, y);
        }
    } else {
        border(id, flags)?.paint(&mut g, Rectangle::new(x, y, w, h));
    }
    match error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
