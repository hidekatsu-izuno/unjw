//! Parsing of annotation value strings in the compiler's declaration stream.
use super::*;
const BUILDER: &str = "java/lang/StringBuilder";

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(STATIC, "parts", &[STR], LIST, parts)?;
    b.return_signature(LIST, "Ljava/lang/String;");
    b.method(STATIC, "unquote", &[STR], STR, unquote)
}

// Split only at top-level commas. Quoted characters and nested values can
// themselves contain delimiters.
fn parts(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(1, LIST)?;
    let (depth, begin, quote, i, c) = (2, 3, 4, 5, 6);
    for local in depth..=c {
        m.int_local(local, 0)?;
    }
    let start = m.loop_start()?;
    m.load(i)?;
    m.length(0)?;
    let done = m.branch(0xa2)?;
    m.char_at(0, i)?;
    m.store(c, "I")?;
    m.load(quote)?;
    let outside = m.branch(FALSE)?;
    m.load(c)?;
    m.integer(92)?;
    let plain = m.branch(0xa0)?;
    m.step(i, 1)?;
    let mut next = vec![m.branch(0xa7)?];
    m.join(&[plain])?;
    m.load_all(&[c, quote])?;
    next.push(m.branch(0xa0)?);
    m.int_local(quote, 0)?;
    next.push(m.branch(0xa7)?);
    m.join(&[outside])?;
    for (a, b, delta) in [(34, 39, 0), (40, 123, 1), (41, 125, -1)] {
        m.load(c)?;
        m.integer(a)?;
        let first = m.branch(0x9f)?;
        m.load(c)?;
        m.integer(b)?;
        let other = m.branch(0xa0)?;
        m.join(&[first])?;
        if delta == 0 {
            m.load(c)?;
            m.store(quote, "I")?;
        } else {
            m.step(depth, delta)?;
        }
        next.push(m.branch(0xa7)?);
        m.join(&[other])?;
    }
    m.load(c)?;
    m.integer(',' as i32)?;
    next.push(m.branch(0xa0)?);
    m.load(depth)?;
    next.push(m.branch(TRUE)?);
    m.load_all(&[1, 0, begin, i])?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.call(STR, "trim", &[], STR)?;
    m.change(LIST, "add")?;
    m.load(i)?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.store(begin, "I")?;
    m.join(&next)?;
    m.step(i, 1)?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.load_all(&[0, begin])?;
    m.call(STR, "substring", &["I"], STR)?;
    m.call(STR, "trim", &[], STR)?;
    m.store(7, STR)?;
    m.load(7)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let empty = m.branch(TRUE)?;
    m.load_all(&[1, 7])?;
    m.change(LIST, "add")?;
    m.join(&[empty])?;
    m.load(1)?;
    m.ret(LIST)
}
fn unquote(m: &mut Method) -> Result<()> {
    m.create(BUILDER)?;
    m.store(1, BUILDER)?;
    let (i, c, index) = (2, 3, 4);
    m.int_local(i, 1)?;
    m.int_local(c, 0)?;
    m.int_local(index, 0)?;
    let start = m.loop_start()?;
    m.load(i)?;
    m.length(0)?;
    m.integer(1)?;
    m.op(0x64, 2, 1)?;
    let done = m.branch(0xa2)?;
    m.char_at(0, i)?;
    m.store(c, "I")?;
    m.load(c)?;
    m.integer(92)?;
    let plain = m.branch(0xa0)?;
    m.step(i, 1)?;
    m.char_at(0, i)?;
    m.store(c, "I")?;
    m.load(c)?;
    m.integer('u' as i32)?;
    let escaped = m.branch(0xa0)?;
    m.load(0)?;
    for offset in [1, 5] {
        m.load(i)?;
        m.integer(offset)?;
        m.op(0x60, 2, 1)?;
    }
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.integer(16)?;
    m.static_call("java/lang/Integer", "parseInt", &[STR, "I"], "I")?;
    m.op(0x92, 1, 1)?;
    m.store(c, "I")?;
    m.step(i, 4)?;
    let unicode = m.branch(0xa7)?;
    m.join(&[escaped])?;
    m.literal("nrtbf")?;
    m.load(c)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(index, "I")?;
    m.load(index)?;
    let literal = m.branch(0x9b)?;
    m.literal("\n\r\t\u{8}\u{c}")?;
    m.load(index)?;
    m.call(STR, "charAt", &["I"], "C")?;
    m.store(c, "I")?;
    m.join(&[plain, unicode, literal])?;
    m.load_all(&[1, c])?;
    m.call(BUILDER, "append", &["C"], BUILDER)?;
    m.pop()?;
    m.step(i, 1)?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.load(1)?;
    m.text()?;
    m.ret(STR)
}
