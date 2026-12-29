//! Offscreen devices and the browser's single viewport-backed screen.
use super::*;
use crate::wasm::bytecode::{Value, documents::field};
const DEV: Builtin = Builtin::Desktop(GraphicsDevice);
const BC: Builtin = Builtin::Desktop(BufferCapabilities);
const COMP: Builtin = Builtin::Desktop(Component);
const WIN: Builtin = Builtin::Desktop(Window);
const RECT: &str = "()Ljava/awt/Rectangle;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    NewMode,
    Equal,
    Hash,
    Text,
    NewCaps,
    Flipping,
    DefaultCaps(bool),
    Mode,
    Modes,
    Change,
    Translucency,
    Devices,
    Screen,
    Center,
    Maximum,
    Viewport,
    Name,
    FullScreen,
    ComponentConfig,
    ComponentModel,
    FromProducer,
    Offscreen(bool),
    WithCaps,
}

// Offscreen surfaces use unit scale. Only types 1..=11 have a standard
// model. Binary and indexed images can have different palettes for one type.
pub(super) fn configuration<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const COUNT: i32 = 11;
    let array = l.classes.load("[Ljava/awt/GraphicsConfiguration;")?;
    let cache = l.builtin_global(
        "sun/awt/image/BufferedImageGraphicsConfig/standardConfigs",
        Value::Ref(array),
    );
    field(class, 0, 0, c);
    c.extend([
        Call(virtual_call(BI, "getType", "()I", l)?),
        I32Const(1),
        I32Sub,
        LocalTee(1),
        I32Const(COUNT),
        I32LtU,
        If(EMPTY),
        GlobalGet(cache),
        RefIsNull,
        If(EMPTY),
        I32Const(COUNT),
        ArrayNewDefault(array),
        GlobalSet(cache),
        Else,
        GlobalGet(cache),
        cast(array),
        LocalGet(1),
        ArrayGet(array),
        LocalTee(2),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(2),
        Return,
        End,
        End,
        End,
    ]);
    field(class, 0, 0, c);
    c.extend([
        Call(virtual_call(BI, "getColorModel", MODEL, l)?),
        LocalSet(2),
        LocalGet(2),
        RefNull(NULL_REF),
        StructNew(l.builtin_instance(Builtin::Desktop(BufferConfig))),
        LocalSet(3),
        LocalGet(1),
        I32Const(COUNT),
        I32LtU,
        If(EMPTY),
    ]);
    l.publish_shared_object(2, c);
    c.extend([
        GlobalGet(cache),
        cast(array),
        LocalGet(1),
        LocalGet(3),
        ArraySet(array),
        End,
        LocalGet(3),
    ]);
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD])
}

pub(super) fn emit<R: Read + Seek>(
    op: Op,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    match op {
        Op::NewMode | Op::NewCaps => {
            let caps = matches!(op, Op::NewCaps);
            if caps {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    LocalGet(2),
                    RefIsNull,
                    I32Or,
                    If(EMPTY),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    literal("Image capabilities specified cannot be null", l),
                    c,
                );
                c.push(End);
            }
            for i in 0..if caps { 3 } else { 4 } {
                c.extend([LocalGet(0), cast(class), LocalGet(i + 1), set(class, i)]);
            }
        }
        Op::Equal => {
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(class)),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
            ]);
            for i in 0..4 {
                field(class, i, 0, c);
                field(class, i, 1, c);
                c.push(I32Eq);
                if i > 0 {
                    c.push(I32And);
                }
            }
        }
        Op::Hash => {
            for (i, factor) in [1, 1, 7, 13].into_iter().enumerate() {
                field(class, i as u32, 0, c);
                if factor > 1 {
                    c.extend([I32Const(factor), I32Mul]);
                }
                if i > 0 {
                    c.push(I32Add);
                }
            }
        }
        Op::Text => {
            let number = static_call(
                class,
                Builtin::String,
                "valueOf",
                "(I)Ljava/lang/String;",
                l,
            )?;
            for i in 0..2 {
                field(class, i, 0, c);
                c.extend([Call(number), literal("x", l)]);
            }
            for (i, suffix, fallback) in [
                (2, "bpp", "[Multi depth]"),
                (3, "Hz", "[Unknown refresh rate]"),
            ] {
                if i == 3 {
                    c.push(literal("@", l));
                }
                field(class, i, 0, c);
                c.extend([I32Const(0), I32GtS, If(BlockType::Result(PAYLOAD))]);
                field(class, i, 0, c);
                c.extend([
                    Call(number),
                    literal(suffix, l),
                    Call(l.concatenate_strings(2)),
                    Else,
                    literal(fallback, l),
                    End,
                ]);
            }
            c.push(Call(l.concatenate_strings(7)));
        }
        Op::Flipping => c.extend([
            LocalGet(0),
            Call(virtual_call(
                BC,
                "getFlipContents",
                "()Ljava/awt/BufferCapabilities$FlipContents;",
                l,
            )?),
            RefIsNull,
            I32Eqz,
        ]),
        Op::DefaultCaps(buffer) => {
            let ty = l.builtin_instance(if buffer { BC } else { CAPS });
            let cached = l.builtin_global(
                if buffer {
                    "java/awt/GraphicsConfiguration/defaultBufferCaps"
                } else {
                    "java/awt/GraphicsConfiguration/defaultImageCaps"
                },
                Value::Ref(ty),
            );
            c.extend([GlobalGet(cached), RefIsNull, If(EMPTY)]);
            if buffer {
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(GC, "getImageCapabilities", CAP, l)?),
                    LocalSet(1),
                ]);
                l.publish_shared_object(1, c);
                c.extend([LocalGet(1), LocalGet(1), RefNull(NULL_REF), StructNew(ty)]);
            } else {
                c.push(StructNewDefault(ty));
            }
            c.extend([GlobalSet(cached), End, GlobalGet(cached)]);
            if buffer {
                return Ok(vec![PAYLOAD]);
            }
        }
        Op::Mode => {
            c.extend([
                LocalGet(0),
                Call(virtual_call(DEV, "getDefaultConfiguration", CONFIG, l)?),
                LocalTee(1),
                Call(virtual_call(GC, "getBounds", RECT, l)?),
                LocalSet(2),
            ]);
            let rect = l.classes.load_builtin(rectangle::OWNER);
            for slot in [2, 3] {
                field(rect, slot, 2, c);
            }
            c.extend([
                LocalGet(1),
                Call(virtual_call(GC, "getColorModel", MODEL, l)?),
                Call(virtual_call(CM, "getPixelSize", "()I", l)?),
                I32Const(0),
                StructNew(l.builtin_instance(Builtin::Desktop(DisplayMode))),
            ]);
            return Ok(vec![PAYLOAD; 2]);
        }
        Op::Modes => c.extend([
            LocalGet(0),
            Call(virtual_call(
                DEV,
                "getDisplayMode",
                "()Ljava/awt/DisplayMode;",
                l,
            )?),
            ArrayNewFixed {
                array_type_index: l.classes.load("[Ljava/awt/DisplayMode;")?,
                array_size: 1,
            },
        ]),
        Op::Change => exceptions::throw_new_with_message(
            l.exception(Builtin::UnsupportedOperationException),
            literal("Cannot change display mode", l),
            c,
        ),
        Op::Name => c.push(literal("Browser", l)),
        Op::Translucency => {
            nonnull(1, l, c);
            // Browser windows implement uniform opacity, but no shape mask.
            let ty = Builtin::Desktop(WindowTranslucency);
            let id = l.classes.load_builtin(ty);
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load_builtin(Builtin::Desktop(ScreenDevice)),
                )),
                Call(l.initialize(id)),
                LocalGet(1),
                GlobalGet(l.object_constant(ty, "TRANSLUCENT").index),
                RefEq,
                I32And,
            ]);
        }
        Op::Devices => c.extend([
            LocalGet(0),
            Call(virtual_call(
                ENVIRONMENT,
                "getDefaultScreenDevice",
                DEVICE,
                l,
            )?),
            ArrayNewFixed {
                array_type_index: l.classes.load("[Ljava/awt/GraphicsDevice;")?,
                array_size: 1,
            },
        ]),
        Op::Screen => {
            let config = l.builtin_instance(Builtin::Desktop(ScreenConfig));
            let device = l.builtin_instance(Builtin::Desktop(ScreenDevice));
            let cached = l.builtin_global(
                "java/awt/GraphicsEnvironment/defaultScreenDevice",
                Value::Ref(device),
            );
            c.extend([
                Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
                If(EMPTY),
            ]);
            c.extend(exceptions::throw_new(l.exception(HEADLESS)));
            c.extend([
                End,
                GlobalGet(cached),
                RefIsNull,
                If(EMPTY),
                Call(static_call(class, CM, "getRGBdefault", MODEL, l)?),
                RefNull(NULL_REF),
                StructNew(config),
                LocalSet(1),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                LocalGet(1),
                StructNew(device),
                GlobalSet(cached),
                LocalGet(1),
                cast(config),
                GlobalGet(cached),
                set(config, 1),
                End,
                GlobalGet(cached),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        Op::ComponentModel | Op::FromProducer => {
            let toolkit = Builtin::Desktop(Toolkit);
            if matches!(op, Op::ComponentModel) {
                c.extend([
                    Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
                    If(EMPTY),
                    Call(static_call(class, CM, "getRGBdefault", MODEL, l)?),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                Call(virtual_call(COMP, "getToolkit", "()Ljava/awt/Toolkit;", l)?),
            ]);
            if matches!(op, Op::FromProducer) {
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(toolkit, "createImage", FROM_PRODUCER, l)?),
                ]);
            } else {
                c.push(Call(virtual_call(toolkit, "getColorModel", MODEL, l)?));
            }
        }
        Op::WithCaps => {
            // Keep virtual dispatch for custom components. A detached component
            // can return null, but an actual surface must meet the request.
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                Call(virtual_call(COMP, "createVolatileImage", VOLATILE, l)?),
                LocalTee(4),
                RefIsNull,
                LocalGet(3),
                RefIsNull,
                I32Or,
                If(EMPTY),
                LocalGet(4),
                Return,
                End,
            ]);
            for capability in ["isAccelerated", "isTrueVolatile"] {
                c.extend([
                    LocalGet(3),
                    Call(virtual_call(CAPS, capability, "()Z", l)?),
                    If(EMPTY),
                    LocalGet(4),
                    Call(virtual_call(VI, "getCapabilities", CAP, l)?),
                    Call(virtual_call(CAPS, capability, "()Z", l)?),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(4),
                    Call(virtual_call(Builtin::Desktop(Image), "flush", "()V", l)?),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::Desktop(AwtException)),
                    literal("Requested image capabilities are unavailable", l),
                    c,
                );
                c.extend([End, End]);
            }
            c.push(LocalGet(4));
            return Ok(vec![PAYLOAD]);
        }
        Op::Offscreen(volatile) => {
            let (name, desc, factory, result) = if volatile {
                (
                    "createVolatileImage",
                    VOLATILE,
                    "createCompatibleVolatileImage",
                    VOLATILE,
                )
            } else {
                (
                    "createImage",
                    OFFSCREEN,
                    "createCompatibleImage",
                    "(II)Ljava/awt/image/BufferedImage;",
                )
            };
            c.extend([
                LocalGet(0),
                Call(virtual_call(COMP, "isDisplayable", "()Z", l)?),
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                Call(virtual_call(COMP, "isLightweight", "()Z", l)?),
                If(EMPTY),
                LocalGet(0),
                Call(virtual_call(
                    COMP,
                    "getParent",
                    "()Ljava/awt/Container;",
                    l,
                )?),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                Call(virtual_call(COMP, name, desc, l)?),
                Return,
                End,
                Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                Call(virtual_call(COMP, "getGraphicsConfiguration", CONFIG, l)?),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                Call(static_call(
                    class,
                    ENVIRONMENT,
                    "getLocalGraphicsEnvironment",
                    "()Ljava/awt/GraphicsEnvironment;",
                    l,
                )?),
                Call(virtual_call(
                    ENVIRONMENT,
                    "getDefaultScreenDevice",
                    DEVICE,
                    l,
                )?),
                Call(virtual_call(DEV, "getDefaultConfiguration", CONFIG, l)?),
                LocalSet(3),
                End,
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                Call(virtual_call(GC, factory, result, l)?),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        Op::ComponentConfig => {
            field(class, super::super::widgets::GRAPHICS_CONFIG, 0, c);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
                Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(WIN))),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                Call(virtual_call(
                    COMP,
                    "getParent",
                    "()Ljava/awt/Container;",
                    l,
                )?),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                Call(virtual_call(COMP, "getGraphicsConfiguration", CONFIG, l)?),
                Return,
                End,
                Call(static_call(
                    class,
                    ENVIRONMENT,
                    "getLocalGraphicsEnvironment",
                    "()Ljava/awt/GraphicsEnvironment;",
                    l,
                )?),
                Call(virtual_call(
                    ENVIRONMENT,
                    "getDefaultScreenDevice",
                    DEVICE,
                    l,
                )?),
                Call(virtual_call(DEV, "getDefaultConfiguration", CONFIG, l)?),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        Op::Viewport => {
            let toolkit = Builtin::Desktop(Toolkit);
            c.extend([
                Call(static_call(
                    class,
                    toolkit,
                    "getDefaultToolkit",
                    "()Ljava/awt/Toolkit;",
                    l,
                )?),
                Call(virtual_call(
                    toolkit,
                    "getScreenSize",
                    "()Ljava/awt/Dimension;",
                    l,
                )?),
                LocalSet(1),
                I32Const(0),
                I32Const(0),
            ]);
            let dim = l.classes.load_builtin(point::DIMENSION);
            for i in 0..2 {
                field(dim, i, 1, c);
            }
            c.push(StructNew(l.builtin_instance(rectangle::OWNER)));
            return Ok(vec![PAYLOAD]);
        }
        Op::Maximum | Op::Center => {
            c.extend([
                // HeadlessGraphicsEnvironment lives outside java.awt.
                Call(static_call(class, ENVIRONMENT, "isHeadless", "()Z", l)?),
                If(EMPTY),
            ]);
            c.extend(exceptions::throw_new(l.exception(HEADLESS)));
            c.extend([
                End,
                LocalGet(0),
                Call(virtual_call(
                    ENVIRONMENT,
                    "getDefaultScreenDevice",
                    DEVICE,
                    l,
                )?),
                Call(virtual_call(DEV, "getDefaultConfiguration", CONFIG, l)?),
                Call(virtual_call(GC, "getBounds", RECT, l)?),
            ]);
            if matches!(op, Op::Center) {
                c.push(LocalSet(1));
                let rect = l.classes.load_builtin(rectangle::OWNER);
                for i in 0..2 {
                    field(rect, i, 1, c);
                    field(rect, i + 2, 1, c);
                    c.extend([I32Const(2), I32DivS, I32Add]);
                }
                c.push(StructNew(l.builtin_instance(Builtin::Desktop(Point))));
                return Ok(vec![PAYLOAD]);
            }
        }
        Op::FullScreen => {
            let rect = l.classes.load_builtin(rectangle::OWNER);
            field(class, 0, 0, c);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY)]);
            field(class, 1, 0, c);
            c.push(LocalSet(3));
            for slot in [2, 3] {
                field(rect, slot, 3, c);
                c.extend([
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    cast(rect),
                    I32Const(1),
                    set(rect, slot),
                    End,
                ]);
            }
            c.extend([
                LocalGet(2),
                LocalGet(3),
                Call(virtual_call(
                    COMP,
                    "setBounds",
                    "(Ljava/awt/Rectangle;)V",
                    l,
                )?),
                End,
            ]);
            l.publish_shared_object(1, c);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                set(class, 0),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(1),
                Call(virtual_call(COMP, "getBounds", RECT, l)?),
                LocalTee(3),
            ]);
            l.publish_shared_object(3, c);
            c.extend([
                End,
                set(class, 1),
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                Call(virtual_call(WIN, "getOpacity", "()F", l)?),
                F32Const(1f32.into()),
                F32Lt,
                If(EMPTY),
                LocalGet(1),
                F32Const(1f32.into()),
                Call(virtual_call(WIN, "setOpacity", "(F)V", l)?),
                End,
                LocalGet(1),
                LocalGet(0),
                Call(virtual_call(DEV, "getDefaultConfiguration", CONFIG, l)?),
                Call(virtual_call(GC, "getBounds", RECT, l)?),
                Call(virtual_call(
                    COMP,
                    "setBounds",
                    "(Ljava/awt/Rectangle;)V",
                    l,
                )?),
                LocalGet(1),
                I32Const(1),
                Call(virtual_call(WIN, "setVisible", "(Z)V", l)?),
                LocalGet(1),
                Call(virtual_call(WIN, "toFront", "()V", l)?),
                End,
            ]);
            return Ok(vec![PAYLOAD; 2]);
        }
    }
    Ok(vec![])
}
