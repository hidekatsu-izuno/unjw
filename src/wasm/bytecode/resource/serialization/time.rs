//! External data in the java.time serialization delegate.
use super::*;
use crate::wasm::bytecode::{
    http, instant::static_call, local_date::Class as Date, zoned_date_time::Class as Time,
};
use BlockType::Empty;
use W::{Call, Else, End, I32Const as Int, LocalGet as Get, LocalSet as Set, LocalTee as Tee};

const INPUT: Builtin = Builtin::Document(documents::Class::DataInput);
const OUTPUT: Builtin = Builtin::Document(documents::Class::DataOutput);
const OFFSET: Builtin = Time::ZoneOffset.builtin();
const REGION: Builtin = Time::ZoneRegion.builtin();
const ZONED: Builtin = Time::Zoned.builtin();
const OFFSET_DATE_TIME: Builtin = Time::OffsetDateTime.builtin();
const OFFSET_TIME: Builtin = Time::OffsetTime.builtin();
const DURATION: Builtin = Builtin::Http(http::Class::Duration);
const DATE: Builtin = Builtin::LocalDate(Date::Date);
const YEAR: Builtin = Builtin::LocalDate(Date::Year);
const MONTH_DAY: Builtin = Builtin::LocalDate(Date::MonthDay);
const YEAR_MONTH: Builtin = Builtin::LocalDate(Date::YearMonth);
const REGION_TAG: i32 = 7;
const OFFSET_TAG: i32 = 8;
const EXTENDED: i32 = 127;
const QUARTER_HOUR: i32 = 900;
const OBJECT: u32 = 2;
const TEMP: u32 = 3;
const PARTS: [u32; 4] = [4, 5, 6, 7];
const LOCALS: [ValType; 6] = [
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
];

const TAGS: &[(i32, Builtin)] = &[
    (1, DURATION),
    (2, Builtin::Instant),
    (3, DATE),
    (4, Builtin::LocalTime),
    (5, Builtin::LocalDateTime),
    (6, ZONED),
    (REGION_TAG, REGION),
    (OFFSET_TAG, OFFSET),
    (9, OFFSET_TIME),
    (10, OFFSET_DATE_TIME),
    (11, YEAR),
    (12, YEAR_MONTH),
    (13, MONTH_DAY),
    (14, Builtin::Period),
];

// All these final classes substitute the same delegate. ZoneRegion and
// ZoneOffset already have individually linked writeReplace methods.
pub(super) fn replacements<R: Read + Seek>(l: &mut Linker<R>) -> Vec<W<'static>> {
    let proxy = l.builtin_instance(Builtin::Serialization(Class::TimeProxy));
    let mut c = Vec::new();
    for &(_, owner) in TAGS {
        if matches!(owner, REGION | OFFSET) {
            continue;
        }
        let ty = l.classes.load_builtin(owner);
        c.extend([
            Get(0),
            W::RefTestNonNull(HeapType::Concrete(ty)),
            W::If(Empty),
            Get(0),
            W::StructNew(proxy),
            W::Return,
            End,
        ]);
    }
    c
}

type Code = Vec<W<'static>>;

fn corrupt<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    documents::throw(
        Builtin::IoException(exceptions::io::Class::StreamCorrupted),
        l,
        c,
    );
}

pub(super) fn read_offset<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        Get(1),
        Call(virtual_call(INPUT, "readByte", "()B", l)?),
        Tee(PARTS[0]),
        Int(EXTENDED),
        W::I32Eq,
        W::If(BlockType::Result(ValType::I32)),
        Get(1),
        Call(virtual_call(INPUT, "readInt", "()I", l)?),
        Else,
        Get(PARTS[0]),
        Int(QUARTER_HOUR),
        W::I32Mul,
        End,
        Call(static_call(
            class,
            OFFSET,
            "ofTotalSeconds",
            "(I)Ljava/time/ZoneOffset;",
            l,
        )?),
    ]);
    Ok(())
}

fn read_region<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        Get(1),
        Call(virtual_call(INPUT, "readUTF", "()Ljava/lang/String;", l)?),
        Int(0),
        Call(static_call(
            class,
            Time::ZoneId.builtin(),
            "of",
            "(Ljava/lang/String;Z)Ljava/time/ZoneId;",
            l,
        )?),
    ]);
    Ok(())
}

fn read_time<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let byte = virtual_call(INPUT, "readByte", "()B", l)?;
    // The last nonzero component is complemented when no nanos follow.
    c.push(W::Block(Empty));
    for &part in &PARTS[..3] {
        c.extend([
            Get(1),
            Call(byte),
            Tee(part),
            Int(0),
            W::I32LtS,
            W::If(Empty),
            Get(part),
            Int(-1),
            W::I32Xor,
            Set(part),
            W::Br(1),
            End,
        ]);
    }
    c.extend([
        Get(1),
        Call(virtual_call(INPUT, "readInt", "()I", l)?),
        Set(PARTS[3]),
        End,
    ]);
    c.extend(PARTS.map(Get));
    c.push(Call(static_call(
        class,
        Builtin::LocalTime,
        "of",
        "(IIII)Ljava/time/LocalTime;",
        l,
    )?));
    Ok(())
}

fn read_zoned<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    // The saved offset is authoritative even when the installed zone
    // database now assigns another offset to the same local date and time.
    c.extend([
        Set(OBJECT),
        Get(1),
        Call(virtual_call(INPUT, "readByte", "()B", l)?),
        Tee(PARTS[0]),
        Int(REGION_TAG),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    read_region(class, l, c)?;
    c.extend([Else, Get(PARTS[0]), Int(OFFSET_TAG), W::I32Ne, W::If(Empty)]);
    corrupt(l, c);
    c.push(End);
    read_offset(class, l, c)?;
    c.extend([
        End,
        Tee(TEMP),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(OFFSET))),
        W::If(Empty),
        Get(TEMP),
        Get(OBJECT),
        Call(virtual_call(
            OFFSET_DATE_TIME,
            "getOffset",
            "()Ljava/time/ZoneOffset;",
            l,
        )?),
        Call(virtual_call(OFFSET, "equals", "(Ljava/lang/Object;)Z", l)?),
        W::I32Eqz,
        W::If(Empty),
    ]);
    documents::throw(Builtin::IllegalArgumentException, l, c);
    c.extend([
        End,
        End,
        Get(OBJECT),
        Call(virtual_call(OFFSET_DATE_TIME, "toEpochSecond", "()J", l)?),
        Get(OBJECT),
        Call(virtual_call(OFFSET_DATE_TIME, "getNano", "()I", l)?),
        Get(OBJECT),
        Call(virtual_call(
            OFFSET_DATE_TIME,
            "getOffset",
            "()Ljava/time/ZoneOffset;",
            l,
        )?),
        Get(TEMP),
        W::StructNew(l.builtin_instance(ZONED)),
    ]);
    Ok(())
}

pub(super) fn read<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let byte = virtual_call(INPUT, "readByte", "()B", l)?;
    let int = virtual_call(INPUT, "readInt", "()I", l)?;
    let tag = PARTS[0];
    c.extend([
        Get(1),
        Call(byte),
        Set(tag),
        Get(0),
        documents::cast(class),
        W::Block(BlockType::Result(PAYLOAD)),
    ]);
    for &(id, owner) in TAGS {
        c.extend([Get(tag), Int(id), W::I32Eq, W::If(Empty)]);
        match owner {
            DURATION | Builtin::Instant => {
                let (name, desc) = if owner == DURATION {
                    ("ofSeconds", "(JJ)Ljava/time/Duration;")
                } else {
                    ("ofEpochSecond", "(JJ)Ljava/time/Instant;")
                };
                c.extend([
                    Get(1),
                    Call(virtual_call(INPUT, "readLong", "()J", l)?),
                    Get(1),
                    Call(int),
                    W::I64ExtendI32S,
                    Call(static_call(class, owner, name, desc, l)?),
                ]);
            }
            REGION => read_region(class, l, c)?,
            OFFSET => read_offset(class, l, c)?,
            YEAR | MONTH_DAY | YEAR_MONTH | Builtin::Period => {
                let (desc, methods): (&str, &[u32]) = match owner {
                    YEAR => ("(I)Ljava/time/Year;", &[int]),
                    YEAR_MONTH => ("(II)Ljava/time/YearMonth;", &[int, byte]),
                    MONTH_DAY => ("(II)Ljava/time/MonthDay;", &[byte, byte]),
                    _ => ("(III)Ljava/time/Period;", &[int, int, int]),
                };
                for &method in methods {
                    c.extend([Get(1), Call(method)]);
                }
                c.push(Call(static_call(class, owner, "of", desc, l)?));
            }
            DATE
            | Builtin::LocalTime
            | Builtin::LocalDateTime
            | ZONED
            | OFFSET_DATE_TIME
            | OFFSET_TIME => {
                if !matches!(owner, Builtin::LocalTime | OFFSET_TIME) {
                    c.extend([
                        Get(1),
                        Call(int),
                        Get(1),
                        Call(byte),
                        Get(1),
                        Call(byte),
                        Call(static_call(
                            class,
                            DATE,
                            "of",
                            "(III)Ljava/time/LocalDate;",
                            l,
                        )?),
                    ]);
                }
                if owner != DATE {
                    read_time(class, l, c)?;
                }
                if matches!(owner, Builtin::LocalDateTime | ZONED | OFFSET_DATE_TIME) {
                    c.push(Call(static_call(
                        class,
                        Builtin::LocalDateTime,
                        "of",
                        "(Ljava/time/LocalDate;Ljava/time/LocalTime;)Ljava/time/LocalDateTime;",
                        l,
                    )?));
                }
                if matches!(owner, OFFSET_TIME | OFFSET_DATE_TIME | ZONED) {
                    read_offset(class, l, c)?;
                    let (target, desc) = if owner == OFFSET_TIME {
                        (
                            OFFSET_TIME,
                            "(Ljava/time/LocalTime;Ljava/time/ZoneOffset;)Ljava/time/OffsetTime;",
                        )
                    } else {
                        (
                            OFFSET_DATE_TIME,
                            "(Ljava/time/LocalDateTime;Ljava/time/ZoneOffset;)Ljava/time/OffsetDateTime;",
                        )
                    };
                    c.push(Call(static_call(class, target, "of", desc, l)?));
                    if owner == ZONED {
                        read_zoned(class, l, c)?;
                    }
                }
            }
            _ => unreachable!(),
        }
        c.extend([W::Br(1), End]);
    }
    corrupt(l, c);
    c.extend([
        End,
        W::StructSet {
            struct_type_index: class,
            field_index: 0,
        },
    ]);
    Ok(LOCALS.to_vec())
}

pub(super) fn write_offset<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let byte = virtual_call(OUTPUT, "writeByte", "(I)V", l)?;
    let seconds = PARTS[0];
    c.extend([
        Get(TEMP),
        Call(virtual_call(OFFSET, "getTotalSeconds", "()I", l)?),
        Tee(seconds),
        Int(QUARTER_HOUR),
        W::I32RemS,
        W::If(Empty),
        Get(1),
        Int(EXTENDED),
        Call(byte),
        Get(1),
        Get(seconds),
        Call(virtual_call(OUTPUT, "writeInt", "(I)V", l)?),
        Else,
        Get(1),
        Get(seconds),
        Int(QUARTER_HOUR),
        W::I32DivS,
        Call(byte),
        End,
    ]);
    Ok(())
}

fn write_region<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        Get(1),
        Get(TEMP),
        Call(virtual_call(
            Time::ZoneId.builtin(),
            "getId",
            "()Ljava/lang/String;",
            l,
        )?),
        Call(virtual_call(
            OUTPUT,
            "writeUTF",
            "(Ljava/lang/String;)V",
            l,
        )?),
    ]);
    Ok(())
}

fn write_time<R: Read + Seek>(owner: Builtin, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let byte = virtual_call(OUTPUT, "writeByte", "(I)V", l)?;
    for (part, method) in PARTS
        .into_iter()
        .zip(["getHour", "getMinute", "getSecond", "getNano"])
    {
        c.extend([
            Get(OBJECT),
            Call(virtual_call(owner, method, "()I", l)?),
            Set(part),
        ]);
    }
    c.push(W::Block(Empty));
    for i in 0..3 {
        c.push(Get(PARTS[i + 1]));
        for &part in &PARTS[i + 2..] {
            c.extend([Get(part), W::I32Or]);
        }
        c.extend([
            W::I32Eqz,
            W::If(Empty),
            Get(1),
            Get(PARTS[i]),
            Int(-1),
            W::I32Xor,
            Call(byte),
            W::Br(1),
            End,
            Get(1),
            Get(PARTS[i]),
            Call(byte),
        ]);
    }
    c.extend([
        Get(1),
        Get(PARTS[3]),
        Call(virtual_call(OUTPUT, "writeInt", "(I)V", l)?),
        End,
    ]);
    Ok(())
}

pub(super) fn write<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let byte = virtual_call(OUTPUT, "writeByte", "(I)V", l)?;
    let int = virtual_call(OUTPUT, "writeInt", "(I)V", l)?;
    field(class, 0, 0, c);
    c.push(Set(OBJECT));
    for &(tag, owner) in TAGS {
        c.extend([
            Get(OBJECT),
            W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(owner))),
            W::If(Empty),
            Get(1),
            Int(tag),
            Call(byte),
        ]);
        match owner {
            DURATION | Builtin::Instant => {
                let name = if owner == DURATION {
                    "getSeconds"
                } else {
                    "getEpochSecond"
                };
                c.extend([
                    Get(1),
                    Get(OBJECT),
                    Call(virtual_call(owner, name, "()J", l)?),
                    Call(virtual_call(OUTPUT, "writeLong", "(J)V", l)?),
                    Get(1),
                    Get(OBJECT),
                    Call(virtual_call(owner, "getNano", "()I", l)?),
                    Call(int),
                ]);
            }
            REGION | OFFSET => {
                c.extend([Get(OBJECT), Set(TEMP)]);
                if owner == REGION {
                    write_region(l, c)?;
                } else {
                    write_offset(l, c)?;
                }
            }
            _ => {
                let fields: &[(&str, u32)] = match owner {
                    YEAR => &[("getValue", int)],
                    MONTH_DAY => &[("getMonthValue", byte), ("getDayOfMonth", byte)],
                    YEAR_MONTH => &[("getYear", int), ("getMonthValue", byte)],
                    Builtin::Period => &[("getYears", int), ("getMonths", int), ("getDays", int)],
                    Builtin::LocalTime | OFFSET_TIME => &[],
                    _ => &[
                        ("getYear", int),
                        ("getMonthValue", byte),
                        ("getDayOfMonth", byte),
                    ],
                };
                for &(name, writer) in fields {
                    c.extend([
                        Get(1),
                        Get(OBJECT),
                        Call(virtual_call(owner, name, "()I", l)?),
                        Call(writer),
                    ]);
                }
                if matches!(
                    owner,
                    Builtin::LocalTime
                        | Builtin::LocalDateTime
                        | OFFSET_TIME
                        | OFFSET_DATE_TIME
                        | ZONED
                ) {
                    write_time(owner, l, c)?;
                }
                if matches!(owner, OFFSET_TIME | OFFSET_DATE_TIME | ZONED) {
                    c.extend([
                        Get(OBJECT),
                        Call(virtual_call(
                            owner,
                            "getOffset",
                            "()Ljava/time/ZoneOffset;",
                            l,
                        )?),
                        Set(TEMP),
                    ]);
                    write_offset(l, c)?;
                }
                if owner == ZONED {
                    c.extend([
                        Get(OBJECT),
                        Call(virtual_call(owner, "getZone", "()Ljava/time/ZoneId;", l)?),
                        Tee(TEMP),
                        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(OFFSET))),
                        W::If(Empty),
                        Get(1),
                        Int(OFFSET_TAG),
                        Call(byte),
                    ]);
                    write_offset(l, c)?;
                    c.extend([Else, Get(1), Int(REGION_TAG), Call(byte)]);
                    write_region(l, c)?;
                    c.push(End);
                }
            }
        }
        c.extend([W::Return, End]);
    }
    documents::throw(
        Builtin::IoException(exceptions::io::Class::InvalidObject),
        l,
        c,
    );
    Ok(LOCALS.to_vec())
}
