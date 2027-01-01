//! The arrow and the non-editable combo share rollover and pressed state.
use super::*;
use unjw_swing::api::button::BUTTON;
const NAMED: &str = "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V";
const FOCUS: &str = "(Ljava/awt/event/FocusListener;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == EDITOR)?.0)
        };
    }
    macro_rules! direct {
        () => {
            Call(l.special_call(class, &method(BUTTON, k, d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$k,$d)?)])};}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! act {
        () => {{
            get!("this$0", spec::OWNER);
            c.push(call!(SYNTH, "shouldActLikeButton", "()Z"));
        }};
    }
    macro_rules! popup {
        () => {{
            let ty = l.classes.load(SYNTH)?;
            get!("this$0", spec::OWNER);
            c.push(LocalSet(1));
            field(
                ty,
                read_slot(l, class, m, SYNTH, "pressedWhenPopupVisible", "Z")?,
                1,
                &mut c,
            );
            c.extend([
                If(I),
                LocalGet(1),
                call!(SYNTH, "getComboBox", spec::GET_BOX),
                call!(BOX, "isPopupVisible", "()Z"),
                Else,
                I32Const(0),
                End,
            ]);
        }};
    }
    if n == spec::BUTTON {
        match k {
            "<init>" => {
                let ty = l.classes.load(BUTTON)?;
                let ctor = l
                    .construct(class, &method(BUTTON, "<init>", "()V"), ty, class)?
                    .context("combo button model")?;
                put!("this$0", spec::OWNER, LocalGet(1));
                c.extend([LocalGet(0), Call(ctor)]);
            }
            "reset" => {
                put!("pressed", "Z", I32Const(0));
                put!("over", "Z", I32Const(0));
            }
            "isPressed" | "isRollover" => {
                act!();
                c.push(If(I));
                get!(if k == "isPressed" { "pressed" } else { "over" }, "Z");
                c.extend([Else, LocalGet(0), direct!(), End]);
                if k == "isPressed" {
                    locals.push(PAYLOAD);
                    popup!();
                    c.push(I32Or);
                }
            }
            "isArmed" => {
                locals.push(PAYLOAD);
                act!();
                popup!();
                c.extend([
                    I32Or,
                    If(I),
                    LocalGet(0),
                    call!(spec::BUTTON, "isPressed", "()Z"),
                    Else,
                    LocalGet(0),
                    direct!(),
                    End,
                ]);
            }
            "mouseClicked" | "popupMenuWillBecomeInvisible" | "popupMenuWillBecomeVisible" => {}
            "popupMenuCanceled" => {
                get!("this$0", spec::OWNER);
                c.extend([
                    call!(SYNTH, "getComboBox", spec::GET_BOX),
                    call!(BOX, "repaint", "()V"),
                ]);
            }
            _ => {
                let setter = k.starts_with("set");
                if setter {
                    c.extend([LocalGet(0), LocalGet(1), direct!()]);
                }
                let over = matches!(k, "setRollover" | "mouseEntered" | "mouseExited");
                let field = if over { "over" } else { "pressed" };
                locals.push(INT);
                get!(field, "Z");
                c.push(LocalSet(2));
                put!(
                    field,
                    "Z",
                    if setter {
                        LocalGet(1)
                    } else {
                        I32Const(i32::from(matches!(k, "mouseEntered" | "mousePressed")))
                    },
                    LocalGet(0),
                    call!(BUTTON, "isEnabled", "()Z"),
                    I32And
                );
                act!();
                if over {
                    get!(field, "Z");
                    c.extend([LocalGet(2), I32Ne, I32And]);
                }
                c.push(If(EMPTY));
                get!("this$0", spec::OWNER);
                c.extend([
                    call!(SYNTH, "getComboBox", spec::GET_BOX),
                    call!(BOX, "repaint", "()V"),
                    End,
                ]);
            }
        }
    } else {
        let editor = n == spec::FOCUS;
        let property = if editor { "editor" } else { "enabled" };
        let tmp = if k == "unregister" { 1 } else { 2 };
        locals.push(PAYLOAD);
        if k == "<init>" {
            put!("comboBox", BOX_TYPE, LocalGet(1));
            c.extend([
                LocalGet(1),
                lit!(property),
                LocalGet(0),
                call!(BOX, "addPropertyChangeListener", NAMED),
            ]);
        } else if k == "unregister" {
            get!("comboBox", BOX_TYPE);
            c.extend([
                lit!(property),
                LocalGet(0),
                call!(BOX, "removePropertyChangeListener", NAMED),
            ]);
        }
        if k.starts_with("focus") {
            get!("comboBox", BOX_TYPE);
            c.push(call!(BOX, "repaint", "()V"));
        } else if editor {
            get!("editorComponent", base::COMP);
            c.extend([
                LocalTee(tmp),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(tmp),
                LocalGet(0),
                call!(AWT, "removeFocusListener", FOCUS),
                End,
            ]);
            put!("editorComponent", base::COMP, RefNull(NULL_REF));
            if k != "unregister" {
                get!("comboBox", BOX_TYPE);
                c.extend([
                    call!(BOX, "getEditor", spec::CREATE_EDITOR),
                    LocalTee(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(tmp),
                    call!(EDITOR, "getEditorComponent", "()Ljava/awt/Component;"),
                    LocalTee(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                ]);
                put!("editorComponent", base::COMP, LocalGet(tmp));
                c.extend([
                    LocalGet(tmp),
                    LocalGet(0),
                    call!(AWT, "addFocusListener", FOCUS),
                    End,
                    End,
                ]);
            }
        } else if k == "propertyChange" {
            get!("comboBox", BOX_TYPE);
            c.extend([
                call!(BOX, "getRenderer", spec::CREATE_RENDERER),
                LocalTee(2),
            ]);
            let ty = l.classes.load(jlist::RENDERER)?;
            l.type_test(ty, &mut c);
            c.extend([If(EMPTY), LocalGet(2)]);
            get!("comboBox", BOX_TYPE);
            c.extend([
                call!(BOX, "isEnabled", "()Z"),
                call!(jlist::RENDERER, "setEnabled", "(Z)V"),
                End,
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
