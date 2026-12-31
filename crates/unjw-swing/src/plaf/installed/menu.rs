use super::*;
use crate::{
    action::KeyStroke,
    graphics::Icon,
    internal::MenuItemLayoutHelper,
    menu::{JMenuItem, JPopupMenu, MenuElement, MenuItemKind},
};
use basic::BasicMenuItemUI;
impl InstalledUI {
    fn menu_row<'a>(
        &self,
        metrics: &'a dyn FontMetrics,
        accelerator_text: &'a dyn Fn(&KeyStroke) -> String,
        item: &JMenuItem,
        submenu: bool,
    ) -> BasicMenuItemUI<'a> {
        let (selection_background, selection_foreground, disabled_foreground, check, arrow, gap) =
            match self {
                Self::Metal(t) => (t.primary[2], t.black, t.secondary[1], 10, 4, 4),
                Self::Nimbus(p) => {
                    let mut d = p.defaults.borrow_mut();
                    (
                        d.get_color("nimbusSelectionBackground")
                            .unwrap_or(0xff39698a),
                        0xffffffff,
                        d.get_color("nimbusDisabledText").unwrap_or(0xff8e8f91),
                        9,
                        9,
                        5,
                    )
                }
            };
        BasicMenuItemUI {
            metrics,
            accelerator_text,
            selection_background,
            selection_foreground,
            disabled_foreground,
            gap,
            check_width: if item.kind == MenuItemKind::Plain {
                0
            } else {
                check
            },
            arrow_width: if submenu { arrow } else { 0 },
        }
    }
    pub fn menu_columns(
        &self,
        popup: &JPopupMenu,
        metrics: &dyn FontMetrics,
        accelerator: &dyn Fn(&KeyStroke) -> String,
    ) -> MenuItemLayoutHelper {
        let mut columns = MenuItemLayoutHelper::default();
        for child in popup.sub_elements() {
            if child.showing()
                && let Some(item) = child.menu_item()
            {
                let ui = self.menu_row(metrics, accelerator, item, child.submenu().is_some());
                columns.include(ui.measure(item));
            }
        }
        columns
    }
    pub fn paint_menu_row(
        &self,
        g: &mut dyn Graphics,
        element: &dyn MenuElement,
        columns: MenuItemLayoutHelper,
        metrics: &dyn FontMetrics,
        accelerator: &dyn Fn(&KeyStroke) -> String,
        top_level: bool,
    ) {
        use SynthConstants as S;
        let Some(item) = element.menu_item() else {
            return;
        };
        let menu = element.submenu().is_some();
        let submenu = menu && !top_level;
        let ui = self.menu_row(metrics, accelerator, item, submenu);
        let label = &item.button.label;
        let c = &label.component;
        let rtl = c.right_to_left;
        let state = item.button.model.borrow().state();
        let active = state.armed || (menu && state.selected);
        let size = item.size();
        let bounds = Rectangle::new(0, 0, size.width, size.height);
        let mut fg = if !state.enabled {
            ui.disabled_foreground
        } else if active {
            ui.selection_foreground
        } else {
            c.foreground.unwrap_or(0xff000000)
        };
        let mut insets = c.insets();
        let prefix = if top_level {
            "MenuBar:Menu"
        } else if menu {
            "Menu"
        } else {
            match item.kind {
                MenuItemKind::Plain => "MenuItem",
                MenuItemKind::Check => "CheckBoxMenuItem",
                MenuItemKind::Radio => "RadioButtonMenuItem",
            }
        };
        let mut synth = if state.enabled {
            S::ENABLED
        } else {
            S::DISABLED
        };
        if state.enabled && active && !menu {
            synth |= S::MOUSE_OVER
        }
        if state.selected || (menu && active) {
            synth |= S::SELECTED
        }
        let flags = State {
            synth,
            ..Default::default()
        };
        if c.opaque
            && let Some(bg) = c.background
        {
            g.fill(bg, bounds)
        }
        match self {
            Self::Metal(t) => {
                if active {
                    g.fill(ui.selection_background, bounds)
                }
                if state.enabled && !active {
                    fg = c.foreground.unwrap_or(t.black)
                }
            }
            Self::Nimbus(p) => {
                let style = NimbusStyle::for_component(prefix, c, &mut p.defaults.borrow_mut());
                let mask = style.extended_state(c, &flags);
                if let Some(Value::Color(color)) = style.get(mask, "textForeground") {
                    fg = *color
                }
                if c.border.is_none()
                    && let Some(Value::Insets(i)) = style.get(mask, "contentMargins")
                {
                    insets = *i
                }
                p.paint_region(c, prefix, "backgroundPainter", &flags, g, bounds);
            }
        }
        let r = insets.interior(bounds);
        let [check, icon, text, acc, arrow] = columns.layout(r, ui.gap, label.icon_text_gap, rtl);
        let center = r.y + r.height / 2;
        let marker = if submenu {
            Some((MetalIconFactory::MenuArrow, arrow, "arrowIconPainter"))
        } else {
            match item.kind {
                MenuItemKind::Plain => None,
                MenuItemKind::Check => Some((
                    MetalIconFactory::CheckBoxMenuItem,
                    check,
                    "checkIconPainter",
                )),
                MenuItemKind::Radio => Some((
                    MetalIconFactory::RadioButtonMenuItem,
                    check,
                    "checkIconPainter",
                )),
            }
        };
        if let Some((kind, slot, property)) = marker {
            match self {
                Self::Metal(t) => {
                    let icon = kind.icon(*t, state, rtl);
                    icon.paint_icon(
                        None,
                        g,
                        slot.x + (slot.width - icon.icon_width()) / 2,
                        center - icon.icon_height() / 2,
                    )
                }
                Self::Nimbus(p) => {
                    p.paint_region(
                        c,
                        prefix,
                        property,
                        &flags,
                        g,
                        Rectangle::new(slot.x + (slot.width - 9) / 2, center - 5, 9, 10),
                    );
                }
            }
        }
        ui.paint_content(g, item, fg, icon, text, acc, center)
    }
}
