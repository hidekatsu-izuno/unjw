//! Rasterize paths outside the WasmGC heap. Apply the existing color-model,
//! clipping and source-over rules to horizontal runs of constant coverage.
use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        documents::{cast, field, nonnull, throw},
        standard,
    },
};
use wasm_encoder::RefType;

pub(super) fn font<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    get(class, FONT, code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
        literal("Dialog", linker),
        W::I32Const(0),
        W::F32Const(12f32.into()),
        literal("Dialog", linker),
    ]);
    code.extend(standard::backing(
        linker.runtime_string(),
        linker.classes.load("[C")?,
    ));
    code.extend([
        W::I32Const(0),
        W::Call(linker.import(Import::FontOpen)),
        W::I32Const(12), crate::wasm::bytecode::NIL, crate::wasm::bytecode::NIL, W::I32Const(0),
        W::F32Const(0f32.into()), W::F32Const(0f32.into()),
        W::I32Const(0),
        W::I32Const(0),
        W::StructNew(linker.builtin_instance(Builtin::Desktop(Font))),
        W::StructSet {
            struct_type_index: class,
            field_index: FONT,
        },
        W::End,
    ]);
    get(class, FONT, code);
    Ok(())
}

pub(super) fn draw<R: Read + Seek>(
    class: u32,
    method: Method,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let blit = matches!(method, Method::Blit { .. });
    let target = match method {
        Method::Path(_) => 2,
        Method::Curve(_) => 7,
        Method::Blit { coordinates, background } => 3 + coordinates + u32::from(background),
        Method::Oval(_)
        | Method::Fill(_)
        | Method::Line
        | Method::Outline => 5,
        _ => 4,
    };
    let streaming = target + 9;
    let face = target + 1;
    let mask = target + 2;
    let [rgb, start, x, y, len, alpha] = [3, 4, 5, 6, 7, 8].map(|o| target + o);
    let image = linker.classes.load_builtin(Builtin::Desktop(BufferedImage));
    let draw = static_call(
        class,
        image::GRAPHICS_OPERATIONS,
        image::DRAW_RECTANGLE,
        image::RECTANGLE_ARGS,
        linker,
    )?;
    let color = virtual_call(color::CLASS, "getRGB", "()I", linker)?;
    get(class, TARGET, code);
    code.extend([W::LocalTee(target), W::RefIsNull, W::If(BlockType::Empty)]);
    if blit {
        code.push(W::I32Const(0));
    }
    code.extend([W::Return, W::End]);
    field(image, 0, target, code);
    field(image, 1, target, code);
    get(class, RASTER_TRANSFORM, code);
    get(class, OPTIONS, code);
    match method {
        Method::Path(fill) => {
            nonnull(1, linker, code);
            let path = linker.classes.load_builtin(Builtin::Desktop(ClipShape));
            let rect = linker.classes.load_builtin(rectangle::OWNER);
            code.extend([
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(rect)),
                W::If(BlockType::Empty),
            ]);

            code.push(W::LocalGet(0));
            for i in 0..4 {
                rectangle::get(rect, 1, i, code)
            }
            code.extend([
                W::Call(virtual_call(
                    GRAPHICS,
                    if fill { "fillRect" } else { "drawRect" },
                    "(IIII)V",
                    linker,
                )?),
                W::Return,
                W::End,
            ]);
            clip::path_handle(path, linker, code)?;
            get(class, TRANSLATE_X, code);
            get(class, TRANSLATE_Y, code);
            code.extend([
                W::I32Const(i32::from(fill)),
                W::Call(linker.import(Import::GraphicsPath)),
            ]);
        }
        Method::Blit { coordinates, background } => {
            code.extend([
                W::LocalGet(1),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::I32Const(1),
                W::Return,
                W::End,
            ]);
            // Loading the type for a test must not mark it allocated. Keep
            // URL decoding unreachable in programs that only draw rasters.
            use crate::wasm::bytecode::renderable::{Class as Renderable, url_image};
            let volatile = linker.classes.load_builtin(Builtin::Desktop(VolatileImage));
            code.extend([
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(volatile)),
                W::If(BlockType::Empty),
                W::LocalGet(1),
                W::Call(virtual_call(Builtin::Desktop(VolatileImage), "getSnapshot", "()Ljava/awt/image/BufferedImage;", linker)?),
                W::LocalSet(1),
                W::End,
            ]);
            let toolkit = linker
                .classes
                .load_builtin(Builtin::Renderable(Renderable::ToolkitImage));
            code.extend([
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(toolkit)),
                W::If(BlockType::Empty),
            ]);
            // URL and byte-array decoding can complete within this call.
            // Memory producers subscribe after delivering their first frame.
            field(toolkit, 0, 1, code);
            let url = linker.classes.load_builtin(Builtin::Renderable(Renderable::UrlSource));
            code.extend([W::RefTestNonNull(HeapType::Concrete(url)), W::If(BlockType::Empty)]);
            crate::wasm::bytecode::renderable::observer::register(1, target - 1, linker, code)?;
            code.extend([W::End, W::LocalGet(1)]);
            code.extend([
                W::Call(virtual_call(
                    Builtin::Renderable(Renderable::ToolkitImage),
                    "decode",
                    url_image::DECODE,
                    linker,
                )?),
            ]);
            field(toolkit, 0, 1, code);
            code.extend([W::RefTestNonNull(HeapType::Concrete(url)), W::I32Eqz, W::If(BlockType::Empty)]);
            crate::wasm::bytecode::renderable::observer::register(1, target - 1, linker, code)?;
            code.push(W::End);
            crate::wasm::bytecode::renderable::scale::streaming(toolkit, 1, linker, code);
            code.extend([
                W::LocalSet(streaming),
                W::LocalSet(1),
                W::End,
                W::LocalGet(1),
                W::RefTestNonNull(HeapType::Concrete(image)),
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::I32Const(0),
                W::Return,
                W::End,
            ]);
            let region = coordinates == 8;
            if region {
                use crate::wasm::archive_runtime::image_storage::{WIDE_BLIT_X, WIDE_BLIT_Y};
                for (i, flag) in [(2, WIDE_BLIT_X), (3, WIDE_BLIT_Y)] {
                    // A wrapped difference has the opposite sign to the
                    // ordering of the original endpoints.
                    code.extend([
                        W::LocalGet(i + 2), W::LocalGet(i), W::I32LtS,
                        W::LocalGet(i + 2), W::LocalGet(i), W::I32Sub,
                        W::I32Const(0), W::I32LtS, W::I32Xor,
                        W::I32Const(flag), W::I32Mul, W::I32Or,
                    ]);
                }
            }
            let bg = coordinates + 2;
            if !region {
                get(class, RASTER_TRANSFORM, code);
                code.push(W::RefIsNull);
                if background {
                    code.extend([W::LocalGet(bg), W::RefIsNull, W::I32And]);
                }
                code.push(W::If(BlockType::Empty));
                if coordinates == 2 {
                    field(image, image::ATTACHED_MODEL, 1, code);
                    code.extend([W::LocalTee(face), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                    pattern::raw_copy(class, target, face, linker, code)?;
                    code.push(W::If(BlockType::Empty));
                    pattern::raster(target, linker, code)?;
                    for (coord, offset) in [(2, TRANSLATE_X), (3, TRANSLATE_Y)] {
                        get(class, offset, code);
                        code.extend([W::LocalGet(coord), W::I32Add]);
                    }
                    pattern::raster(1, linker, code)?;
                    code.extend([W::Call(virtual_call(Builtin::Desktop(WritableRaster), "setRect",
                        "(IILjava/awt/image/Raster;)V", linker)?), W::I32Const(1), W::Return, W::End]);
                    // shared_blit reuses this local as an int[] row.
                    code.extend([W::End, crate::wasm::bytecode::NIL, W::LocalSet(face)]);
                }
                shared_blit(class, image, target, coordinates == 4, draw, linker, code)?;
                code.push(W::End);
            }
            code.extend([W::LocalGet(1), W::I32Const(0), W::I32Const(0)]);
            field(image, 0, 1, code);
            field(image, 1, 1, code);
            code.extend([
                W::RefNull(super::super::super::link::NULL_REF),
                W::I32Const(0),
            ]);
            field(image, 0, 1, code);
            code.extend([
                W::Call(virtual_call(
                    Builtin::Desktop(BufferedImage),
                    "getRGB",
                    "(IIII[III)[I",
                    linker,
                )?),
                cast(linker.classes.load("[I")?),
            ]);
            field(image, 0, 1, code);
            field(image, 1, 1, code);
            for (local, t) in [(2, TRANSLATE_X), (3, TRANSLATE_Y)] {
                code.push(W::LocalGet(local));
                get(class, t, code);
                code.push(W::I32Add);
            }
            match coordinates {
                2 => {
                    field(image, 0, 1, code);
                    field(image, 1, 1, code);
                }
                4 => code.extend([W::LocalGet(4), W::LocalGet(5)]),
                8 => {
                    for i in [2, 3] {
                        code.extend([W::LocalGet(i + 2), W::LocalGet(i), W::I32Sub]);
                    }
                }
                _ => unreachable!(),
            }
            if region || background {
                if region {
                    code.extend((6..=9).map(W::LocalGet));
                } else {
                    code.extend([W::I32Const(0), W::I32Const(0)]);
                    field(image, 0, 1, code);
                    field(image, 1, 1, code);
                }
                // A negative i64 distinguishes null from every unsigned ARGB value.
                if background {
                    code.extend([
                        W::LocalGet(bg), W::RefIsNull, W::If(BlockType::Result(ValType::I64)),
                        W::I64Const(-1), W::Else, W::LocalGet(bg), W::Call(color),
                        W::I64ExtendI32U, W::End,
                    ]);
                } else {
                    code.push(W::I64Const(-1));
                }
                code.push(W::Call(linker.import(Import::GraphicsImageRegion)));
            } else {
                code.push(W::Call(linker.import(Import::GraphicsImage)));
            }
        }
        Method::Polygon(kind) => {
            let ints = linker.classes.load("[I")?;
            code.extend([
                W::LocalGet(3),
                W::I32Const(0),
                W::I32LeS,
                W::If(BlockType::Empty),
                W::Return,
                W::End,
                W::I32Const(kind),
            ]);
            for i in 1..=2 {
                nonnull(i, linker, code);
                code.extend([
                    W::LocalGet(i),
                    cast(ints),
                    W::ArrayLen,
                    W::LocalGet(3),
                    W::I32LtU,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::ArrayIndexOutOfBoundsException, linker, code);
                code.extend([W::End, W::LocalGet(i), cast(ints)]);
            }
            code.push(W::LocalGet(3));
            get(class, TRANSLATE_X, code);
            get(class, TRANSLATE_Y, code);
            code.push(W::Call(linker.import(Import::GraphicsPolygon)));
        }
        Method::Curve(op) => {
            code.push(W::I32Const(op));
            for (local, t) in [(1, TRANSLATE_X), (2, TRANSLATE_Y)] {
                code.push(W::LocalGet(local));
                get(class, t, code);
                code.push(W::I32Add);
            }
            code.extend([
                W::LocalGet(3),
                W::LocalGet(4),
                W::LocalGet(5),
                W::LocalGet(6),
                W::Call(linker.import(Import::GraphicsCurve)),
            ]);
        }
        Method::Fill(_) | Method::Line | Method::Outline => {
            code.push(W::I32Const(match method {
                Method::Fill(_) => 0,
                Method::Line => 1,
                _ => 2,
            }));
            for i in 1..=4 {
                code.push(W::LocalGet(i));
                if i <= 2 || matches!(method, Method::Line) {
                    get(class, if i % 2 == 1 { TRANSLATE_X } else { TRANSLATE_Y }, code);
                    code.push(W::I32Add);
                }
            }
            code.push(W::Call(linker.import(Import::GraphicsShape)));
        }
        Method::Oval(fill) => {
            code.push(W::I32Const(if fill { 3 } else { 4 }));
            for (local, t) in [(1, TRANSLATE_X), (2, TRANSLATE_Y)] {
                code.push(W::LocalGet(local));
                get(class, t, code);
                code.push(W::I32Add);
            }
            code.extend([
                W::LocalGet(3),
                W::LocalGet(4),
                W::Call(linker.import(Import::GraphicsShape)),
            ]);
        }
        Method::Text(vector, integer) => {
            nonnull(1, linker, code);
            let run = linker.classes.load_builtin(Builtin::Desktop(GlyphRun));
            if vector {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(run)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                ]);
                throw(Builtin::UnsupportedOperationException, linker, code);
                code.push(W::End);
                field(run, 0, 1, code);
            } else {
                font(class, linker, code)?;
            }
            code.push(W::LocalSet(face));
            let ty = linker.classes.load_builtin(Builtin::Desktop(Font));
            if !vector {
                // A font with layout attributes needs the same shaping and
                // tracking as TextLayout. Its draw call re-enters via a vector.
                field(ty, 5, face, code);
                code.push(W::RefIsNull);
                field(ty, 6, face, code);
                code.extend([W::RefIsNull, W::I32And, W::I32Eqz, W::If(BlockType::Empty)]);
                text::draw_with_font(class, face, target, integer, linker, code)?;
                code.extend([W::Return, W::End]);
            }
            field(ty, 3, face, code);
            code.extend([W::LocalTee(mask), W::RefIsNull, W::If(BlockType::Empty)]);
            throw(Builtin::Desktop(AwtError), linker, code);
            code.extend([W::End, W::LocalGet(mask), W::RefAsNonNull]);
            field(ty, 2, face, code);
            if vector {
                field(run, 2, 1, code);
                code.push(W::RefNull(RefType::ARRAYREF.heap_type));
            } else {
                code.push(W::RefNull(RefType::EXTERNREF.heap_type));
                code.extend(standard::text(
                    1,
                    linker.runtime_string(),
                    linker.classes.load("[C")?,
                ));
            }
            for (local, t) in [(2, TRANSLATE_X), (3, TRANSLATE_Y)] {
                code.push(W::LocalGet(local));
                if integer {
                    // Cancel large integer translations before narrowing to f32.
                    code.push(W::I64ExtendI32S);
                    get(class, t, code);
                    code.extend([W::I64ExtendI32S, W::I64Add, W::F32ConvertI64S]);
                } else {
                    get(class, t, code);
                    code.extend([W::F32ConvertI32S, W::F32Add]);
                }
            }
            code.push(W::Call(linker.import(Import::GraphicsGlyphs)));
        }
        _ => unreachable!(),
    }
    code.extend([W::LocalTee(mask), W::RefIsNull, W::If(BlockType::Empty)]);
    throw(Builtin::OutOfMemoryError, linker, code);
    code.push(W::End);
    if blit {
        code.extend([W::I32Const(255), W::LocalSet(alpha)]);
    } else {
        if matches!(method, Method::Fill(true)) {
            get(class, BACKGROUND, code);
            code.extend([
                W::LocalTee(face),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
            get(class, FOREGROUND, code);
            code.extend([W::Else, W::LocalGet(face), W::End]);
        } else {
            get(class, FOREGROUND, code);
        }
        code.extend([W::Call(color), W::LocalSet(rgb)]);
    }
    let patterned = !blit && !matches!(method, Method::Fill(true));
    let paint = patterned
        .then(|| pattern::Pattern::begin(class, method, target, linker, code))
        .transpose()?;
    code.extend([
        W::Loop(BlockType::Empty),
        W::LocalGet(mask),
        W::RefAsNonNull,
        W::LocalGet(start),
        W::Call(linker.import(if blit {
            Import::GraphicsImageSpan
        } else {
            Import::GraphicsSpan
        })),
        W::LocalSet(start),
        W::LocalSet(if blit { rgb } else { alpha }),
        W::LocalSet(len),
        W::LocalSet(y),
        W::LocalSet(x),
        W::LocalGet(len),
        W::If(BlockType::Empty),
    ]);
    if let Some(paint) = &paint {
        paint.begin_span(x, y, len, rgb, linker, code)?;
    }
    code.extend([
        W::LocalGet(target),
        W::LocalGet(x),
        W::LocalGet(y),
        W::LocalGet(len),
        W::I32Const(1),
    ]);
    let clear = matches!(method, Method::Fill(true));
    if !clear {
        get(class, MODE, code);
        code.extend([W::If(BlockType::Result(ValType::I32)), W::LocalGet(rgb), W::Else]);
    }
    code.extend([
        W::LocalGet(rgb),
        W::I32Const(0xffffff),
        W::I32And,
        W::LocalGet(rgb),
        W::I32Const(24),
        W::I32ShrU,
        W::LocalGet(alpha),
        W::I32Mul,
        W::I32Const(127),
        W::I32Add,
        W::I32Const(255),
        W::I32DivU,
        W::I32Const(24),
        W::I32Shl,
        W::I32Or,
    ]);
    if clear {
        code.push(W::I32Const(1));
    } else {
        code.push(W::End);
        composite::span_mode(class, Some(alpha), blit, code);
    }
    get(class, CLIP, code);
    code.push(W::Call(draw));
    if let Some(paint) = &paint {
        paint.end_span(x, code);
    }
    code.extend([W::Br(1), W::End, W::End]);
    if let Some(paint) = paint {
        paint.dispose(linker, code)?;
    }
    if blit {
        code.extend([W::LocalGet(streaming), W::I32Eqz]);
    }
    let mut locals = vec![PAYLOAD, PAYLOAD, ValType::Ref(RefType::EXTERNREF)];
    locals.extend([ValType::I32; 6]);
    if blit {
        locals.push(ValType::I32);
    }
    if patterned {
        locals.extend(pattern::Pattern::LOCALS);
    }
    Ok(locals)
}

// Java2D's unscaled loops observe writes to the same backing array. For
// packed ARGB the source is read per pixel. Opaque copies read a row at a
// time, whereas byte ABGR uses a separate conversion buffer.
fn shared_blit<R: Read + Seek>(
    class: u32,
    image: u32,
    target: u32,
    scaled: bool,
    draw: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let row = target + 1;
    let [kind, live, x, y, width, height] = [3, 4, 5, 6, 7, 8].map(|i| target + i);
    let src = Builtin::Desktop(BufferedImage);
    let ints = linker.classes.load("[I")?;
    let pixel = virtual_call(src, "getRGB", "(II)I", linker)?;
    let read = virtual_call(src, "getRGB", "(IIII[III)[I", linker)?;
    field(image, 3, 1, code);
    field(image, 3, target, code);
    code.push(W::RefEq);
    if scaled {
        for (i, local) in [(0, 4), (1, 5)] {
            field(image, i, 1, code);
            code.extend([W::LocalGet(local), W::I32Eq, W::I32And]);
        }
    }
    field(image, 2, 1, code);
    code.extend([
        W::LocalTee(kind),
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(5),
        W::I32LtU,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(kind),
        W::I32Const(2),
        W::I32Sub,
        W::I32Const(2),
        W::I32LtU,
        W::LocalSet(live),
    ]);
    field(image, 0, 1, code);
    code.push(W::LocalSet(width));
    field(image, 1, 1, code);
    code.extend([
        W::LocalSet(height),
        W::Loop(BlockType::Empty),
        W::LocalGet(live),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::I32Const(0),
        W::LocalGet(y),
        W::LocalGet(width),
        W::I32Const(1),
        W::LocalGet(row),
        W::I32Const(0),
        W::LocalGet(width),
        W::Call(read),
        W::LocalSet(row),
        W::End,
        W::I32Const(0),
        W::LocalSet(x),
        W::Loop(BlockType::Empty),
        W::LocalGet(target),
    ]);
    for (axis, offset, translation) in [(2, x, TRANSLATE_X), (3, y, TRANSLATE_Y)] {
        get(class, translation, code);
        code.extend([W::LocalGet(axis), W::I32Add, W::LocalGet(offset), W::I32Add]);
    }
    code.extend([
        W::I32Const(1),
        W::I32Const(1),
        W::LocalGet(live),
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(1),
        W::LocalGet(x),
        W::LocalGet(y),
        W::Call(pixel),
        W::Else,
        W::LocalGet(row),
        cast(ints),
        W::LocalGet(x),
        W::ArrayGet(ints),
        W::End,
    ]);
    composite::span_mode(class, None, true, code);
    get(class, CLIP, code);
    code.push(W::Call(draw));
    for (offset, limit) in [(x, width), (y, height)] {
        code.extend([
            W::LocalGet(offset),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(offset),
            W::LocalGet(limit),
            W::I32LtS,
            W::BrIf(0),
            W::End,
        ]);
    }
    code.extend([W::I32Const(1), W::Return, W::End]);
    Ok(())
}
