//! Tab expansion is virtual and may even replace a shared Segment, so keep
//! the initial array, offset and count separate for the duration of a call.
use super::*;
const METRICS: &str = "java/awt/FontMetrics";
const GRAPHICS: &str = "java/awt/Graphics";
const G2: &str = "java/awt/Graphics2D";
pub(super) fn bind<Rd: Read + Seek>(l: &mut Linker<Rd>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == TAB)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    if k == "measure" {
        c.extend([
            LocalGet(3),
            I32Eqz,
            If(E),
            F32Const(0.0.into()),
            Return,
            End,
            LocalGet(4),
            If(BlockType::Result(F)),
            LocalGet(0),
            call!(METRICS, "getFont", "()Ljava/awt/Font;"),
            LocalGet(1),
            LocalGet(2),
            LocalGet(2),
            LocalGet(3),
            I32Add,
            LocalGet(0),
            call!(
                METRICS,
                "getFontRenderContext",
                "()Ljava/awt/font/FontRenderContext;"
            ),
            call!(
                "java/awt/Font",
                "getStringBounds",
                "([CIILjava/awt/font/FontRenderContext;)Ljava/awt/geom/Rectangle2D;"
            ),
            call!(R, "getWidth", "()D"),
            F32DemoteF64,
            Else,
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            call!(METRICS, "charsWidth", "([CII)I"),
            F32ConvertI32S,
            End,
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    let width = k == "getTabbedTextWidth";
    let draw = k == "drawTabbedText";
    let offset = k == "getTabbedTextOffset";
    let fp = d.ends_with(")F") || d.contains(";FF");
    let args = l.signature(d)?.params.len();
    let arr = l.classes.load("[C")?;
    let segment = l.classes.load(SEGMENT)?;
    let expand = if width { 3 } else { 4 };
    let x0 = if draw { 1 } else { 2 };
    let as_float = if fp { Nop } else { F32ConvertI32S };
    // Common slots 7..19 hold the segment, range, positions and scratch data.
    locals.resize(7 - args, I);
    locals.extend([PAYLOAD, I, I, I, F, F, F, F, I, PAYLOAD, I, F, PAYLOAD]);
    nonnull(0, l, &mut c);
    for (key, ty, i) in [("array", "[C", 7), ("offset", "I", 8), ("count", "I", 9)] {
        field(
            segment,
            read_slot(l, class, m, SEGMENT, key, ty)?,
            0,
            &mut c,
        );
        c.push(LocalSet(i));
    }
    macro_rules! at {
        ($i:expr) => {
            c.extend([
                LocalGet(7),
                cast(arr),
                LocalGet(8),
                LocalGet($i),
                I32Add,
                ArrayGetU(arr),
            ])
        };
    }
    macro_rules! float {
        () => {
            if fp { I32Const(1) } else { I32Const(0) }
        };
    }
    macro_rules! prefix {($($len:expr),+)=>{c.extend([LocalGet(16),LocalGet(7),LocalGet(8),$($len,)+float!(),stat!(UTILS,"measure",MEASURE)])}}
    if k == "getBreakLocation" {
        for i in 0..6 {
            c.push(LocalGet(i));
        }
        c.extend([
            I32Const(0),
            stat!(
                UTILS,
                "getTabbedTextOffset",
                if fp { FLOAT_OFFSET } else { OFFSET }
            ),
            LocalTee(10),
            LocalGet(9),
            I32Const(1),
            I32Sub,
            I32GeS,
            If(E),
            LocalGet(9),
            Return,
            End,
            LocalGet(10),
            LocalSet(17),
            Block(E),
            Loop(E),
            LocalGet(17),
            I32Const(0),
            I32LtS,
            BrIf(1),
        ]);
        at!(17);
        c.extend([
            LocalTee(15),
            I32Const(256),
            I32LtS,
            If(E),
            LocalGet(15),
            stat!("java/lang/Character", "isWhitespace", "(C)Z"),
            If(E),
            LocalGet(17),
            I32Const(1),
            I32Add,
            Return,
            End,
            Else,
            stat!(BREAK, "getLineInstance", "()Ljava/text/BreakIterator;"),
            LocalTee(19),
            LocalGet(0),
            call!(BREAK, "setText", "(Ljava/text/CharacterIterator;)V"),
            LocalGet(19),
            LocalGet(8),
            LocalGet(17),
            I32Add,
            I32Const(1),
            I32Add,
            call!(BREAK, "preceding", "(I)I"),
            LocalGet(8),
            I32Sub,
            LocalTee(17),
            I32Const(0),
            I32GtS,
            If(E),
            LocalGet(17),
            Return,
            End,
            Br(2),
            End,
            LocalGet(17),
            I32Const(1),
            I32Sub,
            LocalSet(17),
            Br(0),
            End,
            End,
            LocalGet(10),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    if draw {
        c.extend([
            LocalGet(3),
            call!(GRAPHICS, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
        ]);
    } else {
        c.push(LocalGet(1));
    }
    c.extend([
        LocalSet(16),
        LocalGet(x0),
        as_float.clone(),
        LocalTee(13),
        LocalSet(11),
    ]);
    if offset {
        c.extend([
            LocalGet(3),
            as_float.clone(),
            LocalTee(14),
            LocalGet(13),
            F32Le,
            If(E),
            I32Const(0),
            Return,
            End,
            LocalGet(14),
            LocalGet(13),
            F32Sub,
            LocalSet(18),
        ]);
    }
    macro_rules! tab_stop {
        () => {{
            c.extend([
                LocalGet(expand),
                RefIsNull,
                If(BlockType::Result(F)),
                LocalGet(11),
                LocalGet(16),
                I32Const(32),
                ArrayNewFixed {
                    array_type_index: arr,
                    array_size: 1,
                },
                I32Const(0),
                I32Const(1),
                float!(),
                stat!(UTILS, "measure", MEASURE),
                F32Add,
                Else,
                LocalGet(expand),
                LocalGet(11),
                LocalGet(expand + 1),
                LocalGet(10),
                I32Add,
                call!(TAB, "nextTabStop", "(FI)F"),
                End,
                LocalSet(11),
            ]);
        }};
    }
    c.extend([Block(E), Loop(E), LocalGet(10), LocalGet(9), I32GeS]);
    if offset {
        c.push(BrIf(1));
        at!(10);
        c.extend([I32Const(9), I32Eq, If(E)]);
        tab_stop!();
        c.extend([
            Else,
            LocalGet(11),
            LocalGet(16),
            LocalGet(7),
            LocalGet(8),
            LocalGet(10),
            I32Add,
            I32Const(1),
            float!(),
            stat!(UTILS, "measure", MEASURE),
            F32Add,
            LocalSet(11),
            End,
            LocalGet(14),
            LocalGet(11),
            F32Lt,
            If(E),
            if args == 7 { LocalGet(6) } else { I32Const(1) },
            If(E),
            LocalGet(10),
            I32Const(1),
            I32Add,
            LocalSet(17),
        ]);
        prefix!(LocalGet(17));
        c.extend([
            LocalTee(12),
            LocalGet(18),
            F32Gt,
            If(E),
            Block(E),
            Loop(E),
            LocalGet(17),
            I32Eqz,
            BrIf(1),
        ]);
        prefix!(LocalGet(17), I32Const(1), I32Sub);
        c.extend([
            LocalTee(11),
            LocalGet(18),
            F32Le,
            If(E),
            LocalGet(17),
            LocalGet(18),
            LocalGet(11),
            F32Sub,
            LocalGet(12),
            LocalGet(18),
            F32Sub,
            F32Lt,
            I32Sub,
            Return,
            End,
            LocalGet(11),
            LocalSet(12),
            LocalGet(17),
            I32Const(1),
            I32Sub,
            LocalSet(17),
            Br(0),
            End,
            End,
            End,
            LocalGet(17),
            Return,
            Else,
            Block(E),
            Loop(E),
            LocalGet(10),
            I32Eqz,
            BrIf(1),
        ]);
        prefix!(LocalGet(10));
        c.extend([
            LocalGet(18),
            F32Le,
            BrIf(1),
            LocalGet(10),
            I32Const(1),
            I32Sub,
            LocalSet(10),
            Br(0),
            End,
            End,
            LocalGet(10),
            Return,
            End,
            End,
        ]);
    } else {
        // A sentinel after the last character flushes the remaining run.
        c.extend([If(BlockType::Result(I)), I32Const(-1), Else]);
        at!(10);
        c.extend([
            End,
            LocalTee(15),
            I32Const(-1),
            I32Eq,
            LocalGet(15),
            I32Const(9),
            I32Eq,
            I32Or,
            LocalGet(15),
            I32Const(10),
            I32Eq,
            I32Or,
        ]);
        if draw {
            c.extend([LocalGet(15), I32Const(13), I32Eq, I32Or]);
        }
        c.extend([
            If(E),
            LocalGet(10),
            LocalGet(17),
            I32GtS,
            If(E),
            LocalGet(11),
            LocalGet(16),
            LocalGet(7),
            LocalGet(8),
            LocalGet(17),
            I32Add,
            LocalGet(10),
            LocalGet(17),
            I32Sub,
        ]);
        if width && fp {
            c.extend([LocalGet(15), I32Const(9), I32Ne]);
        } else if draw && !fp {
            c.extend([LocalGet(15), I32Const(9), I32Eq]);
        } else {
            c.push(float!());
        }
        c.extend([stat!(UTILS, "measure", MEASURE), F32Add, LocalSet(12)]);
        if draw {
            c.extend([
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(G2)?)),
                If(E),
                LocalGet(3),
                LocalGet(7),
                LocalGet(8),
                LocalGet(17),
                I32Add,
                LocalGet(10),
                LocalGet(17),
                I32Sub,
                stat!(STR, "valueOf", "([CII)Ljava/lang/String;"),
                LocalGet(11),
                LocalGet(2),
                as_float.clone(),
                call!(G2, "drawString", "(Ljava/lang/String;FF)V"),
                Else,
                LocalGet(3),
                LocalGet(7),
                LocalGet(8),
                LocalGet(17),
                I32Add,
                LocalGet(10),
                LocalGet(17),
                I32Sub,
                LocalGet(11),
                I32TruncSatF32S,
                LocalGet(2),
                if fp { I32TruncSatF32S } else { Nop },
                call!(GRAPHICS, "drawChars", "([CIIII)V"),
                End,
            ]);
        }
        c.extend([
            LocalGet(12),
            LocalSet(11),
            End,
            LocalGet(15),
            I32Const(-1),
            I32Eq,
            BrIf(2),
            LocalGet(15),
            I32Const(9),
            I32Eq,
            If(E),
        ]);
        tab_stop!();
        c.extend([End, LocalGet(10), I32Const(1), I32Add, LocalSet(17), End]);
    }
    c.extend([
        LocalGet(10),
        I32Const(1),
        I32Add,
        LocalSet(10),
        Br(0),
        End,
        End,
    ]);
    if offset {
        c.push(LocalGet(9));
    } else {
        c.push(LocalGet(11));
        if width {
            c.extend([LocalGet(13), F32Sub]);
        }
        if !fp {
            c.push(I32TruncSatF32S);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
