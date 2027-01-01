//! Interpret a text media type's charset parameter without lowercasing the value.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! string {
        ($k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method(STR, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    let substring = "(I)Ljava/lang/String;";
    let range = "(II)Ljava/lang/String;";
    c.extend([
        Block(E),
        Loop(E),
        LocalGet(1),
        I32Const(59),
        string!("indexOf", "(I)I"),
        LocalTee(2),
        I32Const(0),
        I32LtS,
        If(E),
        LocalGet(1),
        LocalSet(3),
        Else,
        LocalGet(1),
        I32Const(0),
        LocalGet(2),
        string!("substring", range),
        LocalSet(3),
        LocalGet(1),
        LocalGet(2),
        I32Const(1),
        I32Add,
        string!("substring", substring),
        LocalSet(1),
        End,
    ]);
    c.extend([
        LocalGet(3),
        I32Const(61),
        string!("indexOf", "(I)I"),
        LocalTee(4),
        I32Const(0),
        I32GtS,
        If(E),
        LocalGet(3),
        I32Const(0),
        LocalGet(4),
        string!("substring", range),
        string!("trim", MIME),
        lit!("charset"),
        string!("equalsIgnoreCase", "(Ljava/lang/String;)Z"),
        If(E),
    ]);
    c.extend([
        LocalGet(3),
        LocalGet(4),
        I32Const(1),
        I32Add,
        string!("substring", substring),
        string!("trim", MIME),
        LocalTee(3),
        string!("length", "()I"),
        LocalTee(4),
        I32Const(1),
        I32GtS,
        If(E),
        LocalGet(3),
        I32Const(0),
        string!("charAt", "(I)C"),
        I32Const(34),
        I32Eq,
        LocalGet(3),
        LocalGet(4),
        I32Const(1),
        I32Sub,
        string!("charAt", "(I)C"),
        I32Const(34),
        I32Eq,
        I32And,
        If(E),
        LocalGet(3),
        I32Const(1),
        LocalGet(4),
        I32Const(1),
        I32Sub,
        string!("substring", range),
        LocalSet(3),
        End,
        End,
    ]);
    c.extend([
        LocalGet(3),
        string!("length", "()I"),
        If(E),
        LocalGet(0),
        lit!("charset"),
        LocalGet(3),
        Call(
            l.virtual_call(
                class,
                &method(
                    C,
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V",
                ),
                false,
            )?
            .0,
        ),
        Return,
        End,
        End,
        End,
        LocalGet(2),
        I32Const(0),
        I32GeS,
        BrIf(0),
        End,
        End,
        End,
    ]);
    Ok(Body::new(vec![ValType::I32, PAYLOAD, ValType::I32], c))
}
