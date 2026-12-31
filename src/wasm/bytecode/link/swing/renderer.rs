//! Bind reusable cell renderers to public AWT drawing operations.
use super::*;
use crate::java::classfile::swing::{UTILITIES, component::COMPONENT, renderer::*};
const EMPTY: BlockType = BlockType::Empty;
const ADD: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
const PARENT: &str = "()Ljava/awt/Container;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let utility = m.class == UTILITIES;
    if !utility {
        nonnull(0, l, &mut c);
    }
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), false)?
                    .0,
            )
        };
    }
    match (m.name.as_str(), m.descriptor.as_str()) {
        ("<init>", _) => {
            let base = l.classes.load(CONTAINER)?;
            if let Some(init) =
                l.construct(class, &method(CONTAINER, "<init>", "()V"), base, class)?
            {
                c.extend([LocalGet(0), Call(init)]);
            }
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                invoke!(CONTAINER, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                LocalGet(0),
                I32Const(0),
                invoke!(AWT, "setVisible", "(Z)V"),
            ]);
        }
        ("invalidate" | "paint" | "update", _) => {}
        ("addImpl", desc) => {
            c.extend([
                LocalGet(1),
                invoke!(AWT, "getParent", PARENT),
                LocalGet(0),
                RefEq,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(
                    l.special_call(class, &method(CONTAINER, "addImpl", desc), false)?
                        .0,
                ),
                End,
            ]);
        }
        ("paintComponent", RECT) => {
            let rect = if utility { 3 } else { 4 };
            nonnull(rect, l, &mut c);
            c.extend((0..rect).map(LocalGet));
            let id = l.classes.load("java/awt/Rectangle")?;
            for key in ["x", "y", "width", "height"] {
                field(
                    id,
                    slot(l, class, m, "java/awt/Rectangle", key, "I")?,
                    rect,
                    &mut c,
                );
            }
            c.push(if utility {
                Call(l.call(class, &method(UTILITIES, "paintComponent", COORDS), false)?)
            } else {
                invoke!(PANE, "paintComponent", COORDS)
            });
        }
        ("paintComponent", COORDS) => {
            if utility {
                let id = l.allocate(class, PANE)?;
                let ctor = l
                    .construct(class, &method(PANE, "<init>", "()V"), id, id)?
                    .context("renderer pane")?;
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    invoke!(AWT, "getParent", PARENT),
                    LocalTee(7),
                    RefTestNonNull(HeapType::Concrete(id)),
                    I32Eqz,
                    If(EMPTY),
                    l.new_object(id),
                    LocalTee(7),
                    Call(ctor),
                    LocalGet(7),
                    LocalGet(1),
                    invoke!(CONTAINER, "add", ADD),
                    Drop,
                    End,
                    LocalGet(7),
                    invoke!(AWT, "getParent", PARENT),
                    LocalGet(2),
                    RefEq,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(7),
                    invoke!(CONTAINER, "add", ADD),
                    Drop,
                    End,
                    LocalGet(7),
                ]);
            }
            c.extend((0..if utility { 7 } else { 8 }).map(LocalGet));
            c.extend([I32Const(0), invoke!(PANE, "paintComponent", VALIDATE)]);
        }
        ("attachRenderer", _) => {
            c.extend([
                LocalGet(1),
                invoke!(AWT, "getParent", PARENT),
                LocalGet(0),
                RefEq,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                invoke!(CONTAINER, "add", ADD),
                Drop,
                End,
            ]);
        }
        ("clearBackground", _) => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                invoke!(GRAPHICS, "getColor", "()Ljava/awt/Color;"),
                LocalSet(7),
                LocalGet(1),
                LocalGet(2),
                invoke!(AWT, "getBackground", "()Ljava/awt/Color;"),
                invoke!(GRAPHICS, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                invoke!(GRAPHICS, "fillRect", "(IIII)V"),
                LocalGet(1),
                LocalGet(7),
                invoke!(GRAPHICS, "setColor", "(Ljava/awt/Color;)V"),
            ]);
        }
        ("paintComponent", VALIDATE) => {
            // AWT callbacks retain ownership of both the Graphics and the child.
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                Call(
                    l.special_call(class, &method(PANE, "clearBackground", CLEAR), false)?
                        .0,
                ),
                Return,
                End,
            ]);
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
            c.extend((4..9).map(LocalGet));
            c.extend([
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
            ]);
            for (owner, key, desc) in [
                (AWT, "setBounds", "(IIII)V"),
                (AWT, "validate", "()V"),
                (COMPONENT, "isDoubleBuffered", "()Z"),
                (COMPONENT, "setDoubleBuffered", "(Z)V"),
                (GRAPHICS, "create", "(IIII)Ljava/awt/Graphics;"),
                (AWT, "paint", "(Ljava/awt/Graphics;)V"),
                (GRAPHICS, "dispose", "()V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(owner, key, desc), false)?.0,
                ));
            }
            c.extend([
                RefFunc(
                    l.special_call(
                        class,
                        &method(PANE, "attachRenderer", "(Ljava/awt/Component;)V"),
                        false,
                    )?
                    .0,
                ),
                Call(l.import(Import::SwingRenderCell)),
            ]);
        }
        _ => bail!("unexpected renderer method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
