//! Transform the source corners in Java float precision for the public bounds.
//! For sampling, map destination pixel centres back in double precision.
use super::*;
use crate::wasm::bytecode::collections;
use W::*;
const OP: Builtin = Builtin::Desktop(AffineTransformOp);
const TX: Builtin = Builtin::Desktop(AffineTransform);
const MAP: Builtin = Builtin::Desktop(RenderingHints);
const EMPTY: BlockType = BlockType::Empty;
const IMAGE_BOUNDS: &str = "(Ljava/awt/image/BufferedImage;)Ljava/awt/geom/Rectangle2D;";
const KEY: &str = "KEY_INTERPOLATION";
const VALUES: [&str; 3] = [
    "VALUE_INTERPOLATION_NEAREST_NEIGHBOR",
    "VALUE_INTERPOLATION_BILINEAR",
    "VALUE_INTERPOLATION_BICUBIC",
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Init(bool),
    Mode,
    Copy,
    Hints,
    Point,
    Bounds(bool),
    Create(bool),
    Filter(bool),
}

fn put(class: u32, field_index: u32) -> W<'static> {
    StructSet {
        struct_type_index: class,
        field_index,
    }
}
fn hint<T: Read + Seek>(name: &'static str, l: &mut Linker<T>) -> W<'static> {
    GlobalGet(l.object_constant(MAP, name).index)
}
fn num(x: f64) -> W<'static> {
    F64Const(x.into())
}

pub(super) fn emit<T: Read + Seek>(
    op: Op,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if matches!(op, Op::Init(true) | Op::Hints) {
        let map = l.classes.load_builtin(MAP);
        c.push(Call(l.initialize(map)));
    }
    match op {
        Op::Mode => rectangle::get(class, 0, 2, c),
        Op::Copy => {
            rectangle::get(class, 0, 0, c);
            c.push(Call(virtual_call(TX, "clone", "()Ljava/lang/Object;", l)?));
        }
        Op::Point => {
            rectangle::get(class, 0, 0, c);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                Call(virtual_call(TX, "transform", POINT, l)?),
            ]);
        }
        Op::Init(map) => {
            nonnull(1, l, c);
            c.extend([
                LocalGet(1),
                Call(virtual_call(TX, "getDeterminant", "()D", l)?),
                F64Abs,
                num(f64::from_bits(1)),
                F64Le,
            ]);
            reject(Builtin::Desktop(ImagingOpException), l, c);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                Call(virtual_call(TX, "clone", "()Ljava/lang/Object;", l)?),
                put(class, 0),
            ]);
            if map {
                let get = virtual_call(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;", l)?;
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    put(class, 1),
                    I32Const(1),
                    LocalSet(3),
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    hint(KEY, l),
                    Call(get),
                    LocalTee(4),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(2),
                    hint("KEY_RENDERING", l),
                    Call(get),
                    hint("VALUE_RENDER_QUALITY", l),
                    RefEq,
                    If(EMPTY),
                    I32Const(2),
                    LocalSet(3),
                    End,
                    Else,
                ]);
                for (i, name) in VALUES.iter().enumerate().skip(1) {
                    c.extend([
                        LocalGet(4),
                        hint(name, l),
                        RefEq,
                        If(EMPTY),
                        I32Const(i as i32 + 1),
                        LocalSet(3),
                        End,
                    ]);
                }
                c.extend([End, End]);
            } else {
                c.extend([
                    LocalGet(2),
                    LocalTee(3),
                    I32Const(1),
                    I32Sub,
                    I32Const(2),
                    I32GtU,
                ]);
                reject(Builtin::IllegalArgumentException, l, c);
            }
            c.extend([LocalGet(0), cast(class), LocalGet(3), put(class, 2)]);
            return Ok(vec![INT, PAYLOAD]);
        }
        Op::Hints => {
            rectangle::get(class, 0, 1, c);
            c.extend([RefIsNull, If(EMPTY)]);
            let (ty, init) = collections::constructor(
                class,
                MAP,
                "(Ljava/awt/RenderingHints$Key;Ljava/lang/Object;)V",
                l,
            )?;
            c.extend([
                StructNewDefault(ty),
                LocalTee(1),
                hint(KEY, l),
                hint(VALUES[0], l),
            ]);
            for i in 1..3 {
                c.push(hint(VALUES[i], l));
                rectangle::get(class, 0, 2, c);
                c.extend([I32Const(i as i32 + 1), I32Ne, TypedSelect(PAYLOAD)]);
            }
            c.extend([
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                put(class, 1),
                End,
            ]);
            rectangle::get(class, 0, 1, c);
            return Ok(vec![PAYLOAD]);
        }
        Op::Bounds(image) => {
            nonnull(1, l, c);
            if image {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(virtual_call(IMAGE, "getRaster", GET_RASTER, l)?),
                    Call(virtual_call(OP, "getBounds2D", BOUNDS, l)?),
                ]);
            } else {
                let arr = l.classes.load("[F")?;
                for (i, name) in ["getWidth", "getHeight"].iter().enumerate() {
                    c.extend([
                        LocalGet(1),
                        Call(virtual_call(RASTER, name, "()I", l)?),
                        F32ConvertI32S,
                        LocalSet(3 + i as u32),
                    ]);
                }
                let zero = || F32Const(0.0.into());
                c.extend([
                    zero(),
                    zero(),
                    LocalGet(3),
                    zero(),
                    LocalGet(3),
                    LocalGet(4),
                    zero(),
                    LocalGet(4),
                    ArrayNewFixed {
                        array_type_index: arr,
                        array_size: 8,
                    },
                    LocalSet(2),
                ]);
                rectangle::get(class, 0, 0, c);
                c.extend([
                    LocalGet(2),
                    I32Const(0),
                    LocalGet(2),
                    I32Const(0),
                    I32Const(4),
                    Call(virtual_call(TX, "transform", "([FI[FII)V", l)?),
                ]);
                for axis in 0..2 {
                    for max in [false, true] {
                        for i in 0..4 {
                            c.extend([
                                LocalGet(2),
                                cast(arr),
                                I32Const(2 * i + axis),
                                ArrayGet(arr),
                            ]);
                            if i > 0 {
                                c.push(if max { F32Max } else { F32Min })
                            }
                        }
                        if !max {
                            c.push(LocalTee(3 + axis as u32));
                        } else {
                            c.extend([
                                LocalGet(3 + axis as u32),
                                F32Sub,
                                LocalSet(5 + axis as u32),
                            ]);
                        }
                    }
                }
                c.extend([
                    LocalGet(5),
                    LocalGet(6),
                    StructNew(l.builtin_instance(Builtin::Desktop(RectangleFloat))),
                ]);
                return Ok(vec![
                    PAYLOAD,
                    ValType::F32,
                    ValType::F32,
                    ValType::F32,
                    ValType::F32,
                ]);
            }
        }
        Op::Create(image) => return create(class, image, l, c),
        Op::Filter(image) => return apply(class, image, l, c),
    }
    Ok(vec![])
}

fn create<T: Read + Seek>(
    class: u32,
    image: bool,
    l: &mut Linker<T>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let rect = l.builtin_instance(Builtin::Desktop(RectangleFloat));
    let r = if image { 3 } else { 2 };
    c.extend([
        LocalGet(0),
        LocalGet(1),
        Call(virtual_call(
            OP,
            "getBounds2D",
            if image { IMAGE_BOUNDS } else { BOUNDS },
            l,
        )?),
        LocalSet(r),
    ]);
    if !image {
        c.push(LocalGet(1));
        for i in 0..4 {
            rectangle::get(rect, r, i, c);
            c.push(I32TruncSatF32S);
        }
        c.push(Call(virtual_call(
            RASTER,
            "createCompatibleWritableRaster",
            "(IIII)Ljava/awt/image/WritableRaster;",
            l,
        )?));
        return Ok(vec![PAYLOAD]);
    }
    for i in 0..2 {
        for j in [i, i + 2] {
            rectangle::get(rect, r, j, c);
            c.push(F64PromoteF32);
        }
        c.extend([
            F64Add,
            F64Ceil,
            I32TruncSatF64S,
            LocalTee(4 + i),
            I32Const(0),
            I32LeS,
        ]);
        reject(Builtin::Desktop(RasterFormatException), l, c);
    }
    // Preserve the raster layout only for an implicit source model.
    c.extend([
        LocalGet(2),
        RefIsNull,
        LocalTee(6),
        If(EMPTY),
        LocalGet(1),
        Call(virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?),
        LocalSet(2),
    ]);
    rectangle::get(class, 0, 2, c);
    c.extend([
        I32Const(1),
        I32Ne,
        LocalGet(2),
        RefTestNonNull(wasm_encoder::HeapType::Concrete(
            l.classes.load_builtin(Builtin::Desktop(IndexColorModel)),
        )),
        LocalGet(2),
        Call(virtual_call(MODEL, "getTransparency", "()I", l)?),
        I32Const(1),
        I32Eq,
        I32Or,
        I32And,
        If(EMPTY),
        Call(static_call(class, MODEL, "getRGBdefault", GET_MODEL, l)?),
        LocalSet(2),
        I32Const(0),
        LocalSet(6),
        End,
        End,
        LocalGet(6),
        If(BlockType::Result(PAYLOAD)),
        LocalGet(1),
        Call(virtual_call(IMAGE, "getRaster", GET_RASTER, l)?),
    ]);
    for owner in [RASTER, MODEL] {
        if owner == MODEL {
            c.extend([Else, LocalGet(2)]);
        }
        c.extend([
            LocalGet(4),
            LocalGet(5),
            Call(virtual_call(
                owner,
                "createCompatibleWritableRaster",
                "(II)Ljava/awt/image/WritableRaster;",
                l,
            )?),
        ]);
    }
    c.extend([End, LocalSet(3)]);
    c.push(W::F32Const(0.5.into()));
    for field in 0..6 {
        rectangle::get(l.classes.load_builtin(RASTER), 3, field, c);
    }
    c.extend([
        LocalGet(3),
        LocalGet(2),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        I32Const(0),
        StructNew(l.builtin_instance(IMAGE)),
    ]);
    Ok(vec![PAYLOAD, INT, INT, INT])
}

// Local slots 3 and 4 hold the raster views. Use ARGB components when
// changing layouts, otherwise interpolate the original samples directly.
const INVERSE: u32 = 5;
const SW: u32 = 6;
const SH: u32 = 7;
const MODE: u32 = 8;
const RGB: u32 = 12;
const TAPS: u32 = 20;
const U: u32 = 21;
const V: u32 = 22;
const PX: u32 = 23;
const PY: u32 = 24;
const PACKED: u32 = 25;
const MAX: u32 = 26;
const FX: u32 = 27;
const FY: u32 = 28;
const SUM: u32 = 29;
const WEIGHT: u32 = 30;
const DIST: u32 = 31;
const SIZES: u32 = 32;
const PHASES: u32 = 33;

fn apply<T: Read + Seek>(
    class: u32,
    image: bool,
    l: &mut Linker<T>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    c.extend([LocalGet(1), LocalGet(2), RefEq]);
    reject(Builtin::IllegalArgumentException, l, c);
    c.extend([LocalGet(2), RefIsNull, If(EMPTY), LocalGet(0), LocalGet(1)]);
    if image {
        c.extend([
            // filter(src, null) promises the source color model, even when
            // createCompatibleDestImage(src, null) would add transparency.
            LocalGet(1),
            Call(virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?),
            Call(virtual_call(
                OP,
                "createCompatibleDestImage",
                CREATE_IMAGE,
                l,
            )?),
        ]);
    } else {
        c.push(Call(virtual_call(
            OP,
            "createCompatibleDestRaster",
            CREATE,
            l,
        )?));
    }
    c.extend([LocalSet(2), End]);
    for i in 1..=2 {
        c.push(LocalGet(i));
        if image {
            c.push(Call(virtual_call(IMAGE, "getRaster", GET_RASTER, l)?));
        }
        c.push(LocalSet(i + 2));
    }
    for (obj, w, h, x, y) in [(SRC, SW, SH, SX, SY), (DST, WIDTH, HEIGHT, DX, DY)] {
        for (slot, name) in [
            (w, "getWidth"),
            (h, "getHeight"),
            (x, "getMinX"),
            (y, "getMinY"),
        ] {
            c.extend([
                LocalGet(obj),
                Call(virtual_call(RASTER, name, "()I", l)?),
                LocalSet(slot),
            ]);
        }
    }
    if image {
        for i in 1..=2 {
            c.extend([
                LocalGet(i),
                Call(virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?),
            ]);
        }
        // Interpolate colors, not palette indices, even for a shared palette.
        c.extend([RefEq, I32Eqz]);
        rectangle::get(class, 0, 2, c);
        c.extend([
            I32Const(1),
            I32Ne,
            LocalGet(1),
            Call(virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?),
            RefTestNonNull(wasm_encoder::HeapType::Concrete(
                l.classes.load_builtin(Builtin::Desktop(IndexColorModel)),
            )),
            I32And,
            I32Or,
            LocalSet(RGB),
        ]);
    }
    c.extend([LocalGet(RGB), If(EMPTY), I32Const(4), LocalSet(BANDS), Else]);
    let bands = virtual_call(RASTER, "getNumBands", "()I", l)?;
    c.extend([
        LocalGet(SRC),
        Call(bands),
        LocalTee(BANDS),
        LocalGet(DST),
        Call(bands),
        I32Ne,
    ]);
    reject(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    rectangle::get(class, 0, 0, c);
    c.extend([
        Call(virtual_call(
            TX,
            "createInverse",
            "()Ljava/awt/geom/AffineTransform;",
            l,
        )?),
        LocalSet(INVERSE),
    ]);
    rectangle::get(class, 0, 2, c);
    c.extend([
        LocalTee(MODE),
        I32Const(3),
        I32Eq,
        If(EMPTY),
        I32Const(4),
        LocalSet(TAPS),
        Else,
        LocalGet(MODE),
        LocalSet(TAPS),
        End,
    ]);
    let ints = l.classes.load("[I")?;
    c.extend([
        LocalGet(RGB),
        I32Eqz,
        If(EMPTY),
        LocalGet(DST),
        Call(virtual_call(
            RASTER,
            "getSampleModel",
            "()Ljava/awt/image/SampleModel;",
            l,
        )?),
        Call(virtual_call(
            Builtin::Desktop(SampleModel),
            "getSampleSize",
            "()[I",
            l,
        )?),
        LocalSet(SIZES),
        End,
        LocalGet(SRC),
        Call(virtual_call(RASTER, "getTransferType", "()I", l)?),
        I32Const(1),
        I32Eq,
        If(BlockType::Result(ValType::F64)),
        num(512.),
        Else,
        num(256.),
        End,
        LocalSet(PHASES),
    ]);
    begin(Y, HEIGHT, c);
    begin(X, WIDTH, c);
    c.push(Block(EMPTY));
    for (axis, coord, size) in [(0, FX, SW), (1, FY, SH)] {
        for (slot, offset) in [(X, 0), (Y, 2)] {
            rectangle::get(l.builtin_instance(TX), INVERSE, axis + offset, c);
            c.extend([LocalGet(slot), F64ConvertI32S, num(0.5), F64Add, F64Mul]);
        }
        c.push(F64Add);
        rectangle::get(l.builtin_instance(TX), INVERSE, axis + 4, c);
        c.extend([
            F64Add,
            LocalTee(coord),
            num(0.),
            F64Lt,
            BrIf(0),
            LocalGet(coord),
            LocalGet(size),
            F64ConvertI32S,
            F64Ge,
            BrIf(0),
            LocalGet(MODE),
            I32Const(1),
            I32Ne,
            If(EMPTY),
            LocalGet(coord),
            num(0.5),
            F64Sub,
            // The native cubic coefficient table samples the midpoint
            // of each fractional phase (256 for byte channels).
            LocalSet(coord),
            LocalGet(MODE),
            I32Const(3),
            I32Eq,
            If(EMPTY),
            LocalGet(coord),
            LocalGet(PHASES),
            F64Mul,
            F64Floor,
            num(0.5),
            F64Add,
            LocalGet(PHASES),
            F64Div,
            LocalSet(coord),
            End,
            End,
        ]);
    }
    c.extend([I32Const(0), LocalSet(PACKED)]);
    begin(BAND, BANDS, c);
    c.extend([num(0.), LocalSet(SUM)]);
    begin(V, TAPS, c);
    tap(FY, V, PY, SH, c);
    c.push(LocalSet(WEIGHT));
    begin(U, TAPS, c);
    tap(FX, U, PX, SW, c);
    c.extend([
        LocalGet(WEIGHT),
        F64Mul,
        LocalGet(RGB),
        If(BlockType::Result(INT)),
        LocalGet(1),
        LocalGet(PX),
        LocalGet(PY),
        Call(virtual_call(IMAGE, "getRGB", "(II)I", l)?),
        LocalGet(BAND),
        I32Const(3),
        I32Shl,
        I32ShrU,
        I32Const(255),
        I32And,
        Else,
        LocalGet(SRC),
        LocalGet(PX),
        LocalGet(SX),
        I32Add,
        LocalGet(PY),
        LocalGet(SY),
        I32Add,
        LocalGet(BAND),
        Call(virtual_call(RASTER, "getSample", "(III)I", l)?),
        End,
        F64ConvertI32U,
        F64Mul,
        LocalGet(SUM),
        F64Add,
        LocalSet(SUM),
    ]);
    end(U, c);
    end(V, c);
    c.extend([
        LocalGet(RGB),
        If(BlockType::Result(INT)),
        I32Const(255),
        Else,
        I32Const(-1),
        I32Const(32),
        LocalGet(SIZES),
        cast(ints),
        LocalGet(BAND),
        ArrayGet(ints),
        I32Sub,
        I32ShrU,
        End,
        LocalSet(MAX),
        LocalGet(SUM),
        num(0.5),
        F64Add,
        LocalGet(MAX),
        F64ConvertI32U,
        F64Min,
        I32TruncSatF64U,
        LocalSet(MAX),
        LocalGet(RGB),
        If(EMPTY),
        LocalGet(PACKED),
        LocalGet(MAX),
        LocalGet(BAND),
        I32Const(3),
        I32Shl,
        I32Shl,
        I32Or,
        LocalSet(PACKED),
        Else,
        LocalGet(DST),
        LocalGet(X),
        LocalGet(DX),
        I32Add,
        LocalGet(Y),
        LocalGet(DY),
        I32Add,
        LocalGet(BAND),
        LocalGet(MAX),
        Call(virtual_call(WRITABLE, "setSample", "(IIII)V", l)?),
        End,
    ]);
    end(BAND, c);
    c.extend([
        LocalGet(RGB),
        If(EMPTY),
        LocalGet(2),
        LocalGet(X),
        LocalGet(Y),
        LocalGet(PACKED),
        Call(virtual_call(IMAGE, "setRGB", "(III)V", l)?),
        End,
        End,
    ]);
    end(X, c);
    end(Y, c);
    c.push(LocalGet(2));
    let mut locals = vec![PAYLOAD; 3];
    locals.extend([INT; 21]);
    locals.extend([ValType::F64; 5]);
    locals.extend([PAYLOAD, ValType::F64]);
    Ok(locals)
}

// Replicate edge samples. The cubic kernel has support [-2,2] and a=-0.5.
fn tap(coord: u32, tap: u32, pixel: u32, size: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        LocalGet(coord),
        F64Floor,
        LocalGet(tap),
        F64ConvertI32S,
        F64Add,
        LocalGet(MODE),
        I32Const(3),
        I32Eq,
        F64ConvertI32S,
        F64Sub,
        LocalTee(DIST),
        LocalGet(size),
        I32Const(1),
        I32Sub,
        F64ConvertI32S,
        F64Min,
        I32TruncSatF64U,
        LocalSet(pixel),
        LocalGet(coord),
        LocalGet(DIST),
        F64Sub,
        F64Abs,
        LocalSet(DIST),
        LocalGet(MODE),
        I32Const(1),
        I32Eq,
        If(BlockType::Result(ValType::F64)),
        num(1.),
        Else,
        LocalGet(MODE),
        I32Const(2),
        I32Eq,
        If(BlockType::Result(ValType::F64)),
        num(1.),
        LocalGet(DIST),
        F64Sub,
        Else,
        LocalGet(DIST),
        num(1.),
        F64Lt,
        If(BlockType::Result(ValType::F64)),
        num(1.5),
        LocalGet(DIST),
        F64Mul,
        num(2.5),
        F64Sub,
        LocalGet(DIST),
        F64Mul,
        LocalGet(DIST),
        F64Mul,
        num(1.),
        F64Add,
        Else,
        num(-0.5),
        LocalGet(DIST),
        F64Mul,
        num(2.5),
        F64Add,
        LocalGet(DIST),
        F64Mul,
        num(4.),
        F64Sub,
        LocalGet(DIST),
        F64Mul,
        num(2.),
        F64Add,
        End,
        End,
        End,
    ]);
}
