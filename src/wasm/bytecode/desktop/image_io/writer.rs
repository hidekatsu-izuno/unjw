pub(super) mod gif;
pub(super) mod rendered;
use super::super::image_params::{CODEC, CODEC_FLAG, GIF_CODEC, init_web_codec};
use super::*;
use crate::wasm::bytecode::{collections, documents::field, imagespi::Class as Spi};
const WRITER: Builtin = Builtin::Desktop(CodecWriter);

pub(super) const ENCODE: &str = "(Ljava/awt/image/RenderedImage;Ljava/lang/String;Ljavax/imageio/stream/ImageOutputStream;Ljavax/imageio/ImageWriteParam;Ljava/lang/Object;ILjavax/imageio/metadata/IIOMetadata;)Z";
pub(super) const LOOKUP: &str = "(Ljava/lang/String;)Ljava/util/Iterator;";
pub(super) const WRITE: &str = "(Ljavax/imageio/metadata/IIOMetadata;Ljavax/imageio/IIOImage;Ljavax/imageio/ImageWriteParam;)V";

pub(super) fn params<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    for (name, kind) in [
        ("tiff", TiffWriteParam),
        ("jpeg", JPEGImageWriteParam),
        ("bmp", BMPImageWriteParam),
        ("png", ImageWriteParam),
        ("gif", ImageWriteParam),
        ("", ImageWriteParam),
    ] {
        if name == "tiff" && l.classes.target_release() < 9 {
            continue;
        }
        if !name.is_empty() {
            field(class, 8, 0, b);
            b.extend([
                literal(name, l),
                W::Call(l.string_equals()),
                W::If(BlockType::Empty),
            ]);
        }
        let (ty, init) = collections::constructor(
            class,
            Builtin::Desktop(kind),
            if matches!(kind, JPEGImageWriteParam | ImageWriteParam) {
                "(Ljava/util/Locale;)V"
            } else {
                "()V"
            },
            l,
        )?;
        b.extend([W::StructNewDefault(ty), W::LocalTee(1)]);
        if matches!(kind, JPEGImageWriteParam | ImageWriteParam) {
            field(class, 3, 0, b);
        }
        b.push(W::Call(init));
        if matches!(name, "png" | "gif") {
            init_web_codec(name == "gif", l, b)?;
        }
        b.push(W::LocalGet(1));
        if !name.is_empty() {
            b.extend([W::Return, W::End]);
        }
    }
    Ok(vec![PAYLOAD])
}

pub(super) fn write<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(class, 1, 0, b);
    b.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    throw(Builtin::IllegalStateException, l, b);
    b.push(W::End);
    require(2, "image == null!", l, b);
    b.extend([
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::ImageSpi(Spi::IIOImage),
            "getRenderedImage",
            "()Ljava/awt/image/RenderedImage;",
            l,
        )?),
    ]);
    field(class, 8, 0, b);
    field(class, 1, 0, b);
    gif::hint(class, l, b)?;
    // OpenJDK copies the PNG reader's metadata directly. It does not ask
    // an application-defined IIOMetadata for a standard or native tree.
    let png = l.classes.load_builtin(Builtin::Desktop(PngMetadata));
    field(class, 8, 0, b);
    b.extend([
        literal("png", l),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::ImageSpi(Spi::IIOImage),
            "getMetadata",
            "()Ljavax/imageio/metadata/IIOMetadata;",
            l,
        )?),
        W::LocalTee(4),
        W::RefTestNonNull(HeapType::Concrete(png)),
        W::If(BlockType::Empty),
    ]);
    b.extend([W::LocalGet(4), W::LocalSet(5)]);
    field(png, 9, 4, b);
    b.extend([
        W::I32Const(16),
        W::I32ShrU,
        W::I32Const(1),
        W::I32And,
        W::LocalSet(gif::MODE),
        W::LocalGet(3),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(virtual_call(
            WRITER,
            "getDefaultWriteParam",
            "()Ljavax/imageio/ImageWriteParam;",
            l,
        )?),
        W::LocalSet(3),
        W::End,
        W::End,
        W::End,
    ]);
    tiff_stream::prepare(class, l, b)?;
    b.push(W::LocalGet(3));
    // Tag 347 is optional. An empty byte array requests encoder defaults,
    // whereas null keeps each JPEG strip or tile self-contained.
    if l.classes.target_release() >= 9 {
        let meta = l.classes.load_builtin(Builtin::Desktop(TiffMetadata));
        field(class, 8, 0, b);
        b.extend([
            literal("tiff", l),
            W::Call(l.string_equals()),
            W::If(BlockType::Empty),
            W::LocalGet(2),
            W::Call(virtual_call(
                Builtin::ImageSpi(Spi::IIOImage),
                "getMetadata",
                "()Ljavax/imageio/metadata/IIOMetadata;",
                l,
            )?),
            W::LocalTee(4),
            W::RefTestNonNull(HeapType::Concrete(meta)),
            W::If(BlockType::Empty),
        ]);
        field(meta, 7, 4, b);
        b.extend([
            W::I32Const(347),
            W::Call(virtual_call(
                Builtin::Desktop(TiffDirectory),
                "getTIFFField",
                "(I)Ljavax/imageio/plugins/tiff/TIFFField;",
                l,
            )?),
            W::LocalTee(4),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(4),
            W::Call(virtual_call(
                Builtin::Desktop(TiffField),
                "getAsBytes",
                "()[B",
                l,
            )?),
            W::LocalSet(5),
            W::End,
            W::End,
            W::End,
        ]);
    }
    b.extend([
        W::LocalGet(5),
        W::LocalGet(gif::MODE),
        W::LocalGet(1),
        W::Call(static_call(class, WRITER, "encode", ENCODE, l)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(IO_ERROR, l, b);
    b.push(W::End);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::Ref(RefType::EXTERNREF),
        ValType::I32,
    ])
}

// Pass primitive options across the existing image-encode boundary. Neither
// the guest image nor the parameter object is retained by the host.
pub(super) fn options<R: Read + Seek>(
    scratch: u32,
    count: u32,
    temp: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = l.classes.load("[I")?;
    let common = l.classes.load_builtin(Builtin::Desktop(ImageWriteParam));
    let rectangle = l.classes.load_builtin(Builtin::Desktop(Rectangle));
    let param = l.classes.load_builtin(Builtin::Desktop(TiffWriteParam));
    // Keep the no-parameter path allocation-free. The option vector is
    // consumed immediately by ImageEncode and contains only numeric fields.
    b.extend([
        W::LocalGet(3),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::Ref(RefType {
            nullable: true,
            heap_type: HeapType::Concrete(array),
        }))),
        W::RefNull(HeapType::Concrete(array)),
        W::Else,
    ]);
    let explicit = |slot: u32, b: &mut Vec<W<'static>>| {
        b.extend([
            W::LocalGet(3),
            W::RefTestNonNull(HeapType::Concrete(param)),
            W::If(BlockType::Result(ValType::I32)),
        ]);
        field(param, slot, 3, b);
        b.extend([
            W::I32Const(2),
            W::I32Eq,
            W::Else,
            W::I32Const(0),
            W::End,
            W::If(BlockType::Result(ValType::I32)),
        ]);
    };
    explicit(12, b);
    field(param, 13, 3, b);
    b.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    throw(Builtin::IllegalStateException, l, b);
    b.push(W::End);
    let modes = [
        ("CCITT RLE", 2),
        ("CCITT T.4", 3),
        ("CCITT T.6", 4),
        ("LZW", 5),
        ("JPEG", 7),
        ("ZLib", 8),
        ("Deflate", 32946),
        ("PackBits", 32773),
    ];
    for (name, mode) in modes {
        field(param, 13, 3, b);
        b.extend([
            literal(name, l),
            W::Call(l.string_equals()),
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(mode),
            W::Else,
        ]);
    }
    throw(IO_ERROR, l, b);
    for _ in modes {
        b.push(W::End);
    }
    b.extend([W::Else, W::I32Const(1), W::End]);
    for name in ["getTileWidth", "getTileHeight"] {
        explicit(16, b);
        b.extend([
            W::LocalGet(3),
            W::Call(virtual_call(
                Builtin::Desktop(ImageWriteParam),
                name,
                "()I",
                l,
            )?),
            W::Else,
            W::I32Const(0),
            W::End,
        ]);
    }
    for i in 0..4 {
        field(common, 0, 3, b);
        b.extend([
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(if i < 2 { 0 } else { i32::MAX }),
            W::Else,
        ]);
        field(common, 0, 3, b);
        b.extend([
            cast(rectangle),
            W::StructGet {
                struct_type_index: rectangle,
                field_index: i,
            },
            W::End,
        ]);
    }
    for i in 1..=4 {
        field(common, i, 3, b);
    }
    field(common, 12, 3, b);
    b.extend([
        W::I32Const(2),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(common, 14, 3, b);
    // PNG selects one of ten Deflate levels. Round once, directly
    // from the Java float, to avoid shifting quality thresholds.
    b.extend([W::F32Const(9.0.into()), W::F32Const(100.0.into())]);
    field(common, CODEC, 3, b);
    b.extend([
        W::I32Const(4),
        W::I32Eq,
        W::Select,
        W::F32Mul,
        W::F32Const(0.5.into()),
        W::F32Add,
        W::I32TruncSatF32S,
        W::Else,
        W::I32Const(75),
        W::End,
    ]);
    let bmp = l.classes.load_builtin(Builtin::Desktop(BMPImageWriteParam));
    b.extend([
        W::LocalGet(3),
        W::RefTestNonNull(HeapType::Concrete(bmp)),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(bmp, CODEC_FLAG, 3, b);
    b.extend([W::Else, W::I32Const(0), W::End]);
    // With no metadata GIF defaults to interlacing, JPEG and PNG to sequential.
    // Preserve the GIF copy mode separately from an explicit MODE_DEFAULT.
    field(common, CODEC, 3, b);
    b.extend([
        W::I32Const(GIF_CODEC),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    // Slot 5 carries the GIF or PNG interlace hint, or 3 if absent.
    b.push(W::LocalGet(5));
    field(common, 11, 3, b);
    field(common, 11, 3, b);
    b.extend([W::I32Const(3), W::I32Eq, W::Select, W::Else]);
    field(common, 11, 3, b);
    b.extend([W::I32Const(1), W::I32Eq]);
    // MODE_COPY_FROM_METADATA uses the reader hint. MODE_DEFAULT and
    // MODE_DISABLED still take precedence, without modifying the parameter.
    field(common, 11, 3, b);
    b.extend([
        W::I32Const(3),
        W::I32Eq,
        W::LocalGet(5),
        W::I32Const(1),
        W::I32Eq,
        W::I32And,
        W::I32Or,
        W::End,
    ]);
    if l.classes.target_release() >= 9 {
        b.extend([W::LocalGet(1), literal("tiff", l), W::Call(l.string_equals()),
            W::If(BlockType::Result(ValType::I32))]);
        tiff_stream::option(l, b);
        b.push(W::Else);
    }
    field(common, CODEC_FLAG, 3, b);
    if l.classes.target_release() >= 9 {
        b.push(W::End);
    }
    b.extend([W::LocalGet(4), W::RefIsNull, W::I32Eqz]);
    field(common, 12, 3, b);
    b.push(W::ArrayNewFixed {
        array_type_index: array,
        array_size: 17,
    });
    b.push(W::LocalSet(scratch));
    // PNG does not use the TIFF compression ID or tile dimensions. Pass
    // pHYs in those slots, preserving all source-band and quality options.
    let png = l.classes.load_builtin(Builtin::Desktop(PngMetadata));
    b.extend([
        W::LocalGet(4),
        W::RefTestNonNull(HeapType::Concrete(png)),
        W::If(BlockType::Empty),
    ]);
    field(png, 9, 4, b);
    b.extend([W::I32Const(24), W::I32ShrU, W::If(BlockType::Empty)]);
    for index in 0..3 {
        b.extend([W::LocalGet(scratch), cast(array), W::I32Const(index)]);
        if index == 0 {
            b.push(W::I32Const(0));
            field(png, 9, 4, b);
            b.extend([W::I32Const(24), W::I32ShrU, W::I32Sub]);
        } else {
            field(png, (9 + index) as u32, 4, b);
        }
        b.push(W::ArraySet(array));
    }
    b.push(W::End);
    // Color keys use the PNG writer's unused orientation and JPEG options.
    // A negative sample count distinguishes them from legacy flags. Never
    // replace the output image's indexed palette with a metadata palette.
    field(png, 12, 4, b);
    b.extend([
        W::LocalTee(temp),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    field(png, 9, 4, b);
    b.extend([
        W::I32Const(0xff00),
        W::I32And,
        W::I32Const(3 << 8),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    let sample = |i| {
        [
            W::LocalGet(temp),
            cast(array),
            W::I32Const(i),
            W::ArrayGet(array),
        ]
    };
    for slot in [12, 14, 15] {
        b.extend([W::LocalGet(scratch), cast(array), W::I32Const(slot)]);
        match slot {
            12 => {
                b.push(W::I32Const(0));
                b.extend(sample(0));
                b.push(W::I32Sub);
            }
            14 => {
                b.extend(sample(1));
                b.extend([W::I32Const(16), W::I32Shl]);
                b.extend(sample(2));
                b.push(W::I32Or);
            }
            _ => b.extend(sample(3)),
        }
        b.push(W::ArraySet(array));
    }
    // Only TIFF passes a byte array as the encoder's result template.
    b.extend([W::End, W::End, W::RefNull(NULL_REF), W::LocalSet(4), W::End]);
    write_bands(scratch, count, temp, l, b)?;
    b.push(W::LocalGet(scratch));
    jpeg_options(true, scratch, l, b)?;
    b.push(W::End);
    Ok(())
}

// Only explicit PNG, JPEG and TIFF writes with source bands need the extended options.
// Keep the first 17 entries compatible with the regular writer. Append
// the count and up to four raster band indices for the codec to validate.
fn write_bands<R: Read + Seek>(
    out: u32,
    count: u32,
    scratch: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = l.classes.load("[I")?;
    let param = l.classes.load_builtin(Builtin::Desktop(ImageWriteParam));
    let copy = || W::ArrayCopy {
        array_type_index_dst: array,
        array_type_index_src: array,
    };
    field(param, 5, 3, b);
    b.extend([
        W::LocalTee(scratch),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        literal("png", l),
        W::Call(l.string_equals()),
        W::LocalGet(1),
        literal("jpeg", l),
        W::Call(l.string_equals()),
        W::I32Or,
        W::LocalGet(1),
        literal("tiff", l),
        W::Call(l.string_equals()),
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(scratch),
        cast(array),
        W::ArrayLen,
        W::LocalTee(count),
        W::I32Const(4),
        W::I32GtU,
        W::If(BlockType::Empty),
    ]);
    b.extend([
        W::LocalGet(1),
        literal("jpeg", l),
        W::Call(l.string_equals()),
        W::If(BlockType::Empty),
    ]);
    throw(IO_ERROR, l, b);
    b.push(W::End);
    // For PNG zero and more than four bands fail identically. Let the codec
    // choose the exception for the image type without copying a huge list.
    b.extend([
        W::I32Const(0),
        W::LocalSet(count),
        W::End,
        W::I32Const(18),
        W::LocalGet(count),
        W::I32Add,
        W::ArrayNewDefault(array),
        W::LocalTee(scratch),
        cast(array),
        W::I32Const(0),
        W::LocalGet(out),
        cast(array),
        W::I32Const(0),
        W::I32Const(17),
        copy(),
        W::LocalGet(scratch),
        cast(array),
        W::I32Const(17),
        W::LocalGet(count),
        W::ArraySet(array),
        W::LocalGet(scratch),
        cast(array),
        W::I32Const(18),
    ]);
    field(param, 5, 3, b);
    b.extend([
        cast(array),
        W::I32Const(0),
        W::LocalGet(count),
        copy(),
        W::LocalGet(scratch),
        W::LocalSet(out),
        W::I32Const(1),
        W::LocalSet(count),
        W::End,
        W::End,
    ]);
    Ok(())
}

/// Explicit writers validate source bands before reporting unsupported depth.
/// JPEG rejects an oversized list before indexing the individual bands.
pub(super) fn reject_wide<R: Read + Seek>(
    image: u32,
    bands: u32,
    bmp: u32,
    channels: u32,
    index: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::archive_runtime::image_storage::RGBA16;
    let array = l.classes.load("[I")?;
    b.extend([W::Block(BlockType::Empty), W::LocalGet(3), W::RefIsNull, W::BrIf(0)]);
    field(l.classes.load_builtin(Builtin::Desktop(ImageWriteParam)), 5, 3, b);
    b.extend([W::LocalTee(bands), W::RefIsNull, W::BrIf(0)]);
    field(image, 2, 0, b);
    b.extend([
        W::I32Const(RGBA16), W::I32Eq, W::I32Const(3), W::I32Add, W::LocalSet(channels),
        W::LocalGet(bands), cast(array), W::ArrayLen, W::LocalSet(index),
        W::LocalGet(bmp), W::I32Eqz, W::If(BlockType::Empty),
        W::LocalGet(index), W::I32Eqz, W::If(BlockType::Empty),
    ]);
    throw(Builtin::ArrayIndexOutOfBoundsException, l, b);
    b.extend([
        W::End, W::LocalGet(index), W::LocalGet(channels), W::I32GtU, W::BrIf(1), W::End,
        W::Block(BlockType::Empty), W::Loop(BlockType::Empty),
        W::LocalGet(index), W::I32Eqz, W::BrIf(1),
        W::LocalGet(bands), cast(array),
        W::LocalGet(index), W::I32Const(1), W::I32Sub, W::LocalTee(index),
        W::ArrayGet(array), W::LocalGet(channels), W::I32LtU, W::BrIf(0),
    ]);
    throw(Builtin::ArrayIndexOutOfBoundsException, l, b);
    b.extend([W::End, W::End, W::LocalGet(bmp), W::If(BlockType::Empty)]);
    throw(Builtin::IllegalArgumentException, l, b);
    b.extend([W::End, W::End, W::LocalGet(bmp), W::If(BlockType::Empty)]);
    throw(Builtin::IOException, l, b);
    b.push(W::End);
    throw(IO_ERROR, l, b);
    Ok(())
}
