//! Application-defined painters work against an isolated Graphics2D.
use super::*;
use nb::region as r;
const G: &str = "java/awt/Graphics";
const G2: &str = "java/awt/Graphics2D";
const DIM: &str = "java/awt/Dimension";
const AW: &str = "java/awt/Component";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    ops!(l, class, m, n, c);
    macro_rules! read {
        ($ty:expr,$key:expr,$sig:expr,$idx:expr) => {
            field(
                l.classes.load($ty)?,
                read_slot(l, class, m, $ty, $key, $sig)?,
                $idx,
                &mut c,
            )
        };
    }
    macro_rules! color {
        ($idx:expr) => {{
            let id = l.allocate(class, COLOR)?;
            let init = l
                .construct(class, &method(COLOR, "<init>", "(I)V"), id, id)?
                .context("Nimbus paint color")?;
            c.extend([
                l.new_object(id),
                LocalTee($idx),
                LocalGet($idx + 1),
                Call(init),
                LocalGet($idx),
            ]);
        }};
    }
    match k {
        "<init>" if n == r::CTX => {
            if d == r::LONG {
                c.extend([
                    LocalGet(5),
                    F64Const(1.0.into()),
                    F64Lt,
                    LocalGet(6),
                    F64Const(1.0.into()),
                    F64Lt,
                    I32Or,
                    If(EMPTY),
                ]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    lit!("Both maxH and maxV must be >= 1"),
                    &mut c,
                );
                c.push(End);
            }
            let id = l.allocate(class, INSETS)?;
            let init = l
                .construct(class, &method(INSETS, "<init>", "(IIII)V"), id, id)?
                .context("Nimbus zero insets")?;
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(1),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                Call(init),
                End,
            ]);
            put!("insets", r::INSETS, LocalGet(1));
            put!("canvas", r::DIM, LocalGet(2));
            put!("inverted", "Z", LocalGet(3));
        }
        "<init>" => {}
        "getExtendedCacheKeys" => c.push(RefNull(NULL_REF)),
        "configureGraphics" => {
            let hints = l.classes.load("java/awt/RenderingHints")?;
            let constant = crate::wasm::bytecode::desktop::font::HINTS;
            c.extend([
                Call(l.initialize(hints)),
                LocalGet(1),
                GlobalGet(l.object_constant(constant, "KEY_ANTIALIASING").index),
                GlobalGet(l.object_constant(constant, "VALUE_ANTIALIAS_ON").index),
                call!(
                    G2,
                    "setRenderingHint",
                    "(Ljava/awt/RenderingHints$Key;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "paint" if d != r::PAINT => {
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
            let component = l.classes.load(COMPONENT)?;
            l.checked_cast(component, 2, &mut c);
            c.extend([LocalGet(3), LocalGet(4), call!(n, "paint", r::PAINT)]);
        }
        "paint" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(3),
                I32Const(0),
                I32LeS,
                LocalGet(4),
                I32Const(0),
                I32LeS,
                I32Or,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                LocalGet(2),
                call!(n, "getExtendedCacheKeys", r::EXTENDED),
                LocalSet(5),
                LocalGet(0),
                call!(n, "getPaintContext", r::GET_CTX),
                LocalSet(6),
            ]);
            put!("ctx", r::CTX_TYPE, LocalGet(6));
            put!("width", "I", LocalGet(3));
            put!("height", "I", LocalGet(4));
            c.extend([
                LocalGet(0),
                cast(class),
                lit!("scale"),
                static_call!(laf::MANAGER, "get", READ),
                LocalTee(6),
                RefIsNull,
                If(BlockType::Result(ValType::F32)),
                F32Const(1f32.into()),
                Else,
                LocalGet(6),
                call!("java/lang/Number", "floatValue", "()F"),
                End,
                store(class, slot(l, class, m, n, "scale", "F")?),
                LocalGet(1),
                call!(G, "create", "()Ljava/awt/Graphics;"),
                LocalSet(6),
                LocalGet(0),
                LocalGet(6),
                call!(n, "configureGraphics", r::CONFIGURE),
                LocalGet(0),
                LocalGet(6),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                call!(n, "doPaint", r::BODY),
                LocalGet(6),
                call!(G, "dispose", "()V"),
            ]);
        }
        "decodeX" | "decodeY" | "decodeAnchorX" | "decodeAnchorY" => {
            let x = k.ends_with('X');
            let idx = if d == "(F)F" { 2 } else { 3 };
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                F32Const(0f32.into()),
                F32Ge,
                LocalGet(1),
                F32Const(3f32.into()),
                F32Le,
                I32And,
                I32Eqz,
                If(EMPTY),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                lit!(if x { "Invalid x" } else { "Invalid y" }),
                &mut c,
            );
            c.push(End);
            get!("ctx", r::CTX_TYPE);
            c.extend([
                LocalTee(idx),
                RefIsNull,
                If(EMPTY),
                F32Const(0f32.into()),
                Return,
                End,
            ]);
            read!(r::CTX, "canvas", r::DIM, idx);
            c.extend([
                LocalTee(idx + 1),
                RefIsNull,
                If(EMPTY),
                F32Const(0f32.into()),
                Return,
                End,
            ]);
            read!(r::CTX, "insets", r::INSETS, idx);
            c.push(LocalSet(idx + 2));
            let (size, start, end) = if x {
                ("width", "left", "right")
            } else {
                ("height", "top", "bottom")
            };
            read!(DIM, size, "I", idx + 1);
            read!(INSETS, start, "I", idx + 2);
            read!(INSETS, end, "I", idx + 2);
            get!(size, "I");
            read!(r::CTX, "inverted", "Z", idx);
            get!("scale", "F");
            c.extend([
                LocalGet(1),
                if idx == 2 {
                    F32Const(0f32.into())
                } else {
                    LocalGet(2)
                },
                Call(l.import(Import::SwingNimbusCoordinate)),
            ]);
        }
        "decodeColor" if d == r::SETTING => {
            locals.push(PAYLOAD);
            c.extend([
                static_call!(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                LocalTee(6),
                RefTestNonNull(HeapType::Concrete(l.classes.load(laf::NIMBUS)?)),
                If(EMPTY),
                LocalGet(6),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                I32Const(1),
                call!(laf::NIMBUS, "getDerivedColor", nb::DERIVE),
                Return,
                End,
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                static_call!(COLOR, "getHSBColor", "(FFF)Ljava/awt/Color;"),
            ]);
        }
        "decodeColor" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(1),
                call!(COLOR, "getRGB", "()I"),
                LocalGet(2),
                call!(COLOR, "getRGB", "()I"),
                LocalGet(3),
                Call(l.import(Import::SwingNimbusBlend)),
                LocalSet(5),
            ]);
            color!(4);
        }
        "decodeGradient" | "decodeRadialGradient" => {
            locals.push(PAYLOAD);
            let (ty, sig, index) = if k == "decodeGradient" {
                c.extend([
                    LocalGet(1),
                    LocalGet(3),
                    F32Eq,
                    LocalGet(2),
                    LocalGet(4),
                    F32Eq,
                    I32And,
                    If(EMPTY),
                    LocalGet(4),
                    F32Const(0.00001f32.into()),
                    F32Add,
                    LocalSet(4),
                    End,
                ]);
                (
                    "java/awt/LinearGradientPaint",
                    "(FFFF[F[Ljava/awt/Color;)V",
                    7,
                )
            } else {
                c.extend([
                    LocalGet(3),
                    F32Const(0f32.into()),
                    F32Eq,
                    If(EMPTY),
                    F32Const(0.00001f32.into()),
                    LocalSet(3),
                    End,
                ]);
                (
                    "java/awt/RadialGradientPaint",
                    "(FFF[F[Ljava/awt/Color;)V",
                    6,
                )
            };
            let id = l.allocate(class, ty)?;
            let init = l
                .construct(class, &method(ty, "<init>", sig), id, id)?
                .context("Nimbus gradient")?;
            c.extend([l.new_object(id), LocalTee(index)]);
            c.extend((1..index).map(LocalGet));
            c.extend([Call(init), LocalGet(index)]);
        }
        "getComponentColor" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(3),
                Return,
                End,
                Block(EMPTY),
            ]);
            for (property, getter) in [
                ("background", "getBackground"),
                ("foreground", "getForeground"),
            ] {
                c.extend([
                    lit!(property),
                    LocalGet(2),
                    call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                    LocalGet(1),
                    call!(AW, getter, "()Ljava/awt/Color;"),
                    LocalSet(7),
                    Br(1),
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(COMPONENT, CLIENT, READ),
                LocalSet(7),
                End,
                LocalGet(7),
                RefTestNonNull(HeapType::Concrete(l.classes.load(COLOR)?)),
                I32Eqz,
                LocalGet(7),
            ]);
            let resource = l.classes.load(resources::RESOURCE)?;
            l.type_test(resource, &mut c);
            c.extend([
                I32Or,
                If(EMPTY),
                LocalGet(3),
                Return,
                End,
                LocalGet(4),
                F32Const(0f32.into()),
                F32Eq,
                LocalGet(5),
                F32Const(0f32.into()),
                F32Eq,
                I32And,
                LocalGet(6),
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(7),
                Return,
                End,
                LocalGet(7),
                call!(COLOR, "getRGB", "()I"),
                I32Const(1),
                F32Const(0f32.into()),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                Call(l.import(Import::SwingNimbusDerive)),
                LocalSet(8),
            ]);
            color!(7);
        }
        _ => bail!("unknown Nimbus painter method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
