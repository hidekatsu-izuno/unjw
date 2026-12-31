//! BoxLayout and OverlayLayout share the native size calculations and keep
//! an invalidatable cache of child measurements on the layout object.
use super::*;
use crate::java::classfile::swing::size::BOX_LAYOUT;
const CONTAINER: &str = "java/awt/Container";
const COMP: &str = "java/awt/Component";
const DIM: &str = "java/awt/Dimension";
const INSETS: &str = "java/awt/Insets";
const ORIENTATION: &str = "java/awt/ComponentOrientation";
const EMPTY: BlockType = BlockType::Empty;

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = Vec::new();
    let mut locals = vec![];
    let owner = m.class.as_str();
    let target = slot(l, class, m, owner, "target", "Ljava/awt/Container;")?;
    let cache = slot(l, class, m, owner, "requests", "[I")?;
    let axis = if owner == BOX_LAYOUT {
        Some(slot(l, class, m, owner, "axis", "I")?)
    } else {
        None
    };
    nonnull(0, l, &mut c);
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $key, $desc), false)?.0)
        };
    }
    macro_rules! fail {
        ($msg:expr) => {{
            let msg = l.string_literal(&$msg.encode_utf16().collect::<Vec<_>>()).1;
            exceptions::throw_new_with_message(
                l.exception(Builtin::Desktop(
                    crate::wasm::bytecode::desktop::Class::AwtError,
                )),
                Call(msg),
                &mut c,
            );
        }};
    }
    macro_rules! read_axis {
        () => {
            if let Some(a) = axis {
                field(class, a, 0, &mut c);
            } else {
                c.push(I32Const(-1));
            }
        };
    }
    match m.name.as_str() {
        "<init>" => {
            if let Some(a) = axis {
                c.extend([LocalGet(2), I32Const(3), I32GtU, If(EMPTY)]);
                fail!("Invalid axis");
                c.extend([End, LocalGet(0), cast(class), LocalGet(2), store(class, a)]);
            }
            c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, target)]);
        }
        "getAxis" => {
            read_axis!();
        }
        "getTarget" => field(class, target, 0, &mut c),
        "addLayoutComponent" | "removeLayoutComponent" => {
            let child = if m.descriptor.starts_with("(Ljava/lang/String;") {
                2
            } else {
                1
            };
            c.extend([
                LocalGet(0),
                LocalGet(child),
                invoke!(COMP, "getParent", "()Ljava/awt/Container;"),
                invoke!(owner, "invalidateLayout", "(Ljava/awt/Container;)V"),
            ]);
        }
        name => {
            field(class, target, 0, &mut c);
            c.extend([LocalGet(1), RefEq, I32Eqz, If(EMPTY)]);
            fail!(
                (if axis.is_some() {
                    "BoxLayout can't be shared"
                } else {
                    "OverlayLayout can't be shared"
                })
            );
            c.push(End);
            if name == "invalidateLayout" {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    RefNull(NULL_REF),
                    store(class, cache),
                    End,
                ]);
                return Ok(Body::new(locals, c));
            }
            let op = match name {
                "minimumLayoutSize" => 0,
                "preferredLayoutSize" => 1,
                "maximumLayoutSize" => 2,
                "getLayoutAlignmentX" => 3,
                "getLayoutAlignmentY" => 4,
                "layoutContainer" => 5,
                _ => bail!("unknown layout method"),
            };
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
            let array = l.classes.load("[I")?;
            let get = l
                .virtual_call(
                    class,
                    &method(CONTAINER, "getComponent", "(I)Ljava/awt/Component;"),
                    false,
                )?
                .0;
            field(class, cache, 0, &mut c);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                LocalGet(1),
                invoke!(CONTAINER, "getComponentCount", "()I"),
                I32Const(8),
                I32Mul,
                l.new_array(array),
                LocalTee(2),
                cast(array),
            ]);
            read_axis!();
            for key in ["width", "height"] {
                c.push(I32Const(slot(l, class, m, DIM, key, "I")? as i32));
            }
            c.push(RefFunc(get));
            for (key, desc) in [
                ("isVisible", "()Z"),
                ("getMinimumSize", "()Ljava/awt/Dimension;"),
                ("getPreferredSize", "()Ljava/awt/Dimension;"),
                ("getMaximumSize", "()Ljava/awt/Dimension;"),
                ("getAlignmentX", "()F"),
                ("getAlignmentY", "()F"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(COMP, key, desc), false)?.0,
                ));
            }
            c.extend([
                Call(l.import(Import::SwingLayoutMeasure)),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, cache),
                End,
            ]);
            if op == 5 {
                c.extend([
                    LocalGet(1),
                    invoke!(COMP, "getSize", "()Ljava/awt/Dimension;"),
                    LocalSet(4),
                ]);
            }
            if !matches!(op, 3 | 4) {
                c.extend([
                    LocalGet(1),
                    invoke!(CONTAINER, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(3),
                ]);
            }
            c.extend([LocalGet(1), LocalGet(2), cast(array)]);
            read_axis!();
            c.push(I32Const(op));
            if axis.is_some() {
                for key in ["isHorizontal", "isLeftToRight"] {
                    c.extend([
                        LocalGet(1),
                        invoke!(
                            COMP,
                            "getComponentOrientation",
                            "()Ljava/awt/ComponentOrientation;"
                        ),
                        invoke!(ORIENTATION, key, "()Z"),
                    ]);
                }
            } else {
                c.extend([I32Const(1), I32Const(1)]);
            }
            for key in ["top", "left", "bottom", "right"] {
                if matches!(op, 3 | 4) {
                    c.push(I32Const(0));
                } else {
                    field(
                        l.classes.load(INSETS)?,
                        slot(l, class, m, INSETS, key, "I")?,
                        3,
                        &mut c,
                    );
                }
            }
            for key in ["width", "height"] {
                if op == 5 {
                    field(
                        l.classes.load(DIM)?,
                        slot(l, class, m, DIM, key, "I")?,
                        4,
                        &mut c,
                    );
                } else {
                    c.push(I32Const(0));
                }
            }
            c.extend([
                RefFunc(get),
                RefFunc(
                    l.virtual_call(class, &method(COMP, "setBounds", "(IIII)V"), false)?
                        .0,
                ),
                Call(l.import(Import::SwingLayoutApply)),
            ]);
            match op {
                0..=2 => {
                    let dim = l.allocate(class, DIM)?;
                    let init = l
                        .construct(class, &method(DIM, "<init>", "(II)V"), dim, dim)?
                        .context("layout size")?;
                    c.extend([
                        LocalSet(6),
                        LocalSet(5),
                        l.new_object(dim),
                        LocalTee(4),
                        LocalGet(5),
                        LocalGet(6),
                        Call(init),
                        LocalGet(4),
                    ]);
                }
                3 | 4 => c.extend([Drop, F32ReinterpretI32]),
                _ => c.extend([Drop, Drop]),
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn box_component<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    use crate::java::classfile::swing::{
        component::COMPONENT,
        size::{BOX, FILLER, SHAPE},
    };
    let mut c = Vec::new();
    let mut locals = vec![];
    let key = m.name.as_str();
    if !key.starts_with("create") {
        nonnull(0, l, &mut c);
    }
    macro_rules! invoke {
        ($ty:expr,$name:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $name, $desc), false)?.0)
        };
    }
    macro_rules! ctor {
        ($name:expr,$sig:expr) => {{
            let ty = l.allocate(class, $name)?;
            let init = l
                .construct(class, &method($name, "<init>", $sig), ty, ty)?
                .context("box constructor")?;
            (ty, init)
        }};
    }
    if key == "<init>" {
        let parent = l.classes.load(COMPONENT)?;
        if let Some(init) =
            l.construct(class, &method(COMPONENT, "<init>", "()V"), parent, class)?
        {
            c.extend([LocalGet(0), Call(init)]);
        }
    }
    match key {
        "<init>" if m.class == BOX => {
            let (ty, init) = ctor!(BOX_LAYOUT, "(Ljava/awt/Container;I)V");
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(0),
                LocalGet(2),
                Call(
                    l.special_call(
                        class,
                        &method(CONTAINER, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                        false,
                    )?
                    .0,
                ),
            ]);
        }
        "changeShape" | "<init>" => {
            for (i, name) in [
                (1, "setMinimumSize"),
                (2, "setPreferredSize"),
                (3, "setMaximumSize"),
            ] {
                c.extend([
                    LocalGet(0),
                    LocalGet(i),
                    invoke!(COMPONENT, name, "(Ljava/awt/Dimension;)V"),
                ]);
            }
            if key == "changeShape" {
                c.extend([LocalGet(0), invoke!(COMPONENT, "revalidate", "()V")]);
            } else {
                c.extend([
                    LocalGet(0),
                    I32Const(0),
                    invoke!(COMP, "setFocusable", "(Z)V"),
                ]);
            }
        }
        "createHorizontalBox" | "createVerticalBox" => {
            let (ty, init) = ctor!(BOX, "(I)V");
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(ty),
                LocalTee(0),
                I32Const(i32::from(key == "createVerticalBox")),
                Call(init),
                LocalGet(0),
            ]);
        }
        "setLayout" => {
            let msg = l
                .string_literal(&"Illegal request".encode_utf16().collect::<Vec<_>>())
                .1;
            exceptions::throw_new_with_message(
                l.exception(Builtin::Desktop(
                    crate::wasm::bytecode::desktop::Class::AwtError,
                )),
                Call(msg),
                &mut c,
            );
        }
        "paintComponent" => {
            field(
                class,
                slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?,
                0,
                &mut c,
            );
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                invoke!(COMPONENT, "isOpaque", "()Z"),
                If(EMPTY),
                LocalGet(1),
                LocalGet(0),
                invoke!(COMP, "getBackground", "()Ljava/awt/Color;"),
                invoke!("java/awt/Graphics", "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(0),
                invoke!(COMP, "getWidth", "()I"),
                LocalGet(0),
                invoke!(COMP, "getHeight", "()I"),
                invoke!("java/awt/Graphics", "fillRect", "(IIII)V"),
                End,
                Else,
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(COMPONENT, key, &m.descriptor), false)?
                        .0,
                ),
                End,
            ]);
        }
        _ => {
            let (ty, init) = ctor!(FILLER, SHAPE);
            let result = u32::from(!m.descriptor.starts_with("()"));
            locals.push(PAYLOAD);
            c.extend([l.new_object(ty), LocalTee(result)]);
            if key == "createRigidArea" {
                c.extend([LocalGet(0), LocalGet(0), LocalGet(0)]);
            } else {
                let kind = match key {
                    "createHorizontalStrut" => 0,
                    "createVerticalStrut" => 1,
                    "createHorizontalGlue" => 2,
                    "createVerticalGlue" => 3,
                    "createGlue" => 4,
                    _ => bail!("unknown Box method"),
                };
                let (dim, make) = ctor!(DIM, "(II)V");
                locals.push(PAYLOAD);
                locals.extend([ValType::I32; 6]);
                c.extend([
                    I32Const(kind),
                    if result == 1 {
                        LocalGet(0)
                    } else {
                        I32Const(0)
                    },
                    Call(l.import(Import::SwingFiller)),
                ]);
                c.extend((result + 2..result + 8).rev().map(LocalSet));
                for i in [2, 4, 6] {
                    c.extend([
                        l.new_object(dim),
                        LocalTee(result + 1),
                        LocalGet(result + i),
                        LocalGet(result + i + 1),
                        Call(make),
                        LocalGet(result + 1),
                    ]);
                }
            }
            c.extend([Call(init), LocalGet(result)]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
