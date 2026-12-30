//! External data for java.time.zone.Ser. ZoneRules stores its two independent
//! timelines in column order, followed by up to sixteen recurring rules.
use super::*;
use crate::wasm::bytecode::{
    collections::{self, Class as Collection},
    documents::cast,
    enums,
    instant::static_call,
    local_date::Class as Date,
    zoned_date_time::{self, Class as Time},
};
use BlockType::Empty;
use W::{
    Call, Else, End, I32Const as Int, I64Const as Long, If, LocalGet as Get, LocalSet as Set,
    LocalTee as Tee,
};
type Code = Vec<W<'static>>;
const INPUT: Builtin = Builtin::Document(documents::Class::DataInput);
const OUTPUT: Builtin = Builtin::Document(documents::Class::DataOutput);
const RULES: Builtin = Time::ZoneRules.builtin();
const CHANGE: Builtin = Time::ZoneOffsetTransition.builtin();
const RULE: Builtin = Time::TransitionRule.builtin();
const OFFSET: Builtin = Time::ZoneOffset.builtin();
const LIST: Builtin = Builtin::Collections(Collection::List);
const ARRAY_LIST: Builtin = Builtin::Collections(Collection::ArrayList);
const TAGS: [(i32, Builtin); 3] = [(1, RULES), (2, CHANGE), (3, RULE)];
const I: BlockType = BlockType::Result(ValType::I32);
const REF: BlockType = BlockType::Result(PAYLOAD);
const START: i64 = -4_575_744_000;
const END: i64 = 10_413_792_000;
const VALUE: u32 = 2;
// Locals 3 and 4 match the ZoneOffset codec in the java.time delegate.
const TEMP: u32 = 3;
const TOKEN: u32 = 4;
const PACKED: u32 = 5;
const TIME: u32 = 6;
const STANDARD: u32 = 7;
const BEFORE: u32 = 8;
const AFTER: u32 = 9;
const COUNT: u32 = 10;
const INDEX: u32 = 11;
const EPOCH: u32 = 12;
const ITEMS: u32 = 13;
const ITEM: u32 = 14;
const EPOCHS: u32 = 15;
const BASE_WALL: u32 = 16;
const LOCALS: [ValType; 15] = [
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I64,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];

pub(super) fn replacements<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    let proxy = l.builtin_instance(Builtin::Serialization(Class::ZoneProxy));
    for (_, owner) in TAGS {
        let ty = l.classes.load_builtin(owner);
        c.extend([
            Get(0),
            W::RefTestNonNull(HeapType::Concrete(ty)),
            If(Empty),
            Get(0),
            W::StructNew(proxy),
            W::Return,
            End,
        ]);
    }
}

fn write_epoch<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let byte = virtual_call(OUTPUT, "writeByte", "(I)V", l)?;
    c.extend([
        Tee(EPOCH),
        Long(START),
        W::I64GeS,
        Get(EPOCH),
        Long(END),
        W::I64LtS,
        W::I32And,
        Get(EPOCH),
        Long(900),
        W::I64RemS,
        W::I64Eqz,
        W::I32And,
        If(Empty),
        Get(EPOCH),
        Long(START),
        W::I64Sub,
        Long(900),
        W::I64DivU,
        W::I32WrapI64,
        Set(TOKEN),
    ]);
    for shift in [16, 8, 0] {
        c.extend([Get(1), Get(TOKEN), Int(shift), W::I32ShrU, Call(byte)]);
    }
    c.extend([
        Else,
        Get(1),
        Int(255),
        Call(byte),
        Get(1),
        Get(EPOCH),
        Call(virtual_call(OUTPUT, "writeLong", "(J)V", l)?),
        End,
    ]);
    Ok(())
}

fn read_epoch<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let byte = virtual_call(INPUT, "readUnsignedByte", "()I", l)?;
    c.extend([
        Get(1),
        Call(byte),
        Tee(TOKEN),
        Int(255),
        W::I32Eq,
        If(BlockType::Result(ValType::I64)),
        Get(1),
        Call(virtual_call(INPUT, "readLong", "()J", l)?),
        Else,
        Get(TOKEN),
    ]);
    for _ in 0..2 {
        c.extend([Int(8), W::I32Shl, Get(1), Call(byte), W::I32Or]);
    }
    c.extend([
        W::I64ExtendI32U,
        Long(900),
        W::I64Mul,
        Long(START),
        W::I64Add,
        End,
    ]);
    Ok(())
}

fn bits(shift: i32, mask: i32) -> [W<'static>; 5] {
    [Get(PACKED), Int(shift), W::I32ShrU, Int(mask), W::I32And]
}

// The packed word uses hours and quarter hours. Values outside those
// encodings follow the word as full signed seconds, in field order.
fn write_rule<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let ty = l.classes.load_builtin(RULE);
    let int = virtual_call(OUTPUT, "writeInt", "(I)V", l)?;
    let seconds = virtual_call(OFFSET, "getTotalSeconds", "()I", l)?;
    for (slot, local) in [(6, STANDARD), (7, BEFORE), (8, AFTER)] {
        field(ty, slot, ITEM, c);
        c.extend([Call(seconds), Set(local)]);
    }
    field(ty, 4, ITEM, c);
    c.extend([If(I), Int(86400), Else]);
    field(ty, 3, ITEM, c);
    c.extend([
        Call(virtual_call(Builtin::LocalTime, "toSecondOfDay", "()I", l)?),
        End,
        Set(TIME),
    ]);
    field(ty, 0, ITEM, c);
    c.extend([
        Call(virtual_call(Date::Month.builtin(), "getValue", "()I", l)?),
        Int(28),
        W::I32Shl,
    ]);
    field(ty, 1, ITEM, c);
    c.extend([Int(32), W::I32Add, Int(22), W::I32Shl, W::I32Or]);
    field(ty, 2, ITEM, c);
    c.extend([
        Tee(TEMP),
        W::RefIsNull,
        If(I),
        Int(0),
        Else,
        Get(TEMP),
        Call(virtual_call(
            Date::DayOfWeek.builtin(),
            "getValue",
            "()I",
            l,
        )?),
        End,
        Int(19),
        W::I32Shl,
        W::I32Or,
        Get(TIME),
        Int(3600),
        W::I32RemS,
        If(I),
        Int(31),
        Else,
        Get(TIME),
        Int(3600),
        W::I32DivS,
        End,
        Int(14),
        W::I32Shl,
        W::I32Or,
    ]);
    field(ty, 5, ITEM, c);
    c.extend([
        Call(virtual_call(Builtin::Enum, "ordinal", "()I", l)?),
        Int(12),
        W::I32Shl,
        W::I32Or,
        Get(STANDARD),
        Int(900),
        W::I32RemS,
        If(I),
        Int(255),
        Else,
        Get(STANDARD),
        Int(900),
        W::I32DivS,
        Int(128),
        W::I32Add,
        End,
        Int(4),
        W::I32Shl,
        W::I32Or,
    ]);
    for (local, shift) in [(BEFORE, 2), (AFTER, 0)] {
        c.extend([
            Get(local),
            Get(STANDARD),
            W::I32Sub,
            Tee(TOKEN),
            Int(3600),
            W::I32GtU,
            Get(TOKEN),
            Int(1800),
            W::I32RemS,
            W::I32Or,
            If(I),
            Int(3),
            Else,
            Get(TOKEN),
            Int(1800),
            W::I32DivS,
            End,
            Int(shift),
            W::I32Shl,
            W::I32Or,
        ]);
    }
    c.extend([Set(PACKED), Get(1), Get(PACKED), Call(int)]);
    for (local, shift, escape) in [
        (TIME, 14, 31),
        (STANDARD, 4, 255),
        (BEFORE, 2, 3),
        (AFTER, 0, 3),
    ] {
        c.extend(bits(shift, escape));
        c.extend([
            Int(escape),
            W::I32Eq,
            If(Empty),
            Get(1),
            Get(local),
            Call(int),
            End,
        ]);
    }
    Ok(())
}

fn read_rule<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let int = virtual_call(INPUT, "readInt", "()I", l)?;
    let offset = static_call(
        class,
        OFFSET,
        "ofTotalSeconds",
        "(I)Ljava/time/ZoneOffset;",
        l,
    )?;
    c.extend([Get(1), Call(int), Set(PACKED)]);
    c.extend(bits(28, 15));
    c.push(Call(static_call(
        class,
        Date::Month.builtin(),
        "of",
        "(I)Ljava/time/Month;",
        l,
    )?));
    c.extend(bits(22, 63));
    c.extend([Int(32), W::I32Sub]);
    c.extend(bits(19, 7));
    c.extend([
        Tee(TOKEN),
        If(REF),
        Get(TOKEN),
        Call(static_call(
            class,
            Date::DayOfWeek.builtin(),
            "of",
            "(I)Ljava/time/DayOfWeek;",
            l,
        )?),
        Else,
        W::RefNull(NULL_REF),
        End,
    ]);
    c.extend(bits(14, 31));
    c.extend([
        Tee(TIME),
        Int(31),
        W::I32Eq,
        If(I),
        Get(1),
        Call(int),
        Else,
        Get(TIME),
        Int(24),
        W::I32RemU,
        Int(3600),
        W::I32Mul,
        End,
        W::I64ExtendI32S,
        Call(static_call(
            class,
            Builtin::LocalTime,
            "ofSecondOfDay",
            "(J)Ljava/time/LocalTime;",
            l,
        )?),
        Get(TIME),
        Int(24),
        W::I32Eq,
    ]);
    let defs = l
        .classes
        .load("[Ljava/time/zone/ZoneOffsetTransitionRule$TimeDefinition;")?;
    enums::values(Time::TimeDefinition.builtin(), l, c)?;
    c.push(cast(defs));
    c.extend(bits(12, 3));
    c.extend([Tee(TOKEN), Int(3), W::I32Eq, If(Empty)]);
    documents::throw(Builtin::ArrayIndexOutOfBoundsException, l, c);
    c.extend([End, Get(TOKEN), W::ArrayGet(defs)]);
    c.extend(bits(4, 255));
    c.extend([
        Tee(TOKEN),
        Int(255),
        W::I32Eq,
        If(I),
        Get(1),
        Call(int),
        Else,
        Get(TOKEN),
        Int(128),
        W::I32Sub,
        Int(900),
        W::I32Mul,
        End,
        Tee(STANDARD),
        Call(offset),
    ]);
    for shift in [2, 0] {
        c.extend(bits(shift, 3));
        c.extend([
            Tee(TOKEN),
            Int(3),
            W::I32Eq,
            If(I),
            Get(1),
            Call(int),
            Else,
            Get(STANDARD),
            Get(TOKEN),
            Int(1800),
            W::I32Mul,
            W::I32Add,
            End,
            Call(offset),
        ]);
    }
    c.push(Call(static_call(class,RULE,"of","(Ljava/time/Month;ILjava/time/DayOfWeek;Ljava/time/LocalTime;ZLjava/time/zone/ZoneOffsetTransitionRule$TimeDefinition;Ljava/time/ZoneOffset;Ljava/time/ZoneOffset;Ljava/time/ZoneOffset;)Ljava/time/zone/ZoneOffsetTransitionRule;",l)?));
    Ok(())
}

fn start_loop(c: &mut Code) {
    c.extend([
        Int(0),
        Set(INDEX),
        W::Block(Empty),
        W::Loop(Empty),
        Get(INDEX),
        Get(COUNT),
        W::I32GeU,
        W::BrIf(1),
    ]);
}

fn end_loop(c: &mut Code) {
    c.extend([
        Get(INDEX),
        Int(1),
        W::I32Add,
        Set(INDEX),
        W::Br(0),
        End,
        End,
    ]);
}

pub(super) fn write<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let byte = virtual_call(OUTPUT, "writeByte", "(I)V", l)?;
    let int = virtual_call(OUTPUT, "writeInt", "(I)V", l)?;
    let get = virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?;
    let size = virtual_call(LIST, "size", "()I", l)?;
    let change = l.classes.load_builtin(CHANGE);
    let mut locals = LOCALS.to_vec();
    field(class, 0, 0, c);
    c.push(Set(VALUE));
    for (tag, owner) in TAGS {
        let ty = l.classes.load_builtin(owner);
        c.extend([
            Get(VALUE),
            W::RefTestNonNull(HeapType::Concrete(ty)),
            If(Empty),
            Get(1),
            Int(tag),
            Call(byte),
        ]);
        match owner {
            RULES => {
                locals.extend(zoned_date_time::materialize(
                    class,
                    VALUE,
                    2 + locals.len() as u32,
                    l,
                    c,
                )?);
                for (base, slot) in [(1, 2), (0, 3)] {
                    c.push(Get(1));
                    field(ty, slot, VALUE, c);
                    c.extend([Tee(ITEMS), Call(size), Tee(COUNT), Call(int)]);
                    start_loop(c);
                    c.extend([Get(ITEMS), Get(INDEX), Call(get), Set(ITEM)]);
                    field(change, 0, ITEM, c);
                    write_epoch(l, c)?;
                    end_loop(c);
                    field(ty, base, VALUE, c);
                    c.push(Set(TEMP));
                    time::write_offset(l, c)?;
                    start_loop(c);
                    c.extend([Get(ITEMS), Get(INDEX), Call(get), Set(ITEM)]);
                    field(change, 3, ITEM, c);
                    c.push(Set(TEMP));
                    time::write_offset(l, c)?;
                    end_loop(c);
                }
                c.push(Get(1));
                field(ty, 4, VALUE, c);
                c.extend([Tee(ITEMS), Call(size), Tee(COUNT), Call(byte)]);
                start_loop(c);
                c.extend([Get(ITEMS), Get(INDEX), Call(get), Set(ITEM)]);
                write_rule(l, c)?;
                end_loop(c);
            }
            CHANGE => {
                field(ty, 0, VALUE, c);
                write_epoch(l, c)?;
                for slot in [2, 3] {
                    field(ty, slot, VALUE, c);
                    c.push(Set(TEMP));
                    time::write_offset(l, c)?;
                }
            }
            RULE => {
                c.extend([Get(VALUE), Set(ITEM)]);
                write_rule(l, c)?;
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
    Ok(locals)
}

fn read_count<R: Read + Seek>(
    max: i32,
    message: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let read = if max == 16 {
        virtual_call(INPUT, "readByte", "()B", l)?
    } else {
        virtual_call(INPUT, "readInt", "()I", l)?
    };
    c.extend([
        Get(1),
        Call(read),
        Tee(COUNT),
        Int(max),
        W::I32GtS,
        If(Empty),
    ]);
    let text = concat::word(message, l);
    exceptions::throw_new_with_message(
        l.exception(Builtin::IoException(exceptions::io::Class::InvalidObject)),
        Call(text),
        c,
    );
    c.extend([End, Get(COUNT), Int(0), W::I32LtS, If(Empty)]);
    documents::throw(Builtin::NegativeArraySizeException, l, c);
    c.push(End);
    Ok(())
}

// Consume the epoch on the stack. Keep the offset after this transition
// as the preceding offset for the next entry in the same timeline.
fn read_change<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        Int(0),
        Get(TEMP),
        Call(static_call(
            class,
            Builtin::LocalDateTime,
            "ofEpochSecond",
            "(JILjava/time/ZoneOffset;)Ljava/time/LocalDateTime;",
            l,
        )?),
        Get(TEMP),
    ]);
    time::read_offset(class, l, c)?;
    c.extend([Tee(TEMP),Call(static_call(class,CHANGE,"of",
        "(Ljava/time/LocalDateTime;Ljava/time/ZoneOffset;Ljava/time/ZoneOffset;)Ljava/time/zone/ZoneOffsetTransition;",l)?)]);
    Ok(())
}

fn read_rules<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let longs = l.classes.load("[J")?;
    let (list, init) = collections::constructor(class, ARRAY_LIST, "()V", l)?;
    let add = virtual_call(ARRAY_LIST, "add", "(Ljava/lang/Object;)Z", l)?;
    for (base, items, message) in [
        (VALUE, ITEM, "Too many transitions"),
        (BASE_WALL, ITEMS, "Too many saving offsets"),
    ] {
        read_count(1024, message, l, c)?;
        c.extend([Get(COUNT), W::ArrayNewDefault(longs), Set(EPOCHS)]);
        start_loop(c);
        c.extend([Get(EPOCHS), cast(longs), Get(INDEX)]);
        read_epoch(l, c)?;
        c.push(W::ArraySet(longs));
        end_loop(c);
        time::read_offset(class, l, c)?;
        c.extend([
            Tee(TEMP),
            Set(base),
            W::StructNewDefault(list),
            Tee(items),
            Call(init),
        ]);
        start_loop(c);
        c.extend([
            Get(items),
            Get(EPOCHS),
            cast(longs),
            Get(INDEX),
            W::ArrayGet(longs),
        ]);
        read_change(class, l, c)?;
        c.extend([Call(add), W::Drop]);
        end_loop(c);
    }
    read_count(16, "Too many transition rules", l, c)?;
    c.extend([W::StructNewDefault(list), Tee(TEMP), Call(init)]);
    start_loop(c);
    c.push(Get(TEMP));
    read_rule(class, l, c)?;
    c.extend([Call(add), W::Drop]);
    end_loop(c);
    c.extend([Get(VALUE),Get(BASE_WALL),Get(ITEM),Get(ITEMS),Get(TEMP),
        Call(static_call(class,RULES,"of","(Ljava/time/ZoneOffset;Ljava/time/ZoneOffset;Ljava/util/List;Ljava/util/List;Ljava/util/List;)Ljava/time/zone/ZoneRules;",l)?)]);
    Ok(())
}

pub(super) fn read<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    c.extend([
        Get(1),
        Call(virtual_call(INPUT, "readByte", "()B", l)?),
        Set(TOKEN),
        Get(0),
        cast(class),
        W::Block(REF),
    ]);
    for (tag, owner) in TAGS {
        c.extend([Get(TOKEN), Int(tag), W::I32Eq, If(Empty)]);
        match owner {
            RULES => read_rules(class, l, c)?,
            CHANGE => {
                read_epoch(l, c)?;
                time::read_offset(class, l, c)?;
                c.push(Set(TEMP));
                read_change(class, l, c)?;
            }
            RULE => read_rule(class, l, c)?,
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
    Ok(LOCALS.to_vec())
}
