//! Give visible, enabled menu bars a final chance at an unhandled keystroke.
//! Only bars registered with the current enclosing window can claim it.
use super::*;
use unjw_swing::api::{component::COMPONENT, frame::FRAME, keyboard::BINDING, root::MENU};
const E: BlockType = BlockType::Empty;
const COMP: &str = "java/awt/Component";
const WINDOW: &str = "java/awt/Window";
const VECTOR: &str = "java/util/Vector";
const ADD: &str = "(Ljava/lang/Object;)Z";
const KEY: &str = "java/awt/event/KeyEvent";
const PARENT: &str = "()Ljava/awt/Container;";
const TOP: &str = "Ljava/awt/Container;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    let bars = l
        .field(
            class,
            m,
            &FieldRef {
                class: MENU.into(),
                name: "registeredBars".into(),
                descriptor: "Ljava/util/Vector;".into(),
            },
            true,
            true,
        )?
        .index;
    let top = slot(l, class, m, MENU, "registrationRoot", TOP)?;
    match k {
        "addNotify" | "removeNotify" => {
            nonnull(0, l, &mut c);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(COMPONENT, k, "()V"), false)?
                        .0,
                ),
                GlobalGet(bars),
                RefIsNull,
                I32Eqz,
                If(E),
                GlobalGet(bars),
                LocalGet(0),
                call!(VECTOR, "remove", ADD),
                Drop,
                End,
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, top),
            ]);
            if k == "addNotify" {
                locals.extend([PAYLOAD; 2]);
                let vector = l.allocate(class, VECTOR)?;
                let init = l
                    .construct(class, &method(VECTOR, "<init>", "()V"), vector, vector)?
                    .context("menu bar registry")?;
                c.extend([
                    LocalGet(0),
                    LocalSet(1),
                    Block(E),
                    Loop(E),
                    LocalGet(1),
                    call!(COMP, "getParent", PARENT),
                    LocalTee(1),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                ]);
                for ty in [FRAME, "java/applet/Applet"] {
                    c.extend([
                        LocalGet(1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                        BrIf(1),
                    ]);
                }
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(WINDOW)?)),
                    If(E),
                    LocalGet(1),
                    call!(WINDOW, "isFocusableWindow", "()Z"),
                    BrIf(2),
                    End,
                    Br(0),
                    End,
                    End,
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, top),
                    GlobalGet(bars),
                    RefIsNull,
                    If(E),
                    l.new_object(vector),
                    LocalTee(2),
                    Call(init),
                    LocalGet(2),
                    GlobalSet(bars),
                    End,
                    GlobalGet(bars),
                    LocalGet(0),
                    call!(VECTOR, "add", ADD),
                    Drop,
                ]);
            }
        }
        "routeMenus" => {
            // source, event, stroke, pressed, bar index, bar
            locals.extend([ValType::I32, PAYLOAD]);
            c.extend([
                GlobalGet(bars),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                Block(E),
                Loop(E),
                LocalGet(0),
                RefIsNull,
                BrIf(1),
                I32Const(0),
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(4),
                GlobalGet(bars),
                call!(VECTOR, "size", "()I"),
                I32GeU,
                BrIf(1),
                GlobalGet(bars),
                LocalGet(4),
                call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                LocalSet(5),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
            ]);
            field(class, top, 5, &mut c);
            c.extend([
                LocalGet(0),
                RefEq,
                I32Eqz,
                BrIf(0),
                LocalGet(5),
                call!(COMP, "isShowing", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(5),
                call!(COMP, "isEnabled", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(5),
                LocalGet(2),
                LocalGet(1),
                I32Const(2),
                LocalGet(3),
                call!(MENU, "processKeyBinding", BINDING),
                If(E),
                LocalGet(1),
                call!(KEY, "consume", "()V"),
                End,
                LocalGet(1),
                call!(KEY, "isConsumed", "()Z"),
                If(E),
                I32Const(1),
                Return,
                End,
                Br(0),
                End,
                End,
                LocalGet(0),
                call!(COMP, "getParent", PARENT),
                LocalSet(0),
                Br(0),
                End,
                End,
                I32Const(0),
            ]);
        }
        _ => bail!("unknown menu registration method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
