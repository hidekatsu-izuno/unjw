//! Compute insertion feedback from the bounds of the neighboring rows.
use super::*;
use unjw_swing::api::{
    table_component::TREE as LOCATION,
    tree_selection::GET_PATH,
    tree_ui::appearance::{DROP_CHECK, DROP_RECT},
    tree_widget::geometry::GET_BOUNDS,
};
const INSETS: &str = "java/awt/Insets";
const COUNT: &str = "(Ljava/lang/Object;)I";
const CHILD: &str = "(Ljava/lang/Object;I)Ljava/lang/Object;";
const APPEND: &str = "(Ljava/lang/Object;)Ljavax/swing/tree/TreePath;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let rect = l.classes.load(RECT)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == TREE_API)?
                    .0,
            )
        };
    }
    macro_rules! tree {
        () => {
            field(
                class,
                read_slot(l, class, m, BASIC, "tree", TREE_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! val {
        ($id:expr,$key:expr) => {
            field(rect, read_slot(l, class, m, RECT, $key, "I")?, $id, &mut c)
        };
    }
    macro_rules! put {($key:expr,$($arg:expr),+)=>{c.extend([LocalGet(6),cast(rect),$($arg,)+store(rect,slot(l,class,m,RECT,$key,"I")?)])};}
    match m.name.as_str() {
        "isDropLine" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                call!(LOCATION, "getPath", GET_PATH),
                RefIsNull,
                I32Eqz,
                LocalGet(1),
                call!(LOCATION, "getChildIndex", "()I"),
                I32Const(-1),
                I32Ne,
                I32And,
            ]);
        }
        "paintDropLine" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.push(LocalGet(0));
            tree!();
            c.extend([
                call!(
                    TREE,
                    "getDropLocation",
                    "()Ljavax/swing/JTree$DropLocation;"
                ),
                LocalTee(2),
                call!(BASIC, "isDropLine", DROP_CHECK),
                I32Eqz,
                If(E),
                Return,
                End,
                Call(
                    l.string_literal(&"Tree.dropLineColor".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                Call(l.call(
                    class,
                    &method(
                        look::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;",
                    ),
                    false,
                )?),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                LocalGet(3),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(0),
                LocalGet(2),
                call!(BASIC, "getDropLineRect", DROP_RECT),
                LocalSet(3),
                LocalGet(1),
            ]);
            for key in ["x", "y", "width", "height"] {
                val!(3, key);
            }
            c.push(call!(G, "fillRect", "(IIII)V"));
        }
        "getDropLineRect" => {
            // Slots: tree, path, model, parent, result, insets or x bounds;
            // index, child count, rows, x, y, width, trailing edge.
            locals.extend([PAYLOAD; 6]);
            locals.extend([INT; 7]);
            nonnull(1, l, &mut c);
            tree!();
            c.extend([
                LocalSet(2),
                LocalGet(1),
                call!(LOCATION, "getPath", GET_PATH),
                LocalSet(3),
                LocalGet(1),
                call!(LOCATION, "getChildIndex", "()I"),
                LocalSet(8),
                LocalGet(2),
                call!(TREE, "getRowCount", "()I"),
                LocalTee(10),
                I32Eqz,
                If(E),
                LocalGet(2),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(7),
            ]);
            let ins = l.classes.load(INSETS)?;
            field(ins, read_slot(l, class, m, INSETS, "left", "I")?, 7, &mut c);
            c.push(LocalSet(11));
            field(ins, read_slot(l, class, m, INSETS, "top", "I")?, 7, &mut c);
            c.push(LocalSet(12));
            c.extend([
                LocalGet(2),
                call!(AWT, "getWidth", "()I"),
                LocalGet(11),
                I32Sub,
            ]);
            field(
                ins,
                read_slot(l, class, m, INSETS, "right", "I")?,
                7,
                &mut c,
            );
            c.extend([I32Sub, LocalSet(13)]);
            let ty = l.allocate(class, RECT)?;
            let ctor = l
                .construct(class, &method(RECT, "<init>", "()V"), ty, ty)?
                .context("drop rectangle")?;
            c.extend([
                l.new_object(ty),
                LocalTee(6),
                Call(ctor),
                Else,
                LocalGet(2),
                call!(TREE, "getModel", GET_TREE),
                LocalSet(4),
                LocalGet(3),
                call!(PATH, "getLastPathComponent", OBJ),
                LocalSet(5),
                LocalGet(8),
                LocalGet(4),
                LocalGet(5),
                call!(TREE_API, "getChildCount", COUNT),
                LocalTee(9),
                I32GeS,
                LocalTee(14),
                LocalGet(4),
                call!(TREE_API, "getRoot", OBJ),
                LocalGet(5),
                RefEq,
                I32And,
                If(E),
                LocalGet(2),
                LocalGet(10),
                I32Const(1),
                I32Sub,
                call!(TREE, "getRowBounds", ROW_BOUNDS),
                LocalSet(6),
                LocalGet(2),
                call!(TREE, "isRootVisible", "()Z"),
                I32Eqz,
                LocalGet(9),
                I32Eqz,
                I32Or,
                If(E),
                LocalGet(2),
                I32Const(0),
                call!(TREE, "getRowBounds", ROW_BOUNDS),
                LocalSet(7),
                Else,
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(9),
                I32Const(1),
                I32Sub,
                call!(TREE_API, "getChild", CHILD),
                call!(PATH, "pathByAddingChild", APPEND),
                call!(TREE, "getPathBounds", GET_BOUNDS),
                LocalSet(7),
                End,
                Else,
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(8),
                LocalGet(14),
                I32Sub,
                call!(TREE_API, "getChild", CHILD),
                call!(PATH, "pathByAddingChild", APPEND),
                call!(TREE, "getPathBounds", GET_BOUNDS),
                LocalTee(6),
                LocalSet(7),
                End,
            ]);
            nonnull(6, l, &mut c);
            nonnull(7, l, &mut c);
            val!(7, "x");
            c.push(LocalSet(11));
            val!(7, "width");
            c.push(LocalSet(13));
            c.extend([
                LocalGet(9),
                I32Eqz,
                LocalGet(2),
                call!(TREE, "isRootVisible", "()Z"),
                I32And,
                If(E),
            ]);
            field(
                class,
                read_slot(l, class, m, BASIC, "totalChildIndent", "I")?,
                0,
                &mut c,
            );
            c.extend([
                LocalTee(9),
                LocalGet(11),
                I32Add,
                LocalSet(11),
                LocalGet(13),
                LocalGet(9),
                I32Sub,
                LocalGet(9),
                I32Sub,
                LocalSet(13),
                End,
            ]);
            val!(6, "y");
            val!(6, "height");
            c.extend([
                LocalGet(14),
                I32Mul,
                I32Add,
                LocalSet(12),
                End,
                LocalGet(2),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                If(E),
                LocalGet(11),
                LocalGet(13),
                I32Add,
                I32Const(100),
                I32Sub,
                LocalSet(11),
                End,
            ]);
            put!("x", LocalGet(11));
            put!("y", LocalGet(12), LocalGet(12), I32Const(0), I32Ne, I32Sub);
            put!("width", I32Const(100));
            put!("height", I32Const(2));
            c.push(LocalGet(6));
        }
        _ => bail!("unknown drop target {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
