//! Match the selected calendar field by its DateFormat attributes, rather
//! than by parsing the user's localized date string.
use super::*;
use unjw_swing::api::{formatter as f, text::TEXT_COMPONENT as TEXT};
const CAL: &str = "java/util/Calendar";
const FIELD: &str = "java/text/DateFormat$Field";
const ITER: &str = "java/text/AttributedCharacterIterator";
const CI: &str = "java/text/CharacterIterator";
const ATTR: &str = "(Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/lang/Object;";
const RUN: &str = "(Ljava/text/AttributedCharacterIterator$Attribute;)I";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($o, $k, $d),
                    matches!($o, ITER | CI | "java/lang/Comparable"),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    if k == "fixedField" {
        c.extend([
            LocalGet(1),
            call!(s::SPINNER_DATE, "getCalendarField", "()I"),
            LocalGet(2),
            I32Eq,
            If(E),
            I32Const(0),
            Return,
            End,
        ]);
        for (i, key) in [(3, "getStart"), (4, "getEnd")] {
            c.extend([
                LocalGet(1),
                call!(s::SPINNER_DATE, key, "()Ljava/lang/Comparable;"),
                LocalTee(i),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
        }
        c.extend([
            stat!(CAL, "getInstance", "()Ljava/util/Calendar;"),
            LocalSet(5),
        ]);
        for (i, step) in [(3, -1), (4, 1)] {
            c.extend([
                LocalGet(5),
                LocalGet(1),
                call!(s::SPINNER_DATE, "getDate", "()Ljava/util/Date;"),
                call!(CAL, "setTime", "(Ljava/util/Date;)V"),
                LocalGet(5),
                LocalGet(2),
                I32Const(step),
                call!(CAL, "add", "(II)V"),
                LocalGet(i),
                LocalGet(5),
                call!(CAL, "getTime", "()Ljava/util/Date;"),
                call!("java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I"),
                I32Const(0),
            ]);
            if step < 0 {
                c.extend([I32LeS, If(E), I32Const(0), Return, End]);
            } else {
                c.push(I32LtS);
            }
        }
        c.push(End);
        return Ok(Body::new(vec![PAYLOAD; 3], c));
    }
    let select = k == "select";
    macro_rules! done {
        () => {{
            if !select {
                c.push(I32Const(-1));
            }
            c.push(Return);
        }};
    }
    c.extend([
        LocalGet(1),
        call!(SP, "getEditor", s::READ_EDITOR),
        LocalTee(2),
        RefTestNonNull(HeapType::Concrete(l.classes.load(s::DATE_EDITOR)?)),
        I32Eqz,
        If(E),
    ]);
    done!();
    c.extend([
        End,
        LocalGet(2),
        call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
        LocalTee(3),
        call!(f::FORMATTED, "getFormatter", f::GET_FORMAT),
        LocalTee(4),
        RefTestNonNull(HeapType::Concrete(l.classes.load(f::INTERNATIONAL)?)),
        I32Eqz,
        If(E),
    ]);
    done!();
    c.extend([
        End,
        LocalGet(4),
        call!(f::INTERNATIONAL, "getFormat", f::READ_FORMAT),
        LocalTee(4),
        RefIsNull,
        If(E),
    ]);
    done!();
    c.extend([
        End,
        LocalGet(4),
        LocalGet(1),
        call!(SP, "getValue", GET),
        call!(
            "java/text/Format",
            "formatToCharacterIterator",
            "(Ljava/lang/Object;)Ljava/text/AttributedCharacterIterator;"
        ),
        LocalSet(4),
        LocalGet(1),
        call!(SP, "getModel", s::READ_MODEL),
        LocalSet(5),
    ]);
    if select {
        c.extend([
            LocalGet(5),
            call!(s::SPINNER_DATE, "getCalendarField", "()I"),
            LocalSet(7),
            LocalGet(4),
            call!(CI, "getBeginIndex", "()I"),
            LocalSet(8),
            Block(E),
            Loop(E),
            LocalGet(8),
            LocalGet(4),
            call!(CI, "getEndIndex", "()I"),
            I32GeS,
            BrIf(1),
        ]);
    } else {
        c.extend([
            LocalGet(3),
            call!(TEXT, "getSelectionStart", "()I"),
            LocalTee(8),
            LocalGet(4),
            call!(CI, "getEndIndex", "()I"),
            I32GeS,
            If(E),
        ]);
        done!();
        c.push(End);
    }
    c.extend([
        LocalGet(4),
        LocalGet(8),
        call!(CI, "setIndex", "(I)C"),
        W::Drop,
    ]);
    if !select {
        c.extend([
            Block(E),
            Loop(E),
            LocalGet(7),
            I32Const(15),
            I32GeS,
            BrIf(1),
        ]);
    }
    c.extend([
        LocalGet(7),
        stat!(FIELD, "ofCalendarField", "(I)Ljava/text/DateFormat$Field;"),
        LocalSet(6),
    ]);
    for (field, name) in [(10, "HOUR1"), (11, "HOUR_OF_DAY1")] {
        let id = l.classes.load(FIELD)?;
        let index = l
            .field(
                class,
                m,
                &FieldRef {
                    class: FIELD.into(),
                    name: name.into(),
                    descriptor: "Ljava/text/DateFormat$Field;".into(),
                },
                true,
                false,
            )?
            .index;
        c.extend([
            LocalGet(7),
            I32Const(field),
            I32Eq,
            If(E),
            LocalGet(4),
            LocalGet(6),
            call!(ITER, "getAttribute", ATTR),
            RefIsNull,
            If(E),
            Call(l.initialize(id)),
            GlobalGet(index),
            LocalSet(6),
            End,
            End,
        ]);
    }
    c.extend([
        LocalGet(6),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(4),
        LocalGet(6),
        call!(ITER, "getAttribute", ATTR),
        RefIsNull,
        I32Eqz,
        If(E),
    ]);
    if select {
        c.push(LocalGet(3));
        for name in ["getRunStart", "getRunLimit"] {
            c.extend([LocalGet(4), LocalGet(6), call!(ITER, name, RUN)]);
        }
        c.extend([call!(TEXT, "select", "(II)V"), Return]);
    } else {
        c.extend([
            LocalGet(8),
            I32Eqz,
            LocalGet(3),
            call!(TEXT, "getSelectionEnd", "()I"),
            I32Eqz,
            I32And,
            If(E),
            LocalGet(0),
            LocalGet(5),
            LocalGet(7),
            call!(
                u::ACTION,
                "fixedField",
                "(Ljavax/swing/SpinnerDateModel;I)Z"
            ),
            If(E),
            I32Const(-1),
            Return,
            End,
            End,
            LocalGet(7),
            Return,
        ]);
    }
    let i = if select { 8 } else { 7 };
    c.extend([
        End,
        End,
        LocalGet(i),
        I32Const(1),
        I32Add,
        LocalSet(i),
        Br(0),
        End,
        End,
    ]);
    if !select {
        c.push(I32Const(-1));
    }
    c.push(End);
    Ok(Body::new(
        vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I],
        c,
    ))
}
