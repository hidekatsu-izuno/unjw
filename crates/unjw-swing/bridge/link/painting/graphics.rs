//! Inclusive pixel boundaries and the device-space border callback.
use super::*;
const HINTS: &str = "java/awt/RenderingHints";
const KEY: &str = "Ljava/awt/RenderingHints$Key;";
const MAP: &str = "java/util/Map";
const TRANSFORM: &str = "()Ljava/awt/geom/AffineTransform;";
const SET_TX: &str = "(Ljava/awt/geom/AffineTransform;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    ops!(l, class, m, c);
    macro_rules! hint {
        ($name:expr,$d:expr) => {
            global(l, class, m, HINTS, $name, $d, false)?
        };
    }
    match k {
        "applyInsets" => {
            let rect = l.classes.load(RECT)?;
            let insets = "java/awt/Insets";
            c.extend([LocalGet(1), RefIsNull, If(E), Return, End]);
            for (key, first, last) in [
                ("x", "left", "right"),
                ("y", "top", "top"),
                ("width", "left", "right"),
                ("height", "top", "bottom"),
            ] {
                c.extend([LocalGet(0), cast(rect)]);
                read!(RECT, 0, key);
                read!(insets, 1, first);
                if key == "x" && d.ends_with("Z)V") {
                    read!(insets, 1, last);
                    c.extend([LocalGet(2), Select]);
                }
                if key == "width" || key == "height" {
                    read!(insets, 1, last);
                    c.extend([I32Add, I32Sub]);
                } else {
                    c.push(I32Add);
                }
                c.push(store(rect, slot(l, class, m, RECT, key, "I")?));
            }
        }
        "drawHLine" | "drawVLine" => {
            let h = k == "drawHLine";
            let i = if h { 1 } else { 2 };
            let j = i + 1;
            locals.push(I);
            c.extend([
                LocalGet(i),
                LocalGet(j),
                I32GtS,
                If(E),
                LocalGet(i),
                LocalSet(4),
                LocalGet(j),
                LocalSet(i),
                LocalGet(4),
                LocalSet(j),
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(if h { 3 } else { 2 }),
            ]);
            if !h {
                c.push(I32Const(1));
            }
            c.extend([LocalGet(j), LocalGet(i), I32Sub, I32Const(1), I32Add]);
            if h {
                c.push(I32Const(1));
            }
            c.push(call!(G, "fillRect", "(IIII)V"));
        }
        "drawRect" => {
            let fill = call!(G, "fillRect", "(IIII)V");
            c.extend([
                LocalGet(3),
                LocalGet(4),
                I32Or,
                I32Const(0),
                I32LtS,
                If(E),
                Return,
                End,
                LocalGet(3),
                I32Eqz,
                LocalGet(4),
                I32Eqz,
                I32Or,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalGet(4),
                I32Const(1),
                I32Add,
                fill.clone(),
                Else,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                I32Const(1),
                fill.clone(),
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                I32Add,
                LocalGet(2),
                I32Const(1),
                LocalGet(4),
                fill.clone(),
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                I32Add,
                LocalGet(2),
                LocalGet(4),
                I32Add,
                LocalGet(3),
                I32Const(1),
                fill.clone(),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                I32Const(1),
                I32Add,
                I32Const(1),
                LocalGet(4),
                fill,
                End,
            ]);
        }
        "paintBorder" => {
            let (tx, stroke, reset, scale, origin) = (7, 8, 9, 10, 11);
            locals.extend([PAYLOAD, PAYLOAD, I, ValType::F64, ValType::F64]);
            let identity = l.allocate(class, TX)?;
            c.extend([
                F64Const(1f64.into()),
                LocalSet(scale),
                LocalGet(1),
                test!(G2),
                If(E),
                LocalGet(1),
                call!(G2, "getTransform", TRANSFORM),
                LocalSet(tx),
                LocalGet(1),
                call!(G2, "getStroke", "()Ljava/awt/Stroke;"),
                LocalSet(stroke),
            ]);
            for key in ["getScaleX", "getScaleY"] {
                c.extend([LocalGet(tx), call!(TX, key, "()D")]);
            }
            c.extend([F64Min, LocalSet(scale)]);
            for key in ["getShearX", "getShearY"] {
                c.extend([
                    LocalGet(tx),
                    call!(TX, key, "()D"),
                    F64Const(0f64.into()),
                    F64Eq,
                ]);
            }
            c.push(I32And);
            for key in ["getScaleX", "getScaleY"] {
                c.extend([
                    LocalGet(tx),
                    call!(TX, key, "()D"),
                    F64Const(1f64.into()),
                    F64Gt,
                ]);
            }
            c.extend([
                I32Or,
                I32And,
                LocalTee(reset),
                If(E),
                LocalGet(1),
                l.new_object(identity),
            ]);
            locals.push(PAYLOAD);
            c.extend([
                LocalTee(12),
                ctor!(TX, "()V", identity),
                LocalGet(12),
                call!(G2, "setTransform", SET_TX),
            ]);
            let u = l.classes.load(U)?;
            c.push(Call(l.initialize(u)));
            for (key, translate, i) in [
                ("getScaleX", "getTranslateX", 2),
                ("getScaleY", "getTranslateY", 3),
            ] {
                c.extend([
                    LocalGet(tx),
                    call!(TX, key, "()D"),
                    LocalGet(i),
                    F64ConvertI32S,
                    F64Mul,
                    LocalGet(tx),
                    call!(TX, translate, "()D"),
                    F64Add,
                    LocalTee(origin),
                    stat!(U, "clipRound", "(D)I"),
                    LocalSet(i),
                    LocalGet(tx),
                    call!(TX, key, "()D"),
                    LocalGet(i + 2),
                    F64ConvertI32S,
                    F64Mul,
                    LocalGet(origin),
                    F64Add,
                    stat!(U, "clipRound", "(D)I"),
                    LocalGet(i),
                    I32Sub,
                    LocalSet(i + 2),
                ]);
            }
            c.extend([
                End,
                End,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(G, "translate", "(II)V"),
                LocalGet(6),
                LocalGet(0),
                LocalGet(1),
                LocalGet(4),
                LocalGet(5),
                LocalGet(scale),
                call!(p::BORDER, "paintUnscaledBorder", p::CALLBACK),
                LocalGet(1),
                I32Const(0),
                LocalGet(2),
                I32Sub,
                I32Const(0),
                LocalGet(3),
                I32Sub,
                call!(G, "translate", "(II)V"),
                LocalGet(1),
                test!(G2),
                If(E),
                LocalGet(1),
                LocalGet(stroke),
                call!(G2, "setStroke", "(Ljava/awt/Stroke;)V"),
                LocalGet(reset),
                If(E),
                LocalGet(1),
                LocalGet(tx),
                call!(G2, "setTransform", SET_TX),
                End,
                End,
            ]);
        }
        "getGraphics2D" => c.extend([
            LocalGet(0),
            test!(G2),
            If(BlockType::Result(PAYLOAD)),
            LocalGet(0),
            Else,
            RefNull(NULL_REF),
            End,
        ]),
        "isScaledGraphics" => c.extend([
            LocalGet(0),
            test!(G2),
            If(BlockType::Result(I)),
            LocalGet(0),
            call!(G2, "getTransform", TRANSFORM),
            call!(TX, "getType", "()I"),
            I32Const(!65),
            I32And,
            I32Eqz,
            I32Eqz,
            Else,
            I32Const(0),
            End,
        ]),
        "isFloatingPointScale" => {
            c.extend([
                LocalGet(0),
                call!(TX, "getType", "()I"),
                I32Const(!71),
                I32And,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            for axis in ["getScaleX", "getScaleY"] {
                c.extend([
                    LocalGet(0),
                    call!(TX, axis, "()D"),
                    LocalGet(0),
                    call!(TX, axis, "()D"),
                    I32TruncSatF64S,
                    F64ConvertI32S,
                    F64Ne,
                ]);
            }
            c.push(I32Or);
        }
        "isScaleChanged" if d.starts_with("(Ljava/beans") => {
            let ev = "java/beans/PropertyChangeEvent";
            c.extend([
                LocalGet(0),
                call!(ev, "getPropertyName", "()Ljava/lang/String;"),
                LocalGet(0),
                call!(ev, "getOldValue", "()Ljava/lang/Object;"),
                LocalGet(0),
                call!(ev, "getNewValue", "()Ljava/lang/Object;"),
                stat!(
                    U,
                    k,
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)Z"
                ),
            ]);
        }
        "isScaleChanged" => {
            c.extend([
                LocalGet(1),
                LocalGet(2),
                RefEq,
                lit(l, "graphicsConfiguration"),
                LocalGet(0),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                I32Or,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            for i in [1, 2] {
                c.extend([
                    LocalGet(i),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                    LocalGet(i),
                    call!(
                        "java/awt/GraphicsConfiguration",
                        "getDefaultTransform",
                        TRANSFORM
                    ),
                    End,
                ]);
            }
            c.extend([
                stat!(
                    "java/util/Objects",
                    "equals",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Z"
                ),
                I32Eqz,
            ]);
        }
        "putAATextInfo" => {
            locals.extend([PAYLOAD; 2]);
            let tk = "java/awt/Toolkit";
            let id = l.classes.load(HINTS)?;
            c.extend([
                LocalGet(0),
                I32Eqz,
                If(E),
                Return,
                End,
                stat!(tk, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
                lit(l, "awt.font.desktophints"),
                call!(
                    tk,
                    "getDesktopProperty",
                    "(Ljava/lang/String;)Ljava/lang/Object;"
                ),
                LocalTee(2),
            ]);
            let map = l.classes.load(MAP)?;
            l.type_test(map, &mut c);
            c.extend([
                If(E),
                Call(l.initialize(id)),
                LocalGet(2),
                hint!("KEY_TEXT_ANTIALIASING", KEY),
                call!(MAP, "get", GET),
                LocalTee(3),
                RefIsNull,
                LocalGet(3),
                hint!("VALUE_TEXT_ANTIALIAS_OFF", p::OBJ),
                RefEq,
                I32Or,
                LocalGet(3),
                hint!("VALUE_TEXT_ANTIALIAS_DEFAULT", p::OBJ),
                RefEq,
                I32Or,
                If(E),
                Return,
                End,
            ]);
            for name in ["KEY_TEXT_ANTIALIASING", "KEY_TEXT_LCD_CONTRAST"] {
                c.extend([
                    LocalGet(1),
                    hint!(name, KEY),
                    LocalGet(2),
                    hint!(name, KEY),
                    call!(MAP, "get", GET),
                    call!(
                        MAP,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    W::Drop,
                ]);
            }
            c.push(End);
        }
        "getAndSetAntialisingHintForScaledGraphics" | "setAntialiasingHintForScaledGraphics" => {
            let id = l.classes.load(HINTS)?;
            c.push(Call(l.initialize(id)));
            let get = k.starts_with("get");
            if get {
                c.extend([
                    LocalGet(0),
                    stat!(U, "isScaledGraphics", "(Ljava/awt/Graphics;)Z"),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(0),
                    hint!("KEY_ANTIALIASING", KEY),
                    call!(
                        G2,
                        "getRenderingHint",
                        "(Ljava/awt/RenderingHints$Key;)Ljava/lang/Object;"
                    ),
                ]);
            } else {
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
            }
            c.extend([
                LocalGet(0),
                hint!("KEY_ANTIALIASING", KEY),
                if get {
                    hint!("VALUE_ANTIALIAS_ON", p::OBJ)
                } else {
                    LocalGet(1)
                },
                call!(
                    G2,
                    "setRenderingHint",
                    "(Ljava/awt/RenderingHints$Key;Ljava/lang/Object;)V"
                ),
            ]);
            if get {
                c.extend([Else, RefNull(NULL_REF)]);
            }
            c.push(End);
        }
        _ => bail!("unknown graphics helper {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
