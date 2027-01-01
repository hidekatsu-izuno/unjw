//! Forward Synth callbacks to application Painter objects, preserving the
//! origin, clip and translation on the original graphics.
use super::*;
const GRAPHICS: &str = "java/awt/Graphics";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    if k == "<init>" {
        put!("style", s::STYLE_REF, LocalGet(1));
    } else {
        let idx = match m.descriptor.as_str() {
            s::TAB => 9,
            s::ORIENT => 8,
            _ => 7,
        };
        locals.extend([PAYLOAD, PAYLOAD]);
        let getter = if k.ends_with("Background") {
            c.extend([
                LocalGet(1),
                call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                call!("java/awt/Component", "getBackground", "()Ljava/awt/Color;"),
                LocalTee(idx),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(idx),
                call!(COLOR, "getAlpha", "()I"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                End,
            ]);
            "getBackgroundPainter"
        } else if k.ends_with("Border") {
            "getBorderPainter"
        } else {
            "getForegroundPainter"
        };
        get!("style", s::STYLE_REF);
        c.extend([
            LocalGet(1),
            call!(nb::STYLE, getter, nb::PAINTER),
            LocalTee(idx),
            RefIsNull,
            If(EMPTY),
            Return,
            End,
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            LocalGet(5),
            LocalGet(6),
            call!(GRAPHICS, "create", "(IIII)Ljava/awt/Graphics;"),
            LocalSet(idx + 1),
            LocalGet(idx),
            LocalGet(idx + 1),
            LocalGet(1),
            call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
            LocalGet(5),
            LocalGet(6),
            Call(
                l.virtual_call(
                    class,
                    &method(
                        "javax/swing/Painter",
                        "paint",
                        "(Ljava/awt/Graphics2D;Ljava/lang/Object;II)V",
                    ),
                    true,
                )?
                .0,
            ),
            LocalGet(idx + 1),
            call!(GRAPHICS, "dispose", "()V"),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
