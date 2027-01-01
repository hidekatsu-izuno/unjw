use super::super::{arrays::ARRAY_HEAP, collections};
use super::*;
use Method::Builder;
use abi::builder as op;

const LOCALE: u32 = 2;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Action {
    Init,
    Instant,
    DateInstant,
    Single,
    Fields,
    Date,
    Time(bool),
    WeekDate,
    Zone,
    Lenient,
    Type,
    Locale,
    Week,
    Build,
}
use Action::*;

pub(super) const METHODS: &[(&str, &str, Method)] = &[
    ("<init>", "()V", Builder(Init)),
    (
        "setInstant",
        "(J)Ljava/util/Calendar$Builder;",
        Builder(Instant),
    ),
    (
        "setInstant",
        "(Ljava/util/Date;)Ljava/util/Calendar$Builder;",
        Builder(DateInstant),
    ),
    ("set", "(II)Ljava/util/Calendar$Builder;", Builder(Single)),
    (
        "setFields",
        "([I)Ljava/util/Calendar$Builder;",
        Builder(Fields),
    ),
    (
        "setDate",
        "(III)Ljava/util/Calendar$Builder;",
        Builder(Date),
    ),
    (
        "setTimeOfDay",
        "(III)Ljava/util/Calendar$Builder;",
        Builder(Time(false)),
    ),
    (
        "setTimeOfDay",
        "(IIII)Ljava/util/Calendar$Builder;",
        Builder(Time(true)),
    ),
    (
        "setWeekDate",
        "(III)Ljava/util/Calendar$Builder;",
        Builder(WeekDate),
    ),
    (
        "setTimeZone",
        "(Ljava/util/TimeZone;)Ljava/util/Calendar$Builder;",
        Builder(Zone),
    ),
    (
        "setLenient",
        "(Z)Ljava/util/Calendar$Builder;",
        Builder(Lenient),
    ),
    (
        "setCalendarType",
        "(Ljava/lang/String;)Ljava/util/Calendar$Builder;",
        Builder(Type),
    ),
    (
        "setLocale",
        "(Ljava/util/Locale;)Ljava/util/Calendar$Builder;",
        Builder(Locale),
    ),
    (
        "setWeekDefinition",
        "(II)Ljava/util/Calendar$Builder;",
        Builder(Week),
    ),
    ("build", "()Ljava/util/Calendar;", Builder(Build)),
];

fn store(class: u32, index: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: index,
    }
}

impl Action {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Init => {
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::Call(linker.import(Import::CalendarBuilderNew)),
                    store(class, STATE),
                ]);
                return Ok(vec![]);
            }
            Build => return build(class, linker, code),
            DateInstant => {
                nonnull(1, linker, code);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(Builtin::Date, "getTime", "()J", linker)?),
                    W::Call(virtual_call(
                        Class::Builder.builtin(),
                        "setInstant",
                        "(J)Ljava/util/Calendar$Builder;",
                        linker,
                    )?),
                ]);
                return Ok(vec![]);
            }
            Locale | Zone => {
                nonnull(1, linker, code);
                let index = if matches!(self, Zone) { ZONE } else { LOCALE };
                code.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(1),
                    store(class, index),
                    W::LocalGet(0),
                ]);
                return Ok(vec![]);
            }
            _ => {}
        }
        if matches!(self, Fields | Type) {
            nonnull(1, linker, code);
        }
        field(class, STATE, 0, code);
        code.push(W::RefAsNonNull);
        let (operation, argc) = match self {
            Instant => (op::INSTANT, 1),
            Lenient => (op::LENIENT, 1),
            Single => (op::SINGLE, 2),
            Fields => (op::FIELDS, 1),
            Week => (op::WEEK, 2),
            WeekDate => (op::WEEK_DATE, 3),
            Date | Time(false) => (op::FIELDS, 3),
            Time(true) => (op::FIELDS, 4),
            Type => (op::TYPE, 1),
            _ => unreachable!(),
        };
        code.push(W::I32Const(operation));
        match self {
            Instant => code.push(W::LocalGet(1)),
            Lenient => code.extend([W::LocalGet(1), W::I64ExtendI32S]),
            Week => code.extend([
                W::LocalGet(1),
                W::I64ExtendI32S,
                W::I64Const(32),
                W::I64Shl,
                W::LocalGet(2),
                W::I64ExtendI32U,
                W::I64Or,
            ]),
            _ => code.push(W::I64Const(0)),
        }
        match self {
            Fields => code.extend([W::LocalGet(1), cast(linker.classes.load("[I")?)]),
            Type => {
                field(linker.runtime_string(), 0, 1, code);
                code.push(W::RefCastNonNull(ARRAY_HEAP));
            }
            Single | Date | Time(_) | WeekDate => {
                let indices: &[i32] = match self {
                    Single => {
                        code.extend([W::LocalGet(1), W::LocalGet(2)]);
                        &[]
                    }
                    Date => &[1, 2, 5],
                    WeekDate => &[17, 3, 7],
                    _ => &[11, 12, 13, 14],
                };
                for (index, &id) in indices.iter().enumerate() {
                    let param = index as u32 + 1;
                    code.push(W::I32Const(id));
                    code.push(if param <= argc {
                        W::LocalGet(param)
                    } else {
                        W::I32Const(0)
                    });
                }
                code.push(W::ArrayNewFixed {
                    array_type_index: linker.classes.load("[I")?,
                    array_size: 2 * indices.len().max(1) as u32,
                });
            }
            _ => code.push(W::RefNull(ARRAY_HEAP)),
        }
        let status = argc + 1;
        code.extend([
            W::Call(linker.import(Import::CalendarBuilderSet)),
            W::LocalTee(status),
            W::If(BlockType::Empty),
        ]);
        for (value, exception, message) in [
            (
                op::BAD_FIELD,
                Builtin::IllegalArgumentException,
                "field is invalid",
            ),
            (
                op::HAS_INSTANT,
                Builtin::IllegalStateException,
                "instant has been set",
            ),
            (op::HAS_FIELDS, Builtin::IllegalStateException, ""),
            (
                op::OVERRIDE,
                Builtin::IllegalStateException,
                "calendar type override",
            ),
        ] {
            code.extend([
                W::LocalGet(status),
                W::I32Const(value),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            if message.is_empty() {
                throw(exception, linker, code);
            } else {
                exceptions::throw_new_with_message(
                    linker.exception(exception),
                    W::Call(word(message, linker)),
                    code,
                );
            }
            code.push(W::End);
        }
        if matches!(self, Type) {
            exceptions::throw_new_with_detail(
                linker.exception(Builtin::IllegalArgumentException),
                [
                    W::Call(word("unknown calendar type: ", linker)),
                    W::LocalGet(1),
                    W::Call(linker.concatenate_strings(2)),
                ],
                code,
            );
        } else {
            throw(Builtin::IllegalArgumentException, linker, code);
        }
        code.extend([W::End, W::LocalGet(0)]);
        Ok(vec![ValType::I32])
    }
}

fn build<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const RESULT: u32 = 3;
    const KIND: u32 = 4;
    for (index, default) in [
        (ZONE, legacy_time_zone::default_zone(class, linker)?),
        (
            LOCALE,
            static_call(
                class,
                Builtin::Collections(collections::Class::Locale),
                "getDefault",
                "()Ljava/util/Locale;",
                linker,
            )?,
        ),
    ] {
        field(class, index, 0, code);
        code.extend([
            W::LocalTee(index),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            cast(class),
            W::Call(default),
            W::LocalTee(index),
            store(class, index),
            W::End,
        ]);
    }
    initialize(Some(LOCALE), ZONE, true, linker, code)?;
    code.push(W::LocalSet(RESULT));
    field(class, STATE, 0, code);
    code.extend([
        W::RefAsNonNull,
        W::LocalGet(RESULT),
        W::RefAsNonNull,
        W::LocalGet(LOCALE),
        W::RefCastNonNull(STRUCT),
        W::Call(linker.import(Import::CalendarBuilderApply)),
        W::LocalTee(KIND),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(KIND),
        W::I32Const(op::UNSUPPORTED_WEEK),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(word("week date is unsupported by japanese", linker)),
        code,
    );
    code.push(W::End);
    throw(Builtin::IllegalArgumentException, linker, code);
    code.push(W::End);
    for (kind, target) in [
        (op::BUDDHIST, Class::Buddhist),
        (op::JAPANESE, Class::Japanese),
        (op::GREGORY, Class::Gregorian),
    ] {
        code.extend([
            W::LocalGet(KIND),
            W::I32Const(kind),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(RESULT),
            W::LocalGet(ZONE),
        ]);
        protected::new_instance(linker.builtin_instance(target.builtin()), code);
        code.extend([W::Return, W::End]);
    }
    code.push(W::Unreachable);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        ValType::Ref(RefType::EXTERNREF),
        ValType::I32,
    ])
}

pub(super) fn available_types<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use collections::Class::*;
    let set = Builtin::Collections(Set);
    let set_type = linker.classes.load_builtin(set);
    let slot = linker.builtin_global(
        "java/util/Calendar/availableTypes",
        super::super::Value::Ref(set_type),
    );
    let (hash, init) =
        collections::constructor(class, Builtin::Collections(HashSet), "()V", linker)?;
    let add = virtual_call(set, "add", "(Ljava/lang/Object;)Z", linker)?;
    code.extend([
        W::GlobalGet(slot),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(hash),
        W::GlobalSet(slot),
        W::GlobalGet(slot),
        W::Call(init),
    ]);
    for name in ["gregory", "buddhist", "japanese"] {
        code.extend([
            W::GlobalGet(slot),
            W::Call(word(name, linker)),
            W::Call(add),
            W::Drop,
        ]);
    }
    code.extend([
        W::GlobalGet(slot),
        W::Call(static_call(
            class,
            Builtin::Collections(Collections),
            "unmodifiableSet",
            "(Ljava/util/Set;)Ljava/util/Set;",
            linker,
        )?),
        W::GlobalSet(slot),
        W::End,
        W::GlobalGet(slot),
    ]);
    Ok(())
}
