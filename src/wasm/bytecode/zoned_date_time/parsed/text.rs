//! Parsed.toString, including partially resolved TemporalAccessor values.
use super::*;
use abi::pattern;

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (text, calendar, zone, date, time, flags) = (1, 2, 3, 4, 5, 6);
    let object = l.object_to_string()?;
    let join = l.concatenate_strings(3);
    // A custom resolver's mutable map retains its actual Java field keys.
    field(class, 2, 0, c);
    c.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
    empty_chars(l, c)?;
    field(class, 0, 0, c);
    c.extend([
        W::RefAsNonNull,
        W::Call(l.import(Import::ZonedParsedFields)),
        W::StructNew(l.runtime_string()),
        W::Else,
    ]);
    field(class, 2, 0, c);
    c.extend([W::Call(object), W::End, W::Call(concat::word(",", l))]);
    field(class, CALENDAR, 0, c);
    c.push(W::LocalSet(calendar));
    concat::object_string(calendar, l, c)?;
    c.extend([W::Call(join), W::LocalSet(text)]);
    field(class, ZONE_ID, 0, c);
    c.extend([
        W::LocalTee(zone),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(text),
        W::Call(concat::word(",", l)),
        W::LocalGet(zone),
        W::Call(object),
        // Zone IDs parsed without a localized display name are UNDEFINED.
        W::Call(concat::word(",-1", l)),
        W::Call(l.concatenate_strings(4)),
        W::LocalSet(text),
        W::End,
    ]);

    field(class, 0, 0, c);
    c.extend([
        W::RefAsNonNull,
        W::Call(l.import(Import::ZonedTemporalParts)),
        W::LocalSet(flags),
        W::Drop,
        W::Drop,
        W::Drop,
    ]);
    field(class, PROVIDER_DATE, 0, c);
    c.extend([
        W::LocalTee(date),
        W::RefIsNull,
        W::LocalGet(flags),
        W::I32Const(pattern::DATE),
        W::I32And,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(calendar),
    ]);
    value(class, Field::EpochDay, l, c);
    c.extend([
        W::Call(virtual_call(
            Chronology.builtin(),
            "dateEpochDay",
            "(J)Ljava/time/chrono/ChronoLocalDate;",
            l,
        )?),
        W::LocalSet(date),
        W::End,
        W::LocalGet(flags),
        W::I32Const(pattern::TIME),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    value(class, Field::NanoOfDay, l, c);
    c.extend([
        W::Call(instant::static_call(
            class,
            Builtin::LocalTime,
            "ofNanoOfDay",
            "(J)Ljava/time/LocalTime;",
            l,
        )?),
        W::LocalSet(time),
        W::End,
    ]);

    for part in [date, time] {
        c.extend([
            W::LocalGet(part),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(text),
        ]);
        if part == time {
            c.extend([
                W::LocalGet(date),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
        }
        c.push(W::Call(concat::word(" resolved to ", l)));
        if part == time {
            c.extend([W::Else, W::Call(concat::word("T", l)), W::End]);
        }
        c.extend([
            W::LocalGet(part),
            W::Call(object),
            W::Call(join),
            W::LocalSet(text),
            W::End,
        ]);
    }
    c.push(W::LocalGet(text));
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}

// Called only for an already resolved date or time.
fn value<R: Read + Seek>(class: u32, f: Field, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    field(class, 0, 0, c);
    c.extend([
        W::RefAsNonNull,
        W::I32Const(f as i32),
        W::I32Const(i32::from(l.classes.target_release())),
        W::Call(l.import(Import::ZonedTemporalFieldValue)),
        W::Drop,
    ]);
}
