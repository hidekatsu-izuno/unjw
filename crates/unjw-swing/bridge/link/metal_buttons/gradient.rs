//! Render the vertical bands on a copy of Graphics so custom painting sees
//! the original paint and clipping state.
use super::*;
use unjw_swing::api::{
    metal_toolbar::FIND,
    toolbar::{BAR as TOOLBAR, METAL},
};
const G2: &str = "java/awt/Graphics2D";
const LIST: &str = "java/util/List";
const GRADIENT: &str = "java/awt/GradientPaint";
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, MODEL | LIST))?
                    .0,
            )
        };
    }
    macro_rules! model {
        ($k:expr) => {
            c.extend([
                LocalGet(2),
                call!(B, "getModel", GET_MODEL),
                call!(MODEL, $k, "()Z"),
            ])
        };
    }
    if n == METAL {
        require(l, 1, "graphics must be non-null", &mut c);
    } else if n == BAR {
        require(l, 1, "Graphics must be non-null", &mut c);
    }
    c.extend([
        Block(E),
        LocalGet(2),
        call!(AWT, "getBackground", GET_COLOR),
    ]);
    let resource = l.classes.load(unjw_swing::api::resources::RESOURCE)?;
    l.type_test(resource, &mut c);
    c.extend([I32Eqz, BrIf(0)]);
    if matches!(n, BAR | METAL) {
        if n == METAL {
            c.extend([
                LocalGet(2),
                call!(TOOLBAR, "getOrientation", "()I"),
                BrIf(0),
            ]);
        }
        c.extend([LocalGet(2), call!(JC, "isOpaque", "()Z"), I32Eqz, BrIf(0)]);
    } else {
        c.extend([
            LocalGet(2),
            call!(B, "isContentAreaFilled", "()Z"),
            I32Eqz,
            BrIf(0),
            LocalGet(2),
            call!(AWT, "isEnabled", "()Z"),
            I32Eqz,
            BrIf(0),
            LocalGet(2),
            call!(AWT, "getParent", "()Ljava/awt/Container;"),
            RefTestNonNull(HeapType::Concrete(
                l.classes.load(unjw_swing::api::toolbar::BAR)?,
            )),
            If(E),
        ]);
        model!("isRollover");
        if n == TOGGLE {
            model!("isSelected");
            c.push(I32Or);
        }
        c.extend([I32Eqz, BrIf(1), Else]);
        model!("isArmed");
        c.push(BrIf(1));
        model!("isPressed");
        c.extend([BrIf(1), End]);
    }
    let key = match n {
        METAL | BAR => "MenuBar.gradient",
        TOGGLE => "ToggleButton.gradient",
        _ => "Button.gradient",
    };
    c.extend([
        Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1),
        Call(l.call(
            class,
            &method(MANAGER, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
            false,
        )?),
        LocalTee(3),
        RefIsNull,
        BrIf(0),
        LocalGet(1),
        RefTestNonNull(HeapType::Concrete(l.classes.load(G2)?)),
        I32Eqz,
        BrIf(0),
        LocalGet(2),
        call!(AWT, "getWidth", "()I"),
        LocalTee(4),
        I32Const(0),
        I32GtS,
        LocalGet(2),
        call!(AWT, "getHeight", "()I"),
        LocalTee(5),
        I32Const(0),
        I32GtS,
        I32And,
        If(E),
    ]);
    if matches!(n, METAL | BAR) {
        c.extend([
            LocalGet(2),
            Call(l.call(class, &method(METAL, "gradientPartner", FIND), false)?),
            LocalTee(15),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(15),
            call!(AWT, "getHeight", "()I"),
            LocalTee(16),
            LocalGet(5),
            I32Add,
            LocalSet(5),
            End,
        ]);
    }
    for i in 0..5 {
        c.extend([
            LocalGet(3),
            I32Const(i),
            call!(LIST, "get", "(I)Ljava/lang/Object;"),
        ]);
        if i < 2 {
            c.extend([
                call!("java/lang/Number", "floatValue", "()F"),
                LocalGet(5),
                F32ConvertI32S,
                F32Mul,
                I32TruncSatF32S,
            ]);
        }
        c.push(LocalSet(6 + i as u32));
    }
    c.extend([
        LocalGet(1),
        call!(G, "create", "()Ljava/awt/Graphics;"),
        LocalSet(11),
    ]);
    if n == METAL {
        c.extend([
            LocalGet(11),
            I32Const(0),
            I32Const(0),
            LocalGet(16),
            I32Sub,
            call!(G, "translate", "(II)V"),
        ]);
    }
    let ty = l.allocate(class, GRADIENT)?;
    let init = l
        .construct(
            class,
            &method(
                GRADIENT,
                "<init>",
                "(FFLjava/awt/Color;FFLjava/awt/Color;Z)V",
            ),
            ty,
            ty,
        )?
        .context("metal gradient")?;
    // Boundaries are cumulative. A solid middle section can have zero height.
    for (i, (start, end)) in [(8, 9), (9, 9), (9, 8), (8, 10)].into_iter().enumerate() {
        if i == 3 {
            c.push(LocalGet(5));
        } else {
            c.extend([LocalGet(13), LocalGet(if i == 1 { 7 } else { 6 }), I32Add]);
        }
        c.extend([LocalTee(14), LocalGet(13), I32GtS, If(E), LocalGet(11)]);
        if start == end {
            c.extend([LocalGet(start), call!(G, "setColor", SET_COLOR)]);
        } else {
            c.extend([
                l.new_object(ty),
                LocalTee(12),
                I32Const(0),
                F32ConvertI32S,
                LocalGet(13),
                F32ConvertI32S,
                LocalGet(start),
                I32Const(0),
                F32ConvertI32S,
                LocalGet(14),
                F32ConvertI32S,
                LocalGet(end),
                I32Const(1),
                Call(init),
                LocalGet(12),
                call!(G2, "setPaint", "(Ljava/awt/Paint;)V"),
            ]);
        }
        c.extend([
            LocalGet(11),
            I32Const(0),
            LocalGet(13),
            LocalGet(4),
            LocalGet(14),
            LocalGet(13),
            I32Sub,
            call!(G, "fillRect", "(IIII)V"),
            End,
            LocalGet(14),
            LocalSet(13),
        ]);
    }
    c.extend([LocalGet(11), call!(G, "dispose", "()V"), End]);
    if n == METAL {
        c.extend([
            LocalGet(0),
            LocalGet(15),
            Call(
                l.special_call(
                    class,
                    &method(METAL, "setLastMenuBar", "(Ljavax/swing/JMenuBar;)V"),
                    false,
                )?
                .0,
            ),
        ]);
    }
    c.extend([
        LocalGet(0),
        LocalGet(1),
        LocalGet(2),
        call!(UI, "paint", ui::PAINT),
        Return,
        End,
    ]);
    if n == METAL {
        c.extend([
            LocalGet(0),
            RefNull(NULL_REF),
            Call(
                l.special_call(
                    class,
                    &method(METAL, "setLastMenuBar", "(Ljavax/swing/JMenuBar;)V"),
                    false,
                )?
                .0,
            ),
        ]);
    }
    c.extend([
        LocalGet(0),
        LocalGet(1),
        LocalGet(2),
        Call(
            l.special_call(class, &method(UI, "update", ui::PAINT), false)?
                .0,
        ),
        End,
    ]);
    Ok(Body::new(
        vec![
            PAYLOAD, I, I, I, I, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I, PAYLOAD, I,
        ],
        c,
    ))
}
