//! Stroke in user coordinates, then reuse fill's transform, clip and paint.
use super::*;
use crate::wasm::bytecode::{
    collections,
    documents::{cast, field, nonnull, throw},
};
use W::*;

pub(super) fn install<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.extend([LocalGet(1), RefIsNull, If(BlockType::Empty)]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    set(class, STROKE, [LocalGet(1)], c);
    // Preserve the native thin-line path when restoring the default pen.
    let basic = l.classes.load_builtin(Builtin::Desktop(BasicStroke));
    c.extend([
        LocalGet(0),
        cast(class),
        LocalGet(1),
        RefTestNonNull(HeapType::Concrete(basic)),
        If(BlockType::Result(ValType::I32)),
    ]);
    field(basic, 0, 1, c);
    c.extend([F32Const(1.0.into()), F32Ne]);
    field(basic, 1, 1, c);
    c.extend([I32Const(2), I32Ne, I32Or]);
    field(basic, 2, 1, c);
    c.extend([I32Const(0), I32Ne, I32Or]);
    field(basic, 3, 1, c);
    c.extend([F32Const(10.0.into()), F32Ne, I32Or]);
    field(basic, 4, 1, c);
    c.extend([RefIsNull, I32Eqz, I32Or]);
    // A zero-width hairline must remain visible even under scaling.
    field(basic, 0, 1, c);
    c.extend([
        F32Const(0.0.into()),
        F32Ne,
        I32And,
        Else,
        I32Const(1),
        End,
        StructSet {
            struct_type_index: class,
            field_index: OUTLINE_STROKE,
        },
    ]);
}

// A non-antialiased outline thinner than a device pixel can miss every
// sample. For axis-aligned scales use a private pen for this draw only.
// Keep the original dash lengths, joins, caps and application overrides.
fn drawing_stroke<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let basic = l.classes.load_builtin(Builtin::Desktop(BasicStroke));
    let tx = l.classes.load_builtin(Builtin::Desktop(AffineTransform));
    let matrix = |i, c: &mut Vec<W<'static>>| {
        get(class, TRANSFORM, c);
        c.extend([cast(tx), StructGet { struct_type_index: tx, field_index: i }]);
    };
    let min_width = |c: &mut Vec<W<'static>>| {
        c.push(F64Const(1.0.into()));
        matrix(0, c);
        c.push(F64Abs);
        matrix(3, c);
        c.extend([F64Abs, F64Max, F64Div, F32DemoteF64]);
    };
    let property = |i, c: &mut Vec<W<'static>>| {
        get(class, STROKE, c);
        c.extend([cast(basic), StructGet { struct_type_index: basic, field_index: i }]);
    };
    get(class, STROKE, c);
    c.extend([
        Call(virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", l)?),
        Call(l.class_mirror(basic).1), RefEq,
    ]);
    get(class, OPTIONS, c);
    c.extend([I32Const(1), I32And, I32Eqz, I32And, If(BlockType::Result(PAYLOAD))]);
    for i in [1, 2] {
        matrix(i, c);
        c.extend([F64Const(0.0.into()), F64Eq]);
    }
    c.push(I32And);
    min_width(c);
    property(0, c);
    c.extend([F32Gt, I32And]);
    min_width(c);
    c.extend([F32Const(f32::INFINITY.into()), F32Lt, I32And, If(BlockType::Result(PAYLOAD))]);
    min_width(c);
    for i in 1..6 {
        property(i, c);
    }
    c.extend([StructNew(l.builtin_instance(Builtin::Desktop(BasicStroke))), Else]);
    get(class, STROKE, c);
    c.extend([End, Else]);
    get(class, STROKE, c);
    c.push(End);
    Ok(())
}

pub(super) fn draw<R: Read + Seek>(
    class: u32,
    method: Method,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    get(class, OUTLINE_STROKE, c);
    c.push(If(BlockType::Empty));
    c.push(LocalGet(0));
    drawing_stroke(class, l, c)?;
    match method {
        Method::Path(false) => {
            nonnull(1, l, c);
            c.push(LocalGet(1));
        }
        Method::Polygon(kind) => polygon(class, kind == 1, l, c)?,
        _ => {
            let shape = match method {
                Method::Line => LineDouble,
                Method::Outline => RectangleFloat,
                Method::Oval(false) => EllipseFloat,
                Method::Curve(0) => ArcFloat,
                Method::Curve(2) => RoundFloat,
                _ => unreachable!(),
            };
            if shape == ArcFloat {
                c.push(I32Const(0));
            }
            let n = if matches!(method, Method::Curve(_)) {
                6
            } else {
                4
            };
            for i in 1..=n {
                c.push(LocalGet(i));
                c.push(if shape == LineDouble { F64ConvertI32S } else { F32ConvertI32S });
            }
            c.push(StructNew(l.builtin_instance(Builtin::Desktop(shape))));
        }
    }
    c.extend([
        Call(virtual_call(
            Builtin::Desktop(Stroke),
            "createStrokedShape",
            "(Ljava/awt/Shape;)Ljava/awt/Shape;",
            l,
        )?),
        Call(virtual_call(
            Builtin::Desktop(Graphics2D),
            "fill",
            "(Ljava/awt/Shape;)V",
            l,
        )?),
        Return,
        End,
    ]);
    Ok(())
}

// Reuse the image and span cursor scratch locals from skia::draw.
fn polygon<R: Read + Seek>(
    class: u32,
    closed: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    const PATH: u32 = 4;
    const INDEX: u32 = 7;
    let ints = l.classes.load("[I")?;
    c.extend([
        LocalGet(3),
        I32Const(0),
        I32LeS,
        If(BlockType::Empty),
        Return,
        End,
    ]);
    for i in 1..=2 {
        nonnull(i, l, c);
        c.extend([
            LocalGet(i),
            cast(ints),
            ArrayLen,
            LocalGet(3),
            I32LtU,
            If(BlockType::Empty),
        ]);
        throw(Builtin::ArrayIndexOutOfBoundsException, l, c);
        c.push(End);
    }
    let path = Builtin::Desktop(PathDouble);
    let (ty, init) = collections::constructor(class, path, "()V", l)?;
    c.extend([StructNewDefault(ty), LocalTee(PATH), Call(init)]);
    for name in ["moveTo", "lineTo"] {
        if name == "lineTo" {
            c.extend([
                Block(BlockType::Empty),
                Loop(BlockType::Empty),
                LocalGet(INDEX),
                LocalGet(3),
                I32GeU,
                BrIf(1),
            ]);
        }
        c.push(LocalGet(PATH));
        for i in 1..=2 {
            c.extend([
                LocalGet(i),
                cast(ints),
                LocalGet(INDEX),
                ArrayGet(ints),
                F64ConvertI32S,
            ]);
        }
        c.extend([
            Call(virtual_call(path, name, "(DD)V", l)?),
            LocalGet(INDEX),
            I32Const(1),
            I32Add,
            LocalSet(INDEX),
        ]);
    }
    c.extend([Br(0), End, End]);
    if closed {
        c.extend([
            LocalGet(PATH),
            Call(virtual_call(
                Builtin::Desktop(Path2D),
                "closePath",
                "()V",
                l,
            )?),
        ]);
    }
    c.push(LocalGet(PATH));
    Ok(())
}
