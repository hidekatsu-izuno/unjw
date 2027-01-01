//! Locate formatted fields through the Format's attributed output. Date
//! stepping follows the calendar associated with the active DateFormat.
use super::*;
const CAL: &str = "java/util/Calendar";
const DATE_FIELD: &str = "java/text/DateFormat$Field";
const ITER: &str = "java/text/AttributedCharacterIterator";
const CI: &str = "java/text/CharacterIterator";
const FORMAT_REF: &str = "Ljavax/swing/text/InternationalFormatter;";
const RUN: &str = "(Ljava/text/AttributedCharacterIterator$Attribute;)I";
const ATTR: &str = "(Ljava/text/AttributedCharacterIterator$Attribute;)Ljava/lang/Object;";
const OUTPUT: &str = "(Ljava/lang/Object;)Ljava/text/AttributedCharacterIterator;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($o, $k, $d),
                    matches!($o, ITER | CI | "java/util/Set" | "java/util/Map"),
                )?
                .0,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, x::STEP, $key, $d)?, 0, &mut c)
        };
    }
    match k {
        "getActions" => {
            let array = l.classes.load(actions::ARRAY)?;
            let id = l.allocate(class, x::STEP)?;
            let init = l
                .construct(class, &method(x::STEP, "<init>", x::STEP_INIT), id, id)?
                .context("calendar actions")?;
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(CALENDAR_FMT)?)),
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                I32Const(2),
                l.new_array(array),
                LocalSet(1),
            ]);
            for (i, key, step) in [(0, "increment", 1), (1, "decrement", -1)] {
                c.extend([
                    l.new_object(id),
                    LocalTee(2),
                    LocalGet(0),
                    lit(l, key),
                    I32Const(step),
                    Call(init),
                    LocalGet(1),
                    cast(array),
                    I32Const(i),
                    LocalGet(2),
                    ArraySet(array),
                ]);
            }
            c.push(LocalGet(1));
        }
        "getFields" => {
            let arr = l.classes.load(x::FIELD_ARRAY)?;
            locals.extend([PAYLOAD; 3]);
            c.extend([
                I32Const(0),
                l.new_array(arr),
                LocalSet(2),
                LocalGet(0),
                call!(INTERNATIONAL, "getFormat", READ_FORMAT),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
            ]);
            start(&mut c);
            c.extend([
                LocalGet(3),
                LocalGet(0),
                LocalGet(0),
                call!(DEFAULT_FORMAT, "editingField", x::READ_FIELD),
                call!(TEXT_COMPONENT, "getText", READ),
                call!(FORMATTER, "stringToValue", PARSE),
                call!(FORMAT, "formatToCharacterIterator", OUTPUT),
                LocalTee(3),
                call!(CI, "getEndIndex", "()I"),
                LocalGet(1),
                I32GeU,
                If(EMPTY),
                LocalGet(3),
                LocalGet(1),
                call!(CI, "setIndex", "(I)C"),
                W::Drop,
                LocalGet(3),
                call!(ITER, "getAttributes", "()Ljava/util/Map;"),
                call!("java/util/Map", "keySet", "()Ljava/util/Set;"),
                LocalGet(2),
                call!(
                    "java/util/Set",
                    "toArray",
                    "([Ljava/lang/Object;)[Ljava/lang/Object;"
                ),
                LocalSet(2),
                End,
                Br(2),
                End,
                Unreachable,
                End,
                LocalSet(4),
            ]);
            for err in [
                PARSE_ERROR,
                "java/lang/IllegalArgumentException",
                "java/lang/NullPointerException",
            ] {
                let id = l.classes.load(err)?;
                c.push(LocalGet(4));
                l.type_test(id, &mut c);
                c.push(BrIf(0));
            }
            c.extend([LocalGet(4), Throw(exceptions::TAG), End, LocalGet(2)]);
        }
        "<init>" => {
            let parent = l.classes.load(unjw_swing::api::action::ACTION)?;
            let init = l
                .construct(
                    class,
                    &method(unjw_swing::api::action::ACTION, "<init>", WRITE),
                    parent,
                    class,
                )?
                .context("calendar action")?;
            c.extend([
                LocalGet(0),
                LocalGet(2),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, x::STEP, "formatter", FORMAT_REF)?),
                LocalGet(0),
                cast(class),
                LocalGet(3),
                store(class, slot(l, class, m, x::STEP, "direction", "I")?),
            ]);
        }
        "actionPerformed" => {
            locals.extend([
                PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I, PAYLOAD, PAYLOAD, PAYLOAD, I,
            ]);
            get!("formatter", FORMAT_REF);
            c.extend([
                LocalTee(2),
                call!(DEFAULT_FORMAT, "editingField", x::READ_FIELD),
                LocalTee(3),
                call!(TEXT_COMPONENT, "isEditable", "()Z"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                LocalGet(3),
                call!(TEXT_COMPONENT, "getSelectionStart", "()I"),
                call!(INTERNATIONAL, "getFields", x::FIELDS),
                LocalSet(4),
            ]);
            let arr = l.classes.load(x::FIELD_ARRAY)?;
            let df = l.classes.load(DATE_FIELD)?;
            let hour = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: DATE_FIELD.into(),
                        name: "HOUR1".into(),
                        descriptor: "Ljava/text/DateFormat$Field;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(6),
                LocalGet(4),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(4),
                cast(arr),
                LocalGet(6),
                ArrayGet(arr),
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(df)),
                If(EMPTY),
                LocalGet(5),
                Call(l.initialize(df)),
                GlobalGet(hour),
                RefEq,
                If(BlockType::Result(I)),
                I32Const(10),
                Else,
                LocalGet(5),
                call!(DATE_FIELD, "getCalendarField", "()I"),
                End,
                LocalTee(7),
                I32Const(-1),
                I32Ne,
                If(EMPTY),
            ]);
            start(&mut c);
            c.extend([
                LocalGet(2),
                call!(INTERNATIONAL, "getFormat", READ_FORMAT),
                LocalTee(8),
                call!(
                    "java/text/DateFormat",
                    "getCalendar",
                    "()Ljava/util/Calendar;"
                ),
                LocalTee(9),
                LocalGet(2),
                LocalGet(3),
                call!(TEXT_COMPONENT, "getText", READ),
                call!(FORMATTER, "stringToValue", PARSE),
                call!(CAL, "setTime", "(Ljava/util/Date;)V"),
                LocalGet(9),
                LocalGet(7),
            ]);
            get!("direction", "I");
            c.extend([
                call!(CAL, "add", "(II)V"),
                LocalGet(3),
                LocalGet(2),
                LocalGet(9),
                call!(CAL, "getTime", "()Ljava/util/Date;"),
                LocalTee(10),
                call!(FORMATTER, "valueToString", DISPLAY),
                call!(TEXT_COMPONENT, "setText", WRITE),
                LocalGet(8),
                LocalGet(10),
                call!(FORMAT, "formatToCharacterIterator", OUTPUT),
                LocalSet(8),
                Loop(EMPTY),
                LocalGet(11),
                LocalGet(8),
                call!(CI, "getEndIndex", "()I"),
                I32GeS,
                If(EMPTY),
                Return,
                End,
                LocalGet(8),
                LocalGet(11),
                call!(CI, "setIndex", "(I)C"),
                W::Drop,
                LocalGet(8),
                LocalGet(5),
                call!(ITER, "getAttribute", ATTR),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
            ]);
            for key in ["getRunStart", "getRunLimit"] {
                c.extend([LocalGet(8), LocalGet(5), call!(ITER, key, RUN)]);
            }
            c.extend([
                call!(TEXT_COMPONENT, "select", "(II)V"),
                Return,
                End,
                LocalGet(11),
                I32Const(1),
                I32Add,
                LocalSet(11),
                Br(0),
                End,
            ]);
            parse_error(l, 10, &mut c)?;
            c.extend([
                End,
                Br(3),
                End,
                End,
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
                LocalGet(2),
                call!(DEFAULT_FORMAT, "rejectEdit", "()V"),
            ]);
        }
        _ => bail!("unknown international formatter hook {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
