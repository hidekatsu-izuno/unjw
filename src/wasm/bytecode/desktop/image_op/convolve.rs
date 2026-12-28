//! Convolution in raster sample space. Snapshot the input before writing rows
//! so distinct rasters over the same DataBuffer do not feed back into the kernel.
use super::*;
use W::*;

const OP: Builtin = Builtin::Desktop(ConvolveOp);
const KERNEL: Builtin = Builtin::Desktop(Kernel);
const ERROR: Builtin = Builtin::Desktop(ImagingOpException);
const KW: u32 = 20;
const KH: u32 = 21;
const RX: u32 = 22;
const RY: u32 = 23;
const I: u32 = 24;
const J: u32 = 25;
const VALUE: u32 = 26;
const MAX: u32 = 27;
const EDGE: u32 = 28;
const SUM: u32 = 29;
const SIGNED_SHORT: u32 = 30;
const ORIGINAL_DST: u32 = 31;

pub(super) fn init(class: u32, full: bool, c: &mut Vec<W<'static>>) {
    for (field_index, local) in [(0, 1), (1, 3), (2, 2)] {
        c.extend([LocalGet(0), cast(class)]);
        c.push(match (full, field_index) {
            (false, 1) => RefNull(NULL_REF),
            (false, 2) => I32Const(0),
            _ => LocalGet(local),
        });
        if full && field_index == 2 {
            // Only EDGE_NO_OP preserves the border. Store the effective rule
            // so getEdgeCondition also reports EDGE_ZERO_FILL for unknown values.
            c.extend([I32Const(1), I32Eq]);
        }
        c.push(StructSet {
            struct_type_index: class,
            field_index,
        });
    }
}

pub(super) fn failure<R: Read + Seek>(message: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    exceptions::throw_new_with_message(l.exception(ERROR), literal(message, l), c);
}

// Expand palette entries before filtering. Convolving palette indices would
// combine unrelated colors and would also drop per-entry transparency.
fn expand<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let indexed = Builtin::Desktop(IndexColorModel);
    let ty = HeapType::Concrete(l.classes.load_builtin(indexed));
    let get_model = virtual_call(IMAGE, "getColorModel", GET_MODEL, l)?;
    c.extend([
        LocalGet(1),
        Call(get_model),
        LocalTee(ROW),
        RefTestNonNull(ty),
        If(BlockType::Empty),
        LocalGet(ROW),
        LocalGet(1),
        Call(virtual_call(IMAGE, "getRaster", GET_RASTER, l)?),
        I32Const(0),
        Call(virtual_call(
            indexed,
            "convertToIntDiscrete",
            "(Ljava/awt/image/Raster;Z)Ljava/awt/image/BufferedImage;",
            l,
        )?),
        LocalSet(1),
        End,
        // Ask prepare() for a direct-color intermediate when the output is indexed.
        LocalGet(2),
        RefIsNull,
        I32Eqz,
        If(BlockType::Empty),
        LocalGet(2),
        Call(get_model),
        RefTestNonNull(ty),
        If(BlockType::Empty),
        LocalGet(2),
        LocalSet(ORIGINAL_DST),
        RefNull(NULL_REF),
        LocalSet(2),
        End,
        End,
    ]);
    Ok(())
}

// The intermediate has no transform or clip. Send each pixel directly to
// the surface compositor without linking the entire Graphics2D pipeline.
fn draw_indexed<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let draw = static_call(
        class,
        image::GRAPHICS_OPERATIONS,
        image::DRAW_RECTANGLE,
        image::RECTANGLE_ARGS,
        l,
    )?;
    c.extend([
        LocalGet(ORIGINAL_DST),
        RefIsNull,
        I32Eqz,
        If(BlockType::Empty),
    ]);
    begin(Y, HEIGHT, c);
    begin(X, WIDTH, c);
    c.extend([
        LocalGet(ORIGINAL_DST),
        LocalGet(X),
        LocalGet(Y),
        I32Const(1),
        I32Const(1),
        LocalGet(2),
        LocalGet(X),
        LocalGet(Y),
        Call(virtual_call(IMAGE, "getRGB", "(II)I", l)?),
        I32Const(image::BLIT),
        RefNull(NULL_REF),
        Call(draw),
    ]);
    end(X, c);
    end(Y, c);
    c.extend([LocalGet(ORIGINAL_DST), Return, End]);
    Ok(())
}

pub(super) fn filter<R: Read + Seek>(
    class: u32,
    image: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let ints = l.classes.load("[I")?;
    let floats = l.classes.load("[F")?;
    if image {
        c.extend([LocalGet(1), RefIsNull, If(BlockType::Empty)]);
        exceptions::throw_new_with_message(
            l.exception(Builtin::NullPointerException),
            literal("src image is null", l),
            c,
        );
        c.push(End);
    } else {
        nonnull(1, l, c);
    }
    c.extend([LocalGet(1), LocalGet(2), RefEq, If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::IllegalArgumentException),
        literal("src image cannot be the same as the dst image", l),
        c,
    );
    c.push(End);
    if image {
        expand(l, c)?;
    }
    prepare(OP, image, l, c)?;
    // A 16-bit band may hold unsigned samples. Only TYPE_SHORT needs
    // sign extension and saturation to the signed range (JDK-4943139).
    c.extend([
        LocalGet(SRC),
        Call(virtual_call(RASTER, "getTransferType", "()I", l)?),
        I32Const(2),
        I32Eq,
        LocalSet(SIGNED_SHORT),
    ]);
    if !image {
        // The JDK raster entry point cannot handle the reversed byte bands
        // used by TYPE_3BYTE_BGR and TYPE_4BYTE_ABGR(_PRE).
        rectangle::get(l.classes.load_builtin(RASTER), SRC, image::KIND, c);
        c.extend([
            I32Const(5),
            I32Sub,
            I32Const(2),
            I32LeU,
            If(BlockType::Empty),
        ]);
        failure("Unable to convolve src image", l, c);
        c.push(End);
    }
    rectangle::get(class, 0, 0, c);
    c.push(LocalSet(LUT));
    nonnull(LUT, l, c);
    for (method, extent, radius) in [("getWidth", KW, RX), ("getHeight", KH, RY)] {
        c.extend([
            LocalGet(LUT),
            Call(virtual_call(KERNEL, method, "()I", l)?),
            LocalTee(extent),
            I32Const(0),
            I32LeS,
            If(BlockType::Empty),
        ]);
        failure("Unable to convolve src image", l, c);
        c.extend([
            End,
            LocalGet(extent),
            I32Const(1),
            I32ShrU,
            LocalSet(radius),
        ]);
    }
    c.extend([
        LocalGet(LUT),
        RefNull(NULL_REF),
        Call(virtual_call(KERNEL, "getKernelData", "([F)[F", l)?),
        LocalSet(LUT),
        LocalGet(SRC),
        LocalGet(SX),
        LocalGet(SY),
        LocalGet(WIDTH),
        LocalGet(HEIGHT),
        RefNull(NULL_REF),
        Call(virtual_call(RASTER, "getPixels", "(IIII[I)[I", l)?),
        LocalSet(INPUT),
        LocalGet(WIDTH),
        LocalGet(BANDS),
        I32Mul,
        ArrayNewDefault(ints),
        LocalSet(OUTPUT),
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
        LocalSet(ROW),
    ]);
    rectangle::get(class, 0, 2, c);
    c.push(LocalSet(EDGE));
    begin(Y, HEIGHT, c);
    begin(X, WIDTH, c);
    // An even-sized kernel has the same edge width on both sides, but
    // its first tap lies one sample closer to the center than its last.
    for (pos, radius, size) in [(X, RX, WIDTH), (Y, RY, HEIGHT)] {
        c.extend([
            LocalGet(pos),
            LocalGet(radius),
            I32LtS,
            LocalGet(pos),
            LocalGet(size),
            LocalGet(radius),
            I32Sub,
            I32GeS,
            I32Or,
        ]);
    }
    c.extend([I32Or, LocalSet(COUNT)]);
    begin(BAND, BANDS, c);
    c.extend([
        LocalGet(COUNT),
        If(BlockType::Empty),
        LocalGet(EDGE),
        If(BlockType::Result(INT)),
        LocalGet(INPUT),
        cast(ints),
        LocalGet(Y),
        LocalGet(WIDTH),
        I32Mul,
        LocalGet(X),
        I32Add,
        LocalGet(BANDS),
        I32Mul,
        LocalGet(BAND),
        I32Add,
        ArrayGet(ints),
        Else,
        I32Const(0),
        End,
        LocalSet(VALUE),
        Else,
        F64Const(0.0.into()),
        LocalSet(SUM),
    ]);
    c.extend([
        I32Const(1),
        LocalGet(ROW),
        cast(ints),
        LocalGet(BAND),
        ArrayGet(ints),
        I32Shl,
        I32Const(1),
        I32Sub,
        LocalSet(MAX),
    ]);
    begin(J, KH, c);
    begin(I, KW, c);
    c.extend([
        LocalGet(SUM),
        LocalGet(INPUT),
        cast(ints),
        LocalGet(Y),
        LocalGet(RY),
        I32Sub,
        LocalGet(J),
        I32Add,
        LocalGet(WIDTH),
        I32Mul,
        LocalGet(X),
        I32Add,
        LocalGet(RX),
        I32Sub,
        LocalGet(I),
        I32Add,
        LocalGet(BANDS),
        I32Mul,
        LocalGet(BAND),
        I32Add,
        ArrayGet(ints),
        LocalTee(VALUE),
        I32Extend16S,
        LocalGet(VALUE),
        LocalGet(SIGNED_SHORT),
        Select,
        F64ConvertI32S,
        LocalGet(LUT),
        cast(floats),
        LocalGet(KH),
        LocalGet(J),
        I32Sub,
        LocalGet(KW),
        I32Mul,
        I32Const(1),
        I32Sub,
        LocalGet(I),
        I32Sub,
        ArrayGet(floats),
        F64PromoteF32,
        F64Mul,
        F64Add,
        LocalSet(SUM),
    ]);
    end(I, c);
    end(J, c);
    c.extend([
        LocalGet(SIGNED_SHORT),
        If(BlockType::Result(INT)),
        LocalGet(SUM),
        F64Floor,
        F64Const((-32768.0).into()),
        F64Max,
        F64Const(32767.0.into()),
        F64Min,
        I32TruncSatF64S,
        I32Const(65535),
        I32And,
        Else,
        LocalGet(SUM),
        I32TruncSatF64U,
        LocalTee(VALUE),
        LocalGet(MAX),
        LocalGet(VALUE),
        LocalGet(MAX),
        I32LtU,
        Select,
        End,
        LocalSet(VALUE),
        End,
        LocalGet(OUTPUT),
        cast(ints),
        LocalGet(X),
        LocalGet(BANDS),
        I32Mul,
        LocalGet(BAND),
        I32Add,
        LocalGet(VALUE),
        ArraySet(ints),
    ]);
    end(BAND, c);
    end(X, c);
    c.extend([
        LocalGet(DST),
        LocalGet(DX),
        LocalGet(DY),
        LocalGet(Y),
        I32Add,
        LocalGet(WIDTH),
        I32Const(1),
        LocalGet(OUTPUT),
        Call(virtual_call(WRITABLE, "setPixels", "(IIII[I)V", l)?),
    ]);
    end(Y, c);
    if image {
        draw_indexed(class, l, c)?;
    }
    c.push(LocalGet(2));
    let mut locals = vec![PAYLOAD; 6];
    locals.resize((SUM - 3) as usize, INT);
    locals.push(ValType::F64);
    locals.push(INT);
    if image {
        locals.push(PAYLOAD);
    }
    Ok(locals)
}
