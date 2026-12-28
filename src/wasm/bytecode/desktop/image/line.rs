//! Integer line rasterization with bounded iteration for off-screen endpoints.

use super::*;

mod stroke;

pub(super) const DRAW: &str = "paintLine";
pub(super) const ARGS: &str = "(Ljava/awt/image/BufferedImage;IIIIILjava/awt/Rectangle;)V";

const X: u32 = 1;
const Y: u32 = 2;
const END_X: u32 = 3;
const END_Y: u32 = 4;
const COLOR: u32 = 5;
const CLIP: u32 = 6;
const DX: u32 = 7;
const DY: u32 = 8;
const STEP_X: u32 = 9;
const STEP_Y: u32 = 10;
const MAJOR: u32 = 11;
const MINOR: u32 = 12;
const ORIGIN: u32 = 13;
const LIMIT: u32 = 14;
const FIRST: u32 = 15;
const LAST: u32 = 16;
const POSITION: u32 = 17;
const SECONDARY: u32 = 18;
const HORIZONTAL: u32 = 19;

pub(super) fn emit<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let image = linker.classes.load_builtin(Builtin::Desktop(BufferedImage));
    let pixel = static_call(
        caller,
        GRAPHICS_OPERATIONS,
        DRAW_RECTANGLE,
        RECTANGLE_ARGS,
        linker,
    )?;
    code.extend([
        W::LocalGet(COLOR),
        W::I32Const(24),
        W::I32ShrU,
        W::LocalTee(stroke::TRANSLUCENT),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::LocalGet(stroke::TRANSLUCENT),
        W::I32Const(255),
        W::I32LtU,
        W::LocalSet(stroke::TRANSLUCENT),
    ]);
    for (start, end, length, step) in [(X, END_X, DX, STEP_X), (Y, END_Y, DY, STEP_Y)] {
        code.extend([
            W::LocalGet(end),
            W::I64ExtendI32S,
            W::LocalGet(start),
            W::I64ExtendI32S,
            W::I64Sub,
            W::LocalSet(length),
            W::I64Const(1),
            W::I64Const(-1),
            W::LocalGet(length),
            W::I64Const(0),
            W::I64GeS,
            W::Select,
            W::LocalTee(step),
            W::LocalGet(length),
            W::I64Mul,
            W::LocalSet(length),
        ]);
    }
    code.extend([
        W::LocalGet(DX),
        W::LocalGet(DY),
        W::I64GeU,
        W::LocalSet(HORIZONTAL),
    ]);
    axis(DX, DY, MAJOR, code);
    axis(DY, DX, MINOR, code);
    code.extend([
        W::LocalGet(X),
        W::LocalGet(Y),
        W::LocalGet(HORIZONTAL),
        W::Select,
        W::I64ExtendI32S,
        W::LocalSet(ORIGIN),
    ]);
    read(image, WIDTH, code);
    read(image, HEIGHT, code);
    code.extend([
        W::LocalGet(HORIZONTAL),
        W::Select,
        W::I32Const(1),
        W::I32Sub,
        W::I64ExtendI32S,
        W::LocalSet(LIMIT),
    ]);
    span(code);
    code.extend([
        W::LocalGet(FIRST),
        W::LocalGet(LAST),
        W::I64GtS,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::LocalGet(MINOR),
        W::I64Eqz,
        W::If(BlockType::Empty),
    ]);
    straight(pixel, code);
    code.extend([W::Return, W::End]);
    // A 45-degree line has one exact pixel per step. Quarter-pixel
    // coverage would add a second row for negative slopes (JDK-8267596).
    code.extend([
        W::LocalGet(stroke::TRANSLUCENT),
        W::LocalGet(DX),
        W::LocalGet(DY),
        W::I64Ne,
        W::I32And,
        W::LocalTee(stroke::TRANSLUCENT),
        W::If(BlockType::Empty),
    ]);
    stroke::metric(code);
    code.push(W::End);
    draw(pixel, code);
    let mut locals = vec![ValType::I64; (HORIZONTAL - DX) as usize];
    locals.push(ValType::I32);
    locals.extend_from_slice(stroke::LOCALS);
    Ok(locals)
}

fn straight(pixel: u32, code: &mut Vec<W<'static>>) {
    axis(STEP_X, STEP_Y, POSITION, code);
    code.extend([
        W::LocalGet(ORIGIN),
        W::LocalGet(FIRST),
        W::LocalGet(LAST),
        W::LocalGet(POSITION),
        W::I64Const(0),
        W::I64GeS,
        W::Select,
        W::LocalGet(POSITION),
        W::I64Mul,
        W::I64Add,
        W::LocalSet(POSITION),
        W::LocalGet(LAST),
        W::LocalGet(FIRST),
        W::I64Sub,
        W::I64Const(1),
        W::I64Add,
        W::LocalSet(SECONDARY),
        W::LocalGet(0),
        W::LocalGet(POSITION),
        W::I32WrapI64,
        W::LocalGet(X),
        W::LocalGet(HORIZONTAL),
        W::Select,
        W::LocalGet(Y),
        W::LocalGet(POSITION),
        W::I32WrapI64,
        W::LocalGet(HORIZONTAL),
        W::Select,
        W::LocalGet(SECONDARY),
        W::I32WrapI64,
        W::I32Const(1),
        W::LocalGet(HORIZONTAL),
        W::Select,
        W::I32Const(1),
        W::LocalGet(SECONDARY),
        W::I32WrapI64,
        W::LocalGet(HORIZONTAL),
        W::Select,
        W::LocalGet(COLOR),
        W::I32Const(0),
        W::LocalGet(CLIP),
        W::Call(pixel),
    ]);
}

fn axis(x: u32, y: u32, result: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(x),
        W::LocalGet(y),
        W::LocalGet(HORIZONTAL),
        W::Select,
        W::LocalSet(result),
    ]);
}

fn span(code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(STEP_X),
        W::LocalGet(STEP_Y),
        W::LocalGet(HORIZONTAL),
        W::Select,
        W::I64Const(0),
        W::I64GtS,
        W::If(BlockType::Empty),
        W::I64Const(0),
        W::LocalGet(ORIGIN),
        W::I64Sub,
        W::LocalSet(FIRST),
        W::LocalGet(LIMIT),
        W::LocalGet(ORIGIN),
        W::I64Sub,
        W::LocalSet(LAST),
        W::Else,
        W::LocalGet(ORIGIN),
        W::LocalGet(LIMIT),
        W::I64Sub,
        W::LocalSet(FIRST),
        W::LocalGet(ORIGIN),
        W::LocalSet(LAST),
        W::End,
    ]);
    code.extend([
        W::LocalGet(FIRST),
        W::I64Const(0),
        W::LocalGet(FIRST),
        W::I64Const(0),
        W::I64GeS,
        W::Select,
        W::LocalSet(FIRST),
        W::LocalGet(LAST),
        W::LocalGet(MAJOR),
        W::LocalGet(LAST),
        W::LocalGet(MAJOR),
        W::I64LeS,
        W::Select,
        W::LocalSet(LAST),
    ]);
}

fn draw(pixel: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(FIRST),
        W::LocalSet(POSITION),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(POSITION),
        W::LocalGet(LAST),
        W::I64GtU,
        W::BrIf(1),
        W::LocalGet(POSITION),
        W::LocalGet(MINOR),
        W::I64Mul,
        W::LocalGet(MAJOR),
        W::I64Const(1),
        W::I64ShrU,
        W::I64Add,
        W::LocalGet(MAJOR),
        W::I64DivU,
        W::LocalSet(SECONDARY),
    ]);
    for (left, right, step, start, coordinate) in [
        (POSITION, SECONDARY, STEP_X, X, stroke::PIXEL_X),
        (SECONDARY, POSITION, STEP_Y, Y, stroke::PIXEL_Y),
    ] {
        code.extend([
            W::LocalGet(left),
            W::LocalGet(right),
            W::LocalGet(HORIZONTAL),
            W::Select,
            W::LocalGet(step),
            W::I64Mul,
            W::LocalGet(start),
            W::I64ExtendI32S,
            W::I64Add,
            W::LocalSet(coordinate),
        ]);
    }
    code.extend([W::LocalGet(stroke::TRANSLUCENT), W::If(BlockType::Empty)]);
    stroke::draw(pixel, code);
    code.extend([
        W::Else,
        W::LocalGet(0),
        W::LocalGet(stroke::PIXEL_X),
        W::I32WrapI64,
        W::LocalGet(stroke::PIXEL_Y),
        W::I32WrapI64,
    ]);
    paint_pixel(pixel, code);
    code.extend([
        W::End,
        W::LocalGet(POSITION),
        W::I64Const(1),
        W::I64Add,
        W::LocalSet(POSITION),
        W::Br(0),
        W::End,
        W::End,
    ]);
}

fn paint_pixel(pixel: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Const(1),
        W::I32Const(1),
        W::LocalGet(COLOR),
        W::I32Const(0),
        W::LocalGet(CLIP),
        W::Call(pixel),
    ]);
}
