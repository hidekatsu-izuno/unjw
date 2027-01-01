use super::*;
const SB: &str = "java/lang/StringBuilder";
const APPEND: &str = "(Ljava/lang/Object;)Ljava/lang/StringBuilder;";
const APPEND_STR: &str = "(Ljava/lang/String;)Ljava/lang/StringBuilder;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let locals = vec![PAYLOAD, PAYLOAD, I];
    ops!(l, class, m, n, c);
    macro_rules! text {
        ($s:expr) => {
            c.extend([lit!($s), call!(SB, "append", APPEND_STR)])
        };
    }
    make!(SB, 1);
    c.extend([
        LocalGet(0),
        Call(
            l.special_call(class, &method(OBJECT, "toString", laf::GET_TEXT), false)?
                .0,
        ),
        call!(SB, "append", APPEND_STR),
    ]);
    if n == INFO {
        text!(",state=");
        get!("state", "I");
        c.push(call!(SB, "append", "(I)Ljava/lang/StringBuilder;"));
        text!(",font=");
        get!("font", api::FONT);
        c.push(call!(SB, "append", APPEND));
        text!(",");
        c.push(W::Drop);
        get!("colors", api::COLORS_REF);
        c.extend([LocalTee(2), RefIsNull, I32Eqz, If(E), LocalGet(1)]);
        text!("colors=");
        c.extend([
            LocalGet(2),
            static_call!(
                "java/util/Arrays",
                "asList",
                "([Ljava/lang/Object;)Ljava/util/List;"
            ),
            call!(SB, "append", APPEND),
        ]);
        text!(",");
        c.extend([W::Drop, End]);
    } else {
        for (key, ty) in [
            ("data", api::DATA),
            ("font", api::FONT),
            ("insets", api::INSETS),
            ("synthGraphics", api::GRAPHICS_REF),
            ("painter", api::PAINTER_REF),
        ] {
            text!(format!(",{key}="));
            get!(key, ty);
            c.push(call!(SB, "append", APPEND));
        }
        let arr = l.classes.load(api::STATES)?;
        c.push(W::Drop);
        get!("states", api::STATES);
        c.extend([LocalTee(2), RefIsNull, I32Eqz, If(E), LocalGet(1)]);
        text!(",states[");
        c.extend([
            W::Drop,
            Block(E),
            Loop(E),
            LocalGet(3),
            LocalGet(2),
            cast(arr),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(1),
            LocalGet(2),
            cast(arr),
            LocalGet(3),
            ArrayGet(arr),
            call!(SB, "append", APPEND),
        ]);
        text!(",");
        c.extend([
            W::Drop,
            LocalGet(3),
            I32Const(1),
            I32Add,
            LocalSet(3),
            Br(0),
            End,
            End,
            LocalGet(1),
        ]);
        text!("]");
        c.extend([W::Drop, End]);
    }
    c.extend([LocalGet(1), call!(SB, "toString", laf::GET_TEXT), End]);
    Ok(Body::new(locals, c))
}
