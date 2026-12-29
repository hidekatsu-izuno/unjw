//! External form of the built-in java.time.chrono values.
use super::*;
use crate::wasm::bytecode::{
    instant::static_call, local_date::Class as Date, temporal, zoned_date_time::Class as Time,
};
use BlockType::Empty;
use W::{Call, End, I32Const as Int, LocalGet as Get, LocalSet as Set};

type Code = Vec<W<'static>>;
const INPUT: Builtin = Builtin::Document(documents::Class::DataInput);
const OUTPUT: Builtin = Builtin::Document(documents::Class::DataOutput);
const CHRONOLOGY: Builtin = Time::Chronology.builtin();
const LOCAL_DATE: Builtin = Builtin::LocalDate(Date::Chrono);
const JAPANESE_ERA: Builtin = Builtin::LocalDate(Date::JapaneseEra);
const CHRONO: i32 = 1;
const STAMP: i32 = 2;
const ZONED: i32 = 3;
const JAPANESE: i32 = 4;
const ERA: i32 = 5;
const HIJRAH: i32 = 6;
const MINGUO: i32 = 7;
const THAI: i32 = 8;
const PERIOD: i32 = 9;
const VALUE: u32 = 2;
const TAGS: &[(i32, Builtin)] = &[
    (CHRONO, Time::IsoChronology.builtin()),
    (CHRONO, Builtin::LocalDate(Date::JapaneseChronology)),
    (CHRONO, Builtin::LocalDate(Date::HijrahChronology)),
    (CHRONO, Builtin::LocalDate(Date::MinguoChronology)),
    (CHRONO, Builtin::LocalDate(Date::ThaiBuddhistChronology)),
    (STAMP, Builtin::LocalDate(Date::ChronoStamp)),
    (ZONED, Time::ChronoImpl.builtin()),
    (JAPANESE, Builtin::LocalDate(Date::JapaneseDate)),
    (ERA, JAPANESE_ERA),
    (HIJRAH, Builtin::LocalDate(Date::HijrahDate)),
    (MINGUO, Builtin::LocalDate(Date::MinguoDate)),
    (THAI, Builtin::LocalDate(Date::ThaiBuddhistDate)),
    (PERIOD, Time::PeriodImpl.builtin()),
];

pub(super) fn replacements<R: Read + Seek>(l: &mut Linker<R>, code: &mut Code) {
    let proxy = l.builtin_instance(Builtin::Serialization(Class::ChronoProxy));
    for &(_, owner) in TAGS {
        let ty = l.classes.load_builtin(owner);
        code.extend([
            Get(0),
            W::RefTestNonNull(HeapType::Concrete(ty)),
            W::If(Empty),
            Get(0),
            W::StructNew(proxy),
            W::Return,
            End,
        ]);
    }
}

pub(super) fn write<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let byte = virtual_call(OUTPUT, "writeByte", "(I)V", l)?;
    let int = virtual_call(OUTPUT, "writeInt", "(I)V", l)?;
    let object = virtual_call(
        Builtin::Document(documents::Class::ObjectOutput),
        "writeObject",
        "(Ljava/lang/Object;)V",
        l,
    )?;
    let id = virtual_call(CHRONOLOGY, "getId", "()Ljava/lang/String;", l)?;
    let utf = virtual_call(OUTPUT, "writeUTF", "(Ljava/lang/String;)V", l)?;
    let get = virtual_call(
        Builtin::Temporal(temporal::Class::Accessor),
        "get",
        "(Ljava/time/temporal/TemporalField;)I",
        l,
    )?;
    field(class, 0, 0, c);
    c.push(Set(VALUE));
    for &(tag, owner) in TAGS {
        let ty = l.classes.load_builtin(owner);
        c.extend([
            Get(VALUE),
            W::RefTestNonNull(HeapType::Concrete(ty)),
            W::If(Empty),
            Get(1),
            Int(tag),
            Call(byte),
        ]);
        match tag {
            CHRONO => c.extend([Get(1), Get(VALUE), Call(id), Call(utf)]),
            STAMP | ZONED => {
                // ObjectOutput maintains shared handles and block boundaries
                // for the component date/time, offset and zone.
                let count = if tag == STAMP { 2 } else { 3 };
                for slot in 0..count {
                    c.push(Get(1));
                    field(ty, slot, VALUE, c);
                    c.push(Call(object));
                }
            }
            ERA => c.extend([
                Get(1),
                Get(VALUE),
                Call(virtual_call(owner, "getValue", "()I", l)?),
                Call(byte),
            ]),
            JAPANESE | HIJRAH | MINGUO | THAI => {
                if tag == HIJRAH {
                    c.extend([
                        Get(1),
                        Get(VALUE),
                        Call(virtual_call(
                            LOCAL_DATE,
                            "getChronology",
                            "()Ljava/time/chrono/Chronology;",
                            l,
                        )?),
                        Call(object),
                    ]);
                }
                for (name, writer) in [
                    ("YEAR", int),
                    ("MONTH_OF_YEAR", byte),
                    ("DAY_OF_MONTH", byte),
                ] {
                    let key = l.object_constant(Builtin::ChronoField, name);
                    c.extend([
                        Get(1),
                        Get(VALUE),
                        Call(l.initialize(key.owner)),
                        W::GlobalGet(key.index),
                        Call(get),
                        Call(writer),
                    ]);
                }
            }
            PERIOD => {
                c.push(Get(1));
                field(ty, 3, VALUE, c);
                c.extend([Call(id), Call(utf)]);
                for slot in 0..3 {
                    c.push(Get(1));
                    field(ty, slot, VALUE, c);
                    c.push(Call(int));
                }
            }
            _ => unreachable!(),
        }
        c.extend([W::Return, End]);
    }
    documents::throw(
        Builtin::IoException(exceptions::io::Class::InvalidObject),
        l,
        c,
    );
    Ok(vec![PAYLOAD])
}

pub(super) fn read<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let byte = virtual_call(INPUT, "readByte", "()B", l)?;
    let int = virtual_call(INPUT, "readInt", "()I", l)?;
    let object = virtual_call(
        Builtin::Document(documents::Class::ObjectInput),
        "readObject",
        "()Ljava/lang/Object;",
        l,
    )?;
    let utf = virtual_call(INPUT, "readUTF", "()Ljava/lang/String;", l)?;
    let of = static_call(
        class,
        CHRONOLOGY,
        "of",
        "(Ljava/lang/String;)Ljava/time/chrono/Chronology;",
        l,
    )?;
    let tag = 3;
    let nested = |kind, l: &mut Linker<R>, c: &mut Code| {
        c.extend([Get(1), Call(object)]);
        let ty = l.classes.load_builtin(kind);
        l.checked_cast(ty, VALUE, c);
    };
    c.extend([
        Get(1),
        Call(byte),
        Set(tag),
        Get(0),
        documents::cast(class),
        W::Block(BlockType::Result(PAYLOAD)),
    ]);
    for kind in CHRONO..=PERIOD {
        c.extend([Get(tag), Int(kind), W::I32Eq, W::If(Empty)]);
        match kind {
            CHRONO => c.extend([Get(1), Call(utf), Call(of)]),
            STAMP => {
                nested(LOCAL_DATE, l, c);
                nested(Builtin::LocalTime, l, c);
                c.push(Call(virtual_call(
                    LOCAL_DATE,
                    "atTime",
                    "(Ljava/time/LocalTime;)Ljava/time/chrono/ChronoLocalDateTime;",
                    l,
                )?));
            }
            ZONED => {
                // Apply the serialized offset first to disambiguate overlaps.
                nested(Builtin::ChronoLocalDateTime, l, c);
                nested(Time::ZoneOffset.builtin(), l, c);
                nested(Time::ZoneId.builtin(), l, c);
                c.push(Set(VALUE));
                let desc = "(Ljava/time/ZoneId;)Ljava/time/chrono/ChronoZonedDateTime;";
                c.extend([
                    Call(virtual_call(
                        Builtin::ChronoLocalDateTime,
                        "atZone",
                        desc,
                        l,
                    )?),
                    Get(VALUE),
                    Call(virtual_call(
                        Time::Chrono.builtin(),
                        "withZoneSameLocal",
                        desc,
                        l,
                    )?),
                ]);
            }
            ERA => c.extend([
                Get(1),
                Call(byte),
                Call(static_call(
                    class,
                    JAPANESE_ERA,
                    "of",
                    "(I)Ljava/time/chrono/JapaneseEra;",
                    l,
                )?),
            ]),
            JAPANESE | HIJRAH | MINGUO | THAI => {
                if kind == HIJRAH {
                    nested(Date::HijrahChronology.builtin(), l, c);
                }
                c.extend([Get(1), Call(int), Get(1), Call(byte), Get(1), Call(byte)]);
                let factory = match kind {
                    HIJRAH => virtual_call(
                        CHRONOLOGY,
                        "date",
                        "(III)Ljava/time/chrono/ChronoLocalDate;",
                        l,
                    )?,
                    JAPANESE => static_call(
                        class,
                        Date::JapaneseDate.builtin(),
                        "of",
                        "(III)Ljava/time/chrono/JapaneseDate;",
                        l,
                    )?,
                    MINGUO => static_call(
                        class,
                        Date::MinguoDate.builtin(),
                        "of",
                        "(III)Ljava/time/chrono/MinguoDate;",
                        l,
                    )?,
                    THAI => static_call(
                        class,
                        Date::ThaiBuddhistDate.builtin(),
                        "of",
                        "(III)Ljava/time/chrono/ThaiBuddhistDate;",
                        l,
                    )?,
                    _ => unreachable!(),
                };
                c.push(Call(factory));
            }
            PERIOD => {
                c.extend([
                    Get(1),
                    Call(utf),
                    Call(of),
                    Set(VALUE),
                    Get(1),
                    Call(int),
                    Get(1),
                    Call(int),
                    Get(1),
                    Call(int),
                    Get(VALUE),
                    W::StructNew(l.builtin_instance(Time::PeriodImpl.builtin())),
                ]);
            }
            _ => unreachable!(),
        }
        c.extend([W::Br(1), End]);
    }
    documents::throw(
        Builtin::IoException(exceptions::io::Class::StreamCorrupted),
        l,
        c,
    );
    c.extend([
        End,
        W::StructSet {
            struct_type_index: class,
            field_index: 0,
        },
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}
