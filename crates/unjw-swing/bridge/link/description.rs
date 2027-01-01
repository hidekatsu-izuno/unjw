//! Compose each subclass's diagnostics after its immediate superclass.
use super::*;
const STR: &str = "java/lang/String";
const ICON: &str = "Ljavax/swing/Icon;";
const INSETS: &str = "Ljava/awt/Insets;";
const TEXT: &str = "Ljava/lang/String;";
const ALIGN: &[(i32, &str)] = &[
    (0, "CENTER"),
    (1, "TOP"),
    (2, "LEFT"),
    (3, "BOTTOM"),
    (4, "RIGHT"),
    (10, "LEADING"),
    (11, "TRAILING"),
];
const AXIS: &[(i32, &str)] = &[(0, "HORIZONTAL"), (1, "VERTICAL")];
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let key = n.strip_prefix("javax/swing/").context("Swing component")?;
    let base = match key {
        "JButton" | "JMenuItem" | "JToggleButton" => "javax/swing/AbstractButton",
        "JCheckBox" | "JRadioButton" => "javax/swing/JToggleButton",
        "JMenu" | "JRadioButtonMenuItem" | "JCheckBoxMenuItem" => "javax/swing/JMenuItem",
        _ => "javax/swing/JComponent",
    };
    let mut c = vec![];
    nonnull(0, l, &mut c);
    c.extend([
        LocalGet(0),
        Call(
            l.special_call(
                class,
                &method(base, "paramString", "()Ljava/lang/String;"),
                false,
            )?
            .0,
        ),
    ]);
    let concat = Call(
        l.virtual_call(
            class,
            &method(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            false,
        )?
        .0,
    );
    let result = BlockType::Result(PAYLOAD);
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! prefix {
        ($name:expr) => {
            c.extend([lit!(format!(",{}=", $name)), concat.clone()])
        };
    }
    macro_rules! getter {
        ($k:expr,$ty:expr) => {
            c.extend([
                LocalGet(0),
                Call(
                    l.virtual_call(class, &method(n, $k, &format!("(){}", $ty)), false)?
                        .0,
                ),
            ])
        };
    }
    macro_rules! read {
        ($k:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $k, $ty)?, 0, &mut c)
        };
    }
    macro_rules! finish {
        ($ty:expr) => {{
            let ty = match $ty {
                "Z" | "I" => $ty,
                _ => {
                    c.extend([
                        LocalTee(1),
                        RefIsNull,
                        LocalGet(1),
                        LocalGet(0),
                        RefEq,
                        I32Or,
                        If(result),
                        lit!(""),
                        Else,
                        LocalGet(1),
                    ]);
                    "Ljava/lang/Object;"
                }
            };
            c.push(Call(l.call(
                class,
                &method(STR, "valueOf", &format!("({ty})Ljava/lang/String;")),
                false,
            )?));
            if ty == "Ljava/lang/Object;" {
                c.push(End);
            }
            c.push(concat.clone());
        }};
    }
    macro_rules! prop {
        ($name:expr,$k:expr,$ty:expr) => {{
            prefix!($name);
            getter!($k, $ty);
            finish!($ty);
        }};
    }
    macro_rules! stored {
        ($name:expr,$k:expr,$ty:expr) => {{
            prefix!($name);
            read!($k, $ty);
            finish!($ty);
        }};
    }
    macro_rules! choice {
        ($name:expr,$k:expr,$items:expr) => {{
            prefix!($name);
            getter!($k, "I");
            c.push(LocalSet(2));
            for &(v, s) in $items {
                c.extend([LocalGet(2), I32Const(v), I32Eq, If(result), lit!(s), Else]);
            }
            c.push(lit!(""));
            for _ in $items {
                c.push(End);
            }
            c.push(concat.clone());
        }};
    }
    match key {
        "JScrollPane" => {
            const VIEW: &str = "Ljavax/swing/JViewport;";
            const SCROLL: &str = "Ljavax/swing/JScrollBar;";
            const PART: &str = "Ljava/awt/Component;";
            prop!("columnHeader", "getColumnHeader", VIEW);
            prop!("horizontalScrollBar", "getHorizontalScrollBar", SCROLL);
            choice!(
                "horizontalScrollBarPolicy",
                "getHorizontalScrollBarPolicy",
                &[
                    (30, "HORIZONTAL_SCROLLBAR_AS_NEEDED"),
                    (31, "HORIZONTAL_SCROLLBAR_NEVER"),
                    (32, "HORIZONTAL_SCROLLBAR_ALWAYS")
                ]
            );
            stored!("lowerLeft", "lowerLeft", PART);
            stored!("lowerRight", "lowerRight", PART);
            prop!("rowHeader", "getRowHeader", VIEW);
            stored!("upperLeft", "upperLeft", PART);
            stored!("upperRight", "upperRight", PART);
            prop!("verticalScrollBar", "getVerticalScrollBar", SCROLL);
            choice!(
                "verticalScrollBarPolicy",
                "getVerticalScrollBarPolicy",
                &[
                    (20, "VERTICAL_SCROLLBAR_AS_NEEDED"),
                    (21, "VERTICAL_SCROLLBAR_NEVER"),
                    (22, "VERTICAL_SCROLLBAR_ALWAYS")
                ]
            );
            prop!("viewport", "getViewport", VIEW);
            prop!(
                "viewportBorder",
                "getViewportBorder",
                "Ljavax/swing/border/Border;"
            );
        }
        "AbstractButton" => {
            stored!("defaultIcon", "Icon", ICON);
            stored!("disabledIcon", "DisabledIcon", ICON);
            stored!("disabledSelectedIcon", "DisabledSelectedIcon", ICON);
            stored!("margin", "margin", INSETS);
            stored!("paintBorder", "BorderPainted", "Z");
            stored!("paintFocus", "FocusPainted", "Z");
            stored!("pressedIcon", "PressedIcon", ICON);
            stored!("rolloverEnabled", "RolloverEnabled", "Z");
            stored!("rolloverIcon", "RolloverIcon", ICON);
            stored!("rolloverSelectedIcon", "RolloverSelectedIcon", ICON);
            stored!("selectedIcon", "SelectedIcon", ICON);
            stored!("text", "Text", TEXT);
        }
        "JButton" => prop!("defaultCapable", "isDefaultCapable", "Z"),
        "JComboBox" => {
            prop!("isEditable", "isEditable", "Z");
            prop!("lightWeightPopupEnabled", "isLightWeightPopupEnabled", "Z");
            prop!("maximumRowCount", "getMaximumRowCount", "I");
            stored!(
                "selectedItemReminder",
                "selectedItemReminder",
                "Ljava/lang/Object;"
            );
        }
        "JLabel" => {
            stored!("defaultIcon", "Icon", ICON);
            stored!("disabledIcon", "DisabledIcon", ICON);
            choice!("horizontalAlignment", "getHorizontalAlignment", ALIGN);
            choice!("horizontalTextPosition", "getHorizontalTextPosition", ALIGN);
            stored!("iconTextGap", "IconTextGap", "I");
            prop!("labelFor", "getLabelFor", "Ljava/awt/Component;");
            stored!("text", "Text", TEXT);
            choice!("verticalAlignment", "getVerticalAlignment", ALIGN);
            choice!("verticalTextPosition", "getVerticalTextPosition", ALIGN);
        }
        "JLayeredPane" => prop!("optimizedDrawingPossible", "isOptimizedDrawingEnabled", "Z"),
        "JList" => {
            prop!("fixedCellHeight", "getFixedCellHeight", "I");
            prop!("fixedCellWidth", "getFixedCellWidth", "I");
            c.extend([lit!(",horizontalScrollIncrement=-1"), concat.clone()]);
            prop!(
                "selectionBackground",
                "getSelectionBackground",
                "Ljava/awt/Color;"
            );
            prop!(
                "selectionForeground",
                "getSelectionForeground",
                "Ljava/awt/Color;"
            );
            prop!("visibleRowCount", "getVisibleRowCount", "I");
            prop!("layoutOrientation", "getLayoutOrientation", "I");
        }
        "JMenuBar" | "JPopupMenu" => {
            if key == "JPopupMenu" {
                stored!("desiredLocationX", "desiredLocationX", "I");
                stored!("desiredLocationY", "desiredLocationY", "I");
                prop!("label", "getLabel", TEXT);
                prop!("lightWeightPopupEnabled", "isLightWeightPopupEnabled", "Z");
            }
            prop!("margin", "getMargin", INSETS);
            prop!("paintBorder", "isBorderPainted", "Z");
        }
        "JProgressBar" => {
            choice!("orientation", "getOrientation", AXIS);
            prop!("paintBorder", "isBorderPainted", "Z");
            prop!("paintString", "isStringPainted", "Z");
            stored!("progressString", "progressString", TEXT);
            prop!("indeterminateString", "isIndeterminate", "Z");
        }
        "JScrollBar" => {
            prop!("blockIncrement", "getBlockIncrement", "I");
            choice!("orientation", "getOrientation", AXIS);
            prop!("unitIncrement", "getUnitIncrement", "I");
        }
        "JSeparator" => choice!("orientation", "getOrientation", AXIS),
        "JSlider" => {
            prop!("isInverted", "getInverted", "Z");
            prop!("majorTickSpacing", "getMajorTickSpacing", "I");
            prop!("minorTickSpacing", "getMinorTickSpacing", "I");
            choice!("orientation", "getOrientation", AXIS);
            prop!("paintLabels", "getPaintLabels", "Z");
            prop!("paintTicks", "getPaintTicks", "Z");
            prop!("paintTrack", "getPaintTrack", "Z");
            prop!("snapToTicks", "getSnapToTicks", "Z");
            prop!("snapToValue", "getSnapToValue", "Z");
        }
        "JSplitPane" => {
            prop!("continuousLayout", "isContinuousLayout", "Z");
            prop!("dividerSize", "getDividerSize", "I");
            prop!("lastDividerLocation", "getLastDividerLocation", "I");
            prop!("oneTouchExpandable", "isOneTouchExpandable", "Z");
            choice!(
                "orientation",
                "getOrientation",
                &[(1, "HORIZONTAL_SPLIT"), (0, "VERTICAL_SPLIT")]
            );
        }
        "JTabbedPane" => {
            stored!("haveRegistered", "haveRegistered", "Z");
            choice!("tabPlacement", "getTabPlacement", ALIGN);
        }
        "JToolBar" => {
            prop!("floatable", "isFloatable", "Z");
            prop!("margin", "getMargin", INSETS);
            choice!("orientation", "getOrientation", AXIS);
            prop!("paintBorder", "isBorderPainted", "Z");
        }
        "JToolTip" => prop!("tipText", "getTipText", TEXT),
        _ => {}
    }
    c.push(End);
    Ok(Body::new(vec![PAYLOAD, ValType::I32], c))
}
