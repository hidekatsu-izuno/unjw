//! Dispatch repaint overloads through the five-argument virtual method.
//! Lightweight children also keep a separate dirty region for their HTML layer.
use super::*;
use W::*;
use canvas::{CLIP, DIRTY, DUE, now};

const E: BlockType = BlockType::Empty;
const REPAINT: &str = "(JIIII)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Full(bool),
    Region,
    Schedule,
    ImageUpdate,
}

fn full<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend([I32Const(0), I32Const(0)]);
    for axis in [WIDTH, HEIGHT] {
        geometry::value(0, axis, l, c);
    }
    c.push(Call(virtual_call(COMPONENT, "repaint", REPAINT, l)?));
    Ok(())
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let class = l.classes.load_builtin(COMPONENT);
        match self {
            Self::Full(timed) => {
                c.extend([LocalGet(0), if timed { LocalGet(1) } else { I64Const(0) }]);
                full(l, c)?;
            }
            Self::Region => {
                c.extend([
                    LocalGet(0),
                    I64Const(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    Call(virtual_call(COMPONENT, "repaint", REPAINT, l)?),
                ]);
            }
            Self::ImageUpdate => {
                const SOME: i32 = 8;
                const FRAME: i32 = 16;
                const ALL: i32 = 32;
                const ABORT: i32 = 128;
                c.extend([
                    LocalGet(2),
                    I32Const(FRAME | ALL),
                    I32And,
                    If(E),
                    LocalGet(0),
                    I64Const(0),
                ]);
                full(l, c)?;
                c.extend([Else, LocalGet(2), I32Const(SOME), I32And, If(E)]);
                // One guest-wide word. Zero is uninitialized, one disables
                // incremental updates, and !delay encodes every nonnegative
                // Java int, including immediate repaint and Integer.MAX_VALUE.
                let rate = l.builtin_global("java/awt/Component/incrementalRepaint", Value::Int);
                let property = static_call(
                    class,
                    Builtin::System,
                    "getProperty",
                    "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                    l,
                )?;
                c.extend([
                    GlobalGet(rate),
                    I32Eqz,
                    If(E),
                    literal("awt.image.incrementaldraw", l),
                    literal("true", l),
                    Call(property),
                    literal("true", l),
                    Call(virtual_call(
                        Builtin::String,
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    If(BlockType::Result(ValType::I32)),
                    literal("awt.image.redrawrate", l),
                    literal("100", l),
                    Call(property),
                    Call(static_call(
                        class,
                        Builtin::Wrapper(Primitive::Int),
                        "parseInt",
                        "(Ljava/lang/String;)I",
                        l,
                    )?),
                    // The x coordinate is unused for a full repaint.
                    LocalTee(3),
                    I32Const(0),
                    LocalGet(3),
                    I32Const(0),
                    I32GeS,
                    Select,
                    I32Const(-1),
                    I32Xor,
                    Else,
                    I32Const(1),
                    End,
                    GlobalSet(rate),
                    End,
                    GlobalGet(rate),
                    I32Const(0),
                    I32LtS,
                    If(E),
                    LocalGet(0),
                    GlobalGet(rate),
                    I32Const(-1),
                    I32Xor,
                    I64ExtendI32S,
                ]);
                full(l, c)?;
                c.extend([
                    End,
                    End,
                    End,
                    LocalGet(2),
                    I32Const(ALL | ABORT),
                    I32And,
                    I32Eqz,
                ]);
            }
            Self::Schedule => {
                for dim in [4, 5] {
                    c.extend([LocalGet(dim), I32Const(0), I32LeS, If(E), Return, End]);
                }
                // Clip negative origins before forwarding to the parent. Keep
                // the original delay until the parent has observed it.
                field(class, PARENT, 0, c);
                c.extend([
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    Call(virtual_call(COMPONENT, "isLightweight", "()Z", l)?),
                    If(E),
                ]);
                for (pos, dim, axis) in [(2, 4, WIDTH), (3, 5, HEIGHT)] {
                    c.extend([
                        LocalGet(pos),
                        I32Const(0),
                        I32LtS,
                        If(E),
                        LocalGet(dim),
                        LocalGet(pos),
                        I32Add,
                        LocalSet(dim),
                        I32Const(0),
                        LocalSet(pos),
                        End,
                        LocalGet(dim),
                    ]);
                    geometry::value(0, axis, l, c);
                    c.extend([I32GtS, If(E)]);
                    geometry::value(0, axis, l, c);
                    c.extend([
                        LocalSet(dim),
                        End,
                        LocalGet(dim),
                        I32Const(0),
                        I32LeS,
                        If(E),
                        Return,
                        End,
                    ]);
                }
                field(class, PARENT, 0, c);
                c.push(LocalGet(1));
                for (pos, axis) in [(2, X), (3, Y)] {
                    geometry::value(0, axis, l, c);
                    c.extend([LocalGet(pos), I32Add]);
                }
                c.extend([
                    LocalGet(4),
                    LocalGet(5),
                    Call(virtual_call(COMPONENT, "repaint", REPAINT, l)?),
                    End,
                    End,
                ]);
                schedule(class, l, c);
            }
        }
        Ok(())
    }
}

fn schedule<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    // Local 1 is the long delay. Reserve i64::MAX for an idle display.
    c.extend([
        LocalGet(1),
        I64Const(0),
        I64GtS,
        If(BlockType::Result(ValType::I64)),
    ]);
    now(l, c);
    c.extend([
        LocalGet(1),
        I64Add,
        LocalTee(1),
        I64Const(i64::MAX - 1),
        I64GtU,
        If(BlockType::Result(ValType::I64)),
        I64Const(i64::MAX - 1),
        Else,
        LocalGet(1),
        End,
        Else,
        I64Const(0),
        End,
        LocalSet(1),
    ]);
    field(class, DIRTY, 0, c);
    c.extend([I32Eqz, LocalGet(1)]);
    field(class, DUE, 0, c);
    c.extend([I64LtS, I32Or, If(BlockType::Empty)]);
    put(class, 0, DUE, LocalGet(1), c);
    c.push(End);

    // Multiple dirty regions share a full repaint at the earliest deadline.
    field(class, DIRTY, 0, c);
    c.extend([I32Eqz, If(E)]);
    for i in 0..4 {
        put(class, 0, CLIP + i, LocalGet(2 + i), c);
    }
    put(class, 0, DIRTY, I32Const(2), c);
    c.push(Else);
    put(class, 0, DIRTY, I32Const(1), c);
    c.push(End);
}
