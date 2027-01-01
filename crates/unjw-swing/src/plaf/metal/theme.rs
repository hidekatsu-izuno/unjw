use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontRole {
    Control,
    System,
    User,
    Menu,
    WindowTitle,
    Subtext,
}
pub struct MetalFontDesktopProperty {
    pub role: FontRole,
    pub bold_metal: bool,
}
impl MetalFontDesktopProperty {
    pub fn value(&self, desktop: Option<Value>) -> Value {
        use FontRole::*;
        let bold =
            self.role == WindowTitle || self.bold_metal && matches!(self.role, Control | Menu);
        let (mut size, mut style) = (if self.role == Subtext { 10 } else { 12 }, i32::from(bold));
        let mut family = "Dialog".to_string();
        match desktop {
            Some(Value::Integer(n)) => size = n,
            Some(Value::Font {
                family: f,
                size: n,
                style: s,
            }) => {
                family = f;
                size = n;
                style = s
            }
            _ => {}
        }
        Value::Font {
            family,
            size,
            style,
        }
    }
}
pub struct DefaultMetalTheme;
pub struct OceanTheme;
pub struct MetalHighContrastTheme;
impl From<DefaultMetalTheme> for MetalTheme {
    fn from(_: DefaultMetalTheme) -> Self {
        DEFAULT_METAL_THEME
    }
}
impl From<OceanTheme> for MetalTheme {
    fn from(_: OceanTheme) -> Self {
        OCEAN_THEME
    }
}
impl From<MetalHighContrastTheme> for MetalTheme {
    fn from(_: MetalHighContrastTheme) -> Self {
        HIGH_CONTRAST_THEME
    }
}
impl MetalTheme {
    pub fn control_disabled(self) -> u32 {
        if self == OCEAN_THEME {
            0xff999999
        } else {
            self.secondary[1]
        }
    }
    pub fn focus_color(self) -> u32 {
        if self == HIGH_CONTRAST_THEME {
            self.black
        } else {
            self.primary[1]
        }
    }
    pub fn desktop_color(self) -> u32 {
        if self == OCEAN_THEME {
            self.white
        } else {
            self.primary[1]
        }
    }
    pub fn menu_selected_foreground(self) -> u32 {
        if self == HIGH_CONTRAST_THEME {
            self.white
        } else {
            self.black
        }
    }
    pub fn text_highlight(self) -> u32 {
        if self == HIGH_CONTRAST_THEME {
            self.black
        } else {
            self.primary[2]
        }
    }
    pub fn install_component_defaults(self, d: &mut UIDefaults) {
        d.put("Tree.hash", Some(Value::Color(self.primary[2])));
        d.put("Tree.rowHeight", Some(Value::Integer(0)));
        d.put("Tree.line", Some(Value::Color(self.primary[2])));
        use FontRole::*;
        let contrast = self == HIGH_CONTRAST_THEME;
        let selected = self.menu_selected_foreground();
        for (key, color) in [
            ("desktop", self.desktop_color()),
            ("textInactiveText", self.control_disabled()),
            ("textHighlight", self.text_highlight()),
            ("textHighlightText", selected),
            (
                "controlHighlight",
                if contrast {
                    self.secondary[1]
                } else {
                    self.white
                },
            ),
            ("Separator.background", self.white),
            ("inactiveCaptionText", self.black),
        ] {
            d.put(key, Some(Value::Color(color)));
        }
        for (role, components) in [
            (
                Control,
                &[
                    "Button",
                    "CheckBox",
                    "ColorChooser",
                    "ComboBox",
                    "Label",
                    "List",
                    "OptionPane",
                    "Panel",
                    "ProgressBar",
                    "RadioButton",
                    "ScrollPane",
                    "Slider",
                    "Spinner",
                    "TabbedPane",
                    "TableHeader",
                    "ToggleButton",
                    "ToolBar",
                ][..],
            ),
            (System, &["ToolTip", "Tree"]),
            (
                User,
                &[
                    "EditorPane",
                    "FormattedTextField",
                    "PasswordField",
                    "Table",
                    "TextArea",
                    "TextField",
                    "TextPane",
                ],
            ),
            (
                Menu,
                &[
                    "Menu",
                    "MenuItem",
                    "CheckBoxMenuItem",
                    "RadioButtonMenuItem",
                    "MenuBar",
                    "PopupMenu",
                ],
            ),
        ] {
            let font = MetalFontDesktopProperty {
                role,
                bold_metal: true,
            }
            .value(None);
            for name in components {
                d.put(&format!("{name}.font"), Some(font.clone()));
                d.put(
                    &format!("{name}.disabledText"),
                    Some(Value::Color(self.control_disabled())),
                );
                if role == Menu {
                    for (key, color) in [
                        ("selectionBackground", self.focus_color()),
                        ("selectionForeground", selected),
                        ("disabledForeground", self.control_disabled()),
                        ("acceleratorForeground", self.primary[0]),
                        ("acceleratorSelectionForeground", selected),
                    ] {
                        d.put(&format!("{name}.{key}"), Some(Value::Color(color)));
                    }
                } else if role == Control {
                    d.put(
                        &format!("{name}.focus"),
                        Some(Value::Color(self.focus_color())),
                    );
                    d.put(
                        &format!("{name}.select"),
                        Some(Value::Color(self.primary[2])),
                    );
                }
            }
        }
        for (key, role) in [
            ("InternalFrame.titleFont", WindowTitle),
            ("ToolTip.fontAccelerator", Subtext),
            ("MenuItem.acceleratorFont", Subtext),
        ] {
            d.put(
                key,
                Some(
                    MetalFontDesktopProperty {
                        role,
                        bold_metal: true,
                    }
                    .value(None),
                ),
            );
        }
        if self == OCEAN_THEME {
            for (key, rgb) in [
                ("Button.toolBarBorderBackground", 0x999999),
                ("Button.disabledToolBarBorderBackground", 0xcccccc),
                ("Slider.altTrackColor", 0xd2e2ef),
                ("Tree.selectionBorderColor", 0x6382bf),
                ("Tree.dropLineColor", 0x6382bf),
                ("Table.dropLineColor", 0x6382bf),
                ("List.dropLineColor", 0x6382bf),
                ("Table.dropLineShortColor", 0x333333),
            ] {
                d.put(key, Some(Value::Color(0xff000000 | rgb)));
            }
        }
    }
}
