//! Reader-side state extends the public ImageReader fields with the codec
//! name, compressed input handle, dimensions and cached image count.
use super::*;
pub(super) mod bands;
pub(super) mod lazy;
use crate::wasm::bytecode::{
    collections,
    documents::{field, read_stream_from},
    threads::store,
};
const READER: Builtin = Builtin::Desktop(CodecReader);
const INPUT: Builtin =
    Builtin::ImageStream(crate::wasm::bytecode::imagestream::Class::ImageInputStream);
const INT: ValType = ValType::I32;
const EXT: ValType = ValType::Ref(RefType::EXTERNREF);
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Name,
    Params,
    Dimension(u32),
    Tile(i32),
    ReadTile,
    Count,
    Metadata,
    Read,
    Rendered,
}

pub(super) fn open<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(class, 13, 0, b);
    b.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);
    field(class, 1, 0, b);
    b.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    throw(Builtin::IllegalStateException, l, b);
    b.extend([
        W::End,
        W::LocalGet(1),
        W::Call(virtual_call(INPUT, "mark", "()V", l)?),
        W::Block(BlockType::Empty),
    ]);
    let reset = virtual_call(INPUT, "reset", "()V", l)?;
    exceptions::open_catch(b);
    read_stream_from(1, 2, INPUT, l, b)?;
    b.extend([W::Drop, W::Br(2)]);
    exceptions::close_catch(b);
    b.extend([
        W::LocalGet(1),
        W::Call(reset),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(1),
        W::Call(reset),
    ]);
    field(class, 12, 0, b);
    b.extend([W::LocalSet(5), W::LocalGet(3), W::RefAsNonNull]);
    b.extend(standard::text(5, l.runtime_string(), l.classes.load("[C")?));
    b.extend([
        W::Call(l.import(Import::ImageReaderOpen)),
        W::LocalSet(8),
        W::LocalSet(7),
        W::LocalTee(6),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    check_profile(7, l, b);
    throw(IO_ERROR, l, b);
    b.push(W::End);
    for i in 0..3 {
        store(class, 0, 13 + i, W::LocalGet(6 + i), b);
    }
    Ok(vec![PAYLOAD, PAYLOAD, EXT, INT, PAYLOAD, EXT, INT, INT])
}

pub(super) fn emit<R: Read + Seek>(
    op: Op,
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if matches!(op, Op::ReadTile) {
        return lazy::read_tile(l, b);
    }
    if matches!(op, Op::Rendered) {
        return lazy::rendered(class, l, b);
    }
    if matches!(op, Op::Name | Op::Params) {
        for (format, name, kind) in [
            ("jpeg", "JPEG", JPEGImageReadParam),
            ("tiff", "tif", TiffReadParam),
            ("", "", ImageReadParam),
        ] {
            if format == "tiff" && l.classes.target_release() < 9 {
                continue;
            }
            if !format.is_empty() {
                field(class, 12, 0, b);
                b.extend([
                    literal(format, l),
                    W::Call(l.string_equals()),
                    W::If(BlockType::Empty),
                ]);
            }
            if matches!(op, Op::Name) {
                if format.is_empty() {
                    field(class, 12, 0, b);
                } else {
                    b.push(literal(name, l));
                }
            } else {
                let (ty, init) = collections::constructor(class, Builtin::Desktop(kind), "()V", l)?;
                b.extend([
                    W::StructNewDefault(ty),
                    W::LocalTee(1),
                    W::Call(init),
                    W::LocalGet(1),
                ]);
            }
            if !format.is_empty() {
                b.extend([W::Return, W::End]);
            }
        }
        return Ok(vec![PAYLOAD]);
    }
    if matches!(op, Op::Metadata) {
        gif_metadata::snapshot(false, class, l, b)?;
        field(class, 12, 0, b);
        b.extend([
            literal("png", l),
            W::Call(l.string_equals()),
        ]);
        field(class, 12, 0, b);
        b.extend([
            literal("wbmp", l),
            W::Call(l.string_equals()),
            W::LocalTee(3),
            W::I32Or,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
            W::LocalGet(1),
            W::If(BlockType::Empty),
        ]);
        throw(
            Builtin::by_name("java/lang/IndexOutOfBoundsException").unwrap(),
            l,
            b,
        );
        b.push(W::End);
    }
    if matches!(op, Op::Count) {
        field(class, 1, 0, b);
        b.extend([W::RefIsNull, W::If(BlockType::Empty)]);
        throw(Builtin::IllegalStateException, l, b);
        b.push(W::End);
        // A non-searching query must not require a valid header or consume input.
        b.extend([W::LocalGet(1), W::I32Eqz, W::If(BlockType::Empty)]);
        field(class, 16, 0, b);
        b.extend([W::If(BlockType::Empty)]);
        field(class, 16, 0, b);
        b.extend([W::Return, W::End]);
        for name in ["gif", "tiff", "jpeg"] {
            field(class, 12, 0, b);
            b.extend([
                literal(name, l),
                W::Call(l.string_equals()),
                W::If(BlockType::Empty),
                W::I32Const(-1),
                W::Return,
                W::End,
            ]);
        }
        b.extend([W::I32Const(1), W::Return, W::End]);
        field(class, 2, 0, b);
        b.extend([W::LocalGet(1), W::I32And, W::If(BlockType::Empty)]);
        throw(Builtin::IllegalStateException, l, b);
        b.push(W::End);
    } else {
        b.push(W::LocalGet(1));
        field(class, 4, 0, b);
        b.push(W::I32LtS);
        // A PNG stream has exactly one image, even before opening the input.
        field(class, 12, 0, b);
        b.extend([
            literal("png", l),
            W::Call(l.string_equals()),
            W::LocalGet(1),
            W::I32Eqz,
            W::I32Eqz,
            W::I32And,
            W::I32Or,
            W::If(BlockType::Empty),
        ]);
        throw(
            Builtin::by_name("java/lang/IndexOutOfBoundsException").unwrap(),
            l,
            b,
        );
        b.push(W::End);
    }
    b.extend([
        W::LocalGet(0),
        W::Call(static_call(
            class,
            READER,
            "open",
            "(Ljavax/imageio/ImageReader;)V",
            l,
        )?),
    ]);
    if !matches!(op, Op::Count) {
        field(class, 2, 0, b);
        b.push(W::If(BlockType::Empty));
        store(class, 0, 4, W::LocalGet(1), b);
        b.push(W::End);
    }
    let axis = match op {
        Op::Dimension(slot) => {
            b.extend([W::LocalGet(1), W::I32Eqz, W::If(BlockType::Empty)]);
            field(class, slot, 0, b);
            b.extend([W::Return, W::End]);
            slot as i32 - 14
        }
        Op::Metadata => {
            field(class, 17, 0, b);
            b.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
            field(class, 17, 0, b);
            b.extend([W::Return, W::End]);
            b.extend([W::LocalGet(3), W::If(BlockType::Empty)]);
            wbmp_metadata::snapshot(class, l, b);
            b.extend([W::Return, W::End]);
            crate::wasm::archive_runtime::image_storage::PNG_HEADER
        }
        Op::Tile(axis) => axis,
        Op::Count => 0,
        Op::Read => return read(class, l, b),
        _ => unreachable!(),
    };
    field(class, 13, 0, b);
    b.extend([
        W::RefAsNonNull,
        if matches!(op, Op::Count) {
            W::I32Const(-1)
        } else {
            W::LocalGet(1)
        },
        W::I32Const(axis),
        W::Call(l.import(Import::ImageReaderFrame)),
        W::LocalSet(1),
    ]);
    check_result(1, l, b);
    if matches!(op, Op::Metadata) {
        return png_metadata::wrap(class, l, b);
    }
    if matches!(op, Op::Count) {
        store(class, 0, 16, W::LocalGet(1), b);
    }
    b.push(W::LocalGet(1));
    Ok(vec![])
}

pub(super) fn check_result<R: Read + Seek>(local: u32, l: &mut Linker<R>, b: &mut Vec<W<'static>>) {
    for (status, exception) in [
        (-1, IO_ERROR),
        (crate::wasm::archive_runtime::image_storage::PROFILE_CONVERSION_ERROR,
            Builtin::Desktop(CmmException)),
        (-2, Builtin::IllegalArgumentException),
        (-4, Builtin::ArrayIndexOutOfBoundsException),
        (-5, Builtin::Desktop(RasterFormatException)),
        (
            -3,
            Builtin::by_name("java/lang/IndexOutOfBoundsException").unwrap(),
        ),
    ] {
        b.extend([
            W::LocalGet(local),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw(exception, l, b);
        b.push(W::End);
    }
}

fn read<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    // 3 destination, 4 source region, 5 offset, 6 packed result,
    // 7/8 destination origin, 9/10 output dimensions, 11 pixel type.
    let param = l.classes.load_builtin(Builtin::Desktop(ImageReadParam));
    let rect = l.classes.load_builtin(Builtin::Desktop(Rectangle));
    let point = l.classes.load_builtin(Builtin::Desktop(Point));
    let array = l.classes.load("[I")?;
    field(class, 13, 0, b);
    b.extend([
        W::RefAsNonNull,
        W::LocalGet(2),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    for n in [0, 0, i32::MAX, i32::MAX, 1, 1, 0, 0, 0, 0, 0, 0, 0] {
        b.push(W::I32Const(n));
    }
    b.extend([
        W::LocalGet(1),
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: 14,
        },
        W::Else,
    ]);
    for (slot, local) in [(13, 3), (0, 4), (7, 5)] {
        field(param, slot, 2, b);
        b.push(W::LocalSet(local));
    }
    for i in 0..4 {
        b.extend([
            W::LocalGet(4),
            W::RefIsNull,
            W::If(BlockType::Result(INT)),
            W::I32Const(if i < 2 { 0 } else { i32::MAX }),
            W::Else,
        ]);
        field(rect, i, 4, b);
        b.push(W::End);
    }
    for i in 1..=4 {
        field(param, i, 2, b);
    }
    for i in 0..2 {
        field(point, i, 5, b);
    }
    for getter in ["getWidth", "getHeight"] {
        b.extend([
            W::LocalGet(3),
            W::RefIsNull,
            W::If(BlockType::Result(INT)),
            W::I32Const(0),
            W::Else,
            W::LocalGet(3),
            W::Call(virtual_call(IMAGE, getter, "()I", l)?),
            W::End,
        ]);
    }
    b.extend([W::LocalGet(3), W::RefIsNull, W::If(BlockType::Result(INT))]);
    field(param, 6, 2, b);
    b.extend([
        W::RefIsNull,
        W::If(BlockType::Result(INT)),
        W::I32Const(0),
        W::Else,
    ]);
    field(param, 6, 2, b);
    b.extend([
        W::Call(virtual_call(
            Builtin::Desktop(ImageTypeSpecifier),
            "getBufferedImageType",
            "()I",
            l,
        )?),
        W::End,
        W::Else,
    ]);
    // Keep the sample depth of packed binary destinations.
    field(l.classes.load_builtin(IMAGE), 2, 3, b);
    b.extend([W::End]);
    b.push(W::LocalGet(1));
    field(param, 11, 2, b);
    field(param, 12, 2, b);
    b.push(W::ArrayNewFixed {
        array_type_index: array,
        array_size: 16,
    });
    b.push(W::End);
    bands::arguments(class, param, array, l, b)?;
    b.extend([W::Call(l.import(Import::ImageReaderRead)), W::LocalSet(4)]);
    for i in (6..=11).rev() {
        b.push(W::LocalSet(i));
    }
    check_result(11, l, b);
    use crate::wasm::archive_runtime::image_storage::{BANDS_WRITTEN, GRAY_ALPHA8, SPARSE_RGB};
    b.extend([
        W::LocalGet(11),
        W::I32Const(BANDS_WRITTEN),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::Return,
        W::End,
    ]);
    b.extend([
        W::LocalGet(3),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    bands::new_image([9, 10, 11, 6, 4, 3, 15], l, b)?;
    b.extend([
        W::Else,
        W::LocalGet(11),
        W::I32Const(13),
        W::I32Eq,
        W::LocalGet(11),
        W::I32Const(SPARSE_RGB),
        W::I32GeU,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(11),
        W::I32Const(SPARSE_RGB),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::Call(virtual_call(
            IMAGE,
            "getRaster",
            "()Ljava/awt/image/WritableRaster;",
            l,
        )?),
        W::LocalSet(4),
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(12),
        W::LocalGet(9),
        W::LocalGet(10),
        W::I32Mul,
        W::I32GeU,
        W::BrIf(1),
        // Address masks relative to the sampled rectangle.
        W::LocalGet(12),
        W::LocalGet(9),
        W::I32RemU,
        W::LocalSet(13),
        W::LocalGet(12),
        W::LocalGet(9),
        W::I32DivU,
        W::LocalSet(14),
        W::LocalGet(11),
        W::I32Const(13),
        W::I32Eq,
        W::If(BlockType::Result(INT)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(6),
        cast(array),
        W::LocalGet(9),
        W::LocalGet(10),
        W::I32Mul,
        W::LocalGet(14),
        W::I32Const(7),
        W::I32And,
        W::I32Add,
        W::ArrayGet(array),
        W::I32Const(1),
        W::LocalGet(13),
        W::I32Const(7),
        W::I32And,
        W::I32Shl,
        W::I32And,
        W::End,
        W::If(BlockType::Empty),
        W::LocalGet(11),
        W::I32Const(SPARSE_RGB),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    for (rgb, band) in [(true, 0), (false, 0), (false, 1)] {
        if band == 1 {
            // The second sample is packed in the upper half of each gray-alpha pixel.
            field(l.classes.load_builtin(IMAGE), 2, 3, b);
            b.extend([
                W::I32Const(GRAY_ALPHA8),
                W::I32Sub,
                W::I32Const(2),
                W::I32LtU,
                W::If(BlockType::Empty),
            ]);
        }
        b.extend([
            W::LocalGet(if rgb { 3 } else { 4 }),
            W::LocalGet(7),
            W::LocalGet(13),
            W::I32Add,
            W::LocalGet(8),
            W::LocalGet(14),
            W::I32Add,
        ]);
        if !rgb {
            b.push(W::I32Const(band));
        }
        b.extend([
            W::LocalGet(6),
            cast(array),
            W::LocalGet(12),
            W::ArrayGet(array),
        ]);
        if rgb {
            b.extend([
                W::Call(virtual_call(IMAGE, "setRGB", "(III)V", l)?),
                W::Else,
            ]);
        } else {
            if band == 1 {
                b.extend([W::I32Const(16), W::I32ShrU]);
            }
            b.push(W::Call(virtual_call(
                Builtin::Desktop(WritableRaster),
                "setSample",
                "(IIII)V",
                l,
            )?));
        }
    }
    b.extend([
        W::End, // second band
        W::End, // RGB or raw samples
        W::End, // selected pixel
        W::LocalGet(12),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(12),
        W::Br(0),
        W::End,
        W::End,
        W::Else,
        W::LocalGet(3),
        W::LocalGet(7),
        W::LocalGet(8),
        W::LocalGet(9),
        W::LocalGet(10),
        W::LocalGet(6),
        W::I32Const(0),
        W::LocalGet(9),
        W::Call(virtual_call(IMAGE, "setRGB", "(IIII[III)V", l)?),
        W::End,
        W::LocalGet(3),
        W::End,
    ]);
    Ok(vec![
        PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT, INT, INT, INT, INT, INT,
        EXT,
    ])
}
