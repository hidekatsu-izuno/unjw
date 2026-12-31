use super::super::object::{Payload, RootedGcExt};
use super::*;
use unjw_swing::{choice::PopupState, menu::PopupLifecycle};
use wasmtime::{EqRef, Func, TypedFunc};
type Node = Rooted<EqRef>;
type Object = Option<Node>;
struct Host<'a, T: 'static> {
    caller: Caller<'a, T>,
    menu: Node,
    slot: usize,
    new: TypedFunc<Object, Object>,
    show: TypedFunc<Object, ()>,
    hide: TypedFunc<Object, ()>,
    clear: TypedFunc<Object, ()>,
    path: TypedFunc<(Object, i32), ()>,
    visible: TypedFunc<Object, ()>,
    invisible: TypedFunc<Object, ()>,
    canceled: TypedFunc<Object, ()>,
    take: TypedFunc<Object, i32>,
    change: TypedFunc<(Object, i32), ()>,
}
impl<T: 'static> PopupLifecycle for Host<'_, T> {
    type Popup = Node;
    type Error = wasmtime::Error;
    fn active(&mut self) -> Result<Object> {
        let obj = self.menu.unwrap_rooted_struct(&mut self.caller)?;
        match obj
            .payload_field(&mut self.caller, self.slot)?
            .anyref()
            .flatten()
        {
            Some(v) => v.rooted_eqref(&mut self.caller),
            None => Ok(None),
        }
    }
    fn store(&mut self, p: Object) -> Result<()> {
        let obj = self.menu.unwrap_rooted_struct(&mut self.caller)?;
        obj.set_payload_field(
            &mut self.caller,
            self.slot,
            Val::AnyRef(p.map(|v| v.to_anyref().into())),
        )
    }
    fn create(&mut self) -> Result<Node> {
        self.new
            .call(&mut self.caller, Some(self.menu))?
            .ok_or_else(|| wasmtime::Error::msg("popup UI returned null"))
    }
    fn show(&mut self, p: Node) -> Result<()> {
        self.show.call(&mut self.caller, Some(p))
    }
    fn hide(&mut self, p: Node) -> Result<()> {
        self.hide.call(&mut self.caller, Some(p))
    }
    fn clear_selection(&mut self) -> Result<()> {
        self.clear.call(&mut self.caller, Some(self.menu))
    }
    fn selected_path(&mut self, b: bool) -> Result<()> {
        self.path
            .call(&mut self.caller, (Some(self.menu), i32::from(b)))
    }
    fn notify(&mut self, event: PopupState) -> Result<()> {
        let callback = match event {
            PopupState::Visible => &self.visible,
            PopupState::Invisible => &self.invisible,
            PopupState::Canceled => &self.canceled,
        };
        callback.call(&mut self.caller, Some(self.menu))
    }
    fn take_canceled(&mut self) -> Result<bool> {
        Ok(self.take.call(&mut self.caller, Some(self.menu))? != 0)
    }
    fn visibility_changed(&mut self, b: bool) -> Result<()> {
        self.change
            .call(&mut self.caller, (Some(self.menu), i32::from(b)))
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn lifecycle<T: 'static>(
    caller: Caller<'_, T>,
    menu: Object,
    slot: i32,
    op: i32,
    new: Option<Func>,
    show: Option<Func>,
    hide: Option<Func>,
    clear: Option<Func>,
    path: Option<Func>,
    visible: Option<Func>,
    invisible: Option<Func>,
    canceled: Option<Func>,
    take: Option<Func>,
    change: Option<Func>,
) -> Result<()> {
    let required =
        |f: Option<Func>| f.ok_or_else(|| wasmtime::Error::msg("missing popup callback"));
    let mut host = Host {
        new: required(new)?.typed(&caller)?,
        show: required(show)?.typed(&caller)?,
        hide: required(hide)?.typed(&caller)?,
        clear: required(clear)?.typed(&caller)?,
        path: required(path)?.typed(&caller)?,
        visible: required(visible)?.typed(&caller)?,
        invisible: required(invisible)?.typed(&caller)?,
        canceled: required(canceled)?.typed(&caller)?,
        take: required(take)?.typed(&caller)?,
        change: required(change)?.typed(&caller)?,
        caller,
        menu: menu.ok_or_else(|| wasmtime::Error::msg("missing popup menu"))?,
        slot: slot as usize,
    };
    if op == 2 {
        host.refresh()
    } else {
        host.set_visible(op != 0)
    }
}
pub(super) fn position(x: i32, y: i32, dx: i32, dy: i32) -> (i32, i32) {
    unjw_swing::menu::popup_position(x, y, dx, dy)
}
#[allow(clippy::too_many_arguments)]
pub(super) fn origin(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    pw: i32,
    ph: i32,
    sx: i32,
    sy: i32,
    sw: i32,
    sh: i32,
    submenu: i32,
    ltr: i32,
    metal: i32,
) -> (i32, i32) {
    use unjw_swing::{
        Rectangle,
        menu::popup_origin,
        panes::{Dimension, Point},
    };
    let offset = if metal != 0 && submenu != 0 {
        Point { x: -4, y: -3 }
    } else {
        Point::default()
    };
    let p = popup_origin(
        Rectangle {
            x,
            y,
            width,
            height,
        },
        Dimension::new(pw, ph),
        Rectangle {
            x: sx,
            y: sy,
            width: sw,
            height: sh,
        },
        offset,
        submenu != 0,
        ltr != 0,
    );
    (p.x, p.y)
}
