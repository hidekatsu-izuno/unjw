use super::*;
use crate::desktop::{
    DefaultDesktopManager, DesktopManager, Frame, JDesktopPane, JInternalFrame, JRootPane,
    PropertyVeto,
};

impl<C> Component for JRootPane<C> {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
pub struct BasicRootPaneUI;
impl BasicRootPaneUI {
    pub fn press_default_button<C>(
        &self,
        c: &JRootPane<C>,
        accept: impl FnOnce(&C) -> bool,
        click: impl FnOnce(&C),
    ) -> bool {
        let Some(b) = &c.default_button else {
            return false;
        };
        if !accept(b) {
            return false;
        }
        click(b);
        true
    }
}
impl<C> ComponentUI<JRootPane<C>> for BasicRootPaneUI {
    fn install_ui(&self, c: &mut JRootPane<C>) {
        c.component.opaque = true
    }
    fn paint(&self, g: &mut dyn Graphics, c: &JRootPane<C>) {
        if let Some(border) = &c.component.border {
            let s = c.size();
            border.paint(g, Rectangle::new(0, 0, s.width, s.height))
        }
    }
}
impl<C> RootPaneUI<JRootPane<C>> for BasicRootPaneUI {}
impl Component for JInternalFrame {
    fn size(&self) -> Dimension {
        Dimension::new(self.bounds.width, self.bounds.height)
    }
    fn opaque_background(&self) -> Option<u32> {
        None
    }
}
impl Component for JDesktopPane {
    fn size(&self) -> Dimension {
        self.size
    }
    fn opaque_background(&self) -> Option<u32> {
        None
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameCommand {
    Close,
    Maximize,
    Minimize,
    Restore,
    Next,
    Previous,
}
#[derive(Default)]
pub struct BasicDesktopPaneUI {
    pub manager: DefaultDesktopManager,
}
impl BasicDesktopPaneUI {
    pub fn perform(
        &self,
        d: &mut JDesktopPane,
        command: FrameCommand,
    ) -> Result<bool, PropertyVeto> {
        use FrameCommand::*;
        if matches!(command, Next | Previous) {
            return Ok(d.select_frame(command == Next).is_some());
        }
        let Some(f) = d.selected_frame().cloned() else {
            return Ok(false);
        };
        let (closable, maximizable, iconifiable, is_icon) = {
            let frame = f.borrow();
            (
                frame.closable,
                frame.maximizable,
                frame.iconifiable,
                frame.is_icon(),
            )
        };
        match command {
            Close if closable => self.manager.close_frame(d, &f)?,
            Maximize if maximizable => self.manager.maximize_frame(d, &mut f.borrow_mut())?,
            Minimize if iconifiable => self.manager.iconify_frame(d, &f)?,
            Restore if is_icon => self.manager.deiconify_frame(d, &f)?,
            Restore => self.manager.minimize_frame(&mut f.borrow_mut())?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}
impl ComponentUI<JDesktopPane> for BasicDesktopPaneUI {
    fn paint(&self, g: &mut dyn Graphics, d: &JDesktopPane) {
        for frame in d.all_frames().into_iter().rev() {
            let f = frame.borrow();
            if f.visible && !f.is_icon() {
                g.stroke(
                    if f.is_selected() {
                        0xff000080
                    } else {
                        0xff808080
                    },
                    f.bounds,
                    1.,
                    0,
                )
            }
        }
    }
    fn minimum_size(&self, d: &JDesktopPane) -> Option<Dimension> {
        let mut size = Dimension::default();
        for f in d.all_frames() {
            let b = f.borrow().bounds;
            size.width = size.width.max(b.x + b.width);
            size.height = size.height.max(b.y + b.height)
        }
        Some(size)
    }
}
impl DesktopPaneUI<JDesktopPane> for BasicDesktopPaneUI {}
pub struct BasicInternalFrameTitlePane<'a> {
    pub metrics: &'a dyn FontMetrics,
    pub active: u32,
    pub inactive: u32,
    pub active_text: u32,
    pub inactive_text: u32,
}
impl BasicInternalFrameTitlePane<'_> {
    pub fn height(&self) -> i32 {
        (self.metrics.height() + 2).max(18)
    }
    pub fn button_rects(
        &self,
        f: &JInternalFrame,
        r: Rectangle,
        rtl: bool,
    ) -> Vec<(FrameCommand, Rectangle)> {
        let mut buttons = vec![];
        let mut x = if rtl { r.x + 2 } else { r.x + r.width - 18 };
        for (enabled, command) in [
            (f.closable, FrameCommand::Close),
            (
                f.maximizable,
                if f.is_maximum() {
                    FrameCommand::Restore
                } else {
                    FrameCommand::Maximize
                },
            ),
            (
                f.iconifiable,
                if f.is_icon() {
                    FrameCommand::Restore
                } else {
                    FrameCommand::Minimize
                },
            ),
        ] {
            if enabled {
                buttons.push((
                    command,
                    Rectangle::new(x, r.y + (r.height - 16) / 2, 16, 16),
                ));
                x += if rtl { 18 } else { -18 }
            }
        }
        buttons
    }
    pub fn paint(&self, g: &mut dyn Graphics, f: &JInternalFrame, r: Rectangle, rtl: bool) {
        let (bg, fg) = if f.is_selected() {
            (self.active, self.active_text)
        } else {
            (self.inactive, self.inactive_text)
        };
        g.fill(bg, r);
        let buttons = self.button_rects(f, r, rtl);
        let used = buttons.len() as i32 * 18;
        for (command, b) in buttons {
            g.stroke(fg, b, 1., 0);
            let (x, y) = (b.x + 3, b.y + 3);
            match command {
                FrameCommand::Close => {
                    g.line(fg, x, y, x + 9, y + 9);
                    g.line(fg, x + 9, y, x, y + 9)
                }
                FrameCommand::Minimize => g.line(fg, x, y + 9, x + 9, y + 9),
                FrameCommand::Restore => {
                    g.stroke(fg, Rectangle::new(x + 2, y, 8, 8), 1., 0);
                    g.stroke(fg, Rectangle::new(x, y + 2, 8, 8), 1., 0)
                }
                _ => g.stroke(fg, Rectangle::new(x, y, 10, 10), 1., 0),
            }
        }
        let width = (r.width - used - 8).max(0);
        let title = clip_string(self.metrics, &f.title, width);
        g.label(
            &title,
            fg,
            Rectangle::new(r.x + 4 + if rtl { used } else { 0 }, r.y, width, r.height),
        )
    }
}
pub struct BasicInternalFrameUI<'a> {
    pub title: BasicInternalFrameTitlePane<'a>,
    pub insets: Insets,
    pub rtl: bool,
}
impl ComponentUI<JInternalFrame> for BasicInternalFrameUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JInternalFrame) {
        let r = Rectangle::new(0, 0, c.bounds.width, c.bounds.height);
        g.stroke(self.title.inactive, r, 1., 0);
        let mut title = self.insets.interior(r);
        title.height = self.title.height();
        self.title.paint(g, c, title, self.rtl)
    }
    fn minimum_size(&self, c: &JInternalFrame) -> Option<Dimension> {
        let count = self
            .title
            .button_rects(c, Rectangle::default(), self.rtl)
            .len() as i32;
        Some(include_insets(
            Dimension::new(
                26 + 18 * count + self.title.metrics.width("..."),
                self.title.height(),
            ),
            self.insets,
        ))
    }
}
impl InternalFrameUI<JInternalFrame> for BasicInternalFrameUI<'_> {}
pub struct JDesktopIcon {
    pub frame: Frame,
    pub component: JComponent,
}
impl Component for JDesktopIcon {
    fn size(&self) -> Dimension {
        self.component.size()
    }
    fn opaque_background(&self) -> Option<u32> {
        self.component.opaque_background()
    }
}
pub struct BasicDesktopIconUI<'a> {
    pub title: BasicInternalFrameTitlePane<'a>,
}
impl BasicDesktopIconUI<'_> {
    pub fn deiconize(&self, d: &mut JDesktopPane, icon: &JDesktopIcon) -> Result<(), PropertyVeto> {
        DefaultDesktopManager::default().deiconify_frame(d, &icon.frame)
    }
}
impl ComponentUI<JDesktopIcon> for BasicDesktopIconUI<'_> {
    fn paint(&self, g: &mut dyn Graphics, c: &JDesktopIcon) {
        let s = c.size();
        self.title.paint(
            g,
            &c.frame.borrow(),
            Rectangle::new(0, 0, s.width, s.height),
            c.component.right_to_left,
        )
    }
    fn preferred_size(&self, c: &JDesktopIcon) -> Option<Dimension> {
        Some(include_insets(
            Dimension::new(160, self.title.height()),
            c.component.insets(),
        ))
    }
}
impl DesktopIconUI<JDesktopIcon> for BasicDesktopIconUI<'_> {}

impl BasicRootPaneUI {
    pub fn update_bindings<C>(
        &self,
        root: &mut JRootPane<C>,
        ui: &mut crate::defaults::UIManager,
        manager: &mut crate::managers::KeyboardManager,
        window: usize,
        id: usize,
    ) {
        use crate::bindings::Condition::*;
        ui.install_input_map(
            &mut root.component,
            AncestorOfFocusedComponent,
            "RootPane.ancestorInputMap",
        );
        if root.default_button.is_some() {
            ui.install_input_map(
                &mut root.component,
                InFocusedWindow,
                "RootPane.defaultButtonWindowKeyBindings",
            )
        } else {
            root.component
                .input_map(InFocusedWindow)
                .set_ui_parent(Default::default())
        }
        manager.update_window_bindings(window, id, Some(&root.component));
    }
    pub fn perform_action<C>(
        &self,
        root: &JRootPane<C>,
        command: &str,
        accept: impl FnOnce(&C) -> bool,
        click: impl FnOnce(&C),
    ) -> bool {
        match command {
            "press" => self.press_default_button(root, accept, click),
            "release" => root.default_button.as_deref().is_some_and(accept),
            _ => false,
        }
    }
}

#[derive(Default)]
pub struct DesktopKeyboard {
    source: Option<std::rc::Weak<std::cell::RefCell<JInternalFrame>>>,
    resizing: bool,
    saved_focus: Option<usize>,
    pub min_on_screen: Insets,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesktopAction {
    Ignored,
    Handled,
    FocusFrame,
    ReturnFocus(usize),
    Navigate { forward: bool },
}
impl DesktopKeyboard {
    /// The host supplies a focus owner only if it belongs to the selected frame.
    pub fn perform_action(
        &mut self,
        ui: &BasicDesktopPaneUI,
        d: &mut JDesktopPane,
        name: &str,
        focus_owner: Option<usize>,
        frame_focused: bool,
        minimum: Dimension,
    ) -> Result<DesktopAction, PropertyVeto> {
        use DesktopAction::*;
        use FrameCommand::*;
        if d.component.disabled {
            return Ok(Ignored);
        }
        let command = match name {
            "selectNextFrame" => Some(Next),
            "selectPreviousFrame" => Some(Previous),
            "close" => Some(Close),
            "maximize" => Some(Maximize),
            "minimize" => Some(Minimize),
            "restore" => Some(Restore),
            _ => None,
        };
        if let Some(command) = command {
            return Ok(if ui.perform(d, command)? {
                Handled
            } else {
                Ignored
            });
        }
        let same = self
            .source
            .as_ref()
            .and_then(|s| s.upgrade())
            .is_some_and(|f| {
                d.selected_frame()
                    .is_some_and(|current| Rc::ptr_eq(current, &f))
            });
        if name == "escape" {
            self.source = None;
            return Ok(self
                .saved_focus
                .take()
                .filter(|_| same)
                .map_or(Handled, ReturnFocus));
        }
        let Some(source) = d.selected_frame() else {
            return Ok(Ignored);
        };
        let mut f = source.borrow_mut();
        if matches!(name, "move" | "resize") {
            if name == "resize" && !f.is_resizable() {
                return Ok(Ignored);
            }
            self.source = Some(Rc::downgrade(source));
            self.resizing = name == "resize";
            self.saved_focus = focus_owner;
            return Ok(FocusFrame);
        }
        if matches!(name, "navigateNext" | "navigatePrevious") {
            return Ok(Navigate {
                forward: name == "navigateNext",
            });
        }
        if !same || !frame_focused || (self.resizing && !f.is_resizable()) {
            return Ok(Ignored);
        }
        let mut r = f.bounds;
        let (x, span, size, min, near, far) = match name {
            "left" | "right" | "shrinkLeft" | "shrinkRight" => (
                &mut r.x,
                &mut r.width,
                d.size.width,
                minimum.width,
                self.min_on_screen.left,
                self.min_on_screen.right,
            ),
            "up" | "down" | "shrinkUp" | "shrinkDown" => (
                &mut r.y,
                &mut r.height,
                d.size.height,
                minimum.height,
                self.min_on_screen.top,
                self.min_on_screen.bottom,
            ),
            _ => return Ok(Ignored),
        };
        let positive = matches!(name, "right" | "down" | "shrinkRight" | "shrinkDown");
        if name.starts_with("shrink") {
            if !self.resizing {
                return Ok(Ignored);
            }
            let inset = if matches!(name, "shrinkLeft" | "shrinkDown") {
                near
            } else {
                far
            };
            let limit = if positive {
                size - inset - *x
            } else {
                *x + *span - inset
            };
            let delta = 10.min(*span - min).min(limit);
            *span -= delta;
            if positive {
                *x += delta
            }
        } else if self.resizing {
            *span += 10;
            if !positive {
                *x -= 10
            }
        } else if positive {
            *x = (*x + 10).min(size - near)
        } else {
            *x = (*x - 10).max(far - *span)
        }
        f.bounds = r;
        f.component.bounds = r;
        f.component.revalidate();
        d.component.repaint();
        Ok(Handled)
    }
}
