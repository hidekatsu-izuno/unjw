use crate::defaults::{UIDefaults, Value};
pub struct BasicLookAndFeel;
impl BasicLookAndFeel {
    pub fn init_class_defaults(d: &mut UIDefaults) {
        for name in [
            "Button",
            "CheckBox",
            "CheckBoxMenuItem",
            "ColorChooser",
            "ComboBox",
            "DesktopIcon",
            "DesktopPane",
            "EditorPane",
            "FileChooser",
            "FormattedTextField",
            "InternalFrame",
            "Label",
            "List",
            "Menu",
            "MenuBar",
            "MenuItem",
            "OptionPane",
            "Panel",
            "PasswordField",
            "PopupMenu",
            "PopupMenuSeparator",
            "ProgressBar",
            "RadioButton",
            "RadioButtonMenuItem",
            "RootPane",
            "ScrollBar",
            "ScrollPane",
            "Separator",
            "Slider",
            "Spinner",
            "SplitPane",
            "TabbedPane",
            "Table",
            "TableHeader",
            "TextArea",
            "TextField",
            "TextPane",
            "ToggleButton",
            "ToolBar",
            "ToolBarSeparator",
            "ToolTip",
            "Tree",
            "Viewport",
        ] {
            d.put(
                &format!("{name}UI"),
                Some(Value::Text(format!("javax.swing.plaf.basic.Basic{name}UI"))),
            );
        }
    }
    pub fn init_system_color_defaults(d: &mut UIDefaults) {
        for (key, rgb) in [
            ("desktop", 0x005c5c),
            ("activeCaption", 0x000080),
            ("activeCaptionText", 0xffffff),
            ("activeCaptionBorder", 0xc0c0c0),
            ("inactiveCaption", 0x808080),
            ("inactiveCaptionText", 0xc0c0c0),
            ("inactiveCaptionBorder", 0xc0c0c0),
            ("window", 0xffffff),
            ("windowBorder", 0),
            ("windowText", 0),
            ("menu", 0xc0c0c0),
            ("menuText", 0),
            ("text", 0xc0c0c0),
            ("textText", 0),
            ("textHighlight", 0x80),
            ("textHighlightText", 0xffffff),
            ("textInactiveText", 0x808080),
            ("control", 0xc0c0c0),
            ("controlText", 0),
            ("controlHighlight", 0xc0c0c0),
            ("controlLtHighlight", 0xffffff),
            ("controlShadow", 0x808080),
            ("controlDkShadow", 0),
            ("scrollbar", 0xe0e0e0),
            ("info", 0xffffe1),
            ("infoText", 0),
        ] {
            d.put(key, Some(Value::Color(0xff000000 | rgb)));
        }
    }
    pub fn init_component_defaults(d: &mut UIDefaults) {
        crate::internal::install_keys(d, include_str!("../../../resources/basic-keys.tsv"));
        d.put(
            "Button.defaultButtonFollowsFocus",
            Some(Value::Boolean(false)),
        );
        for (group, names) in [
            (
                "control",
                &[
                    "Button",
                    "CheckBox",
                    "ComboBox",
                    "Label",
                    "Panel",
                    "RadioButton",
                    "ToggleButton",
                    "ToolBar",
                    "TabbedPane",
                    "TableHeader",
                    "OptionPane",
                    "ColorChooser",
                    "ProgressBar",
                    "Slider",
                    "Spinner",
                    "SplitPane",
                    "ScrollPane",
                    "Viewport",
                ][..],
            ),
            (
                "menu",
                &[
                    "Menu",
                    "MenuItem",
                    "PopupMenu",
                    "MenuBar",
                    "RadioButtonMenuItem",
                    "CheckBoxMenuItem",
                ],
            ),
            (
                "window",
                &[
                    "List",
                    "Table",
                    "Tree",
                    "TextArea",
                    "EditorPane",
                    "TextPane",
                    "TextField",
                    "PasswordField",
                    "FormattedTextField",
                ],
            ),
            ("info", &["ToolTip"]),
        ] {
            for name in names {
                for (suffix, key) in [
                    ("background", group),
                    ("foreground", &format!("{group}Text")),
                    ("selectionForeground", "textHighlightText"),
                    ("selectionBackground", "textHighlight"),
                ] {
                    let k = format!("{name}.{suffix}");
                    if d.get(&k).is_none() {
                        let value = d.get(key);
                        d.put(&k, value);
                    }
                }
                d.put(
                    &format!("{name}.font"),
                    Some(Value::Font {
                        family: if *name == "PasswordField" {
                            "Monospaced"
                        } else {
                            "Dialog"
                        }
                        .into(),
                        style: 0,
                        size: 12,
                    }),
                );
            }
        }
        d.put("Tree.hash", Some(Value::Color(0xff808080)));
        d.put("Tree.paintLines", Some(Value::Boolean(true)));
        d.put("Tree.lineTypeDashed", Some(Value::Boolean(false)));
        for (key, n) in [
            ("ScrollBar.width", 16),
            ("SplitPane.dividerSize", 7),
            ("Tree.leftChildIndent", 7),
            ("Tree.rightChildIndent", 13),
            ("Tree.rowHeight", 16),
            ("InternalFrame.titlePaneHeight", 18),
            ("ProgressBar.repaintInterval", 50),
            ("ProgressBar.cycleTime", 3000),
        ] {
            d.put(key, Some(Value::Integer(n)));
        }
    }
    pub fn defaults() -> UIDefaults {
        let mut d = UIDefaults::default();
        Self::init_class_defaults(&mut d);
        Self::init_system_color_defaults(&mut d);
        Self::init_component_defaults(&mut d);
        d
    }
}
