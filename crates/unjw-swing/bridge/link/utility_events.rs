//! SwingUtilities coordinates and accessibility hit tests.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    accessible::BASE_CONTEXT,
    jlist::HIT,
    layer::LAYER,
    menu::{GET_MENU, MOUSE as DRAG, MOUSE_BASE as MOUSE},
    viewport,
};
const COMP: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const WHEEL: &str = "java/awt/event/MouseWheelEvent";
const PARENT: &str = "()Ljava/awt/Container;";
const POINT: &str = "java/awt/Point";
const CTX: &str = "javax/accessibility/AccessibleContext";
const ACCESS: &str = "javax/accessibility/Accessible";
const ITEM: &str = "javax/accessibility/AccessibleComponent";
const GET: &str = "()Ljavax/accessibility/AccessibleContext;";
const GET_ITEM: &str = "()Ljavax/accessibility/AccessibleComponent;";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ITEM | ACCESS))?
                    .0,
            )
        };
    }
    macro_rules! coord {
        ($i:expr,$axis:expr) => {
            field(
                l.classes.load(POINT)?,
                read_slot(l, class, m, POINT, $axis, "I")?,
                $i,
                &mut c,
            )
        };
    }
    match k {
        "getUnwrappedView" | "getUnwrappedParent" => {
            let view = k == "getUnwrappedView";
            nonnull(0, l, &mut c);
            c.extend([
                LocalGet(0),
                if view {
                    call!(viewport::VIEW, "getView", viewport::GET_VIEW)
                } else {
                    call!(COMP, "getParent", PARENT)
                },
                LocalSet(0),
                Block(E),
                Loop(E),
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(LAYER)?)),
                I32Eqz,
                BrIf(1),
                LocalGet(0),
                if view {
                    call!(LAYER, "getView", viewport::GET_VIEW)
                } else {
                    call!(COMP, "getParent", PARENT)
                },
                LocalSet(0),
                Br(0),
                End,
                End,
                LocalGet(0),
            ]);
        }
        "findFocusOwner" => {
            let manager = "java/awt/KeyboardFocusManager";
            locals.extend([PAYLOAD; 2]);
            c.extend([
                Call(l.call(
                    class,
                    &method(
                        manager,
                        "getCurrentKeyboardFocusManager",
                        "()Ljava/awt/KeyboardFocusManager;",
                    ),
                    false,
                )?),
                call!(manager, "getFocusOwner", viewport::GET_VIEW),
                LocalTee(1),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                RefIsNull,
                BrIf(1),
                LocalGet(2),
                LocalGet(0),
                RefEq,
                If(E),
                LocalGet(1),
                Return,
                End,
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/awt/Window")?)),
                BrIf(1),
                LocalGet(2),
                call!(COMP, "getParent", PARENT),
                LocalSet(2),
                Br(0),
                End,
                End,
                RefNull(NULL_REF),
            ]);
        }
        "convertMouseEvent" => {
            locals.extend([PAYLOAD; 3]);
            nonnull(1, l, &mut c);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(MOUSE, "getX", "()I"),
                LocalGet(1),
                call!(MOUSE, "getY", "()I"),
                LocalGet(2),
                Call(l.call(
                    class,
                    &method(
                        UTILITIES,
                        "convertPoint",
                        "(Ljava/awt/Component;IILjava/awt/Component;)Ljava/awt/Point;",
                    ),
                    false,
                )?),
                LocalSet(3),
                LocalGet(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                Else,
                LocalGet(2),
                End,
                LocalSet(4),
            ]);
            for (ty, sig) in [
                (WHEEL, "(Ljava/awt/Component;IJIIIIIIZIIID)V"),
                (
                    DRAG,
                    "(Ljava/awt/Component;IJIIIIIIZ[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V",
                ),
                (MOUSE, "(Ljava/awt/Component;IJIIIIIIZI)V"),
            ] {
                let t = l.allocate(class, ty)?;
                let init = l
                    .construct(class, &method(ty, "<init>", sig), t, t)?
                    .context("converted mouse event")?;
                if ty != MOUSE {
                    c.extend([LocalGet(1), RefTestNonNull(HeapType::Concrete(t)), If(E)]);
                }
                c.extend([
                    Call(l.initialize(t)),
                    l.new_object(t),
                    LocalTee(5),
                    LocalGet(4),
                    LocalGet(1),
                    call!(MOUSE, "getID", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getWhen", "()J"),
                    LocalGet(1),
                    call!(MOUSE, "getModifiers", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getModifiersEx", "()I"),
                    I32Or,
                ]);
                coord!(3, "x");
                coord!(3, "y");
                for name in ["getXOnScreen", "getYOnScreen", "getClickCount"] {
                    c.extend([LocalGet(1), call!(MOUSE, name, "()I")]);
                }
                c.extend([LocalGet(1), call!(MOUSE, "isPopupTrigger", "()Z")]);
                match ty {
                    WHEEL => {
                        for name in ["getScrollType", "getScrollAmount", "getWheelRotation"] {
                            c.extend([LocalGet(1), call!(WHEEL, name, "()I")]);
                        }
                        c.extend([LocalGet(1), call!(WHEEL, "getPreciseWheelRotation", "()D")]);
                    }
                    DRAG => c.extend([
                        LocalGet(1),
                        call!(DRAG, "getPath", GET_MENU),
                        LocalGet(1),
                        call!(
                            DRAG,
                            "getMenuSelectionManager",
                            "()Ljavax/swing/MenuSelectionManager;"
                        ),
                    ]),
                    _ => c.extend([LocalGet(1), call!(MOUSE, "getButton", "()I")]),
                }
                c.extend([Call(init), LocalGet(5), Return]);
                if ty != MOUSE {
                    c.push(End);
                }
            }
        }
        "getAccessibleAt" => {
            let context = m.class == BASE_CONTEXT;
            // Context, child index, child, child component, its location, relative point.
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            if context {
                nonnull(0, l, &mut c);
                c.extend([LocalGet(0), LocalSet(2)]);
            } else {
                c.extend([
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(CONT)?)),
                    If(E),
                    LocalGet(0),
                    call!(COMP, "getAccessibleContext", GET),
                    call!(CTX, "getAccessibleComponent", GET_ITEM),
                    LocalGet(1),
                    call!(ITEM, k, HIT),
                    Return,
                    End,
                    LocalGet(0),
                ]);
                let access = l.classes.load(ACCESS)?;
                l.type_test(access, &mut c);
                c.extend([
                    I32Eqz,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(0),
                    call!(ACCESS, "getAccessibleContext", GET),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    LocalGet(0),
                    Return,
                    End,
                ]);
            }
            let point = l.allocate(class, POINT)?;
            let init = l
                .construct(class, &method(POINT, "<init>", "(II)V"), point, point)?
                .context("accessible child point")?;
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(3),
                LocalGet(2),
                call!(CTX, "getAccessibleChildrenCount", "()I"),
                I32GeU,
                BrIf(1),
                LocalGet(2),
                LocalGet(3),
                call!(
                    CTX,
                    "getAccessibleChild",
                    "(I)Ljavax/accessibility/Accessible;"
                ),
                LocalSet(4),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                LocalGet(4),
                RefIsNull,
                BrIf(0),
                LocalGet(4),
                call!(ACCESS, "getAccessibleContext", GET),
                LocalTee(5),
                RefIsNull,
                BrIf(0),
                LocalGet(5),
                call!(CTX, "getAccessibleComponent", GET_ITEM),
                LocalTee(5),
                RefIsNull,
                BrIf(0),
                LocalGet(5),
                call!(ITEM, "isShowing", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(5),
                call!(ITEM, "getLocation", "()Ljava/awt/Point;"),
                LocalSet(6),
                l.new_object(point),
                LocalTee(7),
            ]);
            for axis in ["x", "y"] {
                coord!(1, axis);
                coord!(6, axis);
                c.push(I32Sub);
            }
            c.extend([
                Call(init),
                LocalGet(5),
                LocalGet(7),
                call!(ITEM, "contains", "(Ljava/awt/Point;)Z"),
                If(E),
                LocalGet(4),
                Return,
                End,
                Br(0),
                End,
                End,
            ]);
            if context {
                field(
                    class,
                    read_slot(
                        l,
                        class,
                        m,
                        BASE_CONTEXT,
                        "component",
                        "Ljavax/swing/JComponent;",
                    )?,
                    0,
                    &mut c,
                );
                c.push(LocalTee(4));
                let access = l.classes.load(ACCESS)?;
                l.type_test(access, &mut c);
                // AccessibleAWTContainer falls back to the accessible owner
                // whenever no showing child contains the requested point.
                c.extend([If(E), LocalGet(4), Return, End, RefNull(NULL_REF)]);
            } else {
                c.push(LocalGet(0));
            }
        }
        _ => bail!("unknown Swing utility {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
