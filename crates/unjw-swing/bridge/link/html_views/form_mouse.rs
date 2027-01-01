//! Submit image buttons with the encoded input name and the local click position.
use super::*;
use hv::form_mouse as mouse;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    if m.name == "<init>" {
        put!("this$0", mouse::OWNER, LocalGet(1));
    } else {
        locals.extend([PAYLOAD, PAYLOAD]);
        get!("this$0", mouse::OWNER);
        c.extend([
            LocalTee(2),
            call!(VIEW, "getElement", v::GET_ELEMENT),
            call!(ELEMENT, "getAttributes", tv::ATTR),
        ]);
        key!(h::ATTRIBUTE, "NAME", h::ATTRIBUTE_TYPE);
        let concat = call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
        c.extend([
            call!(a::ATTR, "getAttribute", a::GET),
            LocalTee(3),
            RefIsNull,
            If(E),
            lit!(""),
            LocalSet(3),
            Else,
            LocalGet(3),
            call!(STR, "isEmpty", "()Z"),
            I32Eqz,
            If(E),
            LocalGet(3),
            stat!(
                "java/net/URLEncoder",
                "encode",
                "(Ljava/lang/String;)Ljava/lang/String;"
            ),
            lit!("."),
            concat.clone(),
            LocalSet(3),
            End,
            End,
            LocalGet(2),
            LocalGet(3),
            lit!("x="),
            concat.clone(),
            LocalGet(1),
            call!("java/awt/event/MouseEvent", "getX", "()I"),
            stat!(STR, "valueOf", "(I)Ljava/lang/String;"),
            concat.clone(),
            lit!("&"),
            concat.clone(),
            LocalGet(3),
            concat.clone(),
            lit!("y="),
            concat.clone(),
            LocalGet(1),
            call!("java/awt/event/MouseEvent", "getY", "()I"),
            stat!(STR, "valueOf", "(I)Ljava/lang/String;"),
            concat,
            call!(hv::FORM, "imageSubmit", "(Ljava/lang/String;)V"),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
