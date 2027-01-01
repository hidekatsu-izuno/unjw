//! Text delegates apply style colors only when the application has not
//! explicitly supplied its own. Selection and disabled colors use separate
//! Synth states even when the component is currently enabled.
use super::*;
use tv::{delegates as ui, flow as f, themes as t};
use unjw_swing::{
    api::{component::COMPONENT, laf, synth as s, text::TEXT_COMPONENT as TEXT},
    plaf::synth::SynthConstants as State,
};

const CONTEXT_OP: &str = "(Ljavax/swing/plaf/synth/SynthContext;)V";
const CLIENT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
const CHAR: &str = "java/lang/Character";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let basic = matches!(n, ui::PASSWORD | ui::AREA);
    let parent = if basic {
        f::BASIC_UI
    } else {
        t::CLASSES
            .iter()
            .find(|entry| entry.0 == n)
            .context("text UI parent")?
            .1
    };
    ops!(l, class, m, n, c);
    let install = k == "installDefaults";
    let echo = matches!(n, ui::PASSWORD | t::PASSWORD);
    if k == "getMinimumSize" || k == "getPreferredSize" {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            direct!(parent, k, &m.descriptor),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    if install {
        c.extend([LocalGet(0), direct!(parent, k, "()V")]);
    }
    if !basic && !echo {
        locals.extend([PAYLOAD; 5]);
        c.extend([
            LocalGet(0),
            call!(f::BASIC_UI, "getComponent", f::COMPONENT),
            LocalSet(1),
            LocalGet(0),
            LocalGet(1),
            call!(n, "getContext", t::GET_CONTEXT),
            LocalTee(2),
            call!(s::CONTEXT, "getStyle", s::GET_STYLE),
            LocalSet(3),
        ]);
        if n == t::EDITOR {
            const HONOR: &str = "JEditorPane.honorDisplayProperties";
            const BOOL: &str = "java/lang/Boolean";
            const TYPE: &str = "Ljava/lang/Boolean;";
            c.extend([
                LocalGet(1),
                lit!(HONOR),
                call!(COMPONENT, "getClientProperty", GET),
            ]);
            if install {
                let id = l.allocate(class, BOOL)?;
                let ctor = l
                    .construct(class, &method(BOOL, "<init>", "(Z)V"), id, id)?
                    .context("Synth display property")?;
                c.extend([
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(id),
                    LocalTee(4),
                    I32Const(1),
                    Call(ctor),
                ]);
                put!("localTrue", TYPE, LocalGet(4));
                c.extend([
                    LocalGet(1),
                    lit!(HONOR),
                    LocalGet(4),
                    call!(COMPONENT, "putClientProperty", CLIENT),
                    End,
                ]);
            } else {
                get!("localTrue", TYPE);
                c.extend([
                    LocalTee(4),
                    RefEq,
                    LocalGet(4),
                    RefIsNull,
                    I32Eqz,
                    I32And,
                    If(EMPTY),
                    LocalGet(1),
                    lit!(HONOR),
                    I32Const(0),
                    stat!(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
                    call!(COMPONENT, "putClientProperty", CLIENT),
                    End,
                ]);
            }
        }
        if !install {
            c.extend([
                LocalGet(1),
                lit!("caretAspectRatio"),
                RefNull(NULL_REF),
                call!(COMPONENT, "putClientProperty", CLIENT),
            ]);
        }
        c.extend([LocalGet(3), LocalGet(2), call!(s::STYLE, k, CONTEXT_OP)]);
        if install {
            let resource = l.classes.load("javax/swing/plaf/UIResource")?;
            macro_rules! setting {
                ($key:expr) => {
                    c.extend([
                        LocalGet(3),
                        LocalGet(2),
                        LocalGet(0),
                        call!(f::BASIC_UI, "getPropertyPrefix", f::STRING),
                        lit!($key),
                        call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        call!(s::STYLE, "get", s::READ),
                    ])
                };
            }
            setting!(".caretAspectRatio");
            c.extend([
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Number")?)),
                If(EMPTY),
                LocalGet(1),
                lit!("caretAspectRatio"),
                LocalGet(4),
                call!(COMPONENT, "putClientProperty", CLIENT),
                End,
            ]);
            let ctx = l.allocate(class, s::CONTEXT)?;
            let init = l
                .construct(class, &method(s::CONTEXT, "<init>", s::CTOR), ctx, ctx)?
                .context("Synth text color context")?;
            for (prop, kind, state) in [
                ("CaretColor", "", 0),
                ("Foreground", "TEXT_FOREGROUND", 0),
                (
                    "SelectionColor",
                    "TEXT_BACKGROUND",
                    State::FOCUSED | State::SELECTED,
                ),
                (
                    "SelectedTextColor",
                    "TEXT_FOREGROUND",
                    State::FOCUSED | State::SELECTED,
                ),
                ("DisabledTextColor", "TEXT_FOREGROUND", State::DISABLED),
            ] {
                let owner = if prop == "Foreground" { AWT } else { TEXT };
                c.extend([
                    LocalGet(1),
                    call!(owner, &format!("get{prop}"), "()Ljava/awt/Color;"),
                    LocalTee(4),
                ]);
                l.type_test(resource, &mut c);
                c.extend([LocalGet(4), RefIsNull, I32Or, If(EMPTY)]);
                if state != 0 {
                    c.extend([
                        l.new_object(ctx),
                        LocalTee(5),
                        LocalGet(1),
                        LocalGet(2),
                        call!(s::CONTEXT, "getRegion", "()Ljavax/swing/plaf/synth/Region;"),
                        LocalGet(3),
                        I32Const(state as i32),
                        Call(init),
                    ]);
                }
                if kind.is_empty() {
                    setting!(".caretForeground");
                } else {
                    let idx = l
                        .field(
                            class,
                            m,
                            &FieldRef {
                                class: s::COLOR.into(),
                                name: kind.into(),
                                descriptor: s::COLOR_REF.into(),
                            },
                            true,
                            false,
                        )?
                        .index;
                    let ty = l.classes.load(s::COLOR)?;
                    c.extend([
                        LocalGet(3),
                        LocalGet(if state == 0 { 2 } else { 5 }),
                        Call(l.initialize(ty)),
                        GlobalGet(idx),
                        call!(
                            s::STYLE,
                            if state == 0 {
                                "getColorForState"
                            } else {
                                "getColor"
                            },
                            s::GET_COLOR
                        ),
                    ]);
                }
                c.extend([
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(4),
                    call!(owner, &format!("set{prop}"), "(Ljava/awt/Color;)V"),
                    End,
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                call!(TEXT, "getMargin", "()Ljava/awt/Insets;"),
                LocalTee(4),
            ]);
            l.type_test(resource, &mut c);
            c.extend([LocalGet(4), RefIsNull, I32Or, If(EMPTY)]);
            setting!(".margin");
            c.extend([
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                LocalGet(4),
                call!(TEXT, "setMargin", "(Ljava/awt/Insets;)V"),
                End,
                End,
            ]);
            c.extend([
                LocalGet(1),
                call!(TEXT, "getCaret", "()Ljavax/swing/text/Caret;"),
                LocalTee(5),
            ]);
            l.type_test(resource, &mut c);
            c.push(If(EMPTY));
            setting!(".caretBlinkRate");
            c.extend([
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Integer")?)),
                If(EMPTY),
                LocalGet(5),
                LocalGet(4),
                call!("java/lang/Integer", "intValue", "()I"),
                Call(
                    l.virtual_call(
                        class,
                        &method("javax/swing/text/Caret", "setBlinkRate", "(I)V"),
                        true,
                    )?
                    .0,
                ),
                End,
                End,
            ]);
        }
    }
    if echo {
        locals.push(PAYLOAD);
        c.extend([
            LocalGet(0),
            call!(f::BASIC_UI, "getPropertyPrefix", f::STRING),
            lit!(".echoChar"),
            call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            stat!(laf::MANAGER, "get", GET),
            LocalTee(1),
            RefTestNonNull(HeapType::Concrete(l.classes.load(CHAR)?)),
            If(EMPTY),
            LocalGet(0),
            call!(f::BASIC_UI, "getComponent", f::COMPONENT),
            lit!("echoChar"),
            LocalGet(1),
            stat!(
                laf::LAF,
                "installProperty",
                "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
            ),
            End,
        ]);
    }
    if !install {
        c.extend([LocalGet(0), direct!(parent, k, "()V")]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
