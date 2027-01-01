//! Delegate navigation to the glyph painter, retaining the bias on a miss.
use super::*;
use unjw_swing::api::{caret, text::TEXT_COMPONENT};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    ops!(l, class, m, n, c);
    if n == tv::GLYPH {
        let bad = l.allocate(class, BAD)?;
        let ctor = l
            .construct(
                class,
                &method(BAD, "<init>", "(Ljava/lang/String;I)V"),
                bad,
                bad,
            )?
            .context("glyph caret location")?;
        c.extend([
            LocalGet(1),
            I32Const(-1),
            I32LtS,
            LocalGet(1),
            LocalGet(0),
            call!(VIEW, "getDocument", GET_DOC),
            call!(DOC, "getLength", "()I"),
            I32GtS,
            I32Or,
            If(EMPTY),
            l.new_object(bad),
            LocalTee(6),
            lit!("invalid position"),
            LocalGet(1),
            Call(ctor),
            LocalGet(6),
            Throw(exceptions::TAG),
            End,
        ]);
        get!("painter", tv::PAINTER_TYPE);
        c.extend((0..=5).map(LocalGet));
        c.extend([call!(tv::PAINTER, k, tv::GLYPH_VISUAL), End]);
        return Ok(Body::new(vec![PAYLOAD], c));
    }
    let array = l.classes.load(v::BIASES)?;
    macro_rules! found {
        ($value:expr) => {{
            nonnull(6, l, &mut c);
            c.extend([LocalGet(6), cast(array), ArrayLen, I32Eqz, If(EMPTY)]);
            throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
            c.extend([End, LocalGet(6), cast(array), I32Const(0)]);
            bias!("Forward");
            c.extend([ArraySet(array), $value, Return]);
        }};
    }
    c.extend([
        LocalGet(1),
        call!(VIEW, "getStartOffset", "()I"),
        LocalSet(7),
        LocalGet(1),
        call!(VIEW, "getEndOffset", "()I"),
        LocalSet(8),
        LocalGet(5),
        I32Const(1),
        I32Eq,
        LocalGet(5),
        I32Const(5),
        I32Eq,
        I32Or,
        If(EMPTY),
        LocalGet(2),
        I32Const(-1),
        I32Ne,
        If(EMPTY),
        I32Const(-1),
        Return,
        End,
        LocalGet(1),
        call!(VIEW, "getContainer", v::HOST),
        LocalTee(9),
        RefTestNonNull(HeapType::Concrete(l.classes.load(TEXT_COMPONENT)?)),
        If(EMPTY),
        LocalGet(9),
        call!(TEXT_COMPONENT, "getCaret", caret::GET),
        LocalTee(9),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(9),
        Call(
            l.virtual_call(
                class,
                &method(
                    "javax/swing/text/Caret",
                    "getMagicCaretPosition",
                    "()Ljava/awt/Point;",
                ),
                true,
            )?
            .0,
        ),
        LocalTee(9),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(1),
    ]);
    let pt = "java/awt/Point";
    field(
        l.classes.load(pt)?,
        read_slot(l, class, m, pt, "x", "I")?,
        9,
        &mut c,
    );
    c.extend([
        F32ConvertI32S,
        F32Const(0f32.into()),
        LocalGet(4),
        LocalGet(6),
        call!(VIEW, "viewToModel", v::TO_MODEL),
        Return,
        End,
        End,
    ]);
    found!(LocalGet(7));
    c.extend([
        End,
        I32Const(-1),
        Return,
        End,
        LocalGet(5),
        I32Const(3),
        I32Ne,
        LocalGet(5),
        I32Const(7),
        I32Ne,
        I32And,
        If(EMPTY),
    ]);
    c.extend([
        lit!("Bad direction: "),
        LocalGet(5),
        stat!(STRING, "valueOf", "(I)Ljava/lang/String;"),
        call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
        LocalSet(9),
    ]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::IllegalArgumentException),
        LocalGet(9),
        &mut c,
    );
    c.extend([
        End,
        LocalGet(7),
        LocalGet(1),
        call!(VIEW, "getDocument", GET_DOC),
        call!(DOC, "getLength", "()I"),
        I32Eq,
        If(EMPTY),
        LocalGet(2),
        I32Const(-1),
        I32Eq,
        If(EMPTY),
    ]);
    found!(LocalGet(7));
    c.extend([
        End,
        I32Const(-1),
        Return,
        End,
        LocalGet(5),
        I32Const(3),
        I32Eq,
        If(EMPTY),
        LocalGet(2),
        I32Const(-1),
        I32Eq,
        If(EMPTY),
    ]);
    found!(LocalGet(7));
    c.extend([
        End,
        LocalGet(2),
        LocalGet(8),
        I32Eq,
        LocalGet(2),
        I32Const(1),
        I32Add,
        LocalTee(2),
        LocalGet(8),
        I32Eq,
        I32Or,
        If(EMPTY),
        I32Const(-1),
        Return,
        End,
        Else,
        LocalGet(2),
        LocalGet(7),
        I32Eq,
        If(EMPTY),
        I32Const(-1),
        Return,
        End,
        LocalGet(8),
        LocalGet(2),
        LocalGet(2),
        I32Const(-1),
        I32Eq,
        Select,
        I32Const(1),
        I32Sub,
        LocalSet(2),
        End,
    ]);
    found!(LocalGet(2));
    c.push(End);
    Ok(Body::new(vec![I, I, PAYLOAD], c))
}
