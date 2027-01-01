//! Option pane state is stored on the guest component. Client values and
//! array element types retain their identity across callbacks.
use super::*;
use spec::{ACCESS, ARG, ITEMS, OBJ, PANE, PROPERTIES, UI};
use unjw_swing::api::{accessible as access, component::COMPONENT, laf, option_pane as spec};
mod events;
mod internal;
mod layout;
mod messages;
mod synth;
mod ui;
const E: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const ROLE: &str = "javax/accessibility/AccessibleRole";
const TEXT: &str = "()Ljava/lang/String;";
const DESKTOP: &str = "javax/swing/JDesktopPane";
const FRAME: &str = "java/awt/Frame";
const INTERNAL: &str = "javax/swing/JInternalFrame";
const INT: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    if (owner == spec::SYNTH && !matches!(key, "<init>" | "createUI"))
        || (owner == spec::BASIC && key == "addMessageComponents")
    {
        return synth::bind(l, class, m);
    }
    if spec::events::binding(owner) {
        return events::bind(l, class, m);
    }
    if owner == spec::layout::TYPE {
        return layout::bind(l, class, m);
    }
    if matches!(key, "appendLine" | "appendText" | "burstStringInto") {
        return messages::bind(l, class, m);
    }
    if key == "createInternalFrame" {
        return internal::create(l, class, m);
    }
    if !matches!(owner, PANE | ACCESS) {
        return ui::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let show = key.starts_with("show");
    if !show
        && !matches!(
            key,
            "<clinit>"
                | "getDesktopPaneForComponent"
                | "getFrameForComponent"
                | "getRootFrame"
                | "setRootFrame"
        )
    {
        nonnull(0, l, &mut c);
    }
    macro_rules! lit {
        ($v:expr) => {
            Call(l.string_literal(&$v.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($t:expr,$k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, $t, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, PANE, $k, $d)?),
            ])
        };
    }
    macro_rules! global {
        ($t:expr,$k:expr,$d:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: $t.into(),
                    name: $k.into(),
                    descriptor: $d.into(),
                },
                true,
                matches!(key, "<clinit>" | "setRootFrame"),
            )?
            .index
        };
    }
    macro_rules! base {
        ($t:expr,$d:expr) => {{
            let parent = l.classes.load($t)?;
            if let Some(ctor) = l.construct(class, &method($t, "<init>", $d), parent, class)? {
                c.push(LocalGet(0));
                if $d != "()V" {
                    c.push(LocalGet(1));
                }
                c.push(Call(ctor));
            }
        }};
    }
    macro_rules! clone {
        ($i:expr) => {
            c.extend([
                LocalGet($i),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet($i),
                Call(l.object_clone()),
                End,
            ])
        };
    }
    macro_rules! check {
        ($i:expr,$msg:expr) => {{
            c.extend([
                I32Const(i32::from($msg)),
                LocalGet($i),
                Call(l.import(Import::SwingOptionPaneCheck)),
                I32Eqz,
                If(E),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::RuntimeException),
                lit!(if $msg {
                    spec::TYPE_ERROR
                } else {
                    spec::OPTION_ERROR
                }),
                &mut c,
            );
            c.push(End);
        }};
    }
    macro_rules! headless {
        () => {
            throw(
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException),
                l,
                &mut c,
            )
        };
    }
    macro_rules! parent_error {
        () => {
            exceptions::throw_new_with_message(
                l.exception(Builtin::RuntimeException),
                lit!("JOptionPane: parentComponent does not have a valid parent"),
                &mut c,
            )
        };
    }
    match key {
        "<clinit>" => c.extend([
            lit!("uninitializedValue"),
            GlobalSet(global!(PANE, "UNINITIALIZED_VALUE", OBJ)),
        ]),
        "<init>" if owner == ACCESS => base!(access::BASE_CONTEXT, "(Ljavax/swing/JComponent;)V"),
        "<init>" => {
            let n = spec::CONSTRUCTORS
                .iter()
                .position(|s| *s == d)
                .context("option pane overload")? as u32;
            base!(COMPONENT, "()V");
            put!(
                "message",
                OBJ,
                if n > 0 {
                    LocalGet(1)
                } else {
                    lit!("JOptionPane message")
                }
            );
            if n >= 5 {
                c.extend([LocalGet(0), cast(class)]);
                clone!(5);
                c.push(store(class, slot(l, class, m, PANE, "options", ITEMS)?));
            }
            if n >= 6 {
                put!("initialValue", OBJ, LocalGet(6));
            }
            if n >= 4 {
                put!("icon", spec::ICON, LocalGet(4));
            }
            for (i, k) in [(2, "setMessageType"), (3, "setOptionType")] {
                c.extend([
                    LocalGet(0),
                    if n >= i { LocalGet(i) } else { I32Const(-1) },
                    call!(PANE, k, "(I)V"),
                ]);
            }
            for k in ["value", "inputValue"] {
                put!(k, OBJ, GlobalGet(global!(PANE, "UNINITIALIZED_VALUE", OBJ)));
            }
            c.extend([LocalGet(0), call!(PANE, "updateUI", "()V")]);
        }
        "getAccessibleContext" => {
            let cache = slot(
                l,
                class,
                m,
                COMPONENT,
                "accessibleContext",
                "Ljavax/accessibility/AccessibleContext;",
            )?;
            let id = l.allocate(class, ACCESS)?;
            let ctor = l
                .construct(class, &method(ACCESS, "<init>", ARG), id, id)?
                .context("option pane context")?;
            locals.push(PAYLOAD);
            field(class, cache, 0, &mut c);
            c.extend([
                RefIsNull,
                If(E),
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                Call(ctor),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, cache),
                End,
            ]);
            field(class, cache, 0, &mut c);
        }
        "getAccessibleRole" => {
            let id = l.classes.load(ROLE)?;
            c.push(Call(l.initialize(id)));
            get!(access::BASE_CONTEXT, "component", spec::COMP);
            c.extend([
                call!(PANE, "getMessageType", "()I"),
                I32Const(3),
                I32LtU,
                If(BlockType::Result(PAYLOAD)),
                GlobalGet(global!(
                    ROLE,
                    "ALERT",
                    "Ljavax/accessibility/AccessibleRole;"
                )),
                Else,
                GlobalGet(global!(
                    ROLE,
                    "OPTION_PANE",
                    "Ljavax/accessibility/AccessibleRole;"
                )),
                End,
            ]);
        }
        "getUI" if d == spec::UI_GET => get!(COMPONENT, "ui", "Ljavax/swing/plaf/ComponentUI;"),
        "getUI" => c.extend([LocalGet(0), call!(PANE, key, spec::UI_GET)]),
        "setUI" => {
            get!(COMPONENT, "ui", "Ljavax/swing/plaf/ComponentUI;");
            c.extend([
                LocalGet(1),
                RefEq,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(
                        class,
                        &method(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
                        false,
                    )?
                    .0,
                ),
                LocalGet(0),
                call!(AWT, "invalidate", "()V"),
                End,
            ]);
        }
        "updateUI" => c.extend([
            LocalGet(0),
            LocalGet(0),
            stat!(laf::MANAGER, "getUI", laf::GET_UI),
            call!(PANE, "setUI", spec::UI_SET),
        ]),
        "getUIClassID" => c.push(lit!("OptionPaneUI")),
        "getMaxCharactersPerLineCount" => c.push(I32Const(i32::MAX)),
        "selectInitialValue" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(PANE, "getUI", spec::UI_GET),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(0),
                call!(UI, key, ARG),
                End,
            ]);
        }
        "setRootFrame" => c.extend([
            LocalGet(0),
            GlobalSet(global!(PANE, "rootFrame", "Ljava/awt/Frame;")),
        ]),
        "getRootFrame" => {
            let id = global!(PANE, "rootFrame", "Ljava/awt/Frame;");
            c.extend([GlobalGet(id), RefIsNull, If(E)]);
            headless!();
            c.extend([End, GlobalGet(id)]);
        }
        "getDesktopPaneForComponent" | "getFrameForComponent" => {
            let frame = key == "getFrameForComponent";
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(0),
                RefIsNull,
                BrIf(1),
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(if frame {
                    FRAME
                } else {
                    DESKTOP
                })?)),
                If(E),
                LocalGet(0),
                Return,
                End,
                LocalGet(0),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalSet(0),
                Br(0),
                End,
                End,
                if frame {
                    stat!(PANE, "getRootFrame", spec::FRAME_GET)
                } else {
                    RefNull(NULL_REF)
                },
            ]);
        }
        "createDialog" => headless!(),
        _ if show => {
            if d.contains(";II") {
                check!(4, true);
                check!(3, false);
            } else if d.contains(";I") {
                check!(3, !key.contains("Confirm"));
            }
            if key == "showInternalInputDialog" {
                c.extend([LocalGet(0), RefIsNull, If(E)]);
                parent_error!();
                c.push(End);
            }
            headless!();
        }
        "paramString" => {
            locals.push(PAYLOAD);
            for (k, ty) in [
                ("icon", spec::ICON),
                ("initialValue", OBJ),
                ("message", OBJ),
            ] {
                c.push(lit!(&format!(",{k}=")));
                get!(PANE, k, ty);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    lit!(""),
                    Else,
                    LocalGet(1),
                    call!("java/lang/Object", "toString", TEXT),
                    End,
                ]);
            }
            for (k, labels) in [
                (
                    "messageType",
                    &[
                        "PLAIN_MESSAGE",
                        "ERROR_MESSAGE",
                        "INFORMATION_MESSAGE",
                        "WARNING_MESSAGE",
                        "QUESTION_MESSAGE",
                    ][..],
                ),
                (
                    "optionType",
                    &[
                        "DEFAULT_OPTION",
                        "YES_NO_OPTION",
                        "YES_NO_CANCEL_OPTION",
                        "OK_CANCEL_OPTION",
                    ][..],
                ),
            ] {
                c.push(lit!(&format!(",{k}=")));
                for (i, v) in labels.iter().enumerate() {
                    get!(PANE, k, "I");
                    c.extend([
                        I32Const(i as i32 - 1),
                        I32Eq,
                        If(BlockType::Result(PAYLOAD)),
                        lit!(v),
                        Else,
                    ]);
                }
                c.push(lit!(""));
                c.extend(labels.iter().map(|_| End));
            }
            c.push(lit!(",wantsInput="));
            get!(PANE, "wantsInput", "Z");
            c.extend([
                If(BlockType::Result(PAYLOAD)),
                lit!("true"),
                Else,
                lit!("false"),
                End,
                Call(l.concatenate_strings(12)),
            ]);
        }
        _ => {
            let &(_, k, ty) = PROPERTIES
                .iter()
                .find(|(_, k, _)| key.get(3..) == Some(spec::suffix(k).as_str()))
                .context("option pane property")?;
            if key.starts_with("get") {
                get!(PANE, k, ty);
                if ty == ITEMS {
                    locals.push(PAYLOAD);
                    c.push(LocalSet(1));
                    clone!(1);
                }
            } else {
                let primitive = matches!(ty, "Z" | "I");
                locals.push(if primitive { INT } else { PAYLOAD });
                if ty == "I" {
                    check!(1, k == "messageType");
                }
                get!(PANE, k, ty);
                c.push(LocalSet(2));
                if ty == ITEMS {
                    locals.push(PAYLOAD);
                    clone!(1);
                    c.push(LocalSet(3));
                    put!(k, ty, LocalGet(3));
                } else {
                    put!(k, ty, LocalGet(1));
                }
                let fire = match ty {
                    "I" => "(Ljava/lang/String;II)V",
                    "Z" => "(Ljava/lang/String;ZZ)V",
                    _ => unjw_swing::api::action::FIRE,
                };
                c.extend([
                    LocalGet(0),
                    lit!(k),
                    LocalGet(2),
                    LocalGet(if k == "options" { 3 } else { 1 }),
                    call!(
                        if primitive { COMPONENT } else { AWT },
                        "firePropertyChange",
                        fire
                    ),
                ]);
                if k == "selectionValues" {
                    get!(PANE, k, ty);
                    c.extend([
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(0),
                        I32Const(1),
                        call!(PANE, "setWantsInput", "(Z)V"),
                        End,
                    ]);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
