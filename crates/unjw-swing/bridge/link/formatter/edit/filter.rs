//! Rebuild the proposed string before modifying a restricted input. Even
//! when invalid input is allowed, keep isEditValid and automatic commits
//! synchronized with changes accepted by the document.
use super::*;
const STR: &str = "java/lang/String";
const SLICE: &str = "(II)Ljava/lang/String;";
const CONCAT: &str = "(Ljava/lang/String;)Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! valid {
        ($v:expr) => {
            c.extend([
                LocalGet(6),
                I32Const($v),
                call!(DEFAULT_FORMAT, "markEditValid", "(Z)V"),
            ])
        };
    }
    let formatter = slot(l, class, m, n, "formatter", x::DF)?;
    match k {
        "<init>" => c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, formatter),
        ]),
        "insertString" | "remove" => {
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
            if k == "remove" {
                c.extend([LocalGet(3), RefNull(NULL_REF), RefNull(NULL_REF)]);
            } else {
                c.extend([I32Const(0), LocalGet(3), LocalGet(4)]);
            }
            c.push(call!(n, "replace", &doc::callback(text::REPLACE)));
        }
        "replace" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
            field(class, formatter, 0, &mut c);
            c.extend([
                LocalTee(6),
                call!(DEFAULT_FORMAT, "editingField", x::READ_FIELD),
                LocalTee(7),
                call!(TEXT_COMPONENT, "getText", READ),
                LocalSet(8),
                LocalGet(4),
                RefIsNull,
                If(EMPTY),
                lit(l, ""),
                LocalSet(4),
                End,
                LocalGet(4),
                call!(STR, "length", "()I"),
                LocalSet(10),
            ]);
            masked(l, class, &mut c)?;
            c.extend([
                LocalGet(6),
                call!(DEFAULT_FORMAT, "getOverwriteMode", "()Z"),
                LocalGet(7),
                call!(TEXT_COMPONENT, "getSelectedText", READ),
                RefIsNull,
                I32And,
                If(EMPTY),
                LocalGet(3),
                LocalGet(10),
                I32LtS,
                If(EMPTY),
                LocalGet(10),
                LocalSet(3),
                End,
                LocalGet(8),
                call!(STR, "length", "()I"),
                LocalGet(2),
                I32Sub,
                LocalTee(11),
                LocalGet(3),
                I32LtS,
                If(EMPTY),
                LocalGet(11),
                LocalSet(3),
                End,
                End,
                LocalGet(6),
                call!(DEFAULT_FORMAT, "getAllowsInvalid", "()Z"),
                I32Eqz,
                If(EMPTY),
            ]);
            start(&mut c);
            c.extend([
                LocalGet(6),
                LocalGet(8),
                I32Const(0),
                LocalGet(2),
                call!(STR, "substring", SLICE),
                LocalGet(4),
                call!(STR, "concat", CONCAT),
                LocalGet(8),
                LocalGet(2),
                LocalGet(3),
                I32Add,
                call!(STR, "substring", "(I)Ljava/lang/String;"),
                call!(STR, "concat", CONCAT),
                call!(FORMATTER, "stringToValue", PARSE),
                W::Drop,
            ]);
            parse_error(l, 9, &mut c)?;
            c.extend([
                LocalGet(6),
                call!(DEFAULT_FORMAT, "rejectEdit", "()V"),
                Return,
                End,
                End,
                End,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                call!(doc::BYPASS, "replace", text::REPLACE),
            ]);
            start(&mut c);
            c.extend([
                LocalGet(6),
                call!(DEFAULT_FORMAT, "getCommitsOnValidEdit", "()Z"),
                If(EMPTY),
                LocalGet(7),
                call!(FORMATTED, "commitEdit", "()V"),
                Else,
                LocalGet(6),
                call!(DEFAULT_FORMAT, "getAllowsInvalid", "()Z"),
                If(EMPTY),
                LocalGet(6),
                LocalGet(7),
                call!(TEXT_COMPONENT, "getText", READ),
                call!(FORMATTER, "stringToValue", PARSE),
                W::Drop,
                End,
                End,
            ]);
            valid!(1);
            parse_error(l, 9, &mut c)?;
            valid!(0);
            c.push(End);
            c.extend([
                LocalGet(7),
                LocalGet(2),
                LocalGet(10),
                I32Add,
                call!(TEXT_COMPONENT, "setCaretPosition", "(I)V"),
            ]);
        }
        _ => bail!("unknown formatter filter {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn masked<R: Read + Seek>(l: &mut Linker<R>, class: u32, c: &mut Vec<W<'static>>) -> Result<()> {
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    let chars = l.classes.load("[C")?;
    c.extend([
        LocalGet(6),
        RefTestNonNull(HeapType::Concrete(l.classes.load(MASK)?)),
        LocalGet(6),
        call!(DEFAULT_FORMAT, "getAllowsInvalid", "()Z"),
        I32Eqz,
        I32And,
        If(EMPTY),
    ]);
    for i in [8, 4] {
        c.extend([LocalGet(i), call!(STR, "toCharArray", "()[C"), cast(chars)]);
    }
    for key in [
        "getMask",
        "getValidCharacters",
        "getInvalidCharacters",
        "getPlaceholder",
    ] {
        c.extend([
            LocalGet(6),
            call!(MASK, key, READ),
            LocalTee(9),
            RefIsNull,
            If(BlockType::Result(PAYLOAD)),
            RefNull(NULL_REF),
            Else,
            LocalGet(9),
            call!(STR, "toCharArray", "()[C"),
            End,
            RefCastNullable(HeapType::Concrete(chars)),
        ]);
    }
    c.extend([
        LocalGet(6),
        call!(MASK, "getPlaceholderCharacter", "()C"),
        LocalGet(6),
        call!(DEFAULT_FORMAT, "getOverwriteMode", "()Z"),
        LocalGet(7),
        call!(TEXT_COMPONENT, "getSelectionStart", "()I"),
        LocalGet(2),
        I32Ne,
        I32Const(1),
        I32Shl,
        I32Or,
        LocalGet(2),
        LocalGet(3),
        Call(l.import(Import::SwingMaskEdit)),
        LocalSet(10),
        Call(l.call(
            class,
            &method(STR, "valueOf", "([C)Ljava/lang/String;"),
            false,
        )?),
        LocalSet(4),
        LocalGet(10),
        I32Const(0),
        I32LtS,
        If(EMPTY),
        LocalGet(6),
        call!(DEFAULT_FORMAT, "rejectEdit", "()V"),
        Return,
        End,
        I32Const(0),
        LocalSet(2),
        LocalGet(8),
        call!(STR, "length", "()I"),
        LocalSet(3),
        Else,
    ]);
    Ok(())
}
