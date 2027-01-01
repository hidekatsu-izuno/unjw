//! Lazily install the frame's menu bindings on activation.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! utility {
        ($i:expr) => {
            Call(l.call(
                class,
                &method(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1),
                false,
            )?)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, s::BASIC, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("internal frame keyboard")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    match k {
        "<init>" => {
            let base = l.classes.load(ACTION)?;
            let ctor = l
                .construct(class, &method(ACTION, "<init>", s::MENU_INIT), base, class)?
                .context("frame menu action")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
        }
        "accept" | "actionPerformed" => {
            let basic = l.classes.load(s::BASIC)?;
            let frame = l.classes.load(FRAME)?;
            c.push(LocalGet(1));
            if k == "actionPerformed" {
                c.push(call!("java/awt/event/ActionEvent", "getSource", GET));
            }
            c.push(LocalTee(1));
            l.type_test(frame, &mut c);
            c.extend([
                If(E),
                LocalGet(1),
                call!(FRAME, "getUI", unjw_swing::api::frame::window::GET_FRAME_UI),
                LocalTee(1),
            ]);
            l.type_test(basic, &mut c);
            c.extend([If(E), LocalGet(1)]);
            if k == "accept" {
                c.extend([
                    call!(s::BASIC, "isKeyBindingActive", "()Z"),
                    Return,
                    End,
                    End,
                    I32Const(0),
                ]);
            } else {
                let title = l.classes.load(t::TITLE)?;
                c.extend([call!(s::BASIC, "getNorthPane", s::READ_PANE), LocalTee(1)]);
                l.type_test(title, &mut c);
                c.extend([
                    If(E),
                    LocalGet(1),
                    call!(t::TITLE, "showSystemMenu", "()V"),
                    End,
                    End,
                    End,
                ]);
            }
        }
        _ if m.class == s::METAL => {
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(s::BASIC, k, "()V"), false)?.0),
            ]);
            if k == "installKeyboardActions" {
                get!("frame", desk::TYPE);
                c.extend([
                    Call(l.call(
                        class,
                        &method(UTILITIES, UI_METHODS[1].0, UI_METHODS[1].1),
                        false,
                    )?),
                    lit!("showSystemMenu"),
                    call!(ACTION_MAP, "remove", "(Ljava/lang/Object;)V"),
                ]);
            }
        }
        "installKeyboardActions" | "uninstallKeyboardActions" => {
            let install = k == "installKeyboardActions";
            locals.extend([PAYLOAD, PAYLOAD]);
            if install {
                c.extend([
                    LocalGet(0),
                    call!(s::BASIC, "createInternalFrameListener", "()V"),
                ]);
            }
            get!("internalFrameListener", s::FRAME_LISTENER);
            c.extend([LocalTee(1), RefIsNull, I32Eqz, If(E)]);
            get!("frame", desk::TYPE);
            c.extend([
                LocalGet(1),
                call!(
                    FRAME,
                    if install {
                        "addInternalFrameListener"
                    } else {
                        "removeInternalFrameListener"
                    },
                    "(Ljavax/swing/event/InternalFrameListener;)V"
                ),
                End,
            ]);
            if install {
                // The action map belongs to the look and feel. Metal removes
                // showSystemMenu from this same map when it installs its UI.
                c.extend([
                    lit!("InternalFrame.actionMap"),
                    Call(l.call(
                        class,
                        &method(
                            laf::MANAGER,
                            "get",
                            "(Ljava/lang/Object;)Ljava/lang/Object;",
                        ),
                        false,
                    )?),
                    LocalTee(1),
                    RefIsNull,
                    If(E),
                ]);
                new!("javax/swing/plaf/ActionMapUIResource", "()V", 1);
                new!(s::MENU, s::MENU_INIT, 2, lit!("showSystemMenu"));
                c.extend([
                    LocalGet(1),
                    lit!("showSystemMenu"),
                    LocalGet(2),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                    Call(l.call(
                        class,
                        &method(laf::MANAGER, "getLookAndFeelDefaults", laf::GET_DEFAULTS),
                        false,
                    )?),
                    lit!("InternalFrame.actionMap"),
                    LocalGet(1),
                    call!(
                        laf::DEFAULTS,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    Drop,
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    RefNull(NULL_REF),
                    store(
                        class,
                        slot(
                            l,
                            class,
                            m,
                            s::BASIC,
                            "internalFrameListener",
                            s::FRAME_LISTENER,
                        )?,
                    ),
                    RefNull(NULL_REF),
                    LocalSet(1),
                ]);
                get!("frame", desk::TYPE);
                c.extend([I32Const(2), RefNull(NULL_REF), utility!(2)]);
            }
            get!("frame", desk::TYPE);
            c.extend([LocalGet(1), utility!(3)]);
        }
        "activateKeyboardActions" => {
            c.extend([
                LocalGet(0),
                call!(s::BASIC, "isKeyBindingRegistered", "()Z"),
                I32Eqz,
                If(E),
                LocalGet(0),
                I32Const(1),
                call!(s::BASIC, "setKeyBindingRegistered", "(Z)V"),
                LocalGet(0),
                call!(s::BASIC, "setupMenuOpenKey", "()V"),
                LocalGet(0),
                call!(s::BASIC, "setupMenuCloseKey", "()V"),
                End,
                LocalGet(0),
                LocalGet(0),
                call!(s::BASIC, "isKeyBindingRegistered", "()Z"),
                call!(s::BASIC, "setKeyBindingActive", "(Z)V"),
            ]);
        }
        "setupMenuOpenKey" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("frame", desk::TYPE);
            c.push(LocalSet(1));
            new!(
                "javax/swing/plaf/ComponentInputMapUIResource",
                desk::INSTALL,
                2,
                LocalGet(1)
            );
            for (stroke, cmd) in [
                ("shift ESCAPE", "showSystemMenu"),
                ("ctrl SPACE", "showSystemMenu"),
                ("ESCAPE", "hideSystemMenu"),
            ] {
                c.extend([
                    LocalGet(2),
                    lit!(stroke),
                    Call(l.call(
                        class,
                        &method(
                            STROKE,
                            "getKeyStroke",
                            "(Ljava/lang/String;)Ljavax/swing/KeyStroke;",
                        ),
                        false,
                    )?),
                    lit!(cmd),
                    call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                ]);
            }
            c.extend([LocalGet(1), I32Const(2), LocalGet(2), utility!(2)]);
        }
        "setupMenuCloseKey" => {}
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
