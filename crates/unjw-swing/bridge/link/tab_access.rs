//! The accessible page follows the tab record across model edits.
use super::*;
use unjw_swing::api::{
    accessible::{BASE_CONTEXT, CONTEXT_GET},
    jlist,
    tabbed::*,
};
use unjw_swing::choice::tabs::Field;
const EMPTY: BlockType = BlockType::Empty;
const CTX: &str = "javax/accessibility/AccessibleContext";
const AC: &str = "javax/accessibility/Accessible";
const AWT: &str = "java/awt/Component";
const INT: &str = "java/lang/Integer";
const ROLE: &str = "javax/accessibility/AccessibleRole";
const STATUS: &str = "javax/accessibility/AccessibleState";
const STATES: &str = "javax/accessibility/AccessibleStateSet";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let pane = l.signature(d)?.params.len() as u32 + 1;
    let tmp = pane + 1;
    let pos = tmp + 1;
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, MODEL | AC))?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! constant {
        ($ty:expr,$key:expr) => {{
            let id = l.classes.load($ty)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $ty.into(),
                        name: $key.into(),
                        descriptor: format!("L{};", $ty),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(index)]);
        }};
    }
    macro_rules! read {
        ($owner:expr,$key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, $owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! base {
        ($ty:expr,$desc:expr) => {{
            let id = l.classes.load($ty)?;
            if let Some(init) = l.construct(class, &method($ty, "<init>", $desc), id, class)? {
                c.push(LocalGet(0));
                if $ty == BASE_CONTEXT {
                    c.push(LocalGet(1));
                }
                c.push(Call(init));
            }
        }};
    }
    if m.class == ACCESS {
        if k != "<init>" {
            read!(BASE_CONTEXT, "component", "Ljavax/swing/JComponent;");
            c.push(LocalSet(pane));
        }
        match k {
            "<init>" => {
                base!(BASE_CONTEXT, "(Ljavax/swing/JComponent;)V");
                c.extend([
                    LocalGet(1),
                    call!(PANE, "getModel", READ_MODEL),
                    LocalGet(0),
                    call!(MODEL, "addChangeListener", LISTEN),
                ]);
            }
            "stateChanged" => c.extend([
                LocalGet(0),
                lit!("AccessibleSelection"),
                RefNull(NULL_REF),
                LocalGet(1),
                call!(
                    "javax/swing/event/ChangeEvent",
                    "getSource",
                    "()Ljava/lang/Object;"
                ),
                call!(
                    CTX,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]),
            "getAccessibleName" => {
                read!(CTX, "accessibleName", "Ljava/lang/String;");
                c.extend([
                    LocalTee(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(tmp),
                    Return,
                    End,
                    LocalGet(pane),
                    lit!("AccessibleName"),
                    call!(
                        PANE,
                        "getClientProperty",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    LocalTee(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(tmp),
                    Return,
                    End,
                    LocalGet(pane),
                    LocalGet(pane),
                    call!(PANE, "getSelectedIndex", "()I"),
                    call!(PANE, "accessiblePageAt", PAGE_GET),
                    LocalTee(tmp),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(0),
                    Call(l.special_call(class, &method(BASE_CONTEXT, k, d), false)?.0),
                    Else,
                    LocalGet(tmp),
                    call!(PAGE, k, d),
                    End,
                ]);
            }
            "getAccessibleChildrenCount" => {
                c.extend([LocalGet(pane), call!(PANE, "getTabCount", "()I")])
            }
            "getAccessibleChild" => c.extend([
                LocalGet(pane),
                LocalGet(1),
                call!(PANE, "accessiblePageAt", PAGE_GET),
            ]),
            "getAccessibleSelection" if d.starts_with("()") => c.push(LocalGet(0)),
            "getAccessibleSelection" => c.extend([
                LocalGet(pane),
                LocalGet(pane),
                call!(PANE, "getSelectedIndex", "()I"),
                call!(PANE, "accessiblePageAt", PAGE_GET),
            ]),
            "getAccessibleSelectionCount" => c.push(I32Const(1)),
            "isAccessibleChildSelected" => c.extend([
                LocalGet(1),
                LocalGet(pane),
                call!(PANE, "getSelectedIndex", "()I"),
                I32Eq,
            ]),
            "addAccessibleSelection" => c.extend([
                LocalGet(pane),
                LocalGet(1),
                call!(PANE, "setSelectedIndex", "(I)V"),
            ]),
            "clearAccessibleSelection"
            | "selectAllAccessibleSelection"
            | "removeAccessibleSelection" => {}
            "getAccessibleAt" => {
                c.extend([LocalGet(pane), LocalGet(pane)]);
                for key in ["x", "y"] {
                    let point = "java/awt/Point";
                    field(
                        l.classes.load(point)?,
                        read_slot(l, class, m, point, key, "I")?,
                        1,
                        &mut c,
                    );
                }
                c.extend([
                    call!(PANE, "indexAtLocation", "(II)I"),
                    LocalTee(pos),
                    I32Const(-1),
                    I32Eq,
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(pane),
                    call!(PANE, "getSelectedIndex", "()I"),
                    Else,
                    LocalGet(pos),
                    End,
                    call!(PANE, "accessiblePageAt", PAGE_GET),
                ]);
            }
            _ => unreachable!(),
        }
    } else {
        let objects = l.classes.load(STATE)?;
        macro_rules! record {
            () => {{
                read!(PAGE, "record", STATE);
                c.push(cast(objects));
            }};
        }
        macro_rules! value {
            ($f:expr) => {{
                record!();
                c.extend([I32Const($f as i32), ArrayGet(objects)]);
            }};
        }
        macro_rules! index {
            () => {{
                value!(Field::Component);
                c.extend([
                    LocalTee(tmp),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                ]);
                value!(Field::TabComponent);
                c.extend([
                    LocalTee(tmp),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(pane),
                    LocalGet(tmp),
                    call!(PANE, "indexOfComponent", "(Ljava/awt/Component;)I"),
                    Else,
                    LocalGet(pane),
                    LocalGet(tmp),
                    call!(PANE, "indexOfTabComponent", "(Ljava/awt/Component;)I"),
                    End,
                    Else,
                    LocalGet(pane),
                    LocalGet(tmp),
                    call!(PANE, "indexOfComponent", "(Ljava/awt/Component;)I"),
                    End,
                    LocalSet(pos),
                ]);
            }};
        }
        if k != "<init>" {
            read!(PAGE, "pane", OWNER);
            c.push(LocalSet(pane));
        }
        match k {
            "<init>" => {
                base!(CTX, "()V");
                for (key, ty, i) in [("pane", OWNER, 1), ("record", STATE, 2)] {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(i),
                        store(class, slot(l, class, m, PAGE, key, ty)?),
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(
                        CTX,
                        "setAccessibleParent",
                        "(Ljavax/accessibility/Accessible;)V"
                    ),
                ]);
            }
            "getAccessibleContext" | "getAccessibleComponent" | "getAccessibleValue" => {
                c.push(LocalGet(0))
            }
            "getAccessibleRole" => constant!(ROLE, "PAGE_TAB"),
            "getAccessibleName" | "getAccessibleDescription" => {
                let name = k == "getAccessibleName";
                read!(
                    CTX,
                    if name {
                        "accessibleName"
                    } else {
                        "accessibleDescription"
                    },
                    "Ljava/lang/String;"
                );
                c.extend([LocalTee(tmp), RefIsNull, If(BlockType::Result(PAYLOAD))]);
                value!(if name {
                    Field::Title
                } else {
                    Field::ToolTipText
                });
                c.extend([Else, LocalGet(tmp), End]);
            }
            "getAccessibleIndexInParent" => {
                index!();
                c.push(LocalGet(pos));
            }
            "getAccessibleChildrenCount" | "getAccessibleChild" | "getAccessibleAt" => {
                value!(Field::Component);
                c.push(LocalTee(tmp));
                let ac = l.classes.load(AC)?;
                l.type_test(ac, &mut c);
                if k != "getAccessibleChildrenCount" {
                    c.extend([
                        If(BlockType::Result(PAYLOAD)),
                        LocalGet(tmp),
                        Else,
                        RefNull(NULL_REF),
                        End,
                    ]);
                }
            }
            "getAccessibleStateSet" => {
                index!();
                c.extend([
                    LocalGet(pane),
                    call!(PANE, "getAccessibleContext", CONTEXT_GET),
                    call!(CTX, k, jlist::STATES),
                    LocalTee(tmp),
                ]);
                constant!(STATUS, "SELECTABLE");
                c.extend([
                    call!(STATES, "add", "(Ljavax/accessibility/AccessibleState;)Z"),
                    Drop,
                    LocalGet(pos),
                    LocalGet(pane),
                    call!(PANE, "getSelectedIndex", "()I"),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(tmp),
                ]);
                constant!(STATUS, "SELECTED");
                c.extend([
                    call!(STATES, "add", "(Ljavax/accessibility/AccessibleState;)Z"),
                    Drop,
                    End,
                    LocalGet(tmp),
                ]);
            }
            "getMinimumAccessibleValue"
            | "getMaximumAccessibleValue"
            | "getCurrentAccessibleValue" => {
                if k == "getCurrentAccessibleValue" {
                    index!();
                    c.extend([
                        LocalGet(pos),
                        LocalGet(pane),
                        call!(PANE, "getSelectedIndex", "()I"),
                        I32Eq,
                    ]);
                } else {
                    c.push(I32Const(i32::from(k == "getMaximumAccessibleValue")));
                }
                c.push(Call(l.call(
                    class,
                    &method(INT, "valueOf", "(I)Ljava/lang/Integer;"),
                    false,
                )?));
            }
            "setCurrentAccessibleValue" => {
                index!();
                c.extend([
                    LocalGet(pane),
                    LocalGet(pos),
                    LocalGet(pane),
                    call!(PANE, "getSelectedIndex", "()I"),
                    LocalGet(1),
                    call!("java/lang/Number", "intValue", "()I"),
                    RefFunc(
                        l.virtual_call(class, &method(PANE, "setSelectedIndex", "(I)V"), false)?
                            .0,
                    ),
                    Call(l.import(Import::SwingTabValue)),
                ]);
            }
            "getBackground" | "getForeground" | "setBackground" | "setForeground" => {
                let f = if k.ends_with("Background") {
                    Field::Background
                } else {
                    Field::Foreground
                };
                if k.starts_with("set") {
                    record!();
                    c.extend([I32Const(f as i32), LocalGet(1), ArraySet(objects)]);
                } else {
                    value!(f);
                    c.extend([
                        LocalTee(tmp),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        LocalGet(pane),
                        call!(PANE, k, d),
                        Else,
                        LocalGet(tmp),
                        End,
                    ]);
                }
            }
            "isEnabled" | "setEnabled" => {
                let ints = l.classes.load("[I")?;
                value!(8);
                c.extend([cast(ints), I32Const(0)]);
                if k == "setEnabled" {
                    c.extend([LocalGet(1), ArraySet(ints)]);
                } else {
                    c.push(ArrayGet(ints));
                }
            }
            "getBounds" => {
                index!();
                c.extend([
                    LocalGet(pane),
                    LocalGet(pos),
                    call!(PANE, "getBoundsAt", "(I)Ljava/awt/Rectangle;"),
                ]);
            }
            "getSize" | "getLocation" | "contains" => {
                c.extend([
                    LocalGet(0),
                    call!(PAGE, "getBounds", "()Ljava/awt/Rectangle;"),
                    LocalTee(tmp),
                    RefIsNull,
                    If(EMPTY),
                ]);
                c.push(if k == "contains" {
                    I32Const(0)
                } else {
                    RefNull(NULL_REF)
                });
                c.extend([Return, End, LocalGet(tmp)]);
                if k == "contains" {
                    c.push(LocalGet(1));
                }
                c.push(call!("java/awt/Rectangle", k, d));
            }
            "getLocationOnScreen" => {
                c.extend([
                    LocalGet(pane),
                    call!(AWT, "isShowing", "()Z"),
                    I32Eqz,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(pane),
                    call!(AWT, k, d),
                    LocalSet(tmp),
                    LocalGet(0),
                    call!(PAGE, "getLocation", d),
                    LocalTee(pane),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(pane),
                ]);
                for key in ["x", "y"] {
                    let point = "java/awt/Point";
                    field(
                        l.classes.load(point)?,
                        read_slot(l, class, m, point, key, "I")?,
                        tmp,
                        &mut c,
                    );
                }
                c.extend([
                    call!("java/awt/Point", "translate", "(II)V"),
                    LocalGet(pane),
                ]);
            }
            "setLocation"
            | "setSize"
            | "setBounds"
            | "requestFocus"
            | "addFocusListener"
            | "removeFocusListener" => {}
            "isFocusTraversable" => c.push(I32Const(0)),
            "getCursor" | "setCursor" | "getFont" | "setFont" | "getFontMetrics" | "isVisible"
            | "setVisible" | "isShowing" | "getLocale" => {
                c.push(LocalGet(pane));
                if pane == 2 {
                    c.push(LocalGet(1));
                }
                c.push(call!(AWT, k, d));
            }
            _ => unreachable!(),
        }
    }
    c.push(End);
    Ok(Body::new(vec![PAYLOAD, PAYLOAD, ValType::I32], c))
}
