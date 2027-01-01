//! Preserve a nested desktop's active child without keeping a removed child alive.
use super::*;
use unjw_swing::api::{frame::desktop::*, layers::LAYERS};
const WEAK: &str = "java/lang/ref/WeakReference";
const LISTEN: &str = "(Ljava/lang/String;Ljava/beans/PropertyChangeListener;)V";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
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
    macro_rules! parent {
        () => {
            Call(
                l.special_call(class, &method(LAYERS, k, &m.descriptor), false)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match k {
        "<init>" => put!("desktop", PANE_REF, LocalGet(1)),
        "propertyChange" => {
            get!("desktop", PANE_REF);
            c.extend([
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getNewValue",
                    "()Ljava/lang/Object;"
                ),
                call!("java/lang/Boolean", "equals", "(Ljava/lang/Object;)Z"),
                call!(PANE, "updateNestedSelection", "(Z)V"),
            ]);
        }
        "addNotify" => {
            locals.extend([PAYLOAD; 2]);
            let frame = l.classes.load(FRAME)?;
            let ty = l.allocate(class, NESTED)?;
            let ctor = l
                .construct(class, &method(NESTED, "<init>", INIT_NESTED), ty, ty)?
                .context("nested desktop listener")?;
            c.extend([
                LocalGet(0),
                parent!(),
                Call(l.class_mirror(frame).1),
                LocalGet(0),
                stat!(
                    "javax/swing/SwingUtilities",
                    "getAncestorOfClass",
                    "(Ljava/lang/Class;Ljava/awt/Component;)Ljava/awt/Container;"
                ),
                LocalSet(1),
            ]);
            put!("enclosingFrame", TYPE, LocalGet(1));
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                l.new_object(ty),
                LocalTee(2),
                LocalGet(0),
                Call(ctor),
            ]);
            put!("enclosingSelection", PCL, LocalGet(2));
            c.extend([
                LocalGet(1),
                lit!("selected"),
                LocalGet(2),
                call!(FRAME, "addPropertyChangeListener", LISTEN),
                End,
            ]);
        }
        "removeNotify" => {
            locals.push(PAYLOAD);
            get!("enclosingFrame", TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                lit!("selected"),
            ]);
            get!("enclosingSelection", PCL);
            c.push(call!(FRAME, "removePropertyChangeListener", LISTEN));
            for (key, sig) in [
                ("enclosingFrame", TYPE),
                ("enclosingSelection", PCL),
                ("suspendedSelection", WEAK_REF),
            ] {
                put!(key, sig, RefNull(NULL_REF));
            }
            c.extend([End, LocalGet(0), parent!()]);
        }
        "updateNestedSelection" => {
            locals.extend([PAYLOAD; 2]);
            let weak = l.allocate(class, WEAK)?;
            let ctor = l
                .construct(
                    class,
                    &method(WEAK, "<init>", "(Ljava/lang/Object;)V"),
                    weak,
                    weak,
                )?
                .context("suspended frame")?;
            c.extend([
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(1),
                I32Eqz,
                If(E),
                LocalGet(0),
                call!(PANE, "getSelectedFrame", GET),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(FRAME, "isSelected", "()Z"),
                If(E),
                LocalGet(2),
                I32Const(0),
                call!(FRAME, "setSelected", "(Z)V"),
                l.new_object(weak),
                LocalTee(3),
                LocalGet(2),
                Call(ctor),
            ]);
            put!("suspendedSelection", WEAK_REF, LocalGet(3));
            c.extend([End, Else]);
            get!("suspendedSelection", WEAK_REF);
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(WEAK, "get", "()Ljava/lang/Object;"),
                LocalSet(2),
            ]);
            put!("suspendedSelection", WEAK_REF, RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                call!(PANE, "getSelectedFrame", GET),
                RefIsNull,
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                I32And,
                If(E),
                LocalGet(2),
                call!(FRAME, "getDesktopPane", GET_PANE),
                LocalGet(0),
                RefEq,
                If(E),
                LocalGet(2),
                call!(FRAME, "isShowing", "()Z"),
                If(E),
                LocalGet(2),
                I32Const(1),
                call!(FRAME, "setSelected", "(Z)V"),
                End,
                End,
                End,
                End,
                Return,
                End,
                Unreachable,
                End,
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/beans/PropertyVetoException")?,
                )),
                I32Eqz,
                If(E),
                LocalGet(2),
                Throw(exceptions::TAG),
                End,
            ]);
        }
        "paramString" => {
            locals.push(PAYLOAD);
            let concat = call!(
                "java/lang/String",
                "concat",
                "(Ljava/lang/String;)Ljava/lang/String;"
            );
            c.extend([
                LocalGet(0),
                parent!(),
                lit!(",desktopManager="),
                concat.clone(),
            ]);
            get!("desktopManager", MANAGER_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!(""),
                Else,
                LocalGet(1),
                stat!(
                    "java/lang/String",
                    "valueOf",
                    "(Ljava/lang/Object;)Ljava/lang/String;"
                ),
                End,
                concat,
            ]);
        }
        _ => bail!("unknown desktop method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
