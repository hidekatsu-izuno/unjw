//! Raster views backed by a Java SampleModel and DataBuffer. KIND == 0
//! distinguishes these views from the internal BufferedImage pixel array.
use super::*;
use crate::wasm::bytecode::{
    collections,
    desktop::image_op::{begin, end},
    documents::{cast, field, nonnull, throw},
};
use W::*;
type Code = Vec<W<'static>>;
const E: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const R: Builtin = Builtin::Desktop(Raster);
const SM: Builtin = Builtin::Desktop(SampleModel);
const DB: Builtin = Builtin::Desktop(DataBuffer);
const BAD: Builtin = Builtin::IllegalArgumentException;
const FORMAT: Builtin = Builtin::Desktop(RasterFormatException);
const RANGE: Builtin = Builtin::ArrayIndexOutOfBoundsException;
pub(super) const CREATE: &str = "createWritableRaster";
pub(super) const AUTO: &str =
    "(Ljava/awt/image/SampleModel;Ljava/awt/Point;)Ljava/awt/image/WritableRaster;";
const WRAP: &str = "(Ljava/awt/image/SampleModel;Ljava/awt/image/DataBuffer;Ljava/awt/Point;)Ljava/awt/image/WritableRaster;";
const BUFFER: &str = "()Ljava/awt/image/DataBuffer;";
const CACHE: u32 = 12;
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Init(u32),
    Wrap(bool, bool),
    Simple(Class),
    Layout(Class, bool),
    Bits,
}

fn check<T: Read + Seek>(error: Builtin, l: &mut Linker<T>, c: &mut Code) {
    c.push(If(E));
    throw(error, l, c);
    c.push(End);
}

impl Op {
    pub(super) fn emit<T: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<T>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init(n) => init(class, n, l, c),
            Self::Wrap(writable, buffer) => {
                nonnull(0, l, c);
                if !buffer {
                    c.extend([
                        LocalGet(0),
                        // The model allocates through the last used band. A trailing
                        // gap in the pixel stride does not require extra storage.
                        LocalGet(0),
                        Call(virtual_call(SM, "createDataBuffer", BUFFER, l)?),
                        LocalGet(1),
                        Call(static_call(class, R, CREATE, WRAP, l)?),
                    ]);
                    return Ok(vec![]);
                }
                nonnull(1, l, c);
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    If(E),
                    StructNewDefault(l.builtin_instance(point::OWNER)),
                    LocalSet(2),
                    End,
                ]);
                // JDK packed and interleaved factories expose writable views
                // even through createRaster's Raster return type.
                if !writable {
                    for owner in [
                        SinglePixelPackedSampleModel,
                        PixelInterleavedSampleModel,
                        MultiPixelPackedSampleModel,
                    ] {
                        let id = l.classes.load_builtin(Builtin::Desktop(owner));
                        c.extend([LocalGet(0), RefTestNonNull(HeapType::Concrete(id)), If(E)]);
                        if owner == MultiPixelPackedSampleModel {
                            c.extend([
                                LocalGet(0),
                                Call(virtual_call(SM, "getDataType", "()I", l)?),
                                I32Eqz,
                                LocalGet(0),
                                I32Const(0),
                                Call(virtual_call(SM, "getSampleSize", "(I)I", l)?),
                                I32Const(8),
                                I32LtS,
                                I32And,
                                If(E),
                            ]);
                        }
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            LocalGet(2),
                            Call(static_call(class, R, CREATE, WRAP, l)?),
                            Return,
                        ]);
                        if owner == MultiPixelPackedSampleModel {
                            c.push(End);
                        }
                        c.push(End);
                    }
                }
                let owner = if writable {
                    Builtin::Desktop(WritableRaster)
                } else {
                    R
                };
                let (id, ctor) = collections::constructor(
                    class,
                    owner,
                    "(Ljava/awt/image/SampleModel;Ljava/awt/image/DataBuffer;Ljava/awt/Point;)V",
                    l,
                )?;
                c.extend([
                    StructNewDefault(id),
                    LocalTee(3),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    Call(ctor),
                    LocalGet(3),
                ]);
                Ok(vec![PAYLOAD])
            }
            Self::Simple(owner) => simple(class, owner, l, c),
            Self::Layout(owner, supplied) => layout(class, owner, supplied, l, c),
            Self::Bits => bits(class, l, c),
        }
    }
}

fn init<T: Read + Seek>(
    class: u32,
    n: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let origin = if n == 5 { 4 } else { n };
    for i in 1..=origin {
        nonnull(i, l, c);
    }
    write(class, model::MODEL, [LocalGet(1)], c);
    for (slot, name) in [
        (NUM_BANDS, "getNumBands"),
        (NUM_ELEMENTS, "getNumDataElements"),
    ] {
        write(
            class,
            slot,
            [LocalGet(1), Call(virtual_call(SM, name, "()I", l)?)],
            c,
        );
    }
    if n == 2 {
        write(
            class,
            CACHE,
            [
                LocalGet(1),
                Call(virtual_call(SM, "createDataBuffer", BUFFER, l)?),
            ],
            c,
        );
    } else {
        write(class, CACHE, [LocalGet(2)], c);
    }
    if n == 5 {
        write(class, PARENT, [LocalGet(5)], c);
    }
    let point = l.builtin_instance(point::OWNER);
    let rect = l.builtin_instance(rectangle::OWNER);
    for (axis, min, extent, translate, get) in [
        (0, MIN_X, WIDTH, TRANSLATE_X, "getWidth"),
        (1, MIN_Y, HEIGHT, TRANSLATE_Y, "getHeight"),
    ] {
        let mut pos = vec![];
        field(point, axis, origin, &mut pos);
        write(class, translate, pos.clone(), c);
        let mut size = vec![];
        if n == 5 {
            pos.clear();
            rectangle::get(rect, 3, axis, &mut pos);
            rectangle::get(rect, 3, axis + 2, &mut size);
        } else {
            size.extend([LocalGet(1), Call(virtual_call(SM, get, "()I", l)?)]);
        }
        write(class, min, pos, c);
        write(class, extent, size, c);
        read(class, extent, c);
        c.extend([I32Const(0), I32LeS]);
        check(FORMAT, l, c);
        read(class, min, c);
        c.push(I64ExtendI32S);
        read(class, extent, c);
        c.extend([I64ExtendI32S, I64Add, I64Const(i32::MAX as i64), I64GtS]);
        check(FORMAT, l, c);
    }
    Ok(vec![])
}

// Forward to the actual sample model, including overrides from the application.
// The model receives coordinates relative to its root and the original buffer.
pub(super) fn forward<T: Read + Seek>(
    method: Method,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    use Method::*;
    let raster = l.classes.load_builtin(R);
    if class != raster && class != l.classes.load_builtin(Builtin::Desktop(WritableRaster)) {
        return Ok(());
    }
    let (name, desc, args) = match method {
        Bands => ("getNumBands", "()I".into(), 0),
        DataElements => ("getNumDataElements", "()I".into(), 0),
        TransferType => ("getTransferType", "()I".into(), 0),
        Read(ty) | Write(ty) => {
            let set = matches!(method, Write(_));
            let (name, scalar) = match ty {
                ValType::F32 => ("getSampleFloat", "F"),
                ValType::F64 => ("getSampleDouble", "D"),
                _ => ("getSample", "I"),
            };
            if set {
                (
                    "setSample",
                    format!("(III{scalar}Ljava/awt/image/DataBuffer;)V"),
                    4,
                )
            } else {
                (name, format!("(IIILjava/awt/image/DataBuffer;){scalar}"), 3)
            }
        }
        Pixel(..) | Region(..) | Elements(_) | TransferRegion(_) => {
            let (get, put, set, n, ty) = match method {
                Pixel(t, s) => ("getPixel", "setPixel", s, 2, Some(t)),
                Region(t, s, false) => ("getPixels", "setPixels", s, 4, Some(t)),
                Region(t, s, true) => ("getSamples", "setSamples", s, 5, Some(t)),
                Elements(s) => ("getDataElements", "setDataElements", s, 2, None),
                TransferRegion(s) => ("getDataElements", "setDataElements", s, 4, None),
                _ => unreachable!(),
            };
            let array = match ty {
                None => "Ljava/lang/Object;",
                Some(pixel::Samples::Int) => "[I",
                Some(pixel::Samples::Float) => "[F",
                Some(pixel::Samples::Double) => "[D",
            };
            (
                if set { put } else { get },
                format!(
                    "({}{array}Ljava/awt/image/DataBuffer;){}",
                    "I".repeat(n),
                    if set { "V" } else { array }
                ),
                n as u32 + 1,
            )
        }
        _ => return Ok(()),
    };
    banded::explicit(class, c);
    // Constructor-created rasters cache numBands. Synthesized child views
    // with no cached count still delegate to the current sample model.
    if matches!(method, Bands) {
        read(class, NUM_BANDS, c);
        c.extend([I32Const(-1), I32Ne, If(E)]);
        read(class, NUM_BANDS, c);
        c.extend([Return, End]);
    }
    read(class, model::MODEL, c);
    if args > 0 {
        for (arg, field) in [(1, TRANSLATE_X), (2, TRANSLATE_Y)] {
            c.push(LocalGet(arg));
            read(class, field, c);
            c.push(I32Sub);
        }
        c.extend((3..=args).map(LocalGet));
        c.extend([
            LocalGet(0),
            Call(virtual_call(R, "getDataBuffer", BUFFER, l)?),
        ]);
    }
    c.extend([Call(virtual_call(SM, name, &desc, l)?), Return, End]);
    Ok(())
}

fn simple<T: Read + Seek>(
    class: u32,
    owner: Class,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let ints = l.classes.load("[I")?;
    let banded = owner == BandedSampleModel;
    if banded {
        c.extend([LocalGet(3), I32Const(1), I32LtS]);
        check(RANGE, l, c);
    } else {
        c.extend([LocalGet(3), I32Const(0), I32LtS]);
        check(Builtin::NegativeArraySizeException, l, c);
    }
    c.extend([LocalGet(3), ArrayNewDefault(ints), LocalSet(5)]);
    begin(6, 3, c);
    c.extend([
        LocalGet(5),
        cast(ints),
        LocalGet(6),
        LocalGet(6),
        ArraySet(ints),
    ]);
    end(6, c);
    c.extend([LocalGet(0), LocalGet(1), LocalGet(2), LocalGet(1)]);
    let (name, desc) = if banded {
        c.extend([LocalGet(5), LocalGet(3), ArrayNewDefault(ints)]);
        (
            "createBandedRaster",
            "(IIII[I[ILjava/awt/Point;)Ljava/awt/image/WritableRaster;",
        )
    } else {
        c.extend([LocalGet(3), I32Mul, LocalGet(3), LocalGet(5)]);
        (
            "createInterleavedRaster",
            "(IIIII[ILjava/awt/Point;)Ljava/awt/image/WritableRaster;",
        )
    };
    c.extend([LocalGet(4), Call(static_call(class, R, name, desc, l)?)]);
    Ok(vec![PAYLOAD, INT])
}

fn bits<T: Read + Seek>(class: u32, l: &mut Linker<T>, c: &mut Code) -> Result<Vec<ValType>> {
    let ints = l.classes.load("[I")?;
    for arg in [3, 4] {
        c.extend([LocalGet(arg), I32Const(0), I32LeS]);
        check(BAD, l, c);
    }
    c.extend([LocalGet(3), I32Const(1), I32Eq, If(E)]);
    let (id, ctor) = collections::constructor(
        class,
        Builtin::Desktop(MultiPixelPackedSampleModel),
        "(IIII)V",
        l,
    )?;
    c.extend([
        StructNewDefault(id),
        LocalTee(6),
        LocalGet(0),
        LocalGet(1),
        LocalGet(2),
        LocalGet(4),
        Call(ctor),
        LocalGet(6),
        LocalGet(5),
        Call(static_call(class, R, CREATE, AUTO, l)?),
        Return,
        End,
        LocalGet(3),
        I64ExtendI32S,
        LocalGet(4),
        I64ExtendI32S,
        I64Mul,
        LocalGet(0),
        Call(static_call(class, DB, "getDataTypeSize", "(I)I", l)?),
        I64ExtendI32S,
        I64GtS,
    ]);
    check(BAD, l, c);
    c.extend([LocalGet(3), ArrayNewDefault(ints), LocalSet(6)]);
    begin(7, 3, c);
    c.extend([
        LocalGet(6),
        cast(ints),
        LocalGet(7),
        I32Const(1),
        LocalGet(4),
        I32Shl,
        I32Const(1),
        I32Sub,
        LocalGet(3),
        LocalGet(7),
        I32Sub,
        I32Const(1),
        I32Sub,
        LocalGet(4),
        I32Mul,
        I32Shl,
        ArraySet(ints),
    ]);
    end(7, c);
    c.extend([
        LocalGet(0),
        LocalGet(1),
        LocalGet(2),
        LocalGet(6),
        LocalGet(5),
        Call(static_call(
            class,
            R,
            "createPackedRaster",
            "(III[ILjava/awt/Point;)Ljava/awt/image/WritableRaster;",
            l,
        )?),
    ]);
    Ok(vec![PAYLOAD, INT])
}

fn layout<T: Read + Seek>(
    class: u32,
    owner: Class,
    supplied: bool,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const TYPE: u32 = 7;
    const MODEL: u32 = 8;
    const BUFFER_LOCAL: u32 = 9;
    const SIZE: u32 = 10;
    const BANKS: u32 = 11;
    const I: u32 = 12;
    const N: u32 = 13;
    let banded = owner == BandedSampleModel;
    let pixel = owner == PixelInterleavedSampleModel;
    let multi = owner == MultiPixelPackedSampleModel;
    let point = if pixel || banded {
        6
    } else if multi || !supplied {
        4
    } else {
        5
    };
    if supplied {
        nonnull(0, l, c);
        c.extend([
            LocalGet(0),
            LocalSet(BUFFER_LOCAL),
            LocalGet(0),
            Call(virtual_call(DB, "getDataType", "()I", l)?),
            LocalSet(TYPE),
        ]);
        if !banded {
            c.extend([
                LocalGet(0),
                Call(virtual_call(DB, "getNumBanks", "()I", l)?),
                I32Const(1),
                I32Ne,
            ]);
            check(FORMAT, l, c);
        }
    } else {
        c.extend([LocalGet(0), LocalSet(TYPE)]);
    }
    c.extend([LocalGet(TYPE), I32Const(1), I32GtU]);
    if !pixel {
        c.extend([LocalGet(TYPE), I32Const(3), I32Ne, I32And]);
    }
    check(BAD, l, c);
    if banded && !supplied {
        nonnull(5, l, c);
        c.extend([LocalGet(4), RefIsNull]);
        check(RANGE, l, c);
    }
    let desc = match owner {
        BandedSampleModel => "(IIII[I[I)V",
        PixelInterleavedSampleModel => "(IIIII[I)V",
        SinglePixelPackedSampleModel => "(IIII[I)V",
        _ => "(IIII)V",
    };
    let (id, ctor) = collections::constructor(class, Builtin::Desktop(owner), desc, l)?;
    c.extend([
        StructNewDefault(id),
        LocalTee(MODEL),
        LocalGet(TYPE),
        LocalGet(1),
        LocalGet(2),
    ]);
    match owner {
        BandedSampleModel => c.extend([LocalGet(3), LocalGet(4), LocalGet(5)]),
        PixelInterleavedSampleModel => c.extend([LocalGet(4), LocalGet(3), LocalGet(5)]),
        SinglePixelPackedSampleModel if supplied => c.extend([LocalGet(3), LocalGet(4)]),
        SinglePixelPackedSampleModel => c.extend([LocalGet(1), LocalGet(3)]),
        _ => c.push(LocalGet(3)),
    }
    c.push(Call(ctor));
    if supplied && !banded {
        // Reject a view whose final pixel would address past the end.
        if pixel {
            field(id, banded::SIZE, MODEL, c);
            c.push(I64ExtendI32U);
        } else if multi {
            c.extend([
                LocalGet(MODEL),
                Call(virtual_call(
                    Builtin::Desktop(owner),
                    "getScanlineStride",
                    "()I",
                    l,
                )?),
                I64ExtendI32U,
                LocalGet(2),
                I64ExtendI32U,
                I64Mul,
            ]);
        } else {
            c.extend([
                LocalGet(3),
                I64ExtendI32U,
                LocalGet(2),
                I32Const(1),
                I32Sub,
                I64ExtendI32U,
                I64Mul,
                LocalGet(1),
                I64ExtendI32U,
                I64Add,
            ]);
        }
        c.extend([
            LocalGet(0),
            Call(virtual_call(DB, "getSize", "()I", l)?),
            I64ExtendI32U,
            I64GtU,
        ]);
        check(FORMAT, l, c);
    }
    if !supplied {
        if pixel || banded {
            // Raster factories leave off the padding after the last row.
            c.extend([
                LocalGet(3),
                LocalGet(2),
                I32Const(1),
                I32Sub,
                I32Mul,
                LocalGet(1),
            ]);
            if pixel {
                c.extend([LocalGet(4), I32Mul]);
            }
            c.extend([I32Add, LocalSet(SIZE), I32Const(1), LocalSet(BANKS)]);
            if banded {
                let ints = l.classes.load("[I")?;
                c.extend([LocalGet(5), cast(ints), ArrayLen, LocalSet(N)]);
                begin(I, N, c);
                for (array, out) in [(4, BANKS), (5, SIZE)] {
                    c.extend([LocalGet(array), cast(ints), LocalGet(I), ArrayGet(ints)]);
                    if array == 4 {
                        c.push(I32Const(1));
                    } else {
                        c.extend([
                            LocalGet(3),
                            LocalGet(2),
                            I32Const(1),
                            I32Sub,
                            I32Mul,
                            LocalGet(1),
                            I32Add,
                        ]);
                    }
                    c.extend([
                        I32Add,
                        LocalTee(TYPE),
                        LocalGet(out),
                        I32GtS,
                        If(E),
                        LocalGet(TYPE),
                        LocalSet(out),
                        End,
                    ]);
                }
                end(I, c);
            }
            for (ty, buf) in [
                (0, DataBufferByte),
                (1, DataBufferUShort),
                (3, DataBufferInt),
            ] {
                let (id, ctor) =
                    collections::constructor(class, Builtin::Desktop(buf), "(II)V", l)?;
                c.extend([
                    LocalGet(0),
                    I32Const(ty),
                    I32Eq,
                    If(E),
                    StructNewDefault(id),
                    LocalTee(BUFFER_LOCAL),
                    LocalGet(SIZE),
                    LocalGet(BANKS),
                    Call(ctor),
                    End,
                ]);
            }
        } else {
            c.extend([
                LocalGet(MODEL),
                Call(virtual_call(SM, "createDataBuffer", BUFFER, l)?),
                LocalSet(BUFFER_LOCAL),
            ]);
        }
    }
    c.extend([
        LocalGet(MODEL),
        LocalGet(BUFFER_LOCAL),
        LocalGet(point),
        Call(static_call(class, R, CREATE, WRAP, l)?),
    ]);
    let mut locals = vec![INT; (TYPE - point) as usize];
    locals.extend([PAYLOAD, PAYLOAD, INT, INT, INT, INT]);
    Ok(locals)
}

// A negative format distinguishes application models from explicit layouts.
pub(super) fn sample_init<T: Read + Seek>(class: u32, l: &mut Linker<T>, c: &mut Code) {
    for arg in [2, 3, 4] {
        c.extend([LocalGet(arg), I32Const(0), I32LeS]);
        check(BAD, l, c);
    }
    c.extend([
        LocalGet(2),
        I64ExtendI32S,
        LocalGet(3),
        I64ExtendI32S,
        I64Mul,
        I64Const(i32::MAX as i64),
        I64GtS,
        LocalGet(1),
        I32Const(5),
        I32GtU,
        LocalGet(1),
        I32Const(32),
        I32Ne,
        I32And,
        I32Or,
    ]);
    check(BAD, l, c);
    write(class, WIDTH, [LocalGet(2)], c);
    write(class, HEIGHT, [LocalGet(3)], c);
    write(class, model::CUSTOM, [LocalGet(1)], c);
    write(class, model::NUM_BANDS, [LocalGet(4)], c);
    write(class, KIND, [I32Const(-1)], c);
}
