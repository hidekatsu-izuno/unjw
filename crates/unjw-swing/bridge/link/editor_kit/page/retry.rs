//! Buffer the beginning of a page for a charset directive. Reopen only when
//! the parser has consumed more than the read-ahead limit.
use super::*;
const BUFFER: &str = "java/io/BufferedInputStream";
const INPUT: &str = "java/io/InputStream";
const BOOL: &str = "java/lang/Boolean";
const IGNORE: &str = "IgnoreCharsetDirective";
const LIMIT: i32 = 10 * 1024;
const CHANGE: &str = unjw_swing::api::html_parser::CHANGED;
macro_rules! call {
    ($l:expr,$from:expr,$t:expr,$k:expr,$d:expr) => {
        Call($l.virtual_call($from, &method($t, $k, $d), $t == DOC)?.0)
    };
}
macro_rules! lit {
    ($l:expr,$s:expr) => {
        Call($l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
    };
}
pub(super) fn prepare<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let id = l.allocate(class, BUFFER)?;
    let init = l
        .construct(
            class,
            &method(BUFFER, "<init>", "(Ljava/io/InputStream;I)V"),
            id,
            id,
        )?
        .context("HTML input buffer")?;
    c.extend([
        LocalGet(3),
        lit!(l, IGNORE),
        call!(
            l,
            class,
            DOC,
            "getProperty",
            "(Ljava/lang/Object;)Ljava/lang/Object;"
        ),
        LocalTee(6),
        RefIsNull,
        If(BlockType::Result(ValType::I32)),
        I32Const(0),
        Else,
        LocalGet(6),
        call!(l, class, BOOL, "booleanValue", "()Z"),
        End,
        I32Eqz,
        If(E),
    ]);
    c.extend([
        l.new_object(id),
        LocalTee(6),
        LocalGet(1),
        I32Const(LIMIT),
        Call(init),
        LocalGet(6),
        LocalTee(1),
        I32Const(LIMIT),
        call!(l, class, INPUT, "mark", "(I)V"),
        Else,
        RefNull(NULL_REF),
        LocalSet(6),
        End,
    ]);
    Ok(())
}
pub(super) fn retry<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        LocalGet(4),
        RefTestNonNull(HeapType::Concrete(l.classes.load(CHANGE)?)),
        LocalGet(6),
        RefIsNull,
        I32Eqz,
        I32And,
        If(E),
        LocalGet(4),
        call!(l, class, CHANGE, "getCharSetSpec", MIME),
        LocalSet(6),
        LocalGet(4),
        call!(l, class, CHANGE, "keyEqualsCharSet", "()Z"),
        If(E),
    ]);
    c.extend([
        LocalGet(0),
        lit!(l, "charset"),
        LocalGet(6),
        call!(
            l,
            class,
            C,
            "putClientProperty",
            "(Ljava/lang/Object;Ljava/lang/Object;)V"
        ),
        Else,
        LocalGet(0),
        LocalGet(6),
        Call(
            l.special_call(
                class,
                &method(PANE, "setCharsetFromContentTypeParameters", SINGLE),
                false,
            )?
            .0,
        ),
        End,
    ]);
    c.push(Block(E));
    exceptions::open_catch(c);
    c.extend([LocalGet(1), call!(l, class, INPUT, "reset", "()V"), Br(2)]);
    exceptions::close_catch(c);
    c.extend([
        LocalTee(6),
        RefTestNonNull(HeapType::Concrete(l.exception(Builtin::IOException))),
        I32Eqz,
        If(E),
        LocalGet(6),
        Throw(exceptions::TAG),
        End,
        LocalGet(1),
        call!(l, class, INPUT, "close", "()V"),
    ]);
    c.extend([
        LocalGet(3),
        lit!(l, STREAM),
        call!(
            l,
            class,
            DOC,
            "getProperty",
            "(Ljava/lang/Object;)Ljava/lang/Object;"
        ),
        LocalTee(6),
        RefIsNull,
        If(E),
        LocalGet(4),
        Throw(exceptions::TAG),
        End,
        LocalGet(6),
        call!(
            l,
            class,
            URL,
            "openConnection",
            "()Ljava/net/URLConnection;"
        ),
        call!(l, class, CONN, "getInputStream", "()Ljava/io/InputStream;"),
        LocalSet(1),
        End,
    ]);
    c.extend([
        LocalGet(3),
        I32Const(0),
        LocalGet(3),
        call!(l, class, DOC, "getLength", "()I"),
        call!(l, class, DOC, "remove", "(II)V"),
        LocalGet(3),
        lit!(l, IGNORE),
        I32Const(1),
        Call(l.call(
            class,
            &method(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
            false,
        )?),
        call!(
            l,
            class,
            DOC,
            "putProperty",
            "(Ljava/lang/Object;Ljava/lang/Object;)V"
        ),
        LocalGet(0),
        LocalGet(1),
        LocalGet(3),
        call!(l, class, PANE, "read", pg::LOAD),
        Return,
        End,
    ]);
    Ok(())
}
