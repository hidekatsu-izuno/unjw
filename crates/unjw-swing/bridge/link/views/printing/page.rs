//! Column bands share the same row range. Both dimensions consume at least
//! one item even when the first row or column exceeds the imageable extent.
use super::*;
use unjw_swing::api::table_header::{GET_HEADER, HEADER_TYPE, TABLE_TYPE};
const G: &str = "java/awt/Graphics";
const G2: &str = "java/awt/Graphics2D";
const PAGE: &str = "java/awt/print/PageFormat";
const METRICS: &str = "java/awt/FontMetrics";
const I: ValType = ValType::I32;
const E: BlockType = BlockType::Empty;
const INT: BlockType = BlockType::Result(I);
const DRAW: &str = "(Ljava/awt/Graphics;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == COLUMN_MODEL)?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! read {
        ($key:expr,$ty:expr) => {
            field(
                class,
                read_slot(l, class, m, PRINTABLE, $key, $ty)?,
                0,
                &mut c,
            )
        };
        ($key:expr) => {
            read!($key, "I")
        };
    }
    macro_rules! write {
        ($key:expr,$ty:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, PRINTABLE, $key, $ty)?),
            ])
        };
        ($key:expr,$id:expr) => {
            write!($key, "I", $id)
        };
    }
    macro_rules! orient {
        ($t:expr) => {
            c.extend([
                LocalGet($t),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
            ])
        };
    }
    macro_rules! fit {
        () => {{
            let mode = l.classes.load(MODE)?;
            c.push(Call(l.initialize(mode)));
            read!("printMode", MODE_TYPE);
            c.extend([
                GlobalGet(enum_field(l, class, m, MODE, "FIT_WIDTH")?),
                RefEq,
            ]);
        }};
    }
    macro_rules! check {
        ($msg:expr) => {{
            c.extend([I32Const(0), I32LeS, If(E)]);
            let msg = lit!($msg);
            exceptions::throw_new_with_message(
                l.exception(Builtin::AwtPrint(
                    crate::wasm::bytecode::awtprint::Class::PrinterException,
                )),
                msg,
                &mut c,
            );
            c.push(End);
        }};
    }
    match m.name.as_str() {
        "<init>" => {
            locals.extend([PAYLOAD, I]);
            write!("table", TABLE_TYPE, 1);
            write!("printMode", MODE_TYPE, 2);
            write!("headerFormat", FORMAT, 3);
            write!("footerFormat", FORMAT, 4);
            c.extend([
                LocalGet(1),
                call!(TABLE, "getTableHeader", GET_HEADER),
                LocalSet(5),
            ]);
            write!("header", HEADER_TYPE, 5);
            c.extend([
                LocalGet(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(5),
                call!(AWT, "getHeight", "()I"),
                LocalSet(6),
            ]);
            write!("headerHeight", 6);
            c.extend([
                End,
                LocalGet(1),
                call!(TABLE, "getColumnModel", GET_COLUMNS),
                LocalSet(5),
            ]);
            write!("colModel", COLUMNS_TYPE, 5);
            c.extend([
                LocalGet(5),
                call!(COLUMN_MODEL, "getTotalColumnWidth", "()I"),
                LocalSet(6),
            ]);
            write!("totalColWidth", 6);
            c.extend([I32Const(-1), LocalSet(6)]);
            write!("last", 6);
            for (key, bold, size) in [("headerFont", 1, 18f32), ("footerFont", 0, 12f32)] {
                c.extend([
                    LocalGet(1),
                    call!(AWT, "getFont", "()Ljava/awt/Font;"),
                    I32Const(bold),
                    F32Const(size.into()),
                    call!("java/awt/Font", "deriveFont", "(IF)Ljava/awt/Font;"),
                    LocalSet(5),
                ]);
                write!(key, FONT, 5);
            }
        }
        "findNextClip" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            locals.extend([I; 11]);
            read!("table", TABLE_TYPE);
            c.push(LocalSet(3));
            read!("colModel", COLUMNS_TYPE);
            c.push(LocalSet(4));
            orient!(3);
            c.push(LocalSet(5));
            let fields = [
                ("row", 6),
                ("col", 7),
                ("x", 8),
                ("y", 9),
                ("width", 10),
                ("height", 11),
                ("totalColWidth", 12),
            ];
            for (k, i) in fields {
                read!(k);
                c.push(LocalSet(i));
            }
            c.extend([
                LocalGet(7),
                I32Eqz,
                If(E),
                LocalGet(5),
                If(INT),
                I32Const(0),
                Else,
                LocalGet(12),
                End,
                LocalSet(8),
                LocalGet(9),
                LocalGet(11),
                I32Add,
                LocalSet(9),
                I32Const(0),
                LocalSet(10),
                I32Const(0),
                LocalSet(11),
                LocalGet(3),
                call!(TABLE, "getRowCount", "()I"),
                LocalSet(13),
                Block(E),
                Loop(E),
                LocalGet(3),
                LocalGet(6),
                call!(TABLE, "getRowHeight", "(I)I"),
                LocalSet(14),
                LocalGet(11),
                LocalGet(14),
                I32Add,
                LocalGet(2),
                I32GtS,
                LocalGet(11),
                I32Eqz,
                I32Eqz,
                I32And,
                BrIf(1),
                LocalGet(11),
                LocalGet(14),
                I32Add,
                LocalSet(11),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalTee(6),
                LocalGet(13),
                I32LtS,
                BrIf(0),
                End,
                End,
                End,
            ]);
            fit!();
            c.extend([
                If(E),
                I32Const(0),
                LocalSet(8),
                LocalGet(12),
                LocalSet(10),
                Else,
                LocalGet(5),
                If(E),
                LocalGet(8),
                LocalGet(10),
                I32Add,
                LocalSet(8),
                End,
                I32Const(0),
                LocalSet(10),
                LocalGet(3),
                call!(TABLE, "getColumnCount", "()I"),
                LocalSet(13),
                Block(E),
                Loop(E),
                LocalGet(7),
                LocalGet(13),
                I32GeS,
                If(E),
                I32Const(0),
                LocalSet(7),
                Br(2),
                End,
                LocalGet(4),
                LocalGet(7),
                call!(COLUMN_MODEL, "getColumn", COL_GET),
                call!(COLUMN, "getWidth", "()I"),
                LocalSet(14),
                LocalGet(10),
                LocalGet(14),
                I32Add,
                LocalGet(1),
                I32GtS,
                LocalGet(10),
                I32Eqz,
                I32Eqz,
                I32And,
                BrIf(1),
                LocalGet(10),
                LocalGet(14),
                I32Add,
                LocalSet(10),
                LocalGet(5),
                I32Eqz,
                If(E),
                LocalGet(8),
                LocalGet(14),
                I32Sub,
                LocalSet(8),
                End,
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
                End,
            ]);
            for (k, i) in &fields[..6] {
                write!(k, *i);
            }
        }
        "print" => {
            const BOUNDS: &str = "java/awt/geom/Rectangle2D";
            locals.extend([PAYLOAD; 9]);
            locals.extend([I; 14]);
            locals.push(ValType::F64);
            read!("table", TABLE_TYPE);
            c.push(LocalSet(4));
            read!("header", HEADER_TYPE);
            c.push(LocalSet(5));
            for (k, i) in [("getImageableWidth", 13), ("getImageableHeight", 14)] {
                c.extend([
                    LocalGet(2),
                    call!(PAGE, k, "()D"),
                    I32TruncSatF64S,
                    LocalSet(i),
                ]);
            }
            c.push(LocalGet(13));
            check!("Width of printable area is too small.");
            c.extend([LocalGet(14), LocalSet(15)]);
            let arr = l.classes.load("[Ljava/lang/Object;")?;
            for (part, text, bounds, space) in [("header", 8, 10, 16), ("footer", 9, 11, 17)] {
                read!(&format!("{part}Format"), FORMAT);
                c.extend([
                    LocalTee(12),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(12),
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    Call(l.call(
                        class,
                        &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                        false,
                    )?),
                    ArrayNewFixed {
                        array_type_index: arr,
                        array_size: 1,
                    },
                    call!(
                        "java/text/Format",
                        "format",
                        "(Ljava/lang/Object;)Ljava/lang/String;"
                    ),
                    LocalSet(text),
                    LocalGet(1),
                ]);
                read!(&format!("{part}Font"), FONT);
                c.extend([
                    call!(G, "setFont", "(Ljava/awt/Font;)V"),
                    LocalGet(1),
                    call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                    LocalGet(text),
                    LocalGet(1),
                    call!(
                        METRICS,
                        "getStringBounds",
                        "(Ljava/lang/String;Ljava/awt/Graphics;)Ljava/awt/geom/Rectangle2D;"
                    ),
                    LocalSet(bounds),
                    LocalGet(15),
                    LocalGet(bounds),
                    call!(BOUNDS, "getHeight", "()D"),
                    F64Ceil,
                    I32TruncSatF64S,
                    I32Const(8),
                    I32Add,
                    LocalTee(space),
                    I32Sub,
                    LocalSet(15),
                    End,
                ]);
            }
            c.push(LocalGet(15));
            check!("Height of printable area is too small.");
            for (k, i) in [("headerHeight", 18), ("totalColWidth", 19), ("last", 20)] {
                read!(k);
                c.push(LocalSet(i));
            }
            fit!();
            c.extend([
                LocalTee(25),
                LocalGet(19),
                LocalGet(13),
                I32GtS,
                I32And,
                If(BlockType::Result(ValType::F64)),
                LocalGet(13),
                F64ConvertI32S,
                LocalGet(19),
                F64ConvertI32S,
                F64Div,
                Else,
                F64Const(1f64.into()),
                End,
                LocalSet(27),
                Block(E),
                Loop(E),
                LocalGet(20),
                LocalGet(3),
                I32GeS,
                BrIf(1),
            ]);
            read!("row");
            c.extend([LocalGet(4), call!(TABLE, "getRowCount", "()I"), I32GeS]);
            read!("col");
            c.extend([
                I32Eqz,
                I32And,
                If(E),
                I32Const(1),
                Return,
                End,
                LocalGet(0),
                LocalGet(13),
                F64ConvertI32S,
                LocalGet(27),
                F64Div,
                I32TruncSatF64S,
                LocalGet(15),
                LocalGet(18),
                I32Sub,
                F64ConvertI32S,
                LocalGet(27),
                F64Div,
                I32TruncSatF64S,
                Call(
                    l.special_call(class, &method(PRINTABLE, "findNextClip", "(II)V"), false)?
                        .0,
                ),
            ]);
            for (k, size) in [("x", "Width"), ("y", "Height")] {
                read!(k);
                c.extend([
                    LocalGet(4),
                    call!(AWT, &format!("get{size}"), "()I"),
                    I32GeS,
                ]);
                read!(&size.to_lowercase());
                c.extend([I32Const(0), I32LeS, I32Or, If(E), I32Const(1), Return, End]);
            }
            c.extend([LocalGet(20), I32Const(1), I32Add, LocalSet(20)]);
            write!("last", 20);
            c.extend([Br(0), End, End]);
            for (k, i) in [("x", 21), ("y", 22), ("width", 23), ("height", 24)] {
                read!(k);
                c.push(LocalSet(i));
            }
            c.extend([
                LocalGet(1),
                call!(G, "create", "()Ljava/awt/Graphics;"),
                LocalTee(6),
                LocalGet(2),
                call!(PAGE, "getImageableX", "()D"),
                LocalGet(2),
                call!(PAGE, "getImageableY", "()D"),
                call!(G2, "translate", "(DD)V"),
            ]);
            let color = l.classes.load("java/awt/Color")?;
            c.extend([
                Call(l.initialize(color)),
                LocalGet(6),
                GlobalGet(enum_field(l, class, m, "java/awt/Color", "BLACK")?),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
            ]);
            for (part, text, bounds) in [("footer", 9, 11), ("header", 8, 10)] {
                c.extend([LocalGet(text), RefIsNull, I32Eqz, If(E), LocalGet(6)]);
                read!(&format!("{part}Font"), FONT);
                c.extend([
                    call!(G, "setFont", "(Ljava/awt/Font;)V"),
                    LocalGet(13),
                    F64ConvertI32S,
                    LocalGet(bounds),
                    call!(BOUNDS, "getWidth", "()D"),
                    F64Sub,
                    I32TruncSatF64S,
                    LocalSet(26),
                    LocalGet(6),
                    LocalGet(text),
                    LocalGet(26),
                    I32Const(0),
                    I32GtS,
                    If(INT),
                    LocalGet(26),
                    I32Const(2),
                    I32DivS,
                    Else,
                ]);
                orient!(4);
                c.extend([
                    If(INT),
                    I32Const(0),
                    Else,
                    LocalGet(26),
                    End,
                    End,
                    LocalGet(bounds),
                    call!(BOUNDS, "getY", "()D"),
                    F64Abs,
                    F64Ceil,
                    I32TruncSatF64S,
                ]);
                if text == 9 {
                    c.extend([
                        LocalGet(14),
                        LocalGet(17),
                        I32Sub,
                        I32Const(8),
                        I32Add,
                        I32Add,
                    ]);
                }
                c.extend([call!(G, "drawString", "(Ljava/lang/String;II)V"), End]);
            }
            c.extend([
                LocalGet(6),
                I32Const(0),
                LocalGet(16),
                call!(G, "translate", "(II)V"),
                LocalGet(6),
                I32Const(0),
                I32Const(0),
                LocalGet(13),
                LocalGet(15),
                call!(G, "clipRect", "(IIII)V"),
                LocalGet(27),
                F64Const(1f64.into()),
                F64Ne,
                If(E),
                LocalGet(6),
                LocalGet(27),
                LocalGet(27),
                call!(G2, "scale", "(DD)V"),
                Else,
                LocalGet(6),
                LocalGet(13),
                LocalGet(23),
                I32Sub,
                I32Const(2),
                I32DivS,
                I32Const(0),
                call!(G, "translate", "(II)V"),
                End,
            ]);
            for header in [true, false] {
                if header {
                    c.extend([LocalGet(5), RefIsNull, I32Eqz, If(E)]);
                } else {
                    c.extend([LocalGet(25), If(E), LocalGet(4), lit!("Table.printMode")]);
                    read!("printMode", MODE_TYPE);
                    c.extend([
                        call!(
                            COMPONENT,
                            "putClientProperty",
                            "(Ljava/lang/Object;Ljava/lang/Object;)V"
                        ),
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(6),
                    call!(G, "create", "()Ljava/awt/Graphics;"),
                    LocalTee(7),
                    I32Const(0),
                    if header { I32Const(0) } else { LocalGet(18) },
                    LocalGet(23),
                    LocalGet(if header { 18 } else { 24 }),
                    call!(G, "clipRect", "(IIII)V"),
                    LocalGet(7),
                    I32Const(0),
                    LocalGet(21),
                    I32Sub,
                ]);
                if header {
                    c.push(I32Const(0));
                } else {
                    c.extend([LocalGet(18), LocalGet(22), I32Sub]);
                }
                c.extend([
                    call!(G, "translate", "(II)V"),
                    LocalGet(if header { 5 } else { 4 }),
                    LocalGet(7),
                    call!(COMPONENT, "print", DRAW),
                    LocalGet(7),
                    call!(G, "dispose", "()V"),
                ]);
                if header {
                    c.push(End);
                }
            }
            c.extend([
                LocalGet(6),
                I32Const(0),
                I32Const(0),
                LocalGet(23),
                LocalGet(24),
                LocalGet(18),
                I32Add,
                call!(G, "drawRect", "(IIII)V"),
                LocalGet(25),
                If(E),
                LocalGet(4),
                lit!("Table.printMode"),
                RefNull(NULL_REF),
                call!(
                    COMPONENT,
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                End,
                LocalGet(6),
                call!(G, "dispose", "()V"),
                I32Const(0),
            ]);
        }
        _ => bail!("unknown table printable method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
