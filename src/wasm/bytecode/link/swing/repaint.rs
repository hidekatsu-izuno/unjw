//! Guest references for repaint queues remain reachable through the manager.
use super::*;
use crate::java::classfile::swing::{component::COMPONENT, repaint::*};
const IMAGE: &str = "java/awt/Image";
const VOLATILE: &str = "java/awt/image/VolatileImage";
const MEASURE: &str = "(Ljava/awt/image/ImageObserver;)I";
const AWT: &str = "java/awt/Component";
const MAP: &str = "java/util/IdentityHashMap";
const LIST: &str = "java/util/ArrayList";
const RECTANGLE: &str = "java/awt/Rectangle";
const DIRTY: &str = "Ljava/util/IdentityHashMap;";
const INVALID: &str = "Ljava/util/ArrayList;";
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let name = m.name.as_str();
    let owner = m.class.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! current {
        () => {
            Call(l.call(class, &method(MANAGER, "currentManager", CURRENT), false)?)
        };
    }
    macro_rules! load {
        ($key:expr,$desc:expr) => {
            field(class, slot(l, class, m, owner, $key, $desc)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$desc:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $key, $desc)?),
            ])
        };
    }
    macro_rules! create {
        ($ty:expr,$desc:expr,$local:expr,$args:expr) => {{
            let id = l.allocate(class, $ty)?;
            let init = l
                .construct(class, &method($ty, "<init>", $desc), id, id)?
                .context("repaint constructor")?;
            c.extend([l.new_object(id), LocalTee($local)]);
            c.extend($args);
            c.push(Call(init));
        }};
    }
    macro_rules! post {
        ($manager:expr,$component:expr) => {{
            let idx = next + locals.len() as u32;
            locals.push(PAYLOAD);
            create!(TASK, TASK_INIT, idx, [$manager, $component]);
            c.extend([
                LocalGet(idx),
                Call(l.call(
                    class,
                    &method(
                        "java/awt/EventQueue",
                        "invokeLater",
                        "(Ljava/lang/Runnable;)V",
                    ),
                    false,
                )?),
            ]);
        }};
    }
    if matches!(name, "currentManager" | "setCurrentManager") {
        let setter = name == "setCurrentManager";
        let id = l
            .field(
                class,
                m,
                &FieldRef {
                    class: MANAGER.into(),
                    name: "current".into(),
                    descriptor: MANAGER_TYPE.into(),
                },
                true,
                setter,
            )?
            .index;
        if setter {
            c.extend([LocalGet(0), GlobalSet(id)]);
        } else {
            c.extend([GlobalGet(id), RefIsNull, If(EMPTY)]);
            create!(MANAGER, "()V", 0, []);
            c.extend([LocalGet(0), GlobalSet(id), End, GlobalGet(id)]);
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    nonnull(0, l, &mut c);
    match (owner, name) {
        (COMPONENT, "repaint") if m.descriptor.starts_with("(L") => {
            nonnull(1, l, &mut c);
            c.extend([LocalGet(0), I64Const(0)]);
            let id = l.classes.load(RECTANGLE)?;
            for key in ["x", "y", "width", "height"] {
                field(id, slot(l, class, m, RECTANGLE, key, "I")?, 1, &mut c);
            }
            c.push(invoke!(AWT, "repaint", "(JIIII)V"));
        }
        (COMPONENT, "repaint") => c.extend([
            LocalGet(0),
            current!(),
            LocalGet(0),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            LocalGet(5),
            invoke!(MANAGER, "addDirtyRegion", ADD),
        ]),
        (COMPONENT, "revalidate") => {
            c.extend([
                LocalGet(0),
                invoke!(AWT, "getParent", "()Ljava/awt/Container;"),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                Call(l.call(
                    class,
                    &method("java/awt/EventQueue", "isDispatchThread", "()Z"),
                    false,
                )?),
                If(EMPTY),
                LocalGet(0),
                invoke!(AWT, "invalidate", "()V"),
                LocalGet(0),
                current!(),
                LocalGet(0),
                invoke!(MANAGER, "addInvalidComponent", ONE),
                Else,
            ]);
            load!("revalidateScheduled", "Z");
            c.extend([I32Eqz, If(EMPTY)]);
            put!("revalidateScheduled", "Z", I32Const(1));
            post!(RefNull(NULL_REF), LocalGet(0));
            c.extend([End, End]);
        }
        (TASK, "<init>") => {
            put!("manager", MANAGER_TYPE, LocalGet(1));
            put!("component", "Ljavax/swing/JComponent;", LocalGet(2));
        }
        (TASK, "run") => {
            locals.push(PAYLOAD);
            load!("manager", MANAGER_TYPE);
            c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
            load!("component", "Ljavax/swing/JComponent;");
            let component = l.classes.load(COMPONENT)?;
            let manager = l.classes.load(MANAGER)?;
            c.extend([
                LocalTee(1),
                cast(component),
                I32Const(0),
                store(
                    component,
                    slot(l, class, m, COMPONENT, "revalidateScheduled", "Z")?,
                ),
                LocalGet(1),
                invoke!(AWT, "revalidate", "()V"),
                Else,
                LocalGet(1),
                cast(manager),
                I32Const(0),
                store(manager, slot(l, class, m, MANAGER, "pending", "Z")?),
                LocalGet(1),
                invoke!(MANAGER, "validateInvalidComponents", "()V"),
                LocalGet(1),
                invoke!(MANAGER, "paintDirtyRegions", "()V"),
                End,
            ]);
        }
        (MANAGER, "<init>") => {
            locals.push(PAYLOAD);
            create!(MAP, "()V", 1, []);
            put!("dirty", DIRTY, LocalGet(1));
            create!(LIST, "()V", 1, []);
            put!("invalid", INVALID, LocalGet(1));
            put!("buffering", "Z", I32Const(1));
            create!(MAP, "()V", 1, []);
            put!("buffers", DIRTY, LocalGet(1));
            let ints = l.classes.load("[I")?;
            c.extend([I32Const(3), l.new_array(ints), LocalSet(1)]);
            put!("bufferState", "[I", LocalGet(1));
        }
        (MANAGER, "setDoubleBufferingEnabled") => put!("buffering", "Z", LocalGet(1)),
        (MANAGER, "isDoubleBufferingEnabled") => load!("buffering", "Z"),
        (MANAGER, "setDoubleBufferMaximumSize") => {
            put!("maximum", DIM, LocalGet(1));
            let array = l.classes.load("[Ljava/lang/Object;")?;
            let dimension = l.classes.load("java/awt/Dimension")?;
            load!("buffers", DIRTY);
            c.push(LocalGet(0));
            load!("buffers", DIRTY);
            c.extend([
                invoke!(MAP, "keySet", "()Ljava/util/Set;"),
                Call(
                    l.virtual_call(
                        class,
                        &method("java/util/Set", "toArray", "()[Ljava/lang/Object;"),
                        true,
                    )?
                    .0,
                ),
                cast(array),
            ]);
            for d in ["width", "height"] {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(0),
                    Else,
                ]);
                field(
                    dimension,
                    slot(l, class, m, "java/awt/Dimension", d, "I")?,
                    1,
                    &mut c,
                );
                c.push(End);
            }
            for (ty, key, d) in [
                (MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                (MAP, "remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                (IMAGE, "flush", "()V"),
                (IMAGE, "getWidth", MEASURE),
                (IMAGE, "getHeight", MEASURE),
                (VOLATILE, "getWidth", "()I"),
                (VOLATILE, "getHeight", "()I"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, d), false)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingTrimBuffers)));
        }
        (MANAGER, "resetDoubleBuffer") => {
            load!("bufferState", "[I");
            let ints = l.classes.load("[I")?;
            c.extend([cast(ints), I32Const(2), I32Const(1), ArraySet(ints)]);
        }
        (MANAGER, "getOffscreenBuffer" | "getVolatileOffscreenBuffer") => {
            let volatile = name == "getVolatileOffscreenBuffer";
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            let window = l.classes.load("java/awt/Window")?;
            let component = l.classes.load(COMPONENT)?;
            let dimension = l.classes.load("java/awt/Dimension")?;
            let ints = l.classes.load("[I")?;
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(window)),
                If(EMPTY),
                LocalGet(1),
                LocalSet(4),
                Else,
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/SwingUtilities",
                        "getWindowAncestor",
                        "(Ljava/awt/Component;)Ljava/awt/Window;",
                    ),
                    false,
                )?),
                LocalSet(4),
                End,
                LocalGet(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
                invoke!(AWT, "isOpaque", "()Z"),
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                End,
            ]);
            if volatile {
                c.extend([
                    LocalGet(1),
                    invoke!(
                        AWT,
                        "getGraphicsConfiguration",
                        "()Ljava/awt/GraphicsConfiguration;"
                    ),
                    LocalTee(4),
                    RefIsNull,
                    If(EMPTY),
                    Call(l.call(
                        class,
                        &method(
                            "java/awt/GraphicsEnvironment",
                            "getLocalGraphicsEnvironment",
                            "()Ljava/awt/GraphicsEnvironment;",
                        ),
                        false,
                    )?),
                    invoke!(
                        "java/awt/GraphicsEnvironment",
                        "getDefaultScreenDevice",
                        "()Ljava/awt/GraphicsDevice;"
                    ),
                    invoke!(
                        "java/awt/GraphicsDevice",
                        "getDefaultConfiguration",
                        "()Ljava/awt/GraphicsConfiguration;"
                    ),
                    LocalSet(4),
                    End,
                    I32Const(2),
                    LocalSet(6),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalSet(4),
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(component)),
                    LocalSet(6),
                ]);
            }
            c.extend([
                LocalGet(0),
                invoke!(
                    MANAGER,
                    "getDoubleBufferMaximumSize",
                    "()Ljava/awt/Dimension;"
                ),
                LocalSet(5),
            ]);
            load!("buffers", DIRTY);
            c.extend([LocalGet(4), LocalGet(if volatile { 4 } else { 1 })]);
            load!("bufferState", "[I");
            c.extend([cast(ints), LocalGet(6)]);
            for d in ["width", "height"] {
                field(
                    dimension,
                    slot(l, class, m, "java/awt/Dimension", d, "I")?,
                    5,
                    &mut c,
                );
            }
            c.extend([LocalGet(2), LocalGet(3)]);
            for (ty, key, desc) in [
                (MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                (
                    MAP,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                ),
                (IMAGE, "flush", "()V"),
                (VOLATILE, "getWidth", "()I"),
                (VOLATILE, "getHeight", "()I"),
                if volatile {
                    (
                        "java/awt/GraphicsConfiguration",
                        "createCompatibleVolatileImage",
                        "(II)Ljava/awt/image/VolatileImage;",
                    )
                } else {
                    (AWT, "createImage", "(II)Ljava/awt/Image;")
                },
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, desc), false)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingBuffer)));
            if !volatile {
                c.extend([
                    LocalSet(7),
                    LocalGet(6),
                    If(EMPTY),
                    LocalGet(1),
                    cast(component),
                    I32Const(1),
                    store(
                        component,
                        slot(l, class, m, COMPONENT, "createdDoubleBuffer", "Z")?,
                    ),
                    End,
                    LocalGet(7),
                ]);
            }
        }

        (MANAGER, "getDoubleBufferMaximumSize") => {
            locals.push(PAYLOAD);
            load!("maximum", DIM);
            c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
            create!(
                "java/awt/Dimension",
                "(II)V",
                1,
                [I32Const(i32::MAX), I32Const(i32::MAX)]
            );
            put!("maximum", DIM, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        (MANAGER, "toString") => {
            load!("dirty", DIRTY);
            c.push(invoke!(
                "java/lang/Object",
                "toString",
                "()Ljava/lang/String;"
            ));
        }
        (MANAGER, "markCompletelyDirty") => c.extend([
            LocalGet(0),
            LocalGet(1),
            I32Const(0),
            I32Const(0),
            I32Const(i32::MAX),
            I32Const(i32::MAX),
            invoke!(MANAGER, "addDirtyRegion", ADD),
        ]),
        (MANAGER, "markCompletelyClean") => {
            load!("dirty", DIRTY);
            c.extend([
                LocalGet(1),
                invoke!(MAP, "remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                Drop,
            ]);
        }
        (MANAGER, "getDirtyRegion") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            load!("dirty", DIRTY);
            c.extend([
                LocalGet(1),
                invoke!(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
            ]);
            create!(RECTANGLE, "()V", 3, []);
            c.push(Else);
            create!(RECTANGLE, "(Ljava/awt/Rectangle;)V", 3, [LocalGet(2)]);
            c.extend([End, LocalGet(3)]);
        }
        (MANAGER, "isCompletelyDirty") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                invoke!(
                    MANAGER,
                    "getDirtyRegion",
                    "(Ljavax/swing/JComponent;)Ljava/awt/Rectangle;"
                ),
                LocalSet(2),
            ]);
            let rect = l.classes.load(RECTANGLE)?;
            for dimension in ["width", "height"] {
                field(
                    rect,
                    slot(l, class, m, RECTANGLE, dimension, "I")?,
                    2,
                    &mut c,
                );
                c.extend([I32Const(i32::MAX), I32Eq]);
            }
            c.push(I32And);
        }
        (MANAGER, "removeInvalidComponent") => {
            load!("invalid", INVALID);
            c.extend([
                LocalGet(1),
                invoke!(LIST, "remove", "(Ljava/lang/Object;)Z"),
                Drop,
            ]);
        }
        (MANAGER, "validateInvalidComponents") => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            load!("invalid", INVALID);
            c.push(LocalSet(1));
            create!(LIST, "()V", 2, []);
            put!("invalid", INVALID, LocalGet(2));
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(1),
                invoke!(LIST, "size", "()I"),
                I32GeU,
                BrIf(1),
                LocalGet(1),
                LocalGet(3),
                invoke!(LIST, "get", "(I)Ljava/lang/Object;"),
                invoke!(AWT, "validate", "()V"),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
        }
        (MANAGER, "addInvalidComponent" | "addDirtyRegion") => {
            let validate = name == "addInvalidComponent";
            if !validate {
                locals.extend([PAYLOAD, PAYLOAD]);
                for arg in [4, 5] {
                    c.extend([LocalGet(arg), I32Const(0), I32LeS, If(EMPTY), Return, End]);
                }
                c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
                for getter in ["getWidth", "getHeight"] {
                    c.extend([
                        LocalGet(1),
                        invoke!(AWT, getter, "()I"),
                        I32Const(0),
                        I32LeS,
                        If(EMPTY),
                        Return,
                        End,
                    ]);
                }
                load!("dirty", DIRTY);
                c.extend([
                    LocalGet(1),
                    invoke!(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    LocalSet(6),
                ]);
                create!(
                    RECTANGLE,
                    "(IIII)V",
                    7,
                    [LocalGet(2), LocalGet(3), LocalGet(4), LocalGet(5)]
                );
                c.extend([
                    LocalGet(6),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(6),
                    LocalGet(7),
                    invoke!(RECTANGLE, "add", "(Ljava/awt/Rectangle;)V"),
                    Return,
                    End,
                ]);
            }
            c.extend([LocalGet(1), I32Const(i32::from(validate))]);
            for ty in [
                "java/awt/Window",
                "java/applet/Applet",
                "java/awt/Frame",
                "javax/swing/CellRendererPane",
            ] {
                let id = l.classes.load(ty)?;
                c.push(Call(l.class_mirror(id).1));
            }
            for (ty, key, desc) in [
                (AWT, "getParent", "()Ljava/awt/Container;"),
                (AWT, "isDisplayable", "()Z"),
                (AWT, "isVisible", "()Z"),
                ("java/awt/Container", "isValidateRoot", "()Z"),
                ("java/awt/Frame", "getExtendedState", "()I"),
                ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, desc), false)?.0,
                ));
            }
            c.extend([
                Call(l.import(Import::SwingRepaintTarget)),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            if validate {
                locals.extend([PAYLOAD, ValType::I32]);
                load!("invalid", INVALID);
                c.extend([
                    LocalSet(2),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(3),
                    LocalGet(2),
                    invoke!(LIST, "size", "()I"),
                    I32GeU,
                    BrIf(1),
                    LocalGet(2),
                    LocalGet(3),
                    invoke!(LIST, "get", "(I)Ljava/lang/Object;"),
                    LocalGet(1),
                    RefEq,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                    LocalGet(2),
                    LocalGet(1),
                    invoke!(LIST, "add", "(Ljava/lang/Object;)Z"),
                    Drop,
                ]);
            } else {
                load!("dirty", DIRTY);
                c.extend([
                    LocalGet(1),
                    LocalGet(7),
                    invoke!(
                        MAP,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    Drop,
                ]);
            }
            load!("pending", "Z");
            c.extend([I32Eqz, If(EMPTY)]);
            put!("pending", "Z", I32Const(1));
            post!(LocalGet(0), RefNull(NULL_REF));
            c.push(End);
        }
        (COMPONENT, "paintImmediately") if m.descriptor.starts_with("(L") => {
            nonnull(1, l, &mut c);
            c.push(LocalGet(0));
            let id = l.classes.load(RECTANGLE)?;
            for key in ["x", "y", "width", "height"] {
                field(id, slot(l, class, m, RECTANGLE, key, "I")?, 1, &mut c);
            }
            c.push(invoke!(COMPONENT, "paintImmediately", "(IIII)V"));
        }
        (COMPONENT, "paintImmediately") => {
            let id = l.classes.load(COMPONENT)?;
            c.extend([
                LocalGet(0),
                invoke!(AWT, "isShowing", "()Z"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                Call(l.class_mirror(id).1),
            ]);
            for (ty, key, desc) in [
                ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                (AWT, "getParent", "()Ljava/awt/Container;"),
                (COMPONENT, "isPaintingOrigin", "()Z"),
                (AWT, "isOpaque", "()Z"),
                (AWT, "getX", "()I"),
                (AWT, "getY", "()I"),
                (COMPONENT, "paintImmediately", "(IIII)V"),
                (AWT, "repaint", "(IIII)V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, desc), false)?.0,
                ));
            }
            c.extend([
                RefFunc(l.call(class, &method(MANAGER, "paintRegion", DRAW), false)?),
                Call(l.import(Import::SwingImmediate)),
            ]);
        }
        (MANAGER, "paintRegion") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
            ]);
            for (ty, key, desc) in [
                (AWT, "isShowing", "()Z"),
                (AWT, "getGraphics", "()Ljava/awt/Graphics;"),
                ("java/awt/Graphics", "setClip", "(IIII)V"),
                (AWT, "paint", "(Ljava/awt/Graphics;)V"),
                ("java/awt/Graphics", "dispose", "()V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, desc), false)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingPaintRegion)));
        }
        (MANAGER, "paintDirtyRegions") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            load!("dirty", DIRTY);
            c.extend([
                LocalTee(1),
                invoke!(MAP, "isEmpty", "()Z"),
                If(EMPTY),
                Return,
                End,
            ]);
            create!(MAP, "()V", 2, []);
            put!("dirty", DIRTY, LocalGet(2));
            let swing = l.classes.load(COMPONENT)?;
            let objects = l.classes.load("[Ljava/lang/Object;")?;
            c.extend([
                LocalGet(1),
                LocalGet(1),
                invoke!(MAP, "keySet", "()Ljava/util/Set;"),
                Call(
                    l.virtual_call(
                        class,
                        &method("java/util/Set", "toArray", "()[Ljava/lang/Object;"),
                        true,
                    )?
                    .0,
                ),
                cast(objects),
                Call(l.class_mirror(swing).1),
            ]);
            for (ty, key, desc) in [
                (MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                (AWT, "getParent", "()Ljava/awt/Container;"),
                (AWT, "getBounds", "()Ljava/awt/Rectangle;"),
                ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                (COMPONENT, "paintImmediately", "(IIII)V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, key, desc), false)?.0,
                ));
            }
            c.push(RefFunc(l.call(
                class,
                &method(MANAGER, "paintRegion", DRAW),
                false,
            )?));
            for name in ["x", "y", "width", "height"] {
                c.push(I32Const(slot(l, class, m, RECTANGLE, name, "I")? as i32));
            }
            c.push(Call(l.import(Import::SwingPaintDirty)));
        }
        _ => bail!("unknown repaint method {name}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
