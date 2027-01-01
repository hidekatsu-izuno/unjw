//! Rectangular views that share the image's WasmGC pixel array.

use super::*;

const X: u32 = 1;
const Y: u32 = 2;
const WIDE: u32 = 3;
const TALL: u32 = 4;
const FORMAT: u32 = 5;
const BASE: u32 = 6;
const PARENT: u32 = 7;
const CHILD: u32 = 8;
const MODEL: u32 = 9;

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    read(class, KIND, code);
    code.push(W::LocalSet(FORMAT));
    bounds(class, linker, code);
    read(class, attached::ORIGINAL, code);
    code.push(W::If(BlockType::Empty));
    let image = Builtin::Desktop(BufferedImage);
    let (ty, init) =
        crate::wasm::bytecode::collections::constructor(class, image, attached::INIT, linker)?;
    code.extend([W::StructNewDefault(ty), W::LocalTee(CHILD)]);
    read(class, color_model::MODEL, code);
    read(class, raster::VIEW, code);
    code.extend([
        W::LocalGet(X),
        W::LocalGet(Y),
        W::LocalGet(WIDE),
        W::LocalGet(TALL),
        W::I32Const(0),
        W::I32Const(0),
        W::RefNull(crate::wasm::bytecode::link::NULL_REF),
        W::Call(virtual_call(
            Builtin::Desktop(WritableRaster),
            "createWritableChild",
            "(IIIIII[I)Ljava/awt/image/WritableRaster;",
            linker,
        )?),
        W::LocalGet(0),
        W::Call(virtual_call(image, "isAlphaPremultiplied", "()Z", linker)?),
    ]);
    read(class, attached::PROPS, code);
    code.push(W::Call(init));
    // createWritableChild may return a generic writable view of a custom
    // raster. Keep its original classification even when the masks match.
    read(class, attached::ORIGINAL, code);
    code.extend([
        W::I32Const(attached::CUSTOM_TYPE),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(CHILD),
        W::RefCastNonNull(HeapType::Concrete(ty)),
        W::I32Const(attached::CUSTOM_TYPE),
        W::StructSet {
            struct_type_index: ty,
            field_index: attached::ORIGINAL,
        },
        W::End,
        W::LocalGet(CHILD),
        W::Return,
        W::End,
    ]);
    storage_offset(class, X, Y, code);
    code.push(W::LocalSet(BASE));
    raster::ensure_view(class, FORMAT, linker, code);
    code.push(W::LocalSet(PARENT));

    let raster_class = linker.classes.load_builtin(Builtin::Desktop(Raster));
    raster::allocate(FORMAT, linker, code, |code| {
        shared_fields(class, code);
        for (field, delta) in [(raster::TRANSLATE_X, X), (raster::TRANSLATE_Y, Y)] {
            read_at(raster_class, PARENT, field, code);
            code.extend([W::LocalGet(delta), W::I32Sub]);
        }
        code.extend([W::LocalGet(PARENT), W::I32Const(0), W::I32Const(0)]);
        read_at(raster_class, PARENT, raster::model::MODEL, code);
    });
    code.push(W::LocalSet(CHILD));
    color_model::ensure_model(class, FORMAT, linker, code);
    code.push(W::LocalSet(MODEL));

    let image_class = linker.builtin_instance(Builtin::Desktop(BufferedImage));
    code.push(W::F32Const(0.5.into()));
    shared_fields(class, code);
    code.extend([
        W::LocalGet(CHILD),
        W::LocalGet(MODEL),
        W::RefNull(crate::wasm::bytecode::link::NULL_REF),
    ]);
    read(class, attached::PROPS, code);
    code.extend([W::I32Const(0), W::StructNew(image_class)]);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD])
}

fn shared_fields(class: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(WIDE), W::LocalGet(TALL), W::LocalGet(FORMAT)]);
    read(class, PIXELS, code);
    read(class, SCANLINE, code);
    code.push(W::LocalGet(BASE));
}

fn bounds<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let error = linker.exception(Builtin::Desktop(RasterFormatException));
    for (coordinate, integer, other) in [
        (X, "x lies outside raster", "x lies outside the raster"),
        (Y, "y lies outside raster", "y lies outside the raster"),
    ] {
        code.extend([W::LocalGet(coordinate), W::I32Const(0), W::I32LtS]);
        bounds_error(error, integer, other, linker, code);
    }
    for (coordinate, size, limit, integer, other) in [
        (
            X,
            WIDE,
            WIDTH,
            "(x + width) is outside raster",
            "(x + width) is outside of Raster",
        ),
        (
            Y,
            TALL,
            HEIGHT,
            "(y + height) is outside raster",
            "(y + height) is outside of Raster",
        ),
    ] {
        code.extend([
            W::LocalGet(coordinate),
            W::LocalGet(size),
            W::I32Add,
            W::LocalTee(BASE),
            W::LocalGet(coordinate),
            W::I32LtS,
            W::LocalGet(BASE),
        ]);
        read(class, limit, code);
        code.extend([W::I32GtS, W::I32Or]);
        bounds_error(error, integer, other, linker, code);
    }
    for (size, message) in [
        (WIDE, "negative or zero width"),
        (TALL, "negative or zero height"),
    ] {
        code.extend([W::LocalGet(size), W::I32Eqz, W::If(BlockType::Empty)]);
        exceptions::throw_new_with_message(error, literal(message, linker), code);
        code.push(W::End);
    }
}

fn bounds_error<R: Read + Seek>(
    error: u32,
    integer: &str,
    other: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::If(BlockType::Empty),
        literal(integer, linker),
        literal(other, linker),
        W::LocalGet(FORMAT),
        W::I32Const(4),
        W::I32LeU,
        W::TypedSelect(PAYLOAD),
        W::LocalSet(PARENT),
    ]);
    exceptions::throw_new_with_message(error, W::LocalGet(PARENT), code);
    code.push(W::End);
}
