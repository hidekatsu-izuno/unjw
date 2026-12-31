//! AWT hierarchy callbacks, coordinates and mouse state for SwingUtilities.
use super::*;
use crate::java::classfile::swing::{UTILITIES, component::COMPONENT, hierarchy::*};
const EMPTY: BlockType = BlockType::Empty;
const POINT: &str = "java/awt/Point";
const RECT: &str = "java/awt/Rectangle";
const AWT: &str = "java/awt/Component";
const WINDOW: &str = "(Ljava/awt/Component;)Ljava/awt/Window;";
const SCREEN: &str = "(Ljava/awt/Point;Ljava/awt/Component;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    let name = m.name.as_str();
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $key, $desc), false)?.0)
        };
    }
    macro_rules! utility {
        ($key:expr,$desc:expr) => {
            Call(l.call(class, &method(UTILITIES, $key, $desc), false)?)
        };
    }
    macro_rules! new {
        ($ty:expr,$desc:expr,$dst:expr) => {{
            let id = l.allocate(class, $ty)?;
            let ctor = l
                .construct(class, &method($ty, "<init>", $desc), id, id)?
                .context("coordinate constructor")?;
            c.extend([l.new_object(id), LocalTee($dst)]);
            Call(ctor)
        }};
    }
    macro_rules! coord {
        ($ty:expr,$key:expr,$src:expr) => {
            field(
                l.classes.load($ty)?,
                slot(l, class, m, $ty, $key, "I")?,
                $src,
                &mut c,
            )
        };
    }
    match name {
        "getAccessibleIndexInParent"
        | "getAccessibleChild"
        | "getAccessibleChildrenCount"
        | "getAccessibleStateSet" => {
            nonnull(0, l, &mut c);
            c.extend([
                LocalGet(0),
                invoke!(
                    AWT,
                    "getAccessibleContext",
                    "()Ljavax/accessibility/AccessibleContext;"
                ),
            ]);
            if name == "getAccessibleChild" {
                c.push(LocalGet(1));
            }
            c.push(invoke!(
                "javax/accessibility/AccessibleContext",
                name,
                &m.descriptor.replace("Ljava/awt/Component;", "")
            ));
        }
        "refreshTree" => {
            for key in ["invalidate", "validate", "repaint"] {
                c.extend([LocalGet(0), invoke!(AWT, key, "()V")]);
            }
        }
        "updateComponentTreeUI" | "getDeepestComponentAt" => {
            let update = name == "updateComponentTreeUI";
            nonnull(0, l, &mut c);
            c.extend([
                LocalGet(0),
                I32Const(i32::from(update)),
                if update { I32Const(0) } else { LocalGet(1) },
                if update { I32Const(0) } else { LocalGet(2) },
            ]);
            for ty in ["java/awt/Container", COMPONENT] {
                let id = l.classes.load(ty)?;
                c.push(Call(l.class_mirror(id).1));
            }
            for (ty, key, desc) in [
                ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                (
                    "java/awt/Container",
                    "getComponents",
                    "()[Ljava/awt/Component;",
                ),
                (AWT, "isVisible", "()Z"),
                (AWT, "contains", "(II)Z"),
                (AWT, "getLocation", "()Ljava/awt/Point;"),
                (AWT, "getComponentAt", "(II)Ljava/awt/Component;"),
                (COMPONENT, "updateUI", "()V"),
                (
                    COMPONENT,
                    "getComponentPopupMenu",
                    "()Ljavax/swing/JPopupMenu;",
                ),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, desc), false)?.0,
                ));
            }
            for (key, desc) in [HELPERS[3], HELPERS[1], HELPERS[2]] {
                c.push(RefFunc(l.call(
                    class,
                    &method(UTILITIES, key, desc),
                    false,
                )?));
            }
            c.push(Call(l.import(Import::SwingComponentTree)));
            if update {
                c.push(Drop);
            }
        }

        "pointX" | "pointY" => coord!(POINT, if name == "pointX" { "x" } else { "y" }, 0),
        "screenLocation" => {
            locals.push(PAYLOAD);
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(0),
                invoke!(AWT, "getLocationOnScreen", "()Ljava/awt/Point;"),
                Return,
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/awt/IllegalComponentStateException")?,
                )),
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                Throw(exceptions::TAG),
            ]);
        }
        "computeStringWidth" => c.extend([
            LocalGet(0),
            LocalGet(1),
            invoke!(
                "java/awt/FontMetrics",
                "stringWidth",
                "(Ljava/lang/String;)I"
            ),
        ]),
        "isLeftMouseButton" | "isMiddleMouseButton" | "isRightMouseButton" => {
            nonnull(0, l, &mut c);
            for getter in ["getID", "getButton", "getModifiersEx"] {
                c.extend([
                    LocalGet(0),
                    invoke!("java/awt/event/MouseEvent", getter, "()I"),
                ]);
            }
            c.extend([
                I32Const(match name {
                    "isLeftMouseButton" => 1,
                    "isMiddleMouseButton" => 2,
                    _ => 3,
                }),
                Call(l.import(Import::SwingMouseButton)),
            ]);
        }
        "getLocalBounds" => {
            nonnull(0, l, &mut c);
            locals.push(PAYLOAD);
            let init = new!(RECT, "(Ljava/awt/Rectangle;)V", 1);
            c.extend([
                LocalGet(0),
                invoke!(AWT, "getBounds", "()Ljava/awt/Rectangle;"),
                init,
            ]);
            let id = l.classes.load(RECT)?;
            for key in ["x", "y"] {
                c.extend([
                    LocalGet(1),
                    cast(id),
                    I32Const(0),
                    store(id, slot(l, class, m, RECT, key, "I")?),
                ]);
            }
            c.push(LocalGet(1));
        }
        "calculateInnerArea" => {
            locals.extend([
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
            ]);
            c.extend([
                LocalGet(0),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                invoke!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(2),
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
            ]);
            let init = new!(RECT, "()V", 1);
            c.extend([
                init,
                End,
                I32Const(4),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                LocalGet(0),
                invoke!(AWT, "getWidth", "()I"),
                LocalGet(0),
                invoke!(AWT, "getHeight", "()I"),
            ]);
            for key in ["top", "left", "bottom", "right"] {
                coord!("java/awt/Insets", key, 2);
            }
            c.extend([
                Call(l.import(Import::SwingRectangle)),
                Drop,
                LocalSet(6),
                LocalSet(5),
                LocalSet(4),
                LocalSet(3),
            ]);
            let id = l.classes.load(RECT)?;
            for (i, key) in ["x", "y", "width", "height"].into_iter().enumerate() {
                c.extend([
                    LocalGet(1),
                    cast(id),
                    LocalGet(3 + i as u32),
                    store(id, slot(l, class, m, RECT, key, "I")?),
                ]);
            }
            c.push(LocalGet(1));
        }
        "convertPoint" if m.descriptor == CONVERT => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                RefIsNull,
                LocalGet(2),
                RefIsNull,
                I32And,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
            ]);
            for (index, other, which) in [(0, 2, "Source"), (2, 0, "Destination")] {
                c.extend([
                    LocalGet(index),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(other),
                    utility!("getWindowAncestor", WINDOW),
                    LocalTee(index),
                    RefIsNull,
                    If(EMPTY),
                ]);
                let msg = format!("{which} component not connected to component tree hierarchy");
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Error),
                    Call(l.string_literal(&msg.encode_utf16().collect::<Vec<_>>()).1),
                    &mut c,
                );
                c.extend([End, End]);
                if index == 0 {
                    nonnull(1, l, &mut c);
                    let init = new!(POINT, "(Ljava/awt/Point;)V", 3);
                    c.extend([
                        LocalGet(1),
                        init,
                        LocalGet(3),
                        LocalGet(0),
                        utility!("convertPointToScreen", SCREEN),
                    ]);
                }
            }
            c.extend([
                LocalGet(3),
                LocalGet(2),
                utility!("convertPointFromScreen", SCREEN),
                LocalGet(3),
            ]);
        }
        "convertPoint" => {
            locals.push(PAYLOAD);
            let init = new!(POINT, "(II)V", 4);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                init,
                LocalGet(0),
                LocalGet(4),
                LocalGet(3),
                utility!("convertPoint", CONVERT),
            ]);
        }
        "convertRectangle" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            nonnull(1, l, &mut c);
            c.push(LocalGet(0));
            coord!(RECT, "x", 1);
            coord!(RECT, "y", 1);
            c.extend([
                LocalGet(2),
                utility!(
                    "convertPoint",
                    "(Ljava/awt/Component;IILjava/awt/Component;)Ljava/awt/Point;"
                ),
                LocalSet(3),
            ]);
            let init = new!(RECT, "(IIII)V", 4);
            coord!(POINT, "x", 3);
            coord!(POINT, "y", 3);
            coord!(RECT, "width", 1);
            coord!(RECT, "height", 1);
            c.extend([init, LocalGet(4)]);
        }
        _ => {
            let op = match name {
                "getAncestorOfClass" => 0,
                "getAncestorNamed" => 1,
                "isDescendingFrom" => 2,
                "getWindowAncestor" | "windowForComponent" => 3,
                "getRoot" => 4,
                "convertPointToScreen" | "convertPointFromScreen" => 5,
                _ => bail!("unexpected hierarchy method {m:?}"),
            };
            if op == 2 {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    RefEq,
                    If(EMPTY),
                    I32Const(1),
                    Return,
                    End,
                ]);
            }
            if matches!(op, 2 | 3 | 5) {
                nonnull(0, l, &mut c);
            }
            if op == 5 {
                nonnull(1, l, &mut c);
            }
            c.extend([
                I32Const(op),
                LocalGet(if matches!(op, 0 | 1 | 5) { 1 } else { 0 }),
                match op {
                    0 | 1 => LocalGet(0),
                    2 => LocalGet(1),
                    _ => RefNull(NULL_REF),
                },
            ]);
            for ty in ["java/awt/Window", "java/applet/Applet"] {
                let id = l.classes.load(ty)?;
                c.push(Call(l.class_mirror(id).1));
            }
            for (ty, key, desc) in [
                (AWT, "getParent", "()Ljava/awt/Container;"),
                ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                (AWT, "getName", "()Ljava/lang/String;"),
                ("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                (AWT, "getX", "()I"),
                (AWT, "getY", "()I"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, desc), false)?.0,
                ));
            }
            for &(key, desc) in &HELPERS[..3] {
                c.push(RefFunc(l.call(
                    class,
                    &method(UTILITIES, key, desc),
                    false,
                )?));
            }
            c.push(Call(l.import(Import::SwingHierarchy)));
            if op == 5 {
                locals.extend([ValType::I32, ValType::I32]);
                c.extend([LocalSet(3), LocalSet(2), Drop]);
                let id = l.classes.load(POINT)?;
                for (key, index) in [("x", 2), ("y", 3)] {
                    c.extend([LocalGet(0), cast(id)]);
                    coord!(POINT, key, 0);
                    c.extend([
                        LocalGet(index),
                        if name == "convertPointToScreen" {
                            I32Add
                        } else {
                            I32Sub
                        },
                        store(id, slot(l, class, m, POINT, key, "I")?),
                    ]);
                }
            } else {
                c.extend([Drop, Drop]);
                if op == 2 {
                    c.extend([RefIsNull, I32Eqz]);
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
