use super::*;
use unjw_swing::api::jlist::BIAS;
const BOUNDS: &str = "()Ljava/awt/Rectangle;";
const UNION: &str = "(Ljava/awt/Rectangle;)Ljava/awt/Rectangle;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, SHAPE | PAINTER_API | ELEMENT),
                )?
                .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! rect {
        ($id:expr,$key:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $key, "I")?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! fill {
        ($id:expr) => {{
            c.push(LocalGet(1));
            for name in ["x", "y", "width", "height"] {
                rect!($id, name);
            }
            c.push(call!(GRAPHICS, "fillRect", "(IIII)V"));
        }};
    }
    macro_rules! end_mapping {
        ($layer:expr) => {{
            c.push(Br(2));
            exceptions::close_catch(&mut c);
            c.push(LocalTee(7));
            let bad = l.classes.load(BAD)?;
            l.type_test(bad, &mut c);
            c.push(If(EMPTY));
            if $layer {
                c.push(RefNull(NULL_REF));
            }
            c.extend([Return, End, LocalGet(7), Throw(exceptions::TAG), End]);
        }};
    }
    macro_rules! bias {
        ($key:expr) => {{
            let ty = l.classes.load(BIAS)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: BIAS.into(),
                        name: $key.into(),
                        descriptor: "Ljavax/swing/text/Position$Bias;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(ty)), GlobalGet(index)]);
        }};
    }
    match (n, k) {
        (INFO, "draw") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let layer = l.classes.load(LAYER_INFO)?;
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(layer)),
                If(EMPTY),
            ]);
            get!("painter", PAINTER_TYPE);
            for i in 1..=6 {
                c.push(LocalGet(i));
            }
            c.extend([
                call!(LAYER_PAINTER, "paintLayer", PAINT_LAYER),
                LocalTee(7),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(7),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(7),
            ]);
            let damage = slot(l, class, m, LAYER_INFO, "damage", RECT_TYPE)?;
            field(layer, damage, 0, &mut c);
            c.extend([
                LocalTee(8),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(8),
                LocalGet(7),
                call!(RECT, "union", UNION),
                LocalSet(7),
                End,
                LocalGet(0),
                cast(layer),
                LocalGet(7),
                store(layer, damage),
                End,
                Else,
            ]);
            get!("painter", PAINTER_TYPE);
            for i in 1..=5 {
                c.push(LocalGet(i));
            }
            c.extend([call!(PAINTER_API, "paint", PAINT), End]);
        }
        (VIEW, "<init>") => put!("elem", "Ljavax/swing/text/Element;", LocalGet(1)),
        (VIEW, "getElement") => get!("elem", "Ljavax/swing/text/Element;"),
        (VIEW, "getDocument" | "getStartOffset" | "getEndOffset") => {
            get!("elem", "Ljavax/swing/text/Element;");
            c.push(call!(ELEMENT, k, &m.descriptor));
        }
        (VIEW, "modelToView") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            for (pos, b, id) in [(1, 2, 6), (3, 4, 7)] {
                c.extend([
                    LocalGet(0),
                    LocalGet(pos),
                    LocalGet(5),
                    LocalGet(b),
                    call!(VIEW, "modelToView", ONE_VIEW),
                    call!(SHAPE, "getBounds", BOUNDS),
                    LocalSet(id),
                ]);
            }
            rect!(6, "y");
            rect!(7, "y");
            c.extend([
                I32Ne,
                If(EMPTY),
                LocalGet(5),
                call!(SHAPE, "getBounds", BOUNDS),
                LocalSet(8),
            ]);
            let ty = l.classes.load(RECT)?;
            for key in ["x", "width"] {
                c.extend([LocalGet(6), cast(ty)]);
                rect!(8, key);
                c.push(store(ty, slot(l, class, m, RECT, key, "I")?));
            }
            c.extend([End, LocalGet(6), LocalGet(7), call!(RECT, "union", UNION)]);
        }
        (PAINTER, "<init>") => put!("color", COLOR, LocalGet(1)),
        (PAINTER, "getColor") => get!("color", COLOR),
        (PAINTER, "paint" | "paintLayer") => {
            let layer = k == "paintLayer";
            if !layer {
                locals.push(PAYLOAD);
            }
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(PAINTER, "getColor", "()Ljava/awt/Color;"),
                LocalTee(7),
                RefIsNull,
                If(EMPTY),
                LocalGet(5),
                call!(TEXT_COMPONENT, "getSelectionColor", "()Ljava/awt/Color;"),
                LocalSet(7),
                End,
                LocalGet(1),
                LocalGet(7),
                call!(GRAPHICS, "setColor", "(Ljava/awt/Color;)V"),
            ]);
            if layer {
                c.extend([
                    LocalGet(2),
                    LocalGet(6),
                    call!(VIEW, "getStartOffset", "()I"),
                    I32Eq,
                    LocalGet(3),
                    LocalGet(6),
                    call!(VIEW, "getEndOffset", "()I"),
                    I32Eq,
                    I32And,
                    If(EMPTY),
                    LocalGet(4),
                    LocalSet(7),
                    Else,
                    Block(EMPTY),
                ]);
                exceptions::open_catch(&mut c);
                c.extend([LocalGet(6), LocalGet(2)]);
                bias!("Forward");
                c.push(LocalGet(3));
                bias!("Backward");
                c.extend([
                    LocalGet(4),
                    call!(VIEW, "modelToView", MODEL_VIEW),
                    LocalSet(7),
                ]);
                end_mapping!(true);
                c.push(End);
                let ty = l.classes.load(RECT)?;
                c.extend([
                    LocalGet(7),
                    RefTestNonNull(HeapType::Concrete(ty)),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(7),
                    call!(SHAPE, "getBounds", BOUNDS),
                    LocalSet(7),
                    End,
                ]);
                rect!(7, "width");
                c.extend([
                    I32Const(1),
                    I32LtS,
                    If(EMPTY),
                    LocalGet(7),
                    cast(ty),
                    I32Const(1),
                    store(ty, slot(l, class, m, RECT, "width", "I")?),
                    End,
                ]);
                fill!(7);
                c.push(LocalGet(7));
            } else {
                c.extend([LocalGet(4), call!(SHAPE, "getBounds", BOUNDS), LocalSet(9)]);
                c.push(Block(EMPTY));
                exceptions::open_catch(&mut c);
                for (id, pos) in [(7, 2), (8, 3)] {
                    c.extend([
                        LocalGet(5),
                        call!(TEXT_COMPONENT, "getUI", GET_TEXT_UI),
                        LocalGet(5),
                        LocalGet(pos),
                        call!(look::TEXT_DELEGATE, "modelToView", MAP_POS),
                        LocalSet(id),
                    ]);
                }
                end_mapping!(false);
                rect!(7, "y");
                rect!(8, "y");
                c.extend([
                    I32Eq,
                    If(EMPTY),
                    LocalGet(7),
                    LocalGet(8),
                    call!(RECT, "union", UNION),
                    LocalSet(7),
                ]);
                fill!(7);
                c.extend([Return, End]);
                c.push(LocalGet(1));
                rect!(7, "x");
                rect!(7, "y");
                rect!(9, "x");
                rect!(9, "width");
                c.push(I32Add);
                rect!(7, "x");
                c.push(I32Sub);
                rect!(7, "height");
                c.push(call!(GRAPHICS, "fillRect", "(IIII)V"));
                locals.push(ValType::I32);
                rect!(7, "y");
                rect!(7, "height");
                c.extend([I32Add, LocalTee(10)]);
                rect!(8, "y");
                c.extend([I32Ne, If(EMPTY), LocalGet(1)]);
                rect!(9, "x");
                c.push(LocalGet(10));
                rect!(9, "width");
                rect!(8, "y");
                c.extend([
                    LocalGet(10),
                    I32Sub,
                    call!(GRAPHICS, "fillRect", "(IIII)V"),
                    End,
                    LocalGet(1),
                ]);
                rect!(9, "x");
                rect!(8, "y");
                rect!(8, "x");
                rect!(9, "x");
                c.push(I32Sub);
                rect!(8, "height");
                c.push(call!(GRAPHICS, "fillRect", "(IIII)V"));
            }
        }
        _ => bail!("unknown highlight painter method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
