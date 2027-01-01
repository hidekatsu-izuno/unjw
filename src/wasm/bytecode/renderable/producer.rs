use super::super::concat;
use super::*;
const RASTER: Builtin = Builtin::Desktop(Desktop::Raster);
const MODEL: Builtin = Builtin::Desktop(Desktop::ColorModel);
const MODEL_RESULT: &str = "()Ljava/awt/image/ColorModel;";
const CLIENT: Builtin = B(Consumer);

pub(super) fn emit<Rd: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<Rd>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let Method(_, name, desc) = m;
    match name {
        "<init>" => {
            assign(class, 0, 1, c);
            assign(class, 1, 2, c);
            vector(class, 3, l, c)?;
            assign(class, 2, 3, c);
            return Ok(vec![R]);
        }
        "setRenderContext" => assign(class, 1, 1, c),
        "isConsumer" | "addConsumer" | "removeConsumer" => {
            field(class, 2, 0, c);
            let op = if name == "removeConsumer" {
                "removeElement"
            } else {
                "contains"
            };
            c.extend([W::LocalGet(1), call(V, op, "(Ljava/lang/Object;)Z", l)?]);
            if name == "removeConsumer" {
                c.push(W::Drop)
            }
            if name == "addConsumer" {
                c.extend([W::I32Eqz, W::If(EMPTY)]);
                field(class, 2, 0, c);
                c.extend([W::LocalGet(1), call(V, "addElement", ADD, l)?, W::End])
            }
        }
        "startProduction" => {
            // The overload with inheritThreadLocals was introduced in Java 9.
            let explicit_inheritance = l.classes.target_release() >= 9;
            let (thread, init) = collections::constructor(
                class,
                Builtin::Thread,
                if explicit_inheritance {
                    "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;Ljava/lang/String;JZ)V"
                } else {
                    "(Ljava/lang/ThreadGroup;Ljava/lang/Runnable;Ljava/lang/String;J)V"
                },
                l,
            )?;
            c.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                call(B(Producer), "addConsumer", desc, l)?,
                W::StructNewDefault(thread),
                W::LocalTee(2),
                NIL,
                W::LocalGet(0),
                W::Call(concat::word("RenderableImageProducer Thread", l)),
                W::I64Const(0),
            ]);
            if explicit_inheritance {
                c.push(W::I32Const(0));
            }
            c.extend([
                W::Call(init),
                W::LocalGet(2),
                call(Builtin::Thread, "start", "()V", l)?,
            ]);
            return Ok(vec![R]);
        }
        "requestTopDownLeftRightResend" => {}
        "run" => return run(class, l, c),
        _ => unreachable!(),
    }
    Ok(vec![])
}

const RENDER: u32 = 1;
const COLOR: u32 = 2;
const DATA: u32 = 3;
const WIDTH: u32 = 4;
const HEIGHT: u32 = 5;
const INDEX: u32 = 6;
const SINK: u32 = 7;
const ROW: u32 = 8;
const X: u32 = 9;
const Y: u32 = 10;
const PIXEL: u32 = 11;

enum Update {
    Start,
    Pixels,
    Complete,
}
fn notify<Rd: Read + Seek>(
    stage: Update,
    class: u32,
    l: &mut Linker<Rd>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        W::I32Const(0),
        W::LocalSet(INDEX),
        W::Block(EMPTY),
        W::Loop(EMPTY),
        W::LocalGet(INDEX),
    ]);
    field(class, 2, 0, c);
    c.extend([call(V, "size", "()I", l)?, W::I32GeU, W::BrIf(1)]);
    field(class, 2, 0, c);
    c.extend([
        W::LocalGet(INDEX),
        call(V, "elementAt", ELEMENT, l)?,
        W::LocalTee(SINK),
    ]);
    match stage {
        Update::Start => c.extend([
            W::LocalGet(WIDTH),
            W::LocalGet(HEIGHT),
            call(CLIENT, "setDimensions", "(II)V", l)?,
            W::LocalGet(SINK),
            W::I32Const(30),
            call(CLIENT, "setHints", "(I)V", l)?,
        ]),
        Update::Pixels => c.extend([
            W::I32Const(0),
            W::LocalGet(Y),
            W::LocalGet(WIDTH),
            W::I32Const(1),
            W::LocalGet(COLOR),
            W::LocalGet(ROW),
            W::I32Const(0),
            W::LocalGet(WIDTH),
            call(
                CLIENT,
                "setPixels",
                "(IIIILjava/awt/image/ColorModel;[III)V",
                l,
            )?,
        ]),
        Update::Complete => c.extend([W::I32Const(3), call(CLIENT, "imageComplete", "(I)V", l)?]),
    }
    next(INDEX, c);
    Ok(())
}

fn run<Rd: Read + Seek>(class: u32, l: &mut Linker<Rd>, c: &mut Code) -> Result<Vec<ValType>> {
    field(class, 1, 0, c);
    c.extend([W::RefIsNull, W::If(BlockType::Result(R))]);
    field(class, 0, 0, c);
    c.extend([
        call(B(Image), "createDefaultRendering", DEFAULT, l)?,
        W::Else,
    ]);
    field(class, 0, 0, c);
    field(class, 1, 0, c);
    c.extend([
        call(B(Image), "createRendering", DRAW, l)?,
        W::End,
        W::LocalTee(RENDER),
        call(RENDERED, "getColorModel", MODEL_RESULT, l)?,
        W::LocalTee(COLOR),
        W::RefIsNull,
        W::If(EMPTY),
        W::Call(static_call(class, MODEL, "getRGBdefault", MODEL_RESULT, l)?),
        W::LocalSet(COLOR),
        W::End,
        W::LocalGet(RENDER),
        call(RENDERED, "getData", "()Ljava/awt/image/Raster;", l)?,
        W::LocalSet(DATA),
    ]);
    for (slot, name) in [(WIDTH, "getWidth"), (HEIGHT, "getHeight")] {
        c.extend([
            W::LocalGet(DATA),
            call(RASTER, name, "()I", l)?,
            W::LocalSet(slot),
        ])
    }
    notify(Update::Start, class, l, c)?;
    let ints = l.classes.load("[I")?;
    c.extend([
        W::LocalGet(WIDTH),
        W::ArrayNewDefault(ints),
        W::LocalSet(ROW),
        W::Block(EMPTY),
        W::Loop(EMPTY),
        W::LocalGet(Y),
        W::LocalGet(HEIGHT),
        W::I32GeU,
        W::BrIf(1),
        W::I32Const(0),
        W::LocalSet(X),
        W::Block(EMPTY),
        W::Loop(EMPTY),
        W::LocalGet(X),
        W::LocalGet(WIDTH),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(DATA),
    ]);
    for (slot, name) in [(X, "getMinX"), (Y, "getMinY")] {
        c.extend([
            W::LocalGet(slot),
            W::LocalGet(DATA),
            call(RASTER, name, "()I", l)?,
            W::I32Add,
        ])
    }
    c.extend([
        W::LocalGet(PIXEL),
        call(RASTER, "getPixel", "(II[I)[I", l)?,
        W::LocalSet(PIXEL),
        W::LocalGet(ROW),
        cast(ints),
        W::LocalGet(X),
        W::LocalGet(COLOR),
        W::LocalGet(PIXEL),
        W::I32Const(0),
        call(MODEL, "getDataElement", "([II)I", l)?,
        W::ArraySet(ints),
    ]);
    next(X, c);
    notify(Update::Pixels, class, l, c)?;
    next(Y, c);
    notify(Update::Complete, class, l, c)?;
    Ok(vec![R, R, R, I, I, I, R, R, I, I, R])
}
