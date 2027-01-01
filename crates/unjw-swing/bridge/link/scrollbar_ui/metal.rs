use super::*;
use unjw_swing::api::{
    component::ABSTRACT_BUTTON, icon_factory as icons, laf::METAL, metal_borders as b,
    metal_theme as t,
};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let button = n == u::BUTTON;
    let track = m.name == "paintTrack";
    let flags = if button { 2 } else { 4 };
    let mut locals = vec![I];
    ops!(l, class, m, c, 0);
    macro_rules! flag {
        ($bit:expr) => {
            c.extend([
                I32Const($bit),
                I32Mul,
                LocalGet(flags),
                I32Or,
                LocalSet(flags),
            ])
        };
    }
    let component = if button { 0 } else { 2 };
    c.extend([LocalGet(component), call!(AWT, "isEnabled", "()Z")]);
    flag!(b::ENABLED);
    field(
        class,
        read_slot(l, class, m, n, "isFreeStanding", "Z")?,
        0,
        &mut c,
    );
    flag!(u::FREE_STANDING);
    c.extend([
        stat!(METAL, "getCurrentTheme", t::CURRENT),
        RefTestNonNull(HeapType::Concrete(l.classes.load(t::OCEAN)?)),
        I32Eqz,
    ]);
    flag!(icons::STEEL);
    if button {
        c.extend([
            LocalGet(0),
            call!(ABSTRACT_BUTTON, "getModel", "()Ljavax/swing/ButtonModel;"),
            Call(
                l.virtual_call(
                    class,
                    &method("javax/swing/ButtonModel", "isPressed", "()Z"),
                    true,
                )?
                .0,
            ),
        ]);
        flag!(b::PRESSED);
        c.extend([
            LocalGet(1),
            LocalGet(0),
            call!(ARROW, "getDirection", "()I"),
            LocalGet(flags),
            I32Const(0),
            I32Const(0),
            LocalGet(0),
            call!(AWT, "getWidth", "()I"),
            LocalGet(0),
            call!(AWT, "getHeight", "()I"),
        ]);
    } else {
        let r = l.classes.load(RECT)?;
        macro_rules! xy {
            ($i:expr,$key:expr) => {
                field(r, read_slot(l, class, m, RECT, $key, "I")?, $i, &mut c)
            };
        }
        c.extend([LocalGet(2), call!(BAR, "getOrientation", "()I"), I32Eqz]);
        flag!(b::HORIZONTAL);
        c.extend([
            LocalGet(2),
            call!(
                AWT,
                "getComponentOrientation",
                "()Ljava/awt/ComponentOrientation;"
            ),
            call!(ORIENT, "isLeftToRight", "()Z"),
            I32Eqz,
        ]);
        flag!(b::RTL);
        c.push(LocalGet(1));
        if track {
            locals.push(PAYLOAD);
            get!("thumbRect", u::RECT);
            c.extend([
                LocalSet(5),
                LocalGet(2),
                call!(BAR, "getValue", "()I"),
                LocalGet(2),
                call!(BAR, "getMaximum", "()I"),
                I32Eq,
                If(INT),
                I32Const(i32::MIN),
                Else,
                LocalGet(2),
                call!(BAR, "getOrientation", "()I"),
                If(INT),
            ]);
            xy!(5, "y");
            xy!(5, "height");
            c.extend([I32Add, Else]);
            xy!(5, "x");
            xy!(5, "width");
            c.extend([I32Add, End, End]);
        } else {
            c.push(I32Const(0));
        }
        c.extend([
            LocalGet(flags),
            I32Const(if track { u::TRACK_PART } else { u::THUMB_PART }),
            I32Or,
        ]);
        for key in ["x", "y", "width", "height"] {
            xy!(3, key);
        }
    }
    c.push(RefFunc(l.call(
        class,
        &method(b::FACTORY, "color", b::RGB),
        false,
    )?));
    for (key, d) in [
        ("setColor", "(Ljava/awt/Color;)V"),
        ("drawLine", u::AREA),
        ("fillRect", u::AREA),
        ("drawRect", u::AREA),
    ] {
        c.push(RefFunc(
            l.virtual_call(class, &method("java/awt/Graphics", key, d), false)?
                .0,
        ));
    }
    c.extend([Call(l.import(Import::SwingMetalScroll)), End]);
    Ok(Body::new(locals, c))
}
