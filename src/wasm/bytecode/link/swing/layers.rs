use super::*;
use crate::java::classfile::swing::{component::COMPONENT, layers::*};
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const INT: &str = "java/lang/Integer";
const MAP: &str = "java/util/Hashtable";
const EMPTY: BlockType = BlockType::Empty;
const PARENT: &str = "()Ljava/awt/Container;";
const CHILD: &str = "(I)Ljava/awt/Component;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let static_get = key == "getLayer" && desc == "(Ljavax/swing/JComponent;)I";
    let is_static = static_get || matches!(key, "<clinit>" | "putLayer" | "getLayeredPaneAbove");
    if !is_static {
        nonnull(0, l, &mut c);
    }
    let next = l.signature(desc)?.params.len() as u32 + u32::from(!is_static);
    macro_rules! call {
        ($ty:expr,$name:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $name, $desc), false)?.0)
        };
    }
    macro_rules! direct {
        ($ty:expr,$name:expr,$desc:expr) => {
            Call(l.special_call(class, &method($ty, $name, $desc), false)?.0)
        };
    }
    macro_rules! prop {
        () => {
            Call(
                l.string_literal(&PROPERTY.encode_utf16().collect::<Vec<_>>())
                    .1,
            )
        };
    }
    macro_rules! constant {
        ($name:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: LAYERS.into(),
                    name: $name.into(),
                    descriptor: "Ljava/lang/Integer;".into(),
                },
                true,
                key == "<clinit>",
            )?
            .index
        };
    }
    macro_rules! boxed {
        () => {
            Call(l.call(
                class,
                &method(INT, "valueOf", "(I)Ljava/lang/Integer;"),
                false,
            )?)
        };
    }
    macro_rules! refs {
        ($items:expr) => {
            for (ty, name, sig) in $items {
                let method = method(ty, name, sig);
                let id = if matches!(name, "assignLayer" | "indexWithout" | "explicitLayer") {
                    l.special_call(class, &method, false)?.0
                } else {
                    l.virtual_call(class, &method, false)?.0
                };
                c.push(RefFunc(id));
            }
        };
    }
    let opt = slot(l, class, m, LAYERS, "optimized", "Z")?;
    match key {
        "<clinit>" => {
            for (name, value) in INTS {
                c.extend([I32Const(value), boxed!(), GlobalSet(constant!(name))]);
            }
        }
        "<init>" => {
            let parent = l.classes.load(COMPONENT)?;
            if let Some(init) = l.construct(class, &method(COMPONENT, key, "()V"), parent, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
            c.extend([
                LocalGet(0),
                cast(class),
                I32Const(1),
                store(class, opt),
                LocalGet(0),
                RefNull(NULL_REF),
                call!(CONT, "setLayout", "(Ljava/awt/LayoutManager;)V"),
            ]);
        }
        "isOptimizedDrawingEnabled" => field(class, opt, 0, &mut c),
        "putLayer" => c.extend([
            LocalGet(0),
            prop!(),
            LocalGet(1),
            boxed!(),
            call!(COMPONENT, "putClientProperty", PUT),
        ]),
        "getObjectForLayer" => {
            for (name, value) in INTS.into_iter().take(5) {
                c.extend([
                    LocalGet(1),
                    I32Const(value),
                    I32Eq,
                    If(EMPTY),
                    GlobalGet(constant!(name)),
                    Return,
                    End,
                ]);
            }
            c.extend([LocalGet(1), boxed!()]);
        }
        "getLayeredPaneAbove" => {
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(0),
                RefIsNull,
                BrIf(1),
                LocalGet(0),
                call!(AWT, "getParent", PARENT),
                LocalTee(0),
                RefTestNonNull(HeapType::Concrete(class)),
                I32Eqz,
                BrIf(0),
                End,
                End,
                LocalGet(0),
            ]);
        }
        "getComponentToLayer" => {
            let table = slot(l, class, m, LAYERS, "componentToLayer", LAYER_TABLE)?;
            let id = l.allocate(class, MAP)?;
            let init = l
                .construct(class, &method(MAP, "<init>", "()V"), id, id)?
                .context("component layer map")?;
            locals.push(PAYLOAD);
            field(class, table, 0, &mut c);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(1),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, table),
                End,
                LocalGet(1),
            ]);
        }
        "getLayer" | "explicitLayer" | "assignLayer" | "forget" => {
            let assign = key == "assignLayer";
            if static_get {
                c.extend([
                    LocalGet(0),
                    prop!(),
                    call!(COMPONENT, "getClientProperty", GET),
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                    If(if assign || key == "forget" {
                        EMPTY
                    } else {
                        BlockType::Result(PAYLOAD)
                    }),
                ]);
                if key != "forget" {
                    c.extend([LocalGet(1), prop!()]);
                    if assign {
                        c.extend([LocalGet(2), call!(COMPONENT, "putClientProperty", PUT)]);
                    } else {
                        c.push(call!(COMPONENT, "getClientProperty", GET));
                    }
                }
                c.push(Else);
                if key == "explicitLayer" {
                    c.push(RefNull(NULL_REF));
                } else {
                    c.extend([
                        LocalGet(0),
                        call!(LAYERS, "getComponentToLayer", ACCESS_TABLE),
                        LocalGet(1),
                    ]);
                    if assign {
                        c.extend([
                            LocalGet(2),
                            call!(
                                MAP,
                                "put",
                                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                            ),
                            Drop,
                        ]);
                    } else if key == "forget" {
                        c.extend([call!(MAP, "remove", GET), Drop]);
                    } else {
                        c.push(call!(MAP, "get", GET));
                    }
                }
                c.push(End);
            }
            if key == "getLayer" {
                locals.push(PAYLOAD);
                c.extend([
                    LocalTee(next),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(0),
                    Else,
                    LocalGet(next),
                    call!(INT, "intValue", "()I"),
                    End,
                ]);
            }
        }
        "moveToFront" | "moveToBack" => c.extend([
            LocalGet(0),
            LocalGet(1),
            I32Const(if key == "moveToFront" { 0 } else { -1 }),
            call!(LAYERS, "setPosition", "(Ljava/awt/Component;I)V"),
        ]),
        "setPosition" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(0),
            LocalGet(1),
            call!(LAYERS, "getLayer", INDEX),
            LocalGet(2),
            call!(LAYERS, "setLayer", SET_LAYER),
        ]),
        "setLayer" if desc != SET_LAYER => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            I32Const(-1),
            call!(LAYERS, key, SET_LAYER),
        ]),
        "setLayer" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(0),
                LocalGet(2),
                call!(LAYERS, "getObjectForLayer", "(I)Ljava/lang/Integer;"),
            ]);
            refs!([
                (LAYERS, "getLayer", INDEX),
                (LAYERS, "getPosition", INDEX),
                (
                    LAYERS,
                    "assignLayer",
                    "(Ljava/awt/Component;Ljava/lang/Integer;)V"
                ),
                (AWT, "getParent", PARENT),
                (LAYERS, "indexWithout", "(Ljava/awt/Component;II)I"),
                (CONT, "setComponentZOrder", "(Ljava/awt/Component;I)V"),
                (AWT, "getBounds", "()Ljava/awt/Rectangle;"),
                (COMPONENT, "repaint", "(Ljava/awt/Rectangle;)V")
            ]);
            c.push(Call(l.import(Import::SwingLayerChange)));
        }
        "addImpl" => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(INT)?)),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(INT, "intValue", "()I"),
                LocalTee(4),
                call!(LAYERS, "setLayer", "(Ljava/awt/Component;I)V"),
                Else,
                LocalGet(0),
                LocalGet(1),
                call!(LAYERS, "getLayer", INDEX),
                LocalSet(4),
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(0),
                LocalGet(4),
                LocalGet(3),
                call!(LAYERS, "insertIndexForLayer", "(II)I"),
                direct!(CONT, key, desc),
                LocalGet(1),
                call!(AWT, "validate", "()V"),
                LocalGet(1),
                call!(AWT, "repaint", "()V"),
                LocalGet(0),
                direct!(LAYERS, "checkDrawing", "()V"),
            ]);
        }
        "remove" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(CONT, "getComponent", CHILD),
                LocalSet(2),
                LocalGet(0),
                LocalGet(1),
                direct!(CONT, key, desc),
                LocalGet(0),
                LocalGet(2),
                direct!(LAYERS, "forget", "(Ljava/awt/Component;)V"),
                LocalGet(0),
                direct!(LAYERS, "checkDrawing", "()V"),
            ]);
        }
        "removeAll" => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(0),
                call!(CONT, "getComponentCount", "()I"),
                LocalSet(1),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(1),
                I32Eqz,
                BrIf(1),
                LocalGet(0),
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                I32Sub,
                LocalTee(1),
                call!(CONT, "getComponent", CHILD),
                direct!(LAYERS, "forget", "(Ljava/awt/Component;)V"),
                Br(0),
                End,
                End,
                LocalGet(0),
                direct!(CONT, key, desc),
            ]);
        }
        "paint" => {
            let g = "java/awt/Graphics";
            let rect = "java/awt/Rectangle";
            let color = "java/awt/Color";
            locals.extend([PAYLOAD, PAYLOAD]);
            let color_id = l.classes.load(color)?;
            let gray = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: color.into(),
                        name: "lightGray".into(),
                        descriptor: "Ljava/awt/Color;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "isOpaque", "()Z"),
                If(EMPTY),
                LocalGet(1),
                call!(g, "getClipBounds", "()Ljava/awt/Rectangle;"),
                LocalSet(2),
                LocalGet(1),
                LocalGet(0),
                call!(AWT, "getBackground", "()Ljava/awt/Color;"),
                LocalTee(3),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                Call(l.initialize(color_id)),
                GlobalGet(gray),
                Else,
                LocalGet(3),
                End,
                call!(g, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalGet(0),
                call!(AWT, "getHeight", "()I"),
                call!(g, "fillRect", "(IIII)V"),
                Else,
                LocalGet(1),
            ]);
            for key in ["x", "y", "width", "height"] {
                field(
                    l.classes.load(rect)?,
                    slot(l, class, m, rect, key, "I")?,
                    2,
                    &mut c,
                );
            }
            c.extend([
                call!(g, "fillRect", "(IIII)V"),
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                direct!(COMPONENT, key, desc),
            ]);
        }
        _ => {
            let op = match key {
                "getIndexOf" => 0,
                "getPosition" => 1,
                "highestLayer" => 2,
                "lowestLayer" => 3,
                "getComponentCountInLayer" => 4,
                "getComponentsInLayer" => 5,
                "insertIndexForLayer" | "indexWithout" => 6,
                "checkDrawing" => 7,
                _ => bail!("unknown layered pane operation"),
            };
            let array = l.classes.load("[Ljava/awt/Component;")?;
            let skip = key == "indexWithout";
            if op == 7 {
                c.extend([LocalGet(0), cast(class)]);
            }
            c.extend([
                LocalGet(0),
                I32Const(op),
                if op <= 1 || skip {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                if matches!(op, 4..=6) {
                    LocalGet(1 + u32::from(skip))
                } else {
                    I32Const(0)
                },
                if op == 6 {
                    LocalGet(2 + u32::from(skip))
                } else {
                    I32Const(0)
                },
                I32Const(0),
                l.new_array(array),
                cast(array),
            ]);
            refs!([
                (CONT, "getComponentCount", "()I"),
                (CONT, "getComponent", CHILD),
                (LAYERS, "getLayer", INDEX),
                (LAYERS, "explicitLayer", RAW),
                (INT, "intValue", "()I")
            ]);
            c.push(Call(l.import(Import::SwingLayerQuery)));
            if op == 5 {
                locals.push(PAYLOAD);
                c.extend([LocalSet(next), Drop, LocalGet(next)]);
            } else {
                c.push(Drop);
                if op == 7 {
                    c.push(store(class, opt));
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
