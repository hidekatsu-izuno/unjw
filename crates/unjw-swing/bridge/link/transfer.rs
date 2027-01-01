//! The component, Transferable and clipboard remain guest references. Handler
//! callbacks use virtual dispatch, including the legacy two-argument overloads.
use super::*;
use unjw_swing::api::transfer::SUPPORT;
use unjw_swing::api::{action, component::COMPONENT, laf, transfer::*};
mod basic;
mod property;

const E: BlockType = BlockType::Empty;
const CLIP: &str = "java/awt/datatransfer/Clipboard";
const AWT: &str = "java/awt/Component";
const POINT: &str = "java/awt/Point";
const POINT_TYPE: &str = "Ljava/awt/Point;";
const STRING: &str = "Ljava/lang/String;";
const IMAGE: &str = "Ljava/awt/Image;";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    if unjw_swing::api::transfer::basic::owns(owner) {
        return basic::bind(l, class, m);
    }
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    if owner == PROPERTY || (owner == BEAN_ACCESS && key != "<init>") || key == "matchesFlavor" {
        return property::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == TRANSFER)?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! load {
        ($name:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, owner, $name, $ty)?, 0, &mut c)
        };
    }
    macro_rules! save {
        ($name:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $name, $ty)?),
            ])
        };
    }
    macro_rules! global {
        ($name:expr,$ty:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: owner.into(),
                    name: $name.into(),
                    descriptor: $ty.into(),
                },
                true,
                false,
            )?
            .index
        };
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("transfer dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }}}
    macro_rules! instance {
        () => {
            RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?))
        };
    }
    macro_rules! done {
        ($data:expr,$action:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                $data,
                $action,
                call!(HANDLER, "exportDone", DONE),
            ])
        };
    }
    if let Some(&(_, name, action)) = COMMANDS.iter().find(|(k, _, _)| *k == key) {
        let cache = global!(name, ACTION_API_TYPE);
        locals.push(PAYLOAD);
        c.extend([GlobalGet(cache), RefIsNull, If(E)]);
        init!(COMMAND, ACTION_INIT, 0, lit!(name), I32Const(action));
        c.extend([LocalGet(0), GlobalSet(cache), End, GlobalGet(cache), End]);
        return Ok(Body::new(locals, c));
    }
    nonnull(0, l, &mut c);
    match (owner, key) {
        (COMPONENT, "getTransferHandler") => load!("transferHandler", HANDLER_TYPE),
        (COMPONENT, "setTransferHandler") => {
            locals.push(PAYLOAD);
            load!("transferHandler", HANDLER_TYPE);
            c.push(LocalSet(2));
            save!("transferHandler", HANDLER_TYPE, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!("transferHandler"),
                LocalGet(2),
                LocalGet(1),
                call!(AWT, "firePropertyChange", action::FIRE),
            ]);
        }
        (SUPPORT, "<init>") => {
            for (arg, message) in [(1, "component is null"), (2, "transferable is null")] {
                c.extend([LocalGet(arg), RefIsNull, If(E)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::NullPointerException),
                    lit!(message),
                    &mut c,
                );
                c.push(End);
            }
            save!("component", "Ljava/awt/Component;", LocalGet(1));
            save!("source", TRANSFER_TYPE, LocalGet(2));
        }
        (SUPPORT, "isDrop") => c.push(I32Const(0)),
        (SUPPORT, "getComponent") => load!("component", "Ljava/awt/Component;"),
        (SUPPORT, "getTransferable") => load!("source", TRANSFER_TYPE),
        (SUPPORT, "getDataFlavors") => {
            load!("source", TRANSFER_TYPE);
            c.push(call!(TRANSFER, "getTransferDataFlavors", FLAVORS));
        }
        (SUPPORT, "isDataFlavorSupported") => {
            load!("source", TRANSFER_TYPE);
            c.extend([LocalGet(1), call!(TRANSFER, key, TEST)]);
        }
        (SUPPORT, _) => exceptions::throw_new_with_message(
            l.exception(Builtin::IllegalStateException),
            lit!("Not a drop"),
            &mut c,
        ),
        (BEAN_ACCESS, "<init>") => save!("propertyName", STRING, LocalGet(1)),
        (HANDLER, "<init>") => {
            if desc != "()V" {
                locals.push(PAYLOAD);
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
                init!(BEAN_ACCESS, "(Ljava/lang/String;)V", 2, LocalGet(1));
                save!("beanAccess", ACCESS_TYPE, LocalGet(2));
                c.push(End);
            }
        }
        (HANDLER, _) if matches!(desc, CREATE | SOURCE | CAN | READ) => {
            load!("beanAccess", ACCESS_TYPE);
            c.extend([
                RefIsNull,
                If(E),
                if desc == CREATE {
                    RefNull(NULL_REF)
                } else {
                    I32Const(0)
                },
                Return,
                End,
            ]);
            load!("beanAccess", ACCESS_TYPE);
            c.push(LocalGet(1));
            if matches!(desc, CAN | READ) {
                c.push(LocalGet(2));
            }
            c.push(call!(BEAN_ACCESS, key, desc));
        }
        (HANDLER, "setDragImage") => save!("dragImage", IMAGE, LocalGet(1)),
        (HANDLER, "getDragImage") => load!("dragImage", IMAGE),
        (HANDLER, "setDragImageOffset") => {
            locals.push(PAYLOAD);
            nonnull(1, l, &mut c);
            init!(POINT, "(Ljava/awt/Point;)V", 2, LocalGet(1));
            save!("dragImageOffset", POINT_TYPE, LocalGet(2));
        }
        (HANDLER, "getDragImageOffset") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            load!("dragImageOffset", POINT_TYPE);
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            init!(POINT, "()V", 2);
            c.push(Else);
            init!(POINT, "(Ljava/awt/Point;)V", 2, LocalGet(1));
            c.extend([End, LocalGet(2)]);
        }
        (HANDLER, "getVisualRepresentation") => c.push(RefNull(NULL_REF)),
        (HANDLER, "exportDone") => {}
        (HANDLER, "exportAsDrag") => {
            // No native DragSource is available in the headless AWT backend.
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(HANDLER, "getSourceActions", SOURCE),
                Drop,
            ]);
            done!(RefNull(NULL_REF), I32Const(0));
        }
        (HANDLER, "exportToClipboard") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            // Invalid actions must not call getSourceActions at all.
            c.extend([
                LocalGet(3),
                I32Const(unjw_swing::transfer::COPY_OR_MOVE),
                Call(l.import(Import::SwingTransferAllowed)),
                If(E),
                LocalGet(3),
                LocalGet(0),
                LocalGet(1),
                call!(HANDLER, "getSourceActions", SOURCE),
                Call(l.import(Import::SwingTransferAllowed)),
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(HANDLER, "createTransferable", CREATE),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(2),
                LocalGet(4),
                RefNull(NULL_REF),
                call!(
                    CLIP,
                    "setContents",
                    "(Ljava/awt/datatransfer/Transferable;Ljava/awt/datatransfer/ClipboardOwner;)V"
                ),
            ]);
            done!(LocalGet(4), LocalGet(3));
            c.push(Return);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(
                    l.exception(Builtin::IllegalStateException),
                )),
                If(E),
            ]);
            done!(LocalGet(4), I32Const(0));
            c.extend([End, LocalGet(5), Throw(exceptions::TAG), End, End, End]);
            done!(RefNull(NULL_REF), I32Const(0));
        }
        (HANDLER, "importData" | "canImport") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(SUPPORT, "getComponent", "()Ljava/awt/Component;"),
                LocalTee(2),
                instance!(),
                If(BlockType::Result(ValType::I32)),
                LocalGet(0),
                LocalGet(2),
                LocalGet(1),
            ]);
            if key == "importData" {
                c.extend([
                    call!(
                        SUPPORT,
                        "getTransferable",
                        "()Ljava/awt/datatransfer/Transferable;"
                    ),
                    call!(HANDLER, key, READ),
                ]);
            } else {
                c.extend([
                    call!(SUPPORT, "getDataFlavors", FLAVORS),
                    call!(HANDLER, key, CAN),
                ]);
            }
            c.extend([Else, I32Const(0), End]);
        }
        (COMMAND, "<init>") => {
            save!("name", STRING, LocalGet(1));
            save!("action", "I", LocalGet(2));
        }
        (COMMAND, "getValue") => {
            c.extend([
                LocalGet(1),
                lit!(unjw_swing::action::NAME),
                RefEq,
                If(BlockType::Result(PAYLOAD)),
            ]);
            load!("name", STRING);
            c.extend([Else, RefNull(NULL_REF), End]);
        }
        (COMMAND, "isEnabled") => c.push(I32Const(1)),
        (
            COMMAND,
            "setEnabled"
            | "putValue"
            | "addPropertyChangeListener"
            | "removePropertyChangeListener",
        ) => {}
        (COMMAND, "accept") => c.extend([
            LocalGet(1),
            instance!(),
            If(BlockType::Result(ValType::I32)),
            LocalGet(1),
            call!(COMPONENT, "getTransferHandler", GET),
            RefIsNull,
            I32Eqz,
            Else,
            I32Const(1),
            End,
        ]),
        (COMMAND, "actionPerformed") => {
            let cache = global!("clipboard", CLIPBOARD);
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
                instance!(),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(COMPONENT, "getTransferHandler", GET),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                GlobalGet(cache),
                RefIsNull,
                If(E),
            ]);
            init!(
                CLIP,
                "(Ljava/lang/String;)V",
                4,
                lit!("Sandboxed Component Clipboard")
            );
            c.extend([LocalGet(4), GlobalSet(cache), End]);
            load!("action", "I");
            c.push(LocalSet(7));
            c.push(Block(E));
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(7),
                If(E),
                LocalGet(3),
                LocalGet(2),
                GlobalGet(cache),
                LocalGet(7),
                call!(HANDLER, "exportToClipboard", EXPORT),
                Return,
                End,
                GlobalGet(cache),
                RefNull(NULL_REF),
                call!(
                    CLIP,
                    "getContents",
                    "(Ljava/lang/Object;)Ljava/awt/datatransfer/Transferable;"
                ),
                LocalSet(5),
                Br(2),
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(6),
                RefTestNonNull(HeapType::Concrete(
                    l.exception(Builtin::IllegalStateException),
                )),
                If(E),
                Call(l.call(
                    class,
                    &method(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                    false,
                )?),
                LocalGet(2),
                call!(laf::LAF, "provideErrorFeedback", "(Ljava/awt/Component;)V"),
                Return,
                End,
                LocalGet(6),
                Throw(exceptions::TAG),
                End,
                LocalGet(5),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            init!(SUPPORT, SUPPORT_INIT, 6, LocalGet(2), LocalGet(5));
            c.extend([
                LocalGet(3),
                LocalGet(6),
                call!(HANDLER, "importData", SUPPORTED),
                Drop,
                End,
            ]);
        }
        _ => bail!("unsupported transfer method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
