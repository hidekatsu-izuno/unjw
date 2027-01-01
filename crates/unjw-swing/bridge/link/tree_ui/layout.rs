//! Layout operations are deliberately virtual so overridden geometry and
//! application-provided TreeCellRenderer instances participate in sizing.
use super::*;
use unjw_swing::api::{
    tree_cache as cache,
    tree_ui::{layout::NODE, mouse},
};
const B: &str = ui::BASIC;
const E: BlockType = BlockType::Empty;
const IB: BlockType = BlockType::Result(INT);
const APPEND: &str = "(Ljava/lang/Object;)Ljavax/swing/tree/TreePath;";
const CHILD: &str = "(Ljava/lang/Object;I)Ljava/lang/Object;";
const COUNT: &str = "(Ljava/lang/Object;)I";
const RB: &str = "()Ljava/awt/Rectangle;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, TREE_API | RENDERER_API),
                )?
                .0,
            )
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            call!(B, $k, $d)
        };
    }
    macro_rules! tree {
        () => {
            field(
                class,
                read_slot(l, class, m, B, "tree", TREE_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! outer {
        ($key:expr,$d:expr) => {
            field(
                l.classes.load(B)?,
                read_slot(l, class, m, B, $key, $d)?,
                6,
                &mut c,
            )
        };
    }
    macro_rules! owner {
        () => {
            field(
                class,
                read_slot(l, class, m, NODE, "this$0", mouse::OWNER)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! rect {
        ($id:expr,$key:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $key, "I")?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! alloc {($ty:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
    let ty=l.allocate(class,$ty)?;
    let init=l.construct(class,&method($ty,"<init>",$d),ty,ty)?.context("tree layout helper")?;
    c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(init)]);
 }};}
    match k {
        "<init>" => {
            let ty = l.classes.load(cache::DIMENSIONS)?;
            let init = l
                .construct(class, &method(cache::DIMENSIONS, k, "()V"), ty, class)?
                .context("tree dimensions base")?;
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, NODE, "this$0", mouse::OWNER)?),
                LocalGet(0),
                Call(init),
            ]);
        }
        "getRowX" => {
            owner!();
            c.extend([LocalGet(1), LocalGet(2), own!(k, d)]);
        }
        "getNodeDimensions" => {
            // 6 UI, 7 tree, 8 editor or renderer component, 9 pane/size, 10 height.
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT]);
            owner!();
            c.push(LocalSet(6));
            nonnull(6, l, &mut c);
            outer!("tree", TREE_TYPE);
            c.push(LocalSet(7));
            outer!("editingComponent", "Ljava/awt/Component;");
            c.extend([LocalTee(8), RefIsNull, I32Eqz]);
            outer!("editingRow", "I");
            c.extend([
                LocalGet(2),
                I32Eq,
                I32And,
                If(E),
                LocalGet(6),
                own!("getRowHeight", "()I"),
                LocalSet(10),
                Else,
                LocalGet(6),
                own!("getCellRenderer", READ_RENDERER),
                LocalTee(8),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(8),
                LocalGet(7),
                LocalGet(1),
                LocalGet(7),
                LocalGet(2),
                call!(TREE, "isRowSelected", "(I)Z"),
                LocalGet(4),
                LocalGet(6),
                own!("getModel", GET_TREE),
                LocalGet(1),
                call!(TREE_API, "isLeaf", "(Ljava/lang/Object;)Z"),
                LocalGet(2),
                I32Const(0),
                call!(RENDERER_API, "getTreeCellRendererComponent", RENDER),
                LocalSet(8),
            ]);
            outer!("rendererPane", ui::PANE_TYPE);
            c.extend([
                LocalTee(9),
                call!(CONTAINER, "removeAll", "()V"),
                LocalGet(9),
                LocalGet(8),
                call!(
                    CONTAINER,
                    "add",
                    "(Ljava/awt/Component;)Ljava/awt/Component;"
                ),
                Drop,
                LocalGet(8),
                call!(AWT, "validate", "()V"),
                End,
                LocalGet(8),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(9),
            ]);
            nonnull(9, l, &mut c);
            c.extend([LocalGet(5), RefIsNull, If(E)]);
            alloc!(RECT, "()V", 5);
            let rect = l.classes.load(RECT)?;
            let dim = l.classes.load(DIM)?;
            c.extend([
                End,
                LocalGet(5),
                cast(rect),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                call!(NODE, "getRowX", "(II)I"),
                store(rect, slot(l, class, m, RECT, "x", "I")?),
            ]);
            for key in ["width", "height"] {
                c.extend([LocalGet(5), cast(rect)]);
                if key == "height" {
                    c.extend([
                        LocalGet(10),
                        I32Const(0),
                        I32GtS,
                        If(IB),
                        LocalGet(10),
                        Else,
                    ]);
                }
                field(dim, read_slot(l, class, m, DIM, key, "I")?, 9, &mut c);
                if key == "height" {
                    c.push(End);
                }
                c.push(store(rect, slot(l, class, m, RECT, key, "I")?));
            }
            c.push(LocalGet(5));
        }
        "createNodeDimensions" => {
            locals.push(PAYLOAD);
            alloc!(NODE, mouse::CTOR, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "createLayoutCache" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                own!("isLargeModel", "()Z"),
                LocalGet(0),
                own!("getRowHeight", "()I"),
                I32Const(0),
                I32GtS,
                I32And,
                If(E),
            ]);
            alloc!(cache::FIXED, "()V", 1);
            c.push(Else);
            alloc!(cache::VARIABLE, "()V", 1);
            c.extend([End, LocalGet(1)]);
        }
        "getModel" => field(
            class,
            read_slot(l, class, m, B, "treeModel", cache::MODEL_TYPE)?,
            0,
            &mut c,
        ),
        "getSelectionModel" => field(
            class,
            read_slot(
                l,
                class,
                m,
                B,
                "treeSelectionModel",
                unjw_swing::api::tree_widget::SELECTION_TYPE,
            )?,
            0,
            &mut c,
        ),
        "isLargeModel" => field(
            class,
            read_slot(l, class, m, B, "largeModel", "Z")?,
            0,
            &mut c,
        ),
        "getRowHeight"
        | "getShowsRootHandles"
        | "isRootVisible"
        | "isEditable"
        | "getCellEditor"
        | "getCellRenderer" => {
            locals.push(PAYLOAD);
            tree!();
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                if d.starts_with("()L") {
                    RefNull(NULL_REF)
                } else if k == "getRowHeight" {
                    I32Const(-1)
                } else {
                    I32Const(0)
                },
                Return,
                End,
                LocalGet(1),
                call!(TREE, k, d),
            ]);
        }
        "updateDepthOffset" => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(0),
                own!("getShowsRootHandles", "()Z"),
                LocalGet(0),
                own!("isRootVisible", "()Z"),
                I32Eqz,
                I32Sub,
                store(class, slot(l, class, m, B, "depthOffset", "I")?),
            ]);
        }
        "getLeadSelectionRow" | "updateLeadSelectionRow" => {
            c.extend([LocalGet(0), cast(class)]);
            tree!();
            c.extend([
                call!(TREE, "getLeadSelectionRow", "()I"),
                store(class, slot(l, class, m, B, "leadRow", "I")?),
            ]);
            if k == "getLeadSelectionRow" {
                field(class, read_slot(l, class, m, B, "leadRow", "I")?, 0, &mut c);
            }
        }
        "isLeaf" => {
            locals.push(PAYLOAD);
            c.push(LocalGet(0));
            tree!();
            c.extend([
                LocalGet(1),
                own!(
                    "getPathForRow",
                    "(Ljavax/swing/JTree;I)Ljavax/swing/tree/TreePath;"
                ),
                LocalTee(2),
                RefIsNull,
                If(E),
                I32Const(1),
                Return,
                End,
                LocalGet(0),
                own!("getModel", GET_TREE),
                LocalGet(2),
                call!(PATH, "getLastPathComponent", OBJ),
                call!(TREE_API, "isLeaf", "(Ljava/lang/Object;)Z"),
            ]);
        }
        "getLastChildPath" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            c.extend([
                LocalGet(0),
                own!("getModel", GET_TREE),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                LocalGet(1),
                call!(PATH, "getLastPathComponent", OBJ),
                LocalTee(3),
                call!(TREE_API, "getChildCount", COUNT),
                LocalTee(4),
                I32Const(0),
                I32LeS,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                I32Const(1),
                I32Sub,
                call!(TREE_API, "getChild", CHILD),
                call!(PATH, "pathByAddingChild", APPEND),
            ]);
        }
        "ensureRowsAreVisible" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT]);
            tree!();
            c.extend([
                LocalTee(3),
                RefIsNull,
                LocalGet(1),
                I32Const(0),
                I32LtS,
                I32Or,
                If(E),
                Return,
                End,
                LocalGet(2),
                LocalGet(0),
                LocalGet(3),
                own!("getRowCount", "(Ljavax/swing/JTree;)I"),
                I32GeS,
                If(E),
                Return,
                End,
                LocalGet(3),
                LocalGet(1),
                call!(TREE, "getRowBounds", ROW_BOUNDS),
                LocalTee(4),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(COMPONENT, "getVisibleRect", RB),
                LocalSet(5),
                LocalGet(1),
                LocalGet(2),
                I32Eq,
                If(E),
                Call(
                    l.string_literal(
                        &"Tree.scrollsHorizontallyAndVertically"
                            .encode_utf16()
                            .collect::<Vec<_>>(),
                    )
                    .1,
                ),
                Call(l.call(
                    class,
                    &method(look::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    false,
                )?),
                If(E),
                LocalGet(3),
                LocalGet(4),
                call!(COMPONENT, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                Return,
                End,
                End,
            ]);
            rect!(4, "y");
            c.push(LocalSet(7));
            rect!(5, "height");
            c.extend([
                LocalGet(7),
                I32Add,
                LocalSet(8),
                LocalGet(4),
                LocalSet(6),
                Block(E),
                Loop(E),
                LocalGet(1),
                LocalGet(2),
                I32GeS,
                BrIf(1),
                LocalGet(3),
                LocalGet(1),
                I32Const(1),
                I32Add,
                LocalTee(1),
                call!(TREE, "getRowBounds", ROW_BOUNDS),
                LocalTee(6),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
            rect!(6, "y");
            rect!(6, "height");
            c.extend([I32Add, LocalGet(8), I32LeS, BrIf(0), End, End]);
            let rect = l.classes.load(RECT)?;
            c.extend([LocalGet(4), cast(rect)]);
            rect!(5, "x");
            c.extend([
                store(rect, slot(l, class, m, RECT, "x", "I")?),
                LocalGet(4),
                cast(rect),
                I32Const(1),
                store(rect, slot(l, class, m, RECT, "width", "I")?),
                LocalGet(4),
                cast(rect),
            ]);
            rect!(6, "y");
            rect!(6, "height");
            c.extend([
                I32Add,
                LocalGet(7),
                I32Sub,
                store(rect, slot(l, class, m, RECT, "height", "I")?),
                LocalGet(3),
                LocalGet(4),
                call!(COMPONENT, "scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
            ]);
        }
        _ => bail!("unsupported tree layout {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
