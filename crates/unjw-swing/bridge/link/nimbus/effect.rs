//! Each scratch buffer is held softly and only grows while retained.
use super::*;
use nb::effect::{BUFFERS, SOFT};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let mut c = vec![];
    ops!(l, class, m, n, c);
    if m.name == "<init>" {
        return Ok(Body::new(vec![], vec![End]));
    }
    let (name, _, sig) = BUFFERS
        .into_iter()
        .find(|(_, k, _)| *k == m.name)
        .context("Nimbus effect buffer")?;
    let arr = l.classes.load(&sig[3..])?;
    let ty = "java/lang/ref/SoftReference";
    let id = l.allocate(class, ty)?;
    let init = l
        .construct(
            class,
            &method(ty, "<init>", "(Ljava/lang/Object;)V"),
            id,
            id,
        )?
        .context("Nimbus buffer reference")?;
    get!(name, SOFT);
    c.extend([
        LocalTee(2),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(2),
        call!(ty, "get", "()Ljava/lang/Object;"),
        LocalTee(3),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(3),
        cast(arr),
        ArrayLen,
        LocalGet(1),
        I32GeS,
        If(EMPTY),
        LocalGet(3),
        Return,
        End,
        End,
        End,
        LocalGet(1),
        I32Const(0),
        I32LtS,
        If(EMPTY),
    ]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::NegativeArraySizeException),
        lit!("Negative array size"),
        &mut c,
    );
    c.extend([
        End,
        LocalGet(1),
        l.new_array(arr),
        LocalSet(3),
        l.new_object(id),
        LocalTee(2),
        LocalGet(3),
        Call(init),
    ]);
    put!(name, SOFT, LocalGet(2));
    c.extend([LocalGet(3), End]);
    Ok(Body::new(vec![PAYLOAD, PAYLOAD], c))
}
