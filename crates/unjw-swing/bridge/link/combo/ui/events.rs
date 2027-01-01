//! Keep the combo box, editor and current-value renderer in sync.
use super::*;
const EVENT: &str = "java/beans/PropertyChangeEvent";
const FOCUS: &str = "java/awt/event/FocusEvent";
const DATA: &str = "javax/swing/event/ListDataEvent";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let n = m.class.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let basic = l.classes.load(BASIC)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, MODEL | EDITOR))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$t:expr) => {
            field(basic, read_slot(l, class, m, BASIC, $k, $t)?, 2, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$v:expr) => {
            c.extend([
                LocalGet(2),
                cast(basic),
                $v,
                store(basic, slot(l, class, m, BASIC, $k, "Z")?),
            ])
        };
    }
    macro_rules! when {
        ($s:expr) => {
            c.extend([
                Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1),
                LocalGet(4),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
            ])
        };
    }
    macro_rules! invoke {
        ($k:expr) => {
            c.extend([LocalGet(2), call!(BASIC, $k, "()V")])
        };
    }
    macro_rules! repaint {
        () => {
            c.extend([LocalGet(3), call!(BOX, "repaint", "()V")])
        };
    }
    macro_rules! dirty {
        () => {{
            put!("isMinimumSizeDirty", I32Const(1));
            c.extend([LocalGet(3), call!(BOX, "revalidate", "()V")]);
        }};
    }
    macro_rules! editor {
        () => {{
            get!("editor", spec::COMP);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                LocalGet(3),
                call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                LocalGet(3),
                call!(BOX, "getSelectedItem", GET),
                call!(
                    BOX,
                    "configureEditor",
                    "(Ljavax/swing/ComboBoxEditor;Ljava/lang/Object;)V"
                ),
                End,
            ]);
        }};
    }
    if key == "editablePropertyChanged" {
        c.push(End);
        return Ok(Body::new(vec![], c));
    }
    if n == spec::METAL_PROPERTY {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(spec::PROPERTY, key, spec::PROP), false)?
                    .0,
            ),
        ]);
        field(
            class,
            read_slot(l, class, m, n, "this$0", spec::METAL_TYPE)?,
            0,
            &mut c,
        );
        c.extend([
            LocalGet(1),
            call!(METAL, "applyMetalProperty", spec::PROP),
            End,
        ]);
        return Ok(Body::new(vec![], c));
    }
    let metal = n == METAL;
    if metal {
        c.push(LocalGet(0));
    } else {
        field(
            class,
            read_slot(l, class, m, n, "this$0", spec::BASIC_TYPE)?,
            0,
            &mut c,
        );
    }
    c.push(LocalSet(2));
    get!("comboBox", BOX_TYPE);
    c.extend([LocalTee(3), RefIsNull, If(EMPTY), Return, End]);
    match key {
        "propertyChange" | "applyMetalProperty" => {
            c.extend([
                LocalGet(1),
                call!(EVENT, "getPropertyName", READ_TEXT),
                LocalSet(4),
            ]);
            if metal {
                when!("editable");
                get!("arrowButton", spec::ARROW);
                c.extend([
                    LocalTee(5),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(5),
                    LocalGet(3),
                    call!(BOX, "isEditable", "()Z"),
                    call!(PUSH, "setFocusPainted", "(Z)V"),
                    End,
                ]);
                repaint!();
                c.push(End);
                for (k, attr) in [("background", "Background"), ("foreground", "Foreground")] {
                    when!(k);
                    for (f, t) in [("arrowButton", spec::ARROW), ("listBox", jlist::LTYPE)] {
                        get!(f, t);
                        c.extend([
                            LocalTee(5),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(5),
                            LocalGet(1),
                            call!(EVENT, "getNewValue", GET),
                            call!(AWT, &format!("set{attr}"), "(Ljava/awt/Color;)V"),
                            End,
                        ]);
                    }
                    c.push(End);
                }
            } else {
                c.extend([LocalGet(1), call!(EVENT, "getSource", GET)]);
                get!("editor", spec::COMP);
                c.extend([RefEq, If(EMPTY)]);
                when!("border");
                dirty!();
                c.extend([End, Return, End]);
                when!("model");
                get!("listDataListener", "Ljavax/swing/event/ListDataListener;");
                c.extend([LocalTee(5), RefIsNull, I32Eqz, If(EMPTY)]);
                for (getter, change) in [
                    ("getOldValue", "removeListDataListener"),
                    ("getNewValue", "addListDataListener"),
                ] {
                    c.extend([
                        LocalGet(1),
                        call!(EVENT, getter, GET),
                        LocalTee(6),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(6),
                        LocalGet(5),
                        call!(MODEL, change, LISTEN),
                        End,
                    ]);
                }
                c.push(End);
                editor!();
                dirty!();
                repaint!();
                c.extend([Return, End]);
                when!("editor");
                c.extend([LocalGet(3), call!(BOX, "isEditable", "()Z"), If(EMPTY)]);
                invoke!("addEditor");
                dirty!();
                c.extend([End, Return, End]);
                when!("editable");
                c.extend([
                    LocalGet(3),
                    LocalGet(3),
                    call!(BOX, "isEditable", "()Z"),
                    I32Eqz,
                    call!(BOX, "setRequestFocusEnabled", "(Z)V"),
                    LocalGet(3),
                    call!(BOX, "isEditable", "()Z"),
                    If(EMPTY),
                ]);
                invoke!("addEditor");
                c.push(Else);
                invoke!("removeEditor");
                c.push(End);
                dirty!();
                c.extend([Return, End]);
                for (prop, attr) in [
                    ("enabled", "Enabled"),
                    ("focusable", "Focusable"),
                    ("font", "Font"),
                ] {
                    when!(prop);
                    for (k, t) in [
                        ("editor", spec::COMP),
                        if prop == "font" {
                            ("listBox", jlist::LTYPE)
                        } else {
                            ("arrowButton", spec::ARROW)
                        },
                    ] {
                        get!(k, t);
                        c.extend([
                            LocalTee(5),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(5),
                            LocalGet(3),
                        ]);
                        if prop == "font" {
                            c.extend([
                                call!(BOX, "getFont", "()Ljava/awt/Font;"),
                                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                            ]);
                        } else {
                            c.extend([
                                call!(BOX, &format!("is{attr}"), "()Z"),
                                call!(AWT, &format!("set{attr}"), "(Z)V"),
                            ]);
                        }
                        c.push(End);
                    }
                    if prop == "font" {
                        dirty!();
                    }
                    repaint!();
                    c.extend([Return, End]);
                }
                when!("maximumRowCount");
                c.extend([
                    LocalGet(3),
                    call!(BOX, "isPopupVisible", "()Z"),
                    If(EMPTY),
                    LocalGet(3),
                    call!(BOX, "hidePopup", "()V"),
                    LocalGet(3),
                    call!(BOX, "showPopup", "()V"),
                    End,
                    Return,
                    End,
                ]);
                for k in ["prototypeDisplayValue", "renderer", "graphicsConfiguration"] {
                    when!(k);
                    dirty!();
                    c.extend([Return, End]);
                }
            }
        }
        "focusGained" => {
            get!("editor", spec::COMP);
            c.extend([
                LocalTee(4),
                LocalGet(1),
                call!(FOCUS, "getSource", GET),
                RefEq,
                If(EMPTY),
                Return,
                End,
            ]);
            put!("hasFocus", I32Const(1));
            repaint!();
            c.extend([
                LocalGet(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
                call!(AWT, "requestFocus", "()V"),
                End,
            ]);
        }
        "focusLost" => {
            put!("hasFocus", I32Const(0));
            c.extend([
                LocalGet(1),
                call!(FOCUS, "isTemporary", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                call!(BOX, "hidePopup", "()V"),
                End,
            ]);
            repaint!();
        }
        _ => {
            c.extend([
                LocalGet(1),
                call!(DATA, "getIndex0", "()I"),
                I32Const(-1),
                I32Ne,
                LocalGet(1),
                call!(DATA, "getIndex1", "()I"),
                I32Const(-1),
                I32Ne,
                I32Or,
                If(EMPTY),
            ]);
            dirty!();
            c.push(End);
            editor!();
            repaint!();
        }
    }
    c.push(End);
    Ok(Body::new(vec![PAYLOAD; 5], c))
}
