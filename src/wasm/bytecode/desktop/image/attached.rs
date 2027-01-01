//! BufferedImage constructed over an existing writable raster.
use super::*;
use crate::wasm::bytecode::{
    collections,
    desktop::image_op::{begin, end},
    documents::{cast, nonnull, throw},
    link::NULL_REF,
};
use W::*;
type Code = Vec<W<'static>>;
pub(super) const INIT: &str =
    "(Ljava/awt/image/ColorModel;Ljava/awt/image/WritableRaster;ZLjava/util/Hashtable;)V";
const IMAGE: Builtin = Builtin::Desktop(BufferedImage);
const CM: Builtin = Builtin::Desktop(ColorModel);
const RASTER: Builtin = Builtin::Desktop(Raster);
const TABLE: Builtin = Builtin::Collections(collections::Class::Hashtable);
const SET: Builtin = Builtin::Collections(collections::Class::Set);
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const E: BlockType = BlockType::Empty;
pub(super) const PROPS: u32 = 9;
pub(super) const ORIGINAL: u32 = 10;
pub(super) const CUSTOM_TYPE: i32 = -2;

pub(super) fn initialize<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    nonnull(2, l, c);
    c.extend([
        LocalGet(1),
        LocalGet(2),
        Call(virtual_call(
            CM,
            "isCompatibleRaster",
            "(Ljava/awt/image/Raster;)Z",
            l,
        )?),
        I32Eqz,
        If(E),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    for name in ["getMinX", "getMinY"] {
        c.extend([
            LocalGet(2),
            Call(virtual_call(RASTER, name, "()I", l)?),
            If(E),
        ]);
        throw(Builtin::IllegalArgumentException, l, c);
        c.push(End);
    }
    let raster = l.classes.load_builtin(RASTER);
    let cm = l.classes.load_builtin(CM);
    for slot in 0..6 {
        let mut value = vec![];
        read_at(raster, 2, slot, &mut value);
        write(class, slot, value, c);
    }
    write(class, raster::VIEW, [LocalGet(2)], c);
    write(class, color_model::MODEL, [LocalGet(1)], c);
    write(class, ORIGINAL, [I32Const(-1)], c);
    // The sample layout of an indexed image is determined by its raster.
    // The ARGB and ABGR pairs have identical layouts within each pair.
    let indexed = l.classes.load_builtin(Builtin::Desktop(IndexColorModel));
    c.extend([
        LocalGet(1),
        RefTestNonNull(HeapType::Concrete(indexed)),
        I32Eqz,
        If(E),
    ]);
    let mut format = vec![];
    read_at(cm, 1, 0, &mut format);
    write(class, ORIGINAL, format.clone(), c);
    write(class, KIND, format, c);
    c.push(End);

    // Copy only String keys. Values retain their original object identity.
    const KEYS: u32 = 5;
    const KEY: u32 = 6;
    const COPY: u32 = 7;
    const LENGTH: u32 = 8;
    const INDEX: u32 = 9;
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let (table, init) = collections::constructor(class, TABLE, "()V", l)?;
    c.extend([
        LocalGet(4),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(4),
        Call(virtual_call(TABLE, "keySet", "()Ljava/util/Set;", l)?),
        Call(virtual_call(SET, "toArray", "()[Ljava/lang/Object;", l)?),
        LocalTee(KEYS),
        cast(array),
        ArrayLen,
        LocalSet(LENGTH),
        StructNewDefault(table),
        LocalTee(COPY),
        Call(init),
    ]);
    begin(INDEX, LENGTH, c);
    c.extend([
        LocalGet(KEYS),
        cast(array),
        LocalGet(INDEX),
        ArrayGet(array),
        LocalTee(KEY),
        RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(Builtin::String))),
        If(E),
        LocalGet(COPY),
        LocalGet(KEY),
        LocalGet(4),
        LocalGet(KEY),
        Call(virtual_call(TABLE, "get", GET, l)?),
        Call(virtual_call(
            TABLE,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        Drop,
        End,
    ]);
    end(INDEX, c);
    write(class, PROPS, [LocalGet(COPY)], c);
    c.push(End);
    // Like BufferedImage.isStandard, classify application-defined models
    // at construction. Do not create a lazy sample model just for this check.
    let loader = virtual_call(
        Builtin::Class,
        "getClassLoader",
        "()Ljava/lang/ClassLoader;",
        l,
    )?;
    let class_of = l.object_class_function();
    for slot in [1, 2] {
        c.extend([LocalGet(slot), Call(class_of), Call(loader), RefIsNull]);
    }
    c.push(I32And);
    read_at(raster, 2, raster::model::MODEL, c);
    c.extend([
        LocalTee(KEY),
        RefIsNull,
        If(BlockType::Result(ValType::I32)),
        I32Const(1),
        Else,
        LocalGet(KEY),
        Call(class_of),
        Call(loader),
        RefIsNull,
        End,
        I32And,
        If(E),
    ]);
    classify_single(class, KEY, l, c)?;
    classify_layout(class, raster, l, c)?;
    classify_direct(class, l, c)?;
    c.push(Else);
    write(class, ORIGINAL, [I32Const(CUSTOM_TYPE)], c);
    c.push(End);
    c.extend([
        LocalGet(0),
        LocalGet(3),
        Call(virtual_call(IMAGE, "coerceData", "(Z)V", l)?),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}

// A one-band PixelInterleavedSampleModel can use generic raster storage
// even when the public image type is standard. Keep packed palettes on
// the raster path so their bit depth still determines TYPE_BYTE_BINARY.
fn classify_single<R: Read + Seek>(
    class: u32,
    sm: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let pixel = l
        .classes
        .load_builtin(Builtin::Desktop(PixelInterleavedSampleModel));
    let component = Builtin::Desktop(ComponentSampleModel);
    c.extend([Block(E), LocalGet(sm), RefIsNull, BrIf(0)]);
    read(class, ORIGINAL, c);
    c.extend([I32Const(-1), I32Eq, If(E)]);
    c.extend([
        LocalGet(sm),
        RefTestNonNull(HeapType::Concrete(pixel)),
        I32Eqz,
        BrIf(1),
        LocalGet(1),
        Call(virtual_call(CM, "getPixelSize", "()I", l)?),
        I32Const(8),
        I32GtU,
        LocalGet(1),
        Call(virtual_call(CM, "getTransferType", "()I", l)?),
        I32Or,
        If(E),
    ]);
    write(class, ORIGINAL, [I32Const(CUSTOM_TYPE)], c);
    c.extend([Br(2), End]);
    write(class, ORIGINAL, [I32Const(palette::INDEXED)], c);
    c.push(Else);
    read(class, ORIGINAL, c);
    c.extend([
        I32Const(gray::BYTE_GRAY),
        I32Sub,
        I32Const(1),
        I32GtU,
        BrIf(1),
        LocalGet(sm),
        RefTestNonNull(HeapType::Concrete(pixel)),
        I32Eqz,
        If(E),
    ]);
    write(class, ORIGINAL, [I32Const(CUSTOM_TYPE)], c);
    c.extend([Br(2), End, End]);
    c.extend([
        LocalGet(sm),
        Call(virtual_call(component, "getPixelStride", "()I", l)?),
        I32Const(1),
        I32Ne,
        If(E),
    ]);
    write(class, ORIGINAL, [I32Const(CUSTOM_TYPE)], c);
    c.extend([End, End]);
    Ok(())
}

// Explicit SampleModels can describe the same colors with different strides
// or bank arrangements. Reuse the property-copy locals after that loop.
fn classify_layout<R: Read + Seek>(
    class: u32,
    raster: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    const SM: u32 = 5;
    const OFFSETS: u32 = 6;
    const COUNT: u32 = 8;
    const I: u32 = 9;
    let component = Builtin::Desktop(ComponentSampleModel);
    let pixel = l
        .classes
        .load_builtin(Builtin::Desktop(PixelInterleavedSampleModel));
    let offsets = l.classes.load("[I")?;
    c.push(Block(E));
    read_at(raster, 2, KIND, c);
    c.push(BrIf(0));
    read(class, ORIGINAL, c);
    c.extend([
        I32Const(BYTE_BGR),
        I32Sub,
        I32Const(BYTE_ABGR_PRE - BYTE_BGR),
        I32GtU,
        BrIf(0),
    ]);
    // Default to TYPE_CUSTOM until every BGR/ABGR constraint is met.
    write(class, ORIGINAL, [I32Const(CUSTOM_TYPE)], c);
    c.extend([
        LocalGet(2),
        Call(virtual_call(
            RASTER,
            "getSampleModel",
            "()Ljava/awt/image/SampleModel;",
            l,
        )?),
        LocalTee(SM),
        RefTestNonNull(HeapType::Concrete(pixel)),
        I32Eqz,
        BrIf(0),
        LocalGet(SM),
        Call(virtual_call(component, "getPixelStride", "()I", l)?),
        LocalGet(2),
        Call(virtual_call(RASTER, "getNumBands", "()I", l)?),
        LocalTee(COUNT),
        I32Ne,
        BrIf(0),
        LocalGet(SM),
        Call(virtual_call(component, "getBandOffsets", "()[I", l)?),
        LocalSet(OFFSETS),
    ]);
    begin(I, COUNT, c);
    c.extend([
        LocalGet(OFFSETS),
        cast(offsets),
        LocalGet(I),
        ArrayGet(offsets),
        LocalGet(COUNT),
        I32Const(1),
        I32Sub,
        LocalGet(I),
        I32Sub,
        I32Ne,
        BrIf(2),
    ]);
    end(I, c);
    let mut kind = vec![];
    read(class, KIND, &mut kind);
    write(class, ORIGINAL, kind, c);
    c.push(End);
    Ok(())
}

// The public image type is determined by the original masks, even if
// a linear RGB model requires a distinct conversion path.
fn classify_direct<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let direct = Builtin::Desktop(DirectColorModel);
    read(class, ORIGINAL, c);
    c.extend([I32Const(color_model::CUSTOM_DIRECT), I32Eq, If(E)]);
    for (ty, depth, kind, masks) in [
        (3, 32, PACKED_RGB, [0xff0000, 0xff00, 0xff, 0]),
        (3, 24, PACKED_RGB, [0xff0000, 0xff00, 0xff, 0]),
        (3, 32, PACKED_BGR, [0xff, 0xff00, 0xff0000, 0]),
        (3, 24, PACKED_BGR, [0xff, 0xff00, 0xff0000, 0]),
        (3, 32, PACKED_ARGB, [0xff0000, 0xff00, 0xff, -0x1000000]),
        (1, 16, SHORT_RGB_565, [0xf800, 0x7e0, 0x1f, 0]),
        (1, 16, 9, [0x7c00, 0x3e0, 0x1f, 0]),
    ] {
        c.extend([
            LocalGet(1),
            Call(virtual_call(CM, "getTransferType", "()I", l)?),
            I32Const(ty),
            I32Eq,
            LocalGet(1),
            Call(virtual_call(CM, "getPixelSize", "()I", l)?),
            I32Const(depth),
            I32Eq,
            I32And,
        ]);
        for (name, value) in ["getRedMask", "getGreenMask", "getBlueMask", "getAlphaMask"]
            .into_iter()
            .zip(masks)
        {
            c.extend([
                LocalGet(1),
                Call(virtual_call(direct, name, "()I", l)?),
                I32Const(value),
                I32Eq,
                I32And,
            ]);
        }
        c.push(If(E));
        let mut result = vec![I32Const(kind)];
        if kind == PACKED_ARGB {
            result.extend([
                LocalGet(1),
                Call(virtual_call(CM, "isAlphaPremultiplied", "()Z", l)?),
                I32Add,
            ]);
        }
        write(class, ORIGINAL, result, c);
        c.push(End);
    }
    c.push(End);
    Ok(())
}

pub(super) fn validated_type(class: u32, c: &mut Code) {
    // A standard packed model can be supplied explicitly. Its explicit
    // stride does not change the mask layout validated by DirectColorModel.
    read(class, KIND, c);
    c.extend([I32Const(color_model::CUSTOM_DIRECT), I32Eq]);
    read(class, ORIGINAL, c);
    c.extend([
        I32Const(PACKED_RGB),
        I32Sub,
        I32Const(PACKED_BGR - PACKED_RGB),
        I32LeU,
        I32Or,
    ]);
    read(class, ORIGINAL, c);
    c.extend([
        I32Const(SHORT_RGB_565),
        I32Sub,
        I32Const(gray::SHORT_GRAY - SHORT_RGB_565),
        I32LeU,
        I32Or,
    ]);
    read(class, ORIGINAL, c);
    c.extend([I32Const(palette::INDEXED), I32Eq, I32Or, If(E)]);
    original_type(class, c);
    c.push(End);
}

pub(super) fn original_type(class: u32, c: &mut Code) {
    read(class, ORIGINAL, c);
    c.extend([
        I32Const(CUSTOM_TYPE),
        I32Eq,
        If(E),
        I32Const(0),
        Return,
        End,
    ]);
    read(class, ORIGINAL, c);
    c.extend([I32Const(0), I32GtS, If(E)]);
    read(class, ORIGINAL, c);
    c.extend([
        I32Const(gray::GRAY_ALPHA8),
        I32GeU,
        If(E),
        I32Const(0),
        Return,
        End,
    ]);
    read(class, ORIGINAL, c);
    c.extend([Return, End]);
}

pub(super) fn property<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    read(class, PROPS, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    read(class, PROPS, c);
    c.extend([
        LocalGet(1),
        Call(virtual_call(TABLE, "get", GET, l)?),
        LocalTee(1),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(1),
        Return,
        End,
        End,
    ]);
    Ok(())
}
pub(super) fn names<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    read(class, PROPS, c);
    c.extend([RefIsNull, If(E), RefNull(NULL_REF), Return, End]);
    read(class, PROPS, c);
    c.extend([
        Call(virtual_call(TABLE, "isEmpty", "()Z", l)?),
        If(E),
        RefNull(NULL_REF),
        Return,
        End,
    ]);
    read(class, PROPS, c);
    let strings = l.classes.load("[Ljava/lang/String;")?;
    c.extend([
        Call(virtual_call(TABLE, "keySet", "()Ljava/util/Set;", l)?),
        I32Const(0),
        ArrayNewDefault(strings),
        Call(virtual_call(
            SET,
            "toArray",
            "([Ljava/lang/Object;)[Ljava/lang/Object;",
            l,
        )?),
    ]);
    Ok(())
}

// A caller-supplied raster can address multiple banks or select a subset
// of bands. Only the raster knows the transfer order of such a layout.
pub(super) fn transfer<R: Read + Seek>(
    class: u32,
    x: u32,
    y: u32,
    set: Option<u32>,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if set.is_none() {
        read(class, color_model::MODEL, c);
    }
    read(class, raster::VIEW, c);
    c.extend([LocalGet(x), LocalGet(y)]);
    if let Some(data) = set {
        read(class, color_model::MODEL, c);
        c.extend([
            LocalGet(data),
            RefNull(NULL_REF),
            Call(virtual_call(
                CM,
                "getDataElements",
                "(ILjava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            Call(virtual_call(
                Builtin::Desktop(WritableRaster),
                "setDataElements",
                "(IILjava/lang/Object;)V",
                l,
            )?),
        ]);
    } else {
        c.extend([
            RefNull(NULL_REF),
            Call(virtual_call(
                RASTER,
                "getDataElements",
                "(IILjava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            Call(virtual_call(CM, "getRGB", "(Ljava/lang/Object;)I", l)?),
        ]);
    }
    Ok(())
}

// BufferedImageGraphicsConfig uses a compatible 1x1 raster for custom
// images. Validate the layout before exposing a drawing context.
pub(in crate::wasm::bytecode::desktop) fn check_graphics_layout<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let image = l.classes.load_builtin(IMAGE);
    read(image, ORIGINAL, c);
    c.extend([I32Const(CUSTOM_TYPE), I32Eq, If(E)]);
    read(image, raster::VIEW, c);
    c.extend([
        I32Const(1),
        I32Const(1),
        Call(virtual_call(
            RASTER,
            "createCompatibleWritableRaster",
            "(II)Ljava/awt/image/WritableRaster;",
            l,
        )?),
        Drop,
        End,
    ]);
    Ok(())
}
