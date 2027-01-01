//! Shared Synth button behavior. Each delegate owns its style, while its
//! context reflects the current application-supplied ButtonModel.
use super::*;
use unjw_swing::{
    api::{
        button::BUTTON_API as MODEL,
        button_ui as b,
        component::{ABSTRACT_BUTTON as B, BUTTON_ARG, GET_MODEL, PUSH},
        laf::{self, LAF, MANAGER},
        panel_ui as p,
        resources::RESOURCE,
        synth as sy, synth_buttons as sb,
        text_views::themes as t,
    },
    plaf::synth::SynthConstants as state,
};
mod icons;
pub(super) mod paint;
const UI: &str = sb::BUTTON;
const BASIC: &str = b::BASIC;
const AWT: &str = "java/awt/Component";
const STR: &str = "java/lang/String";
const G: &str = "java/awt/Graphics";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const INSTALL: &str = "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V";
const STYLE_GET: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljava/lang/Object;";
const STYLE_DEFAULTS: &str = "(Ljavax/swing/plaf/synth/SynthContext;)V";
fn lit<R: Read + Seek>(l: &mut Linker<R>, key: &str) -> W<'static> {
    Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == MODEL)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! direct {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! style {
        () => {
            field(
                class,
                read_slot(l, class, m, UI, "style", sy::STYLE_REF)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! yes {
        () => {
            c.extend([
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
            ])
        };
    }
    if matches!(k, "createUI" | "updateStyle") || k == "getContext" && d == p::CONTEXT {
        return super::panel_ui::bind(l, class, m);
    }
    nonnull(0, l, &mut c);
    match k {
        "getPropertyPrefix" => c.push(lit(l, &format!("{}.", sb::prefix(n)))),
        "installListeners" | "uninstallListeners" => c.extend([
            LocalGet(0),
            LocalGet(1),
            direct!(BASIC, k, d),
            LocalGet(1),
            LocalGet(0),
            call!(
                AWT,
                if k == "installListeners" {
                    "addPropertyChangeListener"
                } else {
                    "removePropertyChangeListener"
                },
                "(Ljava/beans/PropertyChangeListener;)V"
            ),
        ]),
        "installDefaults" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(UI, "refreshStyle", BUTTON_ARG),
                LocalGet(1),
                lit(l, "rolloverEnabled"),
            ]);
            yes!();
            c.push(stat!(LAF, "installProperty", INSTALL));
        }
        "propertyChange" => {
            locals.push(PAYLOAD);
            c.extend([
                stat!(MANAGER, "getLookAndFeel", laf::GET_LAF),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(laf::SYNTH)?)),
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(
                    laf::SYNTH,
                    "shouldUpdateStyleOnEvent",
                    "(Ljava/beans/PropertyChangeEvent;)Z"
                ),
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                call!(UI, "refreshStyle", BUTTON_ARG),
                End,
                End,
            ]);
        }
        "uninstallDefaults" => {
            style!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            style!();
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                call!(UI, "getContext", p::CONTEXT),
                call!(sy::STYLE, "uninstallDefaults", STYLE_DEFAULTS),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, slot(l, class, m, UI, "style", sy::STYLE_REF)?),
                End,
            ]);
        }
        "refreshStyle" => {
            locals.extend([PAYLOAD; 4]);
            macro_rules! lookup {
                ($key:expr) => {{
                    style!();
                    c.extend([
                        LocalGet(3),
                        LocalGet(4),
                        lit(l, $key),
                        call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        call!(sy::STYLE, "get", STYLE_GET),
                        LocalSet(5),
                    ]);
                }};
            }
            style!();
            c.extend([
                LocalSet(2),
                LocalGet(0),
                LocalGet(1),
                direct!(UI, "updateStyle", BUTTON_ARG),
            ]);
            style!();
            c.extend([
                LocalGet(2),
                RefEq,
                If(E),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                call!(UI, "getContext", p::CONTEXT),
                LocalSet(3),
                LocalGet(0),
                call!(BASIC, "getPropertyPrefix", b::PREFIX),
                LocalSet(4),
                LocalGet(1),
                call!(B, "getMargin", "()Ljava/awt/Insets;"),
                LocalTee(5),
                RefIsNull,
                LocalGet(5),
            ]);
            let res = l.classes.load(RESOURCE)?;
            l.type_test(res, &mut c);
            c.extend([I32Or, If(E)]);
            lookup!("margin");
            let insets = "javax/swing/plaf/InsetsUIResource";
            let id = l.allocate(class, insets)?;
            let init = l
                .construct(class, &method(insets, "<init>", "(IIII)V"), id, id)?
                .context("Synth button margin")?;
            c.extend([
                LocalGet(5),
                RefIsNull,
                If(E),
                l.new_object(id),
                LocalTee(5),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                Call(init),
                End,
                LocalGet(1),
                LocalGet(5),
                call!(B, "setMargin", "(Ljava/awt/Insets;)V"),
                End,
            ]);
            lookup!("iconTextGap");
            c.extend([
                LocalGet(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                lit(l, "iconTextGap"),
                LocalGet(5),
                stat!(LAF, "installProperty", INSTALL),
                End,
            ]);
            lookup!("contentAreaFilled");
            c.extend([
                LocalGet(1),
                lit(l, "contentAreaFilled"),
                LocalGet(5),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
            ]);
            yes!();
            c.extend([
                Else,
                LocalGet(5),
                End,
                stat!(LAF, "installProperty", INSTALL),
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            for op in ["uninstallKeyboardActions", "installKeyboardActions"] {
                c.extend([LocalGet(0), LocalGet(1), call!(BASIC, op, BUTTON_ARG)]);
            }
            c.push(End);
        }
        "getContext" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(1),
                call!(B, "getModel", GET_MODEL),
                LocalSet(2),
                I32Const(state::ENABLED as i32),
                I32Const(state::DISABLED as i32),
                LocalGet(1),
                call!(AWT, "isEnabled", "()Z"),
                Select,
                LocalSet(3),
                LocalGet(2),
                call!(MODEL, "isPressed", "()Z"),
                If(E),
                I32Const(state::PRESSED as i32),
                I32Const(state::MOUSE_OVER as i32),
                LocalGet(2),
                call!(MODEL, "isArmed", "()Z"),
                Select,
                LocalSet(3),
                End,
            ]);
            macro_rules! add {
                ($v:expr) => {
                    c.extend([
                        If(E),
                        LocalGet(3),
                        I32Const($v as i32),
                        I32Or,
                        LocalSet(3),
                        End,
                    ])
                };
            }
            for (arg, flag) in [
                ("isRollover", state::MOUSE_OVER),
                ("isSelected", state::SELECTED),
            ] {
                c.extend([LocalGet(2), call!(MODEL, arg, "()Z")]);
                add!(flag);
            }
            c.extend([
                LocalGet(1),
                call!(AWT, "isFocusOwner", "()Z"),
                LocalGet(1),
                call!(B, "isFocusPainted", "()Z"),
                I32And,
            ]);
            add!(state::FOCUSED);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PUSH)?)),
                If(E),
                LocalGet(1),
                call!(PUSH, "isDefaultButton", "()Z"),
            ]);
            add!(state::DEFAULT);
            c.extend([
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                call!(UI, "getContext", p::CONTEXT),
            ]);
        }
        "getIcon" | "getSizingIcon" | "getDefaultIcon" | "getSynthIcon" => {
            return icons::bind(l, class, m, c);
        }
        _ => return paint::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
