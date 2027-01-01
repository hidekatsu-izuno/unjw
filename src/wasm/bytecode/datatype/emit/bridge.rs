//! XML Schema interoperability with the existing GregorianCalendar runtime.
use super::*;
use crate::wasm::bytecode::{calendar::Class as Cal, instant::static_call, legacy_time_zone};

const BASE: Builtin = Builtin::Calendar(Cal::Calendar);
const GREG: Builtin = Builtin::Calendar(Cal::Gregorian);
const ZONE: Builtin = Builtin::LegacyTimeZone(legacy_time_zone::Class::Zone);
const XML: Builtin = Builtin::Datatype(Calendar);
const FIELDS: [i32; 7] = [1, 2, 5, 11, 12, 13, 14];
const GETTERS: [&str; 7] = [
    "getYear",
    "getMonth",
    "getDay",
    "getHour",
    "getMinute",
    "getSecond",
    "getMillisecond",
];

fn constructor<R: Read + Seek>(class: u32, desc: &str, l: &mut Linker<R>) -> Result<u32> {
    let method = MethodRef {
        class: GREG.name().into(),
        name: "<init>".into(),
        descriptor: desc.into(),
    };
    Ok(l.construct(class, &method, class, class)?
        .expect("GregorianCalendar constructor"))
}

pub(super) fn from<R: Read + Seek>(
    st: &State,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, l, c);
    let get = virtual_call(BASE, "get", "(I)I", l)?;
    st.empty(c);
    c.push(W::LocalSet(st.data));
    for (i, id) in FIELDS.into_iter().enumerate() {
        c.extend([W::LocalGet(1), W::I32Const(id), W::Call(get)]);
        if i == 0 {
            c.extend([
                W::LocalGet(1),
                W::I32Const(0),
                W::Call(get),
                W::I32Const(2),
                W::I32Mul,
                W::I32Const(1),
                W::I32Sub,
                W::I32Mul,
            ]);
        } else if i == 1 {
            c.extend([W::I32Const(1), W::I32Add]);
        }
        c.push(W::LocalSet(st.number));
        st.invoke(CAL_SET + i as i32, Arg::Int(st.number), l, c)?;
    }
    c.extend([
        W::LocalGet(1),
        W::I32Const(15),
        W::Call(get),
        W::LocalGet(1),
        W::I32Const(16),
        W::Call(get),
        W::I32Add,
        W::I32Const(60000),
        W::I32DivS,
        W::LocalSet(st.number),
    ]);
    st.invoke(CAL_SET + 7, Arg::Int(st.number), l, c)?;
    st.create(CalendarImpl, l, c);
    Ok(())
}

pub(super) fn zone<R: Read + Seek>(
    class: u32,
    st: &State,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    st.read(class, c);
    st.invoke(CAL_ZONE, Arg::Int(1), l, c)?;
    c.extend([
        W::LocalGet(st.number),
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(legacy_time_zone::default_zone(class, l)?),
        W::Else,
        W::LocalGet(st.data),
        cast(st.chars),
        W::StructNew(l.runtime_string()),
        W::Call(static_call(
            class,
            ZONE,
            "getTimeZone",
            "(Ljava/lang/String;)Ljava/util/TimeZone;",
            l,
        )?),
        W::End,
    ]);
    Ok(())
}

pub(super) fn to<R: Read + Seek>(
    defaults: bool,
    st: &State,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let result = st.data;
    let v = st.number;
    let g = l.builtin_instance(GREG);
    let set = virtual_call(BASE, "set", "(II)V", l)?;
    let clear = virtual_call(BASE, "clear", "()V", l)?;
    let zone = virtual_call(XML, "getTimeZone", "(I)Ljava/util/TimeZone;", l)?;
    c.extend([W::StructNewDefault(g), W::LocalTee(result)]);
    if defaults {
        c.extend([
            W::LocalGet(1),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
        ])
    }
    c.push(W::LocalGet(0));
    if defaults {
        c.extend([
            W::LocalGet(3),
            W::RefIsNull,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(UNDEF),
            W::Else,
            W::LocalGet(3),
            W::Call(virtual_call(XML, "getTimezone", "()I", l)?),
            W::End,
        ]);
    } else {
        c.push(W::I32Const(UNDEF))
    }
    c.push(W::Call(zone));
    if defaults {
        c.extend([W::Else, W::LocalGet(1), W::End]);
    }
    c.push(W::LocalSet(st.data + 2));
    if defaults {
        c.extend([
            W::Drop,
            W::LocalGet(2),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(result),
            W::LocalGet(st.data + 2),
            W::LocalGet(2),
            W::Call(constructor(
                g,
                "(Ljava/util/TimeZone;Ljava/util/Locale;)V",
                l,
            )?),
            W::Else,
            W::LocalGet(result),
        ]);
    }
    c.extend([
        W::LocalGet(st.data + 2),
        W::Call(constructor(g, "(Ljava/util/TimeZone;)V", l)?),
    ]);
    if defaults {
        c.push(W::End)
    }
    c.extend([
        W::LocalGet(result),
        W::Call(clear),
        W::LocalGet(result),
        W::I64Const(i64::MIN),
        crate::wasm::bytecode::date::EMPTY_PENDING,
        W::StructNew(l.builtin_instance(Builtin::Date)),
        W::Call(virtual_call(
            GREG,
            "setGregorianChange",
            "(Ljava/util/Date;)V",
            l,
        )?),
    ]);
    for (i, id) in FIELDS.into_iter().enumerate() {
        let get = virtual_call(XML, GETTERS[i], "()I", l)?;
        c.extend([W::LocalGet(0), W::Call(get), W::LocalSet(v)]);
        if defaults {
            c.extend([
                W::LocalGet(v),
                W::I32Const(UNDEF),
                W::I32Eq,
                W::LocalGet(3),
                W::RefIsNull,
                W::I32Eqz,
                W::I32And,
                W::If(BlockType::Empty),
                W::LocalGet(3),
                W::Call(get),
                W::LocalSet(v),
                W::End,
            ]);
        }
        c.extend([
            W::LocalGet(v),
            W::I32Const(UNDEF),
            W::I32Ne,
            W::If(BlockType::Empty),
        ]);
        if i == 0 {
            c.extend([
                W::LocalGet(v),
                W::I32Const(0),
                W::I32LtS,
                W::If(BlockType::Empty),
                W::LocalGet(result),
                W::I32Const(0),
                W::I32Const(0),
                W::Call(set),
                W::I32Const(0),
                W::LocalGet(v),
                W::I32Sub,
                W::LocalSet(v),
                W::End,
            ]);
        }
        c.extend([W::LocalGet(result), W::I32Const(id), W::LocalGet(v)]);
        if i == 1 {
            c.extend([W::I32Const(1), W::I32Sub]);
        }
        c.extend([W::Call(set), W::End]);
    }
    c.push(W::LocalGet(result));
    Ok(())
}

pub(super) fn elapsed<R: Read + Seek>(
    class: u32,
    date: bool,
    mode: u8,
    st: &State,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, l, c);
    let cal = st.data + 2;
    let millis = virtual_call(BASE, "getTimeInMillis", "()J", l)?;
    let start = if date {
        let g = l.builtin_instance(GREG);
        c.extend([
            W::StructNewDefault(g),
            W::LocalTee(cal),
            W::Call(constructor(g, "()V", l)?),
            W::LocalGet(cal),
            W::LocalGet(1),
            W::Call(virtual_call(BASE, "setTime", "(Ljava/util/Date;)V", l)?),
        ]);
        virtual_call(Builtin::Date, "getTime", "()J", l)?
    } else {
        c.push(W::LocalGet(1));
        if mode != 0 {
            c.push(W::Call(virtual_call(
                BASE,
                "clone",
                "()Ljava/lang/Object;",
                l,
            )?))
        }
        c.push(W::LocalSet(cal));
        millis
    };
    if mode == 1 {
        c.extend([
            W::LocalGet(0),
            W::LocalGet(cal),
            W::Call(virtual_call(Builtin::Datatype(Duration), "addTo", "(Ljava/util/Calendar;)V", l)?),
            W::LocalGet(cal),
            W::Call(millis),
            W::LocalGet(1),
            W::Call(start),
            W::I64Sub,
        ]);
        return Ok(());
    }
    let add = virtual_call(BASE, "add", "(II)V", l)?;
    let dur = Builtin::Datatype(Duration);
    let sign = virtual_call(dur, "getSign", "()I", l)?;
    for (i, getter) in [
        "getYears",
        "getMonths",
        "getDays",
        "getHours",
        "getMinutes",
        "getSeconds",
    ]
    .into_iter()
    .enumerate()
    {
        if mode == 2 && i >= 3 {
            break;
        }
        c.extend([
            W::LocalGet(cal),
            W::I32Const(FIELDS[i]),
            W::LocalGet(0),
            W::Call(virtual_call(dur, getter, "()I", l)?),
            W::LocalGet(0),
            W::Call(sign),
            W::I32Mul,
            W::Call(add),
        ]);
    }
    st.read(class, c);
    if mode != 2 {
        st.invoke(DUR_FRACTION, Arg::Zero, l, c)?;
        c.extend([
            W::LocalGet(cal),
            W::I32Const(14),
            W::LocalGet(st.number),
            W::Call(add),
        ]);
    }
    if mode == 0 {
        if date {
            c.extend([
                W::LocalGet(1),
                W::LocalGet(cal),
                W::Call(millis),
                W::Call(virtual_call(Builtin::Date, "setTime", "(J)V", l)?),
            ]);
        }
    } else {
        c.extend([
            W::LocalGet(cal),
            W::Call(millis),
            W::LocalGet(1),
            W::Call(start),
            W::I64Sub,
        ]);
        if mode == 2 {
            c.extend([
                W::I64Const(86400000),
                W::I64DivS,
                W::I32WrapI64,
                W::LocalSet(st.number),
            ]);
            st.invoke(DUR_NORMAL, Arg::Int(st.number), l, c)?;
            st.create(DurationImpl, l, c);
        }
    }
    Ok(())
}
