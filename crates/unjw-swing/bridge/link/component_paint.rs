//! AWT callback signatures for the Rust paint pass.
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    resources::{BORDER, PAINT_EDGE},
};
const AWT: &str = "java/awt/Component";
const CONTAINER: &str = "java/awt/Container";
const G: &str = "java/awt/Graphics";
const UI: &str = "javax/swing/plaf/ComponentUI";
const GRAPHICS: &str = "(Ljava/awt/Graphics;)Ljava/awt/Graphics;";
const DRAW: &str = "(Ljava/awt/Graphics;)V";
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let key = m.name.as_str();
    let mut locals = vec![];
    macro_rules! target {
        ($ty:expr,$name:expr,$desc:expr) => {
            l.virtual_call(class, &method($ty, $name, $desc), $ty == BORDER)?
                .0
        };
    }
    macro_rules! invoke {
        ($ty:expr,$name:expr,$desc:expr) => {
            Call(target!($ty, $name, $desc))
        };
    }
    macro_rules! callback {
        ($ty:expr,$name:expr,$desc:expr) => {
            RefFunc(target!($ty, $name, $desc))
        };
    }
    let printing = slot(l, class, m, COMPONENT, "printing", "Z")?;
    let all = slot(l, class, m, COMPONENT, "printingAll", "Z")?;
    match key {
        "isPaintingForPrint" => field(class, printing, 0, &mut c),
        "getComponentGraphics" => {
            use unjw_swing::api::debug_graphics::{DEBUG, INIT};
            let debug = l.allocate(class, DEBUG)?;
            let init = l
                .construct(class, &method(DEBUG, "<init>", INIT), debug, debug)?
                .context("component debug graphics")?;
            locals.push(PAYLOAD);
            field(
                class,
                read_slot(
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
                I32Eqz,
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(debug)),
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(0),
                invoke!(COMPONENT, "shouldDebugGraphics", "()I"),
                If(EMPTY),
                Call(l.initialize(debug)),
                l.new_object(debug),
                LocalTee(2),
                LocalGet(1),
                LocalGet(0),
                Call(init),
                LocalGet(2),
                LocalSet(1),
                End,
                End,
            ]);
            for name in ["Color", "Font"] {
                let key = if name == "Color" {
                    "getForeground"
                } else {
                    "getFont"
                };
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(AWT, key, &format!("()Ljava/awt/{name};")),
                    invoke!(G, &format!("set{name}"), &format!("(Ljava/awt/{name};)V")),
                ]);
            }
            c.push(LocalGet(1));
        }
        "update" | "printComponent" | "printBorder" | "printChildren" => {
            let name = if key == "update" {
                "paint".to_string()
            } else {
                key.replacen("print", "paint", 1)
            };
            c.extend([LocalGet(0), LocalGet(1), invoke!(COMPONENT, &name, DRAW)]);
        }
        "print" | "printAll" => {
            let flag = if key == "print" { printing } else { all };
            let target = if key == "print" { "paint" } else { "print" };
            let prop = l
                .string_literal(&"paintingForPrint".encode_utf16().collect::<Vec<_>>())
                .1;
            macro_rules! flag {
                ($v:expr) => {{
                    c.extend([LocalGet(0), cast(class), I32Const($v), store(class, flag)]);
                    if key == "print" {
                        c.extend([
                            LocalGet(0),
                            Call(prop),
                            I32Const(1 - $v),
                            I32Const($v),
                            invoke!(AWT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
                        ]);
                    }
                }};
            }
            flag!(1);
            c.push(Block(EMPTY));
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                invoke!(COMPONENT, target, DRAW),
                Br(2),
            ]);
            exceptions::close_catch(&mut c);
            flag!(0);
            c.extend([Throw(exceptions::TAG), End]);
            flag!(0);
        }
        "paint" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(0),
                invoke!(AWT, "getWidth", "()I"),
                LocalGet(0),
                invoke!(AWT, "getHeight", "()I"),
                callback!(COMPONENT, "getComponentGraphics", GRAPHICS),
                callback!(G, "create", "()Ljava/awt/Graphics;"),
                callback!(G, "getClipBounds", "()Ljava/awt/Rectangle;"),
                callback!(G, "setClip", "(IIII)V"),
            ]);
            for suffix in ["Component", "Border", "Children"] {
                field(class, printing, 0, &mut c);
                c.extend([
                    If(BlockType::Result(ValType::Ref(
                        wasm_encoder::RefType::FUNCREF,
                    ))),
                    callback!(COMPONENT, &format!("print{suffix}"), DRAW),
                    Else,
                    callback!(COMPONENT, &format!("paint{suffix}"), DRAW),
                    End,
                ]);
            }
            c.extend([
                callback!(G, "dispose", "()V"),
                Call(l.import(Import::SwingPaint)),
            ]);
        }
        "paintBorder" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                invoke!(COMPONENT, "getBorder", "()Ljavax/swing/border/Border;"),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                LocalGet(0),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(0),
                invoke!(AWT, "getWidth", "()I"),
                LocalGet(0),
                invoke!(AWT, "getHeight", "()I"),
                invoke!(BORDER, "paintBorder", PAINT_EDGE),
                End,
            ]);
        }
        "paintComponent" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let ui = slot(
                l,
                class,
                m,
                COMPONENT,
                "ui",
                "Ljavax/swing/plaf/ComponentUI;",
            )?;
            field(class, ui, 0, &mut c);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                invoke!(G, "create", "()Ljava/awt/Graphics;"),
                LocalSet(3),
                Block(EMPTY),
            ]);
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(2),
                LocalGet(3),
                LocalGet(0),
                invoke!(
                    UI,
                    "update",
                    "(Ljava/awt/Graphics;Ljavax/swing/JComponent;)V"
                ),
                Br(2),
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalGet(3),
                invoke!(G, "dispose", "()V"),
                Throw(exceptions::TAG),
                End,
                LocalGet(3),
                invoke!(G, "dispose", "()V"),
            ]);
        }
        "paintChildren" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(0),
                invoke!(CONTAINER, "getComponentCount", "()I"),
                callback!(CONTAINER, "getComponent", "(I)Ljava/awt/Component;"),
                callback!(AWT, "isVisible", "()Z"),
            ]);
            for getter in ["getX", "getY", "getWidth", "getHeight"] {
                c.push(callback!(AWT, getter, "()I"));
            }
            c.extend([
                callback!(G, "hitClip", "(IIII)Z"),
                callback!(G, "create", "(IIII)Ljava/awt/Graphics;"),
            ]);
            let ty = BlockType::Result(ValType::Ref(wasm_encoder::RefType::FUNCREF));
            field(class, printing, 0, &mut c);
            c.push(If(ty));
            field(class, all, 0, &mut c);
            c.extend([
                If(ty),
                callback!(AWT, "printAll", DRAW),
                Else,
                callback!(AWT, "print", DRAW),
                End,
                Else,
                callback!(AWT, "paint", DRAW),
                End,
                callback!(G, "dispose", "()V"),
                Call(l.import(Import::SwingPaintChildren)),
            ]);
        }
        _ => bail!("unexpected paint method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
