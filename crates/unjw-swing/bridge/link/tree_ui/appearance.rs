//! BasicTreeUI's measurement and painting hooks for custom UI subclasses.
use super::*;
mod drop_line;
use unjw_swing::api::{
    tree_ui::appearance::{DASH, HASH, READ_SIZE, SIZE_TYPE},
    tree_widget::{
        default_editor::{DEFAULT_EDITOR, INIT},
        renderer::LABEL_RENDERER,
    },
};
const G: &str = "java/awt/Graphics";
const E: BlockType = BlockType::Empty;
const IB: BlockType = BlockType::Result(INT);
const BASIC: &str = ui::BASIC;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if matches!(k, "isDropLine" | "getDropLineRect" | "paintDropLine") {
        return drop_line::bind(l, class, m);
    }
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, ICON | RENDERER_API),
                )?
                .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, BASIC, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, BASIC, $k, $d)?),
            ])
        };
    }
    macro_rules! tree {
        () => {
            get!("tree", TREE_TYPE)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! alloc {($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
  let ty=l.allocate(class,$t)?;
  let init=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tree appearance")?;
  c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(init),LocalGet($id)]);
 }};}
    match k {
        "getHashColor" => get!("hashColor", HASH),
        "setHashColor" => put!("hashColor", HASH, LocalGet(1)),
        "installLineDefaults" => {
            locals.push(INT);
            let res = l.classes.load("javax/swing/plaf/UIResource")?;
            c.extend([
                LocalGet(0),
                call!(BASIC, "getHashColor", "()Ljava/awt/Color;"),
                RefIsNull,
                LocalGet(0),
                call!(BASIC, "getHashColor", "()Ljava/awt/Color;"),
            ]);
            l.type_test(res, &mut c);
            c.extend([
                I32Or,
                If(E),
                LocalGet(0),
                lit!("Tree.hash"),
                Call(l.call(
                    class,
                    &method(
                        look::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;",
                    ),
                    false,
                )?),
                call!(BASIC, "setHashColor", "(Ljava/awt/Color;)V"),
                End,
                lit!("Tree.lineTypeDashed"),
                Call(l.call(
                    class,
                    &method(look::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    false,
                )?),
                LocalSet(1),
            ]);
            put!("lineTypeDashed", "Z", LocalGet(1));
        }
        "getPreferredMinSize" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("preferredMinSize", SIZE_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            alloc!(DIM, "(Ljava/awt/Dimension;)V", 2, LocalGet(1));
        }
        "setPreferredMinSize" => put!("preferredMinSize", SIZE_TYPE, LocalGet(1)),
        "createCellRendererPane" | "createDefaultCellRenderer" => {
            locals.push(PAYLOAD);
            let ty = if k == "createCellRendererPane" {
                cell::PANE
            } else {
                LABEL_RENDERER
            };
            alloc!(ty, "()V", 1);
        }
        "createDefaultCellEditor" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            tree!();
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(TREE, "getCellRenderer", READ_RENDERER),
                LocalTee(2),
            ]);
            let renderer = l.classes.load(LABEL_RENDERER)?;
            l.type_test(renderer, &mut c);
            c.extend([I32Eqz, If(E), RefNull(NULL_REF), LocalSet(2), End, End]);
            alloc!(DEFAULT_EDITOR, INIT, 3, LocalGet(1), LocalGet(2));
        }
        "installComponents" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(
                    BASIC,
                    "createCellRendererPane",
                    "()Ljavax/swing/CellRendererPane;"
                ),
                LocalSet(1),
            ]);
            put!("rendererPane", ui::PANE_TYPE, LocalGet(1));
            tree!();
            c.extend([
                LocalGet(1),
                call!(
                    CONTAINER,
                    "add",
                    "(Ljava/awt/Component;)Ljava/awt/Component;"
                ),
                Drop,
            ]);
        }
        "uninstallComponents" => {
            locals.push(PAYLOAD);
            get!("rendererPane", ui::PANE_TYPE);
            c.extend([LocalTee(1), RefIsNull, I32Eqz, If(E)]);
            tree!();
            c.extend([
                LocalGet(1),
                call!(CONTAINER, "remove", "(Ljava/awt/Component;)V"),
                End,
            ]);
        }
        "getVerticalLegBuffer" | "getHorizontalLegBuffer" => c.push(I32Const(0)),
        "drawCentered" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                LocalGet(4),
                LocalGet(3),
                call!(ICON, "getIconWidth", "()I"),
            ]);
            tree!();
            c.extend([
                LocalTee(6),
                RefIsNull,
                If(IB),
                I32Const(0),
                Else,
                LocalGet(6),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                End,
                I32Add,
                I32Const(1),
                I32ShrS,
                I32Sub,
                LocalGet(5),
                LocalGet(3),
                call!(ICON, "getIconHeight", "()I"),
                I32Const(2),
                I32DivS,
                I32Sub,
                call!(
                    ICON,
                    "paintIcon",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
                ),
            ]);
        }
        "paintHorizontalLine" | "paintVerticalLine" => {
            let horizontal = k == "paintHorizontalLine";
            get!("lineTypeDashed", "Z");
            c.extend([
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                call!(
                    BASIC,
                    if horizontal {
                        "drawDashedHorizontalLine"
                    } else {
                        "drawDashedVerticalLine"
                    },
                    DASH
                ),
                Else,
                LocalGet(1),
            ]);
            for id in if horizontal {
                [4, 3, 5, 3]
            } else {
                [3, 4, 3, 5]
            } {
                c.push(LocalGet(id));
            }
            c.extend([call!(G, "drawLine", "(IIII)V"), End]);
        }
        "drawDashedHorizontalLine" | "drawDashedVerticalLine" => {
            c.extend([
                LocalGet(3),
                LocalGet(4),
                I32GeS,
                If(E),
                Return,
                End,
                LocalGet(3),
                LocalGet(3),
                I32Const(2),
                I32RemS,
                I32Add,
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                LocalGet(4),
                I32GeS,
                BrIf(1),
                LocalGet(1),
            ]);
            for id in if k == "drawDashedHorizontalLine" {
                [3, 2]
            } else {
                [2, 3]
            } {
                c.push(LocalGet(id));
            }
            c.extend([
                I32Const(1),
                I32Const(1),
                call!(G, "fillRect", "(IIII)V"),
                LocalGet(3),
                I32Const(i32::MAX - 1),
                I32GeS,
                BrIf(1),
                LocalGet(3),
                I32Const(2),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
        }
        "getBaselineResizeBehavior" => {
            let ty =
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
            let id = l.classes.load_builtin(ty);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(ui::UI, k, d), false)?.0),
                Drop,
                Call(l.initialize(id)),
                GlobalGet(l.object_constant(ty, "CONSTANT_ASCENT").index),
            ]);
        }
        "getBaseline" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(l.special_call(class, &method(ui::UI, k, d), false)?.0),
                Drop,
                LocalGet(0),
                call!(BASIC, "createDefaultCellRenderer", READ_RENDERER),
            ]);
            tree!();
            c.extend([
                lit!("a"),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(-1),
                I32Const(0),
                call!(RENDERER_API, "getTreeCellRendererComponent", RENDER),
                LocalSet(4),
            ]);
            tree!();
            c.extend([
                call!(TREE, "getRowHeight", "()I"),
                LocalTee(6),
                I32Const(0),
                I32GtS,
                If(IB),
                LocalGet(4),
                I32Const(i32::MAX),
                LocalGet(6),
                call!(AWT, k, "(II)I"),
                Else,
                LocalGet(4),
                call!(AWT, "getPreferredSize", READ_SIZE),
                LocalSet(5),
                LocalGet(4),
            ]);
            let dim = l.classes.load(DIM)?;
            for key in ["width", "height"] {
                field(dim, read_slot(l, class, m, DIM, key, "I")?, 5, &mut c);
            }
            c.extend([call!(AWT, k, "(II)I"), End]);
            tree!();
            c.extend([
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(5),
            ]);
            let inset = l.classes.load("java/awt/Insets")?;
            field(
                inset,
                read_slot(l, class, m, "java/awt/Insets", "top", "I")?,
                5,
                &mut c,
            );
            c.push(I32Add);
        }
        _ => bail!("unknown tree appearance {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
