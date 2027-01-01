//! Dispatch connector painting through BasicTreeUI subclass hooks. Geometry
//! lives in tree_view::ui::legs and is shared by both component orientations.
use super::*;
use unjw_swing::api::{
    tree_selection::GET_PATH,
    tree_ui::{
        appearance::LINE,
        layout::LAST,
        legs::{CACHE, VERTICAL},
    },
    tree_widget::geometry::GET_BOUNDS,
};
const B: &str = ui::BASIC;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const TABLE: &str = "java/util/Hashtable";
const G: &str = "java/awt/Graphics";
const INSETS: &str = "java/awt/Insets";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let k = m.name.as_str();
    let rect = l.classes.load(RECT)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == TREE_API)?
                    .0,
            )
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            call!(B, $k, $d)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, B, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! val {
        ($id:expr,$key:expr) => {
            field(rect, read_slot(l, class, m, RECT, $key, "I")?, $id, &mut c)
        };
    }
    macro_rules! inset {
        ($key:expr) => {
            field(
                l.classes.load(INSETS)?,
                read_slot(l, class, m, INSETS, $key, "I")?,
                3,
                &mut c,
            )
        };
    }
    macro_rules! alloc {($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
    let ty=l.allocate(class,$t)?;
    let init=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tree connector resource")?;
    c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(init)]);
 }};}
    macro_rules! center {
        ($id:expr) => {{
            val!($id, "y");
            val!($id, "height");
            c.extend([I32Const(2), I32DivS, I32Add]);
        }};
    }
    match k {
        "initLegs" => {
            locals.push(PAYLOAD);
            alloc!(TABLE, "(I)V", 1, I32Const(7));
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, B, "drawingCache", CACHE)?),
                LocalGet(0),
                cast(class),
                Call(
                    l.string_literal(&"Tree.paintLines".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                Call(l.call(
                    class,
                    &method(
                        look::MANAGER,
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                    ),
                    false,
                )?),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(1),
                Else,
                LocalGet(1),
                call!("java/lang/Boolean", "booleanValue", "()Z"),
                End,
                store(class, slot(l, class, m, B, "paintLines", "Z")?),
            ]);
        }
        "paintLegs" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("tree", TREE_TYPE);
            c.extend([LocalSet(10), LocalGet(2), RefIsNull, If(E)]);
            alloc!(
                RECT,
                "(IIII)V",
                2,
                I32Const(0),
                I32Const(0),
                LocalGet(10),
                call!(AWT, "getWidth", "()I"),
                LocalGet(10),
                call!(AWT, "getHeight", "()I")
            );
            c.push(End);
            get!("drawingCache", CACHE);
            c.extend([
                LocalSet(11),
                LocalGet(5),
                LocalSet(12),
                Block(E),
                Loop(E),
                LocalGet(12),
                call!(PATH, "getParentPath", GET_PATH),
                LocalTee(12),
                RefIsNull,
                BrIf(1),
                LocalGet(11),
                LocalGet(12),
                call!(TABLE, "containsKey", "(Ljava/lang/Object;)Z"),
                BrIf(1),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(12),
                own!("paintVerticalPartOfLeg", VERTICAL),
                LocalGet(11),
                LocalGet(12),
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                call!(
                    TABLE,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                Drop,
                Br(0),
                End,
                End,
            ]);
            for i in 0..=9 {
                c.push(LocalGet(i));
            }
            c.push(own!("paintHorizontalPartOfLeg", ui::ROW_PAINT));
        }
        "paintHorizontalPartOfLeg" | "paintVerticalPartOfLeg" => {
            let h = k == "paintHorizontalPartOfLeg";
            let tree = if h { 10 } else { 5 };
            let path = if h { 5 } else { 4 };
            locals.push(PAYLOAD);
            if !h {
                locals.extend([PAYLOAD; 5]);
            }
            // 11 mode, 12 orientation, 13 x, 14 top, 15 last child center,
            // 16 first child center, 17 child depth, 18..20 returned segment.
            locals.extend([I; 10]);
            get!("paintLines", "Z");
            c.extend([I32Eqz, If(E), Return, End]);
            get!("tree", TREE_TYPE);
            c.extend([
                LocalTee(tree),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalSet(12),
                LocalGet(path),
                call!(PATH, "getPathCount", "()I"),
                LocalSet(17),
                LocalGet(0),
                own!("getShowsRootHandles", "()Z"),
                I32Eqz,
                If(E),
                LocalGet(17),
                I32Const(if h { 1 } else { 0 }),
                LocalGet(0),
                own!("isRootVisible", "()Z"),
                I32Eqz,
                I32Add,
                I32LeS,
                If(E),
                Return,
                End,
                End,
            ]);
            if !h {
                c.extend([
                    I32Const(1),
                    LocalSet(11),
                    LocalGet(0),
                    I32Const(-1),
                    LocalGet(17),
                    own!("getRowX", "(II)I"),
                    LocalSet(13),
                    LocalGet(12),
                    If(E),
                    LocalGet(13),
                ]);
                inset!("left");
                c.extend([
                    I32Add,
                    LocalSet(13),
                    Else,
                    LocalGet(tree),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(13),
                    I32Sub,
                ]);
                inset!("right");
                c.extend([
                    I32Sub,
                    LocalSet(13),
                    End,
                    LocalGet(tree),
                    LocalGet(0),
                    LocalGet(path),
                    own!("getLastChildPath", LAST),
                    call!(TREE, "getPathBounds", GET_BOUNDS),
                    LocalTee(8),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                ]);
                center!(8);
                c.extend([
                    LocalSet(15),
                    LocalGet(tree),
                    LocalGet(path),
                    call!(TREE, "getPathBounds", GET_BOUNDS),
                    LocalTee(6),
                    RefIsNull,
                    If(E),
                ]);
                inset!("top");
                c.extend([LocalSet(14), Else]);
                val!(6, "y");
                val!(6, "height");
                c.extend([
                    I32Add,
                    LocalSet(14),
                    End,
                    LocalGet(17),
                    I32Const(1),
                    I32Eq,
                    LocalGet(0),
                    own!("isRootVisible", "()Z"),
                    I32Eqz,
                    I32And,
                    If(E),
                    LocalGet(0),
                    own!("getModel", GET_TREE),
                    LocalTee(9),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(9),
                    LocalGet(9),
                    call!(TREE_API, "getRoot", OBJ),
                    LocalTee(10),
                    call!(TREE_API, "getChildCount", "(Ljava/lang/Object;)I"),
                    I32Const(0),
                    I32GtS,
                    If(E),
                    LocalGet(tree),
                    LocalGet(path),
                    LocalGet(9),
                    LocalGet(10),
                    I32Const(0),
                    call!(
                        TREE_API,
                        "getChild",
                        "(Ljava/lang/Object;I)Ljava/lang/Object;"
                    ),
                    call!(
                        PATH,
                        "pathByAddingChild",
                        "(Ljava/lang/Object;)Ljavax/swing/tree/TreePath;"
                    ),
                    call!(TREE, "getPathBounds", GET_BOUNDS),
                    LocalTee(7),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    I32Const(2),
                    LocalSet(11),
                ]);
                inset!("top");
                c.push(LocalSet(14));
                center!(7);
                c.extend([LocalSet(16), End, End, End, End]);
            }
            c.extend([LocalGet(11), LocalGet(12)]);
            for key in ["x", "y", "width", "height"] {
                val!(2, key);
            }
            if h {
                for key in ["x", "y", "width", "height"] {
                    val!(4, key);
                }
            } else {
                for i in 13..=16 {
                    c.push(LocalGet(i));
                }
            }
            c.extend([
                LocalGet(0),
                own!("getRightChildIndent", "()I"),
                LocalGet(0),
                own!(
                    if h {
                        "getHorizontalLegBuffer"
                    } else {
                        "getVerticalLegBuffer"
                    },
                    "()I"
                ),
                Call(l.import(Import::SwingTreeLeg)),
                LocalSet(20),
                LocalSet(19),
                LocalSet(18),
                LocalGet(19),
                LocalGet(20),
                I32GtS,
                If(E),
                Return,
                End,
                LocalGet(1),
                LocalGet(0),
                own!("getHashColor", "()Ljava/awt/Color;"),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(0),
                LocalGet(1),
                LocalGet(tree),
                LocalGet(18),
                LocalGet(19),
                LocalGet(20),
                own!(
                    if h {
                        "paintHorizontalLine"
                    } else {
                        "paintVerticalLine"
                    },
                    LINE
                ),
            ]);
        }
        _ => bail!("unknown tree leg method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
