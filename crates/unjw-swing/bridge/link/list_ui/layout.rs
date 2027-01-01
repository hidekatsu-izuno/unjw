//! Cache per-cell heights for vertical lists. Wrapping lists share the maximum
//! renderer height. The same measurements feed ListGeometry and repaint.
use super::*;
use unjw_swing::api::{
    jlist::{BASIC as B, delegate as api},
    renderer::CONTAINER,
};
const I: ValType = ValType::I32;
const E: BlockType = BlockType::Empty;
const RENDERER: &str = "javax/swing/ListCellRenderer";
const READ_RENDERER: &str = "()Ljavax/swing/ListCellRenderer;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let ints = l.classes.load("[I")?;
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, B, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, B, $k, $d)?),
            ])
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, MODEL_API | RENDERER),
                )?
                .0,
            )
        };
    }
    macro_rules! list {
        () => {
            get!("list", jl::LTYPE)
        };
    }
    macro_rules! fail {
        () => {
            c.extend([If(E), I32Const(-1), Return, End])
        };
    }
    match k {
        "maybeUpdateLayoutState" => {
            get!("updateLayoutStateNeeded", "I");
            c.extend([If(E), LocalGet(0), call!(B, "updateLayoutState", "()V")]);
            put!("updateLayoutStateNeeded", "I", I32Const(0));
            c.push(End);
        }
        "updateLayoutState" => {
            // 1 list, 2 model, 3 renderer, 4 component, 5 dimension, 6 heights,
            // 7 count, 8 width, 9 height, 10 index, 11 max height, 12 measure width.
            locals.extend([PAYLOAD; 6]);
            locals.extend([I; 6]);
            list!();
            c.extend([
                LocalTee(1),
                call!(WIDGET, "getModel", READ_MODEL),
                LocalTee(2),
                call!(MODEL_API, "getSize", "()I"),
                LocalSet(7),
                LocalGet(1),
                call!(WIDGET, "getFixedCellWidth", "()I"),
                LocalTee(8),
                I32Const(-1),
                I32Eq,
                LocalSet(12),
                LocalGet(1),
                call!(WIDGET, "getFixedCellHeight", "()I"),
                LocalTee(9),
                I32Const(-1),
                I32Eq,
                If(E),
                LocalGet(7),
                l.new_array(ints),
                LocalSet(6),
                End,
                LocalGet(12),
                LocalGet(9),
                I32Const(-1),
                I32Eq,
                I32Or,
                If(E),
                LocalGet(1),
                call!(WIDGET, "getCellRenderer", READ_RENDERER),
                LocalTee(3),
                RefIsNull,
                If(E),
                LocalGet(12),
                If(E),
                I32Const(0),
                LocalSet(8),
                End,
                Else,
                Block(E),
                Loop(E),
                LocalGet(10),
                LocalGet(7),
                I32GeS,
                BrIf(1),
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                LocalGet(10),
                call!(MODEL_API, "getElementAt", "(I)Ljava/lang/Object;"),
                LocalGet(10),
                I32Const(0),
                I32Const(0),
                call!(RENDERER, "getListCellRendererComponent", RENDER),
                LocalSet(4),
            ]);
            get!("rendererPane", api::PANE);
            c.extend([
                LocalGet(4),
                call!(
                    CONTAINER,
                    "add",
                    "(Ljava/awt/Component;)Ljava/awt/Component;"
                ),
                Drop,
                LocalGet(4),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(5),
                LocalGet(12),
                If(E),
                LocalGet(8),
            ]);
            let dim = l.classes.load(DIM)?;
            let max = l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?;
            field(dim, read_slot(l, class, m, DIM, "width", "I")?, 5, &mut c);
            c.extend([
                Call(max),
                LocalSet(8),
                End,
                LocalGet(6),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(6),
                cast(ints),
                LocalGet(10),
            ]);
            field(dim, read_slot(l, class, m, DIM, "height", "I")?, 5, &mut c);
            c.extend([ArraySet(ints), LocalGet(11)]);
            field(dim, read_slot(l, class, m, DIM, "height", "I")?, 5, &mut c);
            c.extend([
                Call(max),
                LocalSet(11),
                End,
                LocalGet(10),
                I32Const(1),
                I32Add,
                LocalSet(10),
                Br(0),
                End,
                End,
                End,
                End,
                LocalGet(1),
                call!(WIDGET, "getLayoutOrientation", "()I"),
                LocalGet(6),
                RefIsNull,
                I32Eqz,
                I32Mul,
                If(E),
                LocalGet(11),
                LocalSet(9),
                RefNull(NULL_REF),
                LocalSet(6),
                End,
            ]);
            put!("cellWidth", "I", LocalGet(8));
            put!("cellHeight", "I", LocalGet(9));
            put!("cellHeights", "[I", LocalGet(6));
            put!("columnCount", "I", I32Const(1));
        }
        "getRowHeight" | "convertRowToY" | "convertYToRow" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I]);
            list!();
            c.extend([
                LocalTee(2),
                call!(WIDGET, "getModel", READ_MODEL),
                call!(MODEL_API, "getSize", "()I"),
                LocalSet(5),
            ]);
            if k == "convertRowToY" {
                c.extend([LocalGet(1), LocalGet(5), I32GeU]);
                fail!();
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(1),
                    LocalGet(1),
                    call!(
                        B,
                        "getCellBounds",
                        "(Ljavax/swing/JList;II)Ljava/awt/Rectangle;"
                    ),
                    LocalTee(4),
                    RefIsNull,
                ]);
                fail!();
                field(
                    l.classes.load(RECT)?,
                    read_slot(l, class, m, RECT, "y", "I")?,
                    4,
                    &mut c,
                );
            } else {
                get!("cellHeights", "[I");
                c.push(LocalSet(3));
                if k == "getRowHeight" {
                    c.extend([LocalGet(1), I32Const(0), I32LtS]);
                    fail!();
                    c.extend([
                        LocalGet(2),
                        call!(WIDGET, "getLayoutOrientation", "()I"),
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        LocalGet(5),
                        I32GeS,
                    ]);
                    fail!();
                    c.extend([
                        LocalGet(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        LocalGet(3),
                        cast(ints),
                        ArrayLen,
                        I32GeU,
                    ]);
                    fail!();
                    c.extend([
                        LocalGet(3),
                        cast(ints),
                        LocalGet(1),
                        ArrayGet(ints),
                        Return,
                        End,
                        End,
                    ]);
                    get!("cellHeight", "I");
                } else {
                    c.extend([LocalGet(5), I32Const(0), I32LeS]);
                    fail!();
                    c.extend([
                        LocalGet(2),
                        call!(WIDGET, "getInsets", "()Ljava/awt/Insets;"),
                        LocalSet(4),
                    ]);
                    field(
                        l.classes.load(INSETS)?,
                        read_slot(l, class, m, INSETS, "top", "I")?,
                        4,
                        &mut c,
                    );
                    c.extend([LocalSet(6), LocalGet(3), RefIsNull, If(E)]);
                    get!("cellHeight", "I");
                    c.extend([
                        LocalTee(7),
                        I32Eqz,
                        If(E),
                        I32Const(0),
                        Return,
                        End,
                        LocalGet(1),
                        LocalGet(6),
                        I32Sub,
                        LocalGet(7),
                        I32DivS,
                        Return,
                        End,
                        LocalGet(5),
                        LocalGet(3),
                        cast(ints),
                        ArrayLen,
                        I32GtS,
                    ]);
                    fail!();
                    c.extend([
                        Block(E),
                        Loop(E),
                        LocalGet(7),
                        LocalGet(5),
                        I32GeS,
                        BrIf(1),
                        LocalGet(1),
                        LocalGet(6),
                        I32GeS,
                        LocalGet(1),
                        LocalGet(6),
                        LocalGet(3),
                        cast(ints),
                        LocalGet(7),
                        ArrayGet(ints),
                        I32Add,
                        LocalTee(6),
                        I32LtS,
                        I32And,
                        If(E),
                        LocalGet(7),
                        Return,
                        End,
                        LocalGet(7),
                        I32Const(1),
                        I32Add,
                        LocalSet(7),
                        Br(0),
                        End,
                        End,
                        LocalGet(5),
                        I32Const(1),
                        I32Sub,
                    ]);
                }
            }
        }
        _ => bail!("unknown list layout method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
