//! Extend reader options for band selection and caller-supplied destinations.
//! The final two slots describe a translated destination raster.
use super::*;
use crate::wasm::archive_runtime::image_storage::{BAND_OPTIONS, BMP_LAYOUT, BMP_LAYOUT_REQUEST};

pub(super) fn arguments<R: Read + Seek>(
    class: u32,
    param: u32,
    array: u32,
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    let image = l.classes.load_builtin(IMAGE);
    let copy = || W::ArrayCopy {
        array_type_index_dst: array,
        array_type_index_src: array,
    };
    // Local 6 holds the original options, 4 the extended options, 5 the
    // destination backing array, and 12 a temporary band count.
    b.extend([
        W::LocalSet(6),
        W::RefNull(NULL_REF),
        W::LocalSet(5),
        W::Block(BlockType::Empty),
        W::LocalGet(2),
        W::RefIsNull,
        W::BrIf(0),
    ]);
    // Raw raster transfers (including 16-bit PNG into a narrower raster)
    // need the backing array, stride and base even without band selection.
    for (index, format) in ["tiff", "bmp", "png", "jpeg"].into_iter().enumerate() {
        field(class, 12, 0, b);
        b.extend([literal(format, l), W::Call(l.string_equals())]);
        if index != 0 {
            b.push(W::I32Or);
        }
    }
    b.extend([W::I32Eqz, W::BrIf(0), W::LocalGet(3), W::RefIsNull]);
    field(param, 5, 2, b);
    b.push(W::RefIsNull);
    field(param, 10, 2, b);
    b.extend([
        W::RefIsNull,
        W::I32And,
        W::I32And,
        W::BrIf(0),
        W::I32Const(BAND_OPTIONS as i32),
        W::ArrayNewDefault(array),
        W::LocalTee(4),
        cast(array),
        W::I32Const(0),
        W::LocalGet(6),
        cast(array),
        W::I32Const(0),
        W::I32Const(16),
        copy(),
    ]);
    // Distinguish the extended prefix from older abbreviated JPEG streams
    // whose table byte count occupies slot 14.
    for (format, marker) in [("jpeg", -1), ("bmp", BMP_LAYOUT_REQUEST)] {
        field(class, 12, 0, b);
        b.extend([
            literal(format, l),
            W::Call(l.string_equals()),
            W::If(BlockType::Empty),
            W::LocalGet(4),
            cast(array),
            W::I32Const(14),
            W::I32Const(marker),
            W::ArraySet(array),
            W::End,
        ]);
    }
    for (field_index, slot) in [(5, 16), (10, 21)] {
        field(param, field_index, 2, b);
        b.extend([
            W::LocalTee(6),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(4),
            cast(array),
            W::I32Const(slot),
            W::I32Const(-1),
            W::ArraySet(array),
            W::Else,
            W::LocalGet(6),
            cast(array),
            W::ArrayLen,
            W::LocalTee(12),
            W::I32Const(4),
            W::I32GtU,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalArgumentException, l, b);
        b.extend([
            W::End,
            W::LocalGet(4),
            cast(array),
            W::I32Const(slot),
            W::LocalGet(12),
            W::ArraySet(array),
            W::LocalGet(4),
            cast(array),
            W::I32Const(slot + 1),
            W::LocalGet(6),
            cast(array),
            W::I32Const(0),
            W::LocalGet(12),
            copy(),
            W::End,
        ]);
    }
    b.extend([
        W::I32Const(0),
        W::LocalSet(12),
        W::LocalGet(4),
        W::LocalSet(6),
        W::LocalGet(3),
        W::RefIsNull,
        W::BrIf(0),
    ]);
    for (field_index, slot) in [(4, 26), (5, 27)] {
        b.extend([W::LocalGet(4), cast(array), W::I32Const(slot)]);
        field(image, field_index, 3, b);
        b.push(W::ArraySet(array));
    }
    field(image, 3, 3, b);
    b.extend([W::LocalSet(5), W::End, W::LocalGet(6), cast(array)]);
    jpeg_options(false, 6, l, b)?;
    b.extend([
        W::LocalGet(5),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::Else,
        W::LocalGet(5),
        W::End,
        cast(array),
    ]);
    Ok(())
}

// Both ImageIO.read and ImageReader.read expose TIFF RGB(A) byte order
// through the sample model while retaining the usual packed pixel cells.
pub(in crate::wasm::bytecode::desktop::image_io) fn new_image<R: Read + Seek>(
    [width, height, kind, pixels, table, result, plan]: [u32; 7],
    l: &mut Linker<R>,
    b: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::archive_runtime::image_storage::{BMP_LINEAR, BMP_LUT, TIFF_LAYOUT};
    let raster = l.classes.load_builtin(Builtin::Desktop(Raster));
    let storage = [
        W::I32Const(5),
        W::LocalGet(kind),
        W::I32Const(!(TIFF_LAYOUT | BMP_LINEAR | BMP_LUT)),
        W::I32And,
        W::LocalGet(kind),
        W::I32Const(BMP_LAYOUT),
        W::I32And,
        W::Select,
    ];
    b.push(W::F32Const(0.5.into()));
    b.extend([W::LocalGet(width), W::LocalGet(height)]);
    b.extend(storage.clone());
    b.extend([
        W::LocalGet(pixels),
        W::LocalGet(width),
        W::I32Const(0),
        W::RefNull(NULL_REF),
    ]);
    b.extend([
        W::LocalGet(kind), W::I32Const(BMP_LINEAR), W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(table), W::RefIsNull, W::If(BlockType::Empty),
        W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type), W::LocalSet(plan),
        W::Else,
        W::LocalGet(table), cast(l.classes.load("[I")?),
        W::I32Const(0), W::ArrayNewDefault(l.classes.load("[B")?),
        W::Call(l.import(Import::ImageBmpProfile)),
        W::LocalSet(plan), W::LocalSet(table), W::End,
    ]);
    b.extend(storage.clone());
    b.extend([W::I32Const(5), W::I32Eq]);
    b.extend(storage.clone());
    b.extend([
        W::I32Const(crate::wasm::archive_runtime::image_storage::CMYK8),
        W::I32Eq, W::I32Or, W::If(BlockType::Result(PAYLOAD)),
    ]);
    for class in [ComponentColorModel, DirectColorModel] {
        b.extend(storage.clone());
        image::color_model::profiled_image(class, kind, table, plan, l, b);
        b.push(if class == ComponentColorModel { W::Else } else { W::End });
    }
    b.push(W::Else);
    image::color_model::indexed::from_table(kind, table, l, b);
    b.push(W::End);
    b.extend([
        W::RefNull(crate::wasm::bytecode::link::NULL_REF),
        W::RefNull(crate::wasm::bytecode::link::NULL_REF),
        W::I32Const(0),
        W::StructNew(l.builtin_instance(IMAGE)),
        W::LocalSet(result),
        W::LocalGet(kind),
        W::I32Const(BMP_LAYOUT | TIFF_LAYOUT),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(result),
        W::Call(virtual_call(
            IMAGE,
            "getRaster",
            "()Ljava/awt/image/WritableRaster;",
            l,
        )?),
        cast(raster),
        W::LocalGet(width),
        W::LocalGet(height),
    ]);
    b.extend(storage);
    b.extend([
        W::LocalGet(kind),
        W::I32Const(TIFF_LAYOUT),
        W::I32And,
        W::If(BlockType::Result(INT)),
        W::I32Const(0x00020100),
        W::I32Const(0x03020100),
        W::LocalGet(kind),
        W::I32Const(TIFF_LAYOUT | 5),
        W::I32Eq,
        W::Select,
        W::Else,
        W::LocalGet(kind),
        W::I32Const(BMP_LAYOUT - 1),
        W::I32And,
        W::End,
        W::RefNull(NULL_REF),
    ]);
    image::raster::model::construct(PixelInterleavedSampleModel, l, b);
    b.extend([
        W::StructSet {
            struct_type_index: raster,
            field_index: image::raster::model::MODEL,
        },
        W::End,
        W::LocalGet(result),
    ]);
    Ok(())
}
