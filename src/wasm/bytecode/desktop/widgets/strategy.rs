//! Software blitting for active rendering. Index zero is the displayed
//! surface. The application draws into the last surface in the chain.
use super::*;
use crate::wasm::bytecode::documents::throw;
use W::*;
const IM: Builtin = Builtin::Desktop(BufferedImage);
const BC: Builtin = Builtin::Desktop(BufferCapabilities);
const IC: Builtin = Builtin::Desktop(ImageCapabilities);
const SOFTWARE: Builtin = Builtin::Desktop(SoftwareStrategy);
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const OWNER: u32 = 0;
pub(super) const CAPS: u32 = 1;
const COUNT: u32 = 2;
const BUFFERS: u32 = 3;
const WIDE: u32 = 4;
const HIGH: u32 = 5;
pub(super) const RESTORED: u32 = 6;
pub(in crate::wasm::bytecode::desktop) const FIELDS: &[ValType] =
    &[PAYLOAD, PAYLOAD, I, PAYLOAD, I, I, I];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Create(bool),
    Draw,
    Show,
    Lost,
    Dispose,
}

fn dirty(component: u32, owner: u32, c: &mut Vec<W<'static>>) {
    put(component, owner, canvas::DIRTY, I32Const(1), c);
    put(component, owner, canvas::DUE, I64Const(0), c);
}

fn reject<R: Read + Seek>(
    exception: Builtin,
    message: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    c.push(If(E));
    exceptions::throw_new_with_message(l.exception(exception), literal(message, l), c);
    c.push(End);
}

impl Op {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let comp = l.classes.load_builtin(COMPONENT);
        let ints = l.classes.load("[I")?;
        let images = l.classes.load("[[I")?;
        let get = |slot, c: &mut Vec<W<'static>>| field(class, slot, 0, c);
        if let Self::Create(explicit) = self {
            c.extend([LocalGet(1), I32Const(1), I32LtS]);
            reject(
                Builtin::IllegalArgumentException,
                "Number of buffers must be at least 1",
                l,
                c,
            );
            if explicit {
                c.extend([LocalGet(2), RefIsNull]);
                reject(
                    Builtin::IllegalArgumentException,
                    "No capabilities specified",
                    l,
                    c,
                );
            }
            field(comp, STRATEGY, 0, c);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            field(comp, STRATEGY, 0, c);
            c.extend([
                Call(virtual_call(
                    Builtin::Desktop(BufferStrategy),
                    "dispose",
                    "()V",
                    l,
                )?),
                End,
                LocalGet(1),
                I32Const(1),
                I32GtS,
                If(E),
                Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
                LocalGet(0),
                Call(virtual_call(COMPONENT, "isDisplayable", "()Z", l)?),
                I32Eqz,
                I32Or,
            ]);
            reject(
                Builtin::IllegalStateException,
                "Component must have a valid peer",
                l,
                c,
            );
            if explicit {
                c.extend([
                    LocalGet(2),
                    Call(virtual_call(BC, "isPageFlipping", "()Z", l)?),
                ]);
                reject(
                    Builtin::Desktop(AwtException),
                    "Page flipping is not available",
                    l,
                    c,
                );
                for name in ["getFrontBufferCapabilities", "getBackBufferCapabilities"] {
                    c.extend([
                        LocalGet(2),
                        Call(virtual_call(BC, name, "()Ljava/awt/ImageCapabilities;", l)?),
                        Call(virtual_call(IC, "isAccelerated", "()Z", l)?),
                    ]);
                    reject(
                        Builtin::Desktop(AwtException),
                        "Accelerated buffers are not available",
                        l,
                        c,
                    );
                }
            }
            c.push(End);
            if !explicit {
                let image_caps = l.builtin_instance(IC);
                for _ in 0..2 {
                    c.extend([LocalGet(1), I32Const(1), I32Eq, StructNew(image_caps)]);
                }
                c.extend([NIL, StructNew(l.builtin_instance(BC)), LocalSet(2)]);
            }
            c.extend([
                LocalGet(0),
                cast(comp),
                LocalGet(0),
                LocalGet(2),
                LocalGet(1),
                NIL,
                I32Const(0),
                I32Const(0),
                I32Const(0),
                StructNew(l.builtin_instance(SOFTWARE)),
                store(comp, STRATEGY),
            ]);
            dirty(comp, 0, c);
            return Ok(if explicit { vec![] } else { vec![PAYLOAD] });
        }
        get(OWNER, c);
        c.push(LocalSet(1));
        match self {
            Self::Create(_) => unreachable!(),
            Self::Draw => {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(E),
                    NIL,
                    Return,
                    End,
                    LocalGet(1),
                    Call(virtual_call(COMPONENT, "isDisplayable", "()Z", l)?),
                    I32Eqz,
                    If(E),
                    NIL,
                    Return,
                    End,
                ]);
                for (slot, local) in [(WIDTH, 2), (HEIGHT, 3)] {
                    geometry::value(1, slot, l, c);
                    c.extend([
                        LocalTee(local),
                        I32Const(1),
                        I32LtS,
                        If(E),
                        I32Const(1),
                        LocalSet(local),
                        End,
                        LocalGet(local),
                        I32Const(4096),
                        I32GtS,
                        If(E),
                        I32Const(4096),
                        LocalSet(local),
                        End,
                    ]);
                }
                put(class, 0, RESTORED, I32Const(0), c);
                get(WIDE, c);
                c.extend([LocalGet(2), I32Ne]);
                get(HIGH, c);
                c.extend([LocalGet(3), I32Ne, I32Or, If(E)]);
                // Match the raster memory ceiling, including the visible surface.
                get(COUNT, c);
                c.extend([
                    I32Const(64 * 1024 * 1024),
                    LocalGet(2),
                    LocalGet(3),
                    I32Mul,
                    I32DivU,
                    I32GtU,
                ]);
                get(COUNT, c);
                c.extend([I32Const(65536), I32GtU, I32Or, If(E)]);
                throw(Builtin::OutOfMemoryError, l, c);
                c.push(End);
                get(COUNT, c);
                c.extend([
                    ArrayNewDefault(images),
                    LocalSet(4),
                    I32Const(0),
                    LocalSet(5),
                    Loop(E),
                    LocalGet(4),
                    cast(images),
                    LocalGet(5),
                    LocalGet(2),
                    LocalGet(3),
                    I32Mul,
                    ArrayNewDefault(ints),
                    ArraySet(images),
                    LocalGet(5),
                    I32Const(1),
                    I32Add,
                    LocalTee(5),
                ]);
                get(COUNT, c);
                c.extend([I32LtU, BrIf(0), End, LocalGet(0), cast(class)]);
                get(BUFFERS, c);
                c.extend([RefIsNull, I32Eqz]);
                get(COUNT, c);
                c.extend([I32Const(1), I32GtS, I32And, store(class, RESTORED)]);
                for (slot, local) in [(WIDE, 2), (HIGH, 3), (BUFFERS, 4)] {
                    put(class, 0, slot, LocalGet(local), c);
                }
                c.push(End);
                get(COUNT, c);
                c.extend([I32Const(1), I32Eq, If(E)]);
                dirty(comp, 1, c);
                c.push(End);
                get(BUFFERS, c);
                c.push(cast(images));
                get(COUNT, c);
                c.extend([I32Const(1), I32Sub, ArrayGet(images), LocalSet(6)]);
                let image = l.builtin_instance(IM);
                super::super::image::canvas_surface(l, image, 4, 2, 3, 6, c);
                c.push(Call(virtual_call(
                    IM,
                    "createGraphics",
                    "()Ljava/awt/Graphics2D;",
                    l,
                )?));
                return Ok(vec![PAYLOAD, I, I, PAYLOAD, I, PAYLOAD]);
            }
            Self::Show => {
                get(BUFFERS, c);
                c.extend([
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                    I32Const(1),
                    LocalSet(3),
                    Block(E),
                    Loop(E),
                    LocalGet(3),
                ]);
                get(COUNT, c);
                c.extend([
                    I32GeU,
                    BrIf(1),
                    LocalGet(2),
                    cast(images),
                    LocalGet(3),
                    I32Const(1),
                    I32Sub,
                    ArrayGet(images),
                    cast(ints),
                    I32Const(0),
                    LocalGet(2),
                    cast(images),
                    LocalGet(3),
                    ArrayGet(images),
                    cast(ints),
                    I32Const(0),
                ]);
                get(WIDE, c);
                get(HIGH, c);
                c.extend([
                    I32Mul,
                    ArrayCopy {
                        array_type_index_dst: ints,
                        array_type_index_src: ints,
                    },
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
                dirty(comp, 1, c);
                return Ok(vec![PAYLOAD, PAYLOAD, I]);
            }
            Self::Lost => c.extend([LocalGet(1), RefIsNull]),
            Self::Dispose => {
                // SingleBufferStrategy inherits BufferStrategy's no-op dispose.
                get(COUNT, c);
                c.extend([
                    I32Const(1),
                    I32Eq,
                    LocalGet(1),
                    RefIsNull,
                    I32Or,
                    If(E),
                    Return,
                    End,
                ]);
                field(comp, STRATEGY, 1, c);
                c.extend([LocalGet(0), RefEq, If(E)]);
                put(comp, 1, STRATEGY, NIL, c);
                dirty(comp, 1, c);
                c.push(End);
                put(class, 0, BUFFERS, NIL, c);
                put(class, 0, OWNER, NIL, c);
            }
        }
        Ok(vec![PAYLOAD])
    }
}

// The display owns its snapshot for dirty-region comparisons. Never alias
// the strategy's mutable front buffer into the previous-frame cache.
pub(super) fn present<R: Read + Seek>(
    node: u32,
    pixels: u32,
    width: u32,
    height: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let comp = l.classes.load_builtin(COMPONENT);
    let ty = l.classes.load_builtin(SOFTWARE);
    let images = l.classes.load("[[I")?;
    let ints = l.classes.load("[I")?;
    let read = |slot, c: &mut Vec<W<'static>>| {
        field(comp, STRATEGY, node, c);
        c.extend([
            cast(ty),
            StructGet {
                struct_type_index: ty,
                field_index: slot,
            },
        ]);
    };
    field(comp, STRATEGY, node, c);
    c.extend([RefIsNull, If(BlockType::Result(I)), I32Const(0), Else]);
    read(BUFFERS, c);
    c.extend([RefIsNull, I32Eqz]);
    for (slot, local) in [(WIDE, width), (HIGH, height)] {
        read(slot, c);
        c.extend([LocalGet(local), I32Eq, I32And]);
    }
    c.extend([If(E), LocalGet(pixels), cast(ints), I32Const(0)]);
    read(BUFFERS, c);
    c.extend([
        cast(images),
        I32Const(0),
        ArrayGet(images),
        cast(ints),
        I32Const(0),
        LocalGet(width),
        LocalGet(height),
        I32Mul,
        ArrayCopy {
            array_type_index_dst: ints,
            array_type_index_src: ints,
        },
        End,
        I32Const(1),
        End,
    ]);
    Ok(())
}
