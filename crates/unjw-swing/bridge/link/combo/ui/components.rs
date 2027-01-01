//! Arrow-button and editor creation and attachment.
use super::*;
use unjw_swing::api::{icon_factory, spinner_ui};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let metal = m.class == METAL;
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![PAYLOAD, PAYLOAD];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, EDITOR | POPUP_API))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$t:expr) => {
            field(class, read_slot(l, class, m, BASIC, $k, $t)?, 0, &mut c)
        };
    }
    macro_rules! put {($k:expr,$t:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,BASIC,$k,$t)?)])};}
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("combo button dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! invoke {
        ($k:expr) => {
            c.extend([LocalGet(0), call!(BASIC, $k, "()V")])
        };
    }
    get!("comboBox", BOX_TYPE);
    c.push(LocalSet(1));
    match key {
        "createArrowButton" if !metal => {
            let ty = l.allocate(class, spinner_ui::ARROW)?;
            let ctor = l
                .construct(
                    class,
                    &method(spinner_ui::ARROW, "<init>", spinner_ui::COLORS),
                    ty,
                    ty,
                )?
                .context("combo arrow")?;
            c.extend([l.new_object(ty), LocalTee(2), I32Const(5)]);
            for name in [
                "ComboBox.buttonBackground",
                "ComboBox.buttonShadow",
                "ComboBox.buttonDarkShadow",
                "ComboBox.buttonHighlight",
            ] {
                c.extend([
                    lit!(name),
                    Call(l.call(
                        class,
                        &method(
                            laf::MANAGER,
                            "getColor",
                            "(Ljava/lang/Object;)Ljava/awt/Color;",
                        ),
                        false,
                    )?),
                ]);
            }
            c.extend([
                Call(ctor),
                LocalGet(2),
                lit!("ComboBox.arrowButton"),
                call!(COMPONENT, "setName", WRITE_TEXT),
                LocalGet(2),
            ]);
        }
        "createArrowButton" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            new!(icon_factory::COMBO, "()V", 3);
            get!("currentValuePane", spec::PANE);
            c.push(LocalSet(4));
            get!("listBox", jlist::LTYPE);
            c.push(LocalSet(5));
            new!(
                spec::BUTTON,
                spec::NEW_ICON_BUTTON,
                2,
                LocalGet(1),
                LocalGet(3),
                I32Const(1),
                LocalGet(4),
                LocalGet(5)
            );
            new!(
                INS,
                "(IIII)V",
                3,
                I32Const(0),
                I32Const(1),
                I32Const(1),
                I32Const(3)
            );
            c.extend([
                LocalGet(2),
                LocalGet(3),
                call!(PUSH, "setMargin", "(Ljava/awt/Insets;)V"),
                LocalGet(2),
                LocalGet(1),
                call!(BOX, "isEditable", "()Z"),
                call!(PUSH, "setFocusPainted", "(Z)V"),
                LocalGet(2),
            ]);
        }
        "installComponents" => {
            put!(
                "arrowButton",
                spec::ARROW,
                LocalGet(0),
                call!(BASIC, "createArrowButton", spec::CREATE_ARROW)
            );
            get!("arrowButton", spec::ARROW);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                LocalGet(2),
                call!(BOX, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                Drop,
            ]);
            invoke!("configureArrowButton");
            c.extend([End, LocalGet(1), call!(BOX, "isEditable", "()Z"), If(EMPTY)]);
            invoke!("addEditor");
            c.extend([End, LocalGet(1)]);
            get!("currentValuePane", spec::PANE);
            c.extend([
                call!(BOX, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                Drop,
            ]);
        }
        "uninstallComponents" => {
            for (k, t, hook) in [
                ("arrowButton", spec::ARROW, "unconfigureArrowButton"),
                ("editor", spec::COMP, "unconfigureEditor"),
            ] {
                get!(k, t);
                c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                invoke!(hook);
                c.push(End);
                put!(k, t, RefNull(NULL_REF));
            }
            c.extend([LocalGet(1), call!(BOX, "removeAll", "()V")]);
        }
        "addEditor" => {
            invoke!("removeEditor");
            c.extend([
                LocalGet(1),
                call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            put!(
                "editor",
                spec::COMP,
                LocalGet(2),
                call!(EDITOR, "getEditorComponent", "()Ljava/awt/Component;")
            );
            get!("editor", spec::COMP);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY)]);
            invoke!("configureEditor");
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(BOX, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                Drop,
                LocalGet(1),
                call!(BOX, "isFocusOwner", "()Z"),
                If(EMPTY),
                LocalGet(2),
                call!(AWT, "requestFocusInWindow", "()Z"),
                Drop,
                End,
                End,
            ]);
        }
        "removeEditor" => {
            get!("editor", spec::COMP);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY)]);
            invoke!("unconfigureEditor");
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(BOX, "remove", "(Ljava/awt/Component;)V"),
            ]);
            put!("editor", spec::COMP, RefNull(NULL_REF));
            c.push(End);
        }
        "configureEditor" | "unconfigureEditor" if metal => c.extend([
            LocalGet(0),
            Call(l.special_call(class, &method(BASIC, key, "()V"), false)?.0),
        ]),
        _ => {
            let add = key.starts_with("configure");
            let prefix = if add { "add" } else { "remove" };
            let editor = key.ends_with("Editor");
            if editor {
                get!("editor", spec::COMP);
            } else {
                get!("arrowButton", spec::ARROW);
            }
            c.extend([LocalTee(2), RefIsNull, If(EMPTY), Return, End]);
            if add {
                for attr in ["Enabled", "Focusable"] {
                    c.extend([
                        LocalGet(2),
                        LocalGet(1),
                        call!(BOX, &format!("is{attr}"), "()Z"),
                        call!(AWT, &format!("set{attr}"), "(Z)V"),
                    ]);
                }
            }
            if editor {
                if add {
                    c.extend([
                        LocalGet(2),
                        LocalGet(1),
                        call!(BOX, "getFont", "()Ljava/awt/Font;"),
                        call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                    ]);
                }
                for (k, s, t) in [
                    (
                        "focusListener",
                        "FocusListener",
                        "Ljava/awt/event/FocusListener;",
                    ),
                    (
                        "propertyChangeListener",
                        "PropertyChangeListener",
                        "Ljava/beans/PropertyChangeListener;",
                    ),
                ] {
                    c.push(LocalGet(2));
                    get!(k, t);
                    c.push(call!(AWT, &format!("{prefix}{s}"), &format!("({t})V")));
                }
                if add {
                    c.extend([
                        LocalGet(1),
                        LocalGet(1),
                        call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                        LocalGet(1),
                        call!(BOX, "getSelectedItem", GET),
                        call!(
                            BOX,
                            "configureEditor",
                            "(Ljavax/swing/ComboBoxEditor;Ljava/lang/Object;)V"
                        ),
                    ]);
                }
            } else {
                if add {
                    c.extend([
                        LocalGet(2),
                        I32Const(0),
                        call!(PUSH, "setRequestFocusEnabled", "(Z)V"),
                    ]);
                }
                for (_, s, t) in &spec::POPUP_EVENTS[..2] {
                    c.push(LocalGet(2));
                    get!("popup", POPUP_TYPE);
                    c.extend([
                        call!(POPUP_API, &format!("get{s}"), &format!("(){t}")),
                        call!(PUSH, &format!("{prefix}{s}"), &format!("({t})V")),
                    ]);
                }
                if add {
                    c.extend([LocalGet(2), call!(PUSH, "resetKeyboardActions", "()V")]);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
