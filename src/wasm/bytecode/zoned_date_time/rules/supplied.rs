//! Immutable transition tables supplied by an application. A null standard
//! offset distinguishes host-backed zones from the five-argument factory.
use super::*;
use W::{Call, LocalGet as Get, LocalSet as Set, LocalTee as Tee};
const STD: u32 = 1;
const STANDARDS: u32 = 2;
const WALLS: u32 = 3;
const LAST: u32 = 4;
const T: Builtin = ZoneOffsetTransition.builtin();
const E: BlockType = BlockType::Empty;
const R: BlockType = BlockType::Result(PAYLOAD);
const OFFSET_AT: &str = "(Ljava/time/Instant;)Ljava/time/ZoneOffset;";
const LOCAL_AT: &str = "(Ljava/time/LocalDateTime;)Ljava/time/ZoneOffset;";
const GET: &str = "(I)Ljava/lang/Object;";
const EQUALS: &str = "(Ljava/lang/Object;)Z";
use crate::wasm::bytecode::Code;

pub(super) fn create<Rd: Read + Seek>(
    class: u32,
    l: &mut Linker<Rd>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    for (i, key) in [
        "baseStandardOffset",
        "baseWallOffset",
        "standardOffsetTransitionList",
        "transitionList",
        "lastRules",
    ]
    .into_iter()
    .enumerate()
    {
        require_nonnull(i as u32, key, l, c);
    }
    c.extend([Get(1), Get(0)]);
    let (ty, init) = collections::constructor(
        class,
        Builtin::Collections(collections::Class::ArrayList),
        "(Ljava/util/Collection;)V",
        l,
    )?;
    let freeze = instant::static_call(
        class,
        COLLECTIONS,
        "unmodifiableList",
        "(Ljava/util/List;)Ljava/util/List;",
        l,
    )?;
    for slot in 2..=3 {
        c.extend([
            W::StructNewDefault(ty),
            Tee(5),
            Get(slot),
            Call(init),
            Get(5),
            Call(freeze),
        ]);
    }
    // A custom List can expose a mutable array with a different length
    // from size(). Validate and retain the same private, typed snapshot.
    let rules = l
        .classes
        .load("[Ljava/time/zone/ZoneOffsetTransitionRule;")?;
    // toArray() may return a covariant array. Its nominal Wasm type is
    // distinct from Object[], but all reference arrays share this storage.
    let storage = l
        .classes
        .reference_array()
        .expect("reference array storage");
    c.extend([
        Get(4),
        Call(virtual_call(LIST, "size", "()I", l)?),
        W::I32Const(0),
        W::I32GtS,
        W::If(R),
        Get(4),
        Call(virtual_call(LIST, "toArray", "()[Ljava/lang/Object;", l)?),
        Set(4),
    ]);
    nonnull(4, l, c);
    c.extend([
        Get(4),
        W::I32Const(0),
        Get(4),
        cast(storage),
        W::ArrayLen,
        Tee(6),
        W::ArrayNewDefault(rules),
        Tee(5),
        W::I32Const(0),
        Get(6),
        Call(instant::static_call(
            class,
            Builtin::System,
            "arraycopy",
            "(Ljava/lang/Object;ILjava/lang/Object;II)V",
            l,
        )?),
        Get(6),
        W::I32Const(16),
        W::I32GtU,
        W::If(E),
    ]);
    throw_message(
        Builtin::IllegalArgumentException,
        concat::word("Too many transition rules", l),
        l,
        c,
    );
    c.extend([
        W::End,
        Get(5),
        Call(instant::static_call(
            class,
            Builtin::Streams(crate::wasm::bytecode::streams::Class::Arrays),
            "asList",
            "([Ljava/lang/Object;)Ljava/util/List;",
            l,
        )?),
        Call(freeze),
        W::Else,
        Call(instant::static_call(
            class,
            COLLECTIONS,
            "emptyList",
            "()Ljava/util/List;",
            l,
        )?),
        W::End,
        W::StructNew(l.builtin_instance(RULES_CLASS)),
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}

pub(super) fn begin(class: u32, c: &mut Code) {
    field(class, STD, 0, c);
    c.extend([W::RefIsNull, W::I32Eqz, W::If(E)]);
}

pub(super) fn fixed<Rd: Read + Seek>(class: u32, l: &mut Linker<Rd>, c: &mut Code) -> Result<()> {
    begin(class, c);
    field(class, STD, 0, c);
    field(class, RULE_ZONE, 0, c);
    c.push(Call(virtual_call(OFFSET_CLASS, "equals", EQUALS, l)?));
    for slot in STANDARDS..=LAST {
        field(class, slot, 0, c);
        c.extend([Call(virtual_call(LIST, "isEmpty", "()Z", l)?), W::I32And]);
    }
    c.extend([W::Return, W::End]);
    Ok(())
}

pub(super) fn season<Rd: Read + Seek>(
    method: Method,
    class: u32,
    l: &mut Linker<Rd>,
    c: &mut Code,
) -> Result<()> {
    begin(class, c);
    if let Method::Daylight(predicate) = method {
        let seconds = virtual_call(OFFSET_CLASS, "getTotalSeconds", "()I", l)?;
        for op in ["getOffset", "getStandardOffset"] {
            c.extend([
                Get(0),
                Get(1),
                Call(virtual_call(RULES_CLASS, op, OFFSET_AT, l)?),
                Call(seconds),
            ]);
        }
        if predicate {
            c.push(W::I32Ne);
        } else {
            c.extend([
                W::I32Sub,
                W::I64ExtendI32S,
                Call(instant::static_call(
                    class,
                    Builtin::Http(crate::wasm::bytecode::http::Class::Duration),
                    "ofSeconds",
                    "(J)Ljava/time/Duration;",
                    l,
                )?),
            ]);
        }
    } else {
        field(class, STD, 0, c);
        c.push(Set(2));
        field(class, STANDARDS, 0, c);
        c.extend([
            Call(virtual_call(LIST, "size", "()I", l)?),
            Set(3),
            W::Block(E),
            W::Loop(E),
            Get(3),
            W::I32Eqz,
            W::BrIf(1),
        ]);
        nonnull(1, l, c);
        field(class, STANDARDS, 0, c);
        c.extend([
            Get(3),
            W::I32Const(1),
            W::I32Sub,
            Tee(3),
            Call(virtual_call(LIST, "get", GET, l)?),
            Tee(4),
            Call(virtual_call(T, "toEpochSecond", "()J", l)?),
        ]);
        field(
            l.classes.load_builtin(Builtin::Instant),
            instant::SECONDS,
            1,
            c,
        );
        c.extend([
            W::I64GtS,
            W::BrIf(0),
            Get(4),
            Call(virtual_call(T, "getOffsetAfter", GET_OFFSET, l)?),
            Set(2),
            W::End,
            W::End,
            Get(2),
        ]);
    }
    c.extend([W::Return, W::End]);
    Ok(())
}

pub(super) fn valid<Rd: Read + Seek>(
    class: u32,
    single: u32,
    empty: u32,
    l: &mut Linker<Rd>,
    c: &mut Code,
) -> Result<()> {
    begin(class, c);
    c.extend([
        Get(0),
        Get(1),
        Call(virtual_call(
            RULES_CLASS,
            "getTransition",
            "(Ljava/time/LocalDateTime;)Ljava/time/zone/ZoneOffsetTransition;",
            l,
        )?),
        Tee(2),
        W::RefIsNull,
        W::If(E),
        Get(0),
        Get(1),
        Call(virtual_call(RULES_CLASS, "getOffset", LOCAL_AT, l)?),
        Call(single),
        W::Return,
        W::End,
        Get(2),
        Call(virtual_call(T, "isGap", "()Z", l)?),
        W::If(E),
        Call(empty),
        W::Return,
        W::End,
    ]);
    let legacy = l.classes.target_release() == 8;
    if legacy {
        let (ty, init) = collections::constructor(
            class,
            Builtin::Collections(collections::Class::ArrayList),
            "()V",
            l,
        )?;
        c.extend([W::StructNewDefault(ty), Tee(6), Call(init)]);
    }
    for op in ["getOffsetBefore", "getOffsetAfter"] {
        if legacy {
            c.push(Get(6));
        }
        c.extend([Get(2), Call(virtual_call(T, op, GET_OFFSET, l)?)]);
        if legacy {
            c.extend([
                Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", l)?),
                W::Drop,
            ]);
        }
    }
    if legacy {
        c.push(Get(6));
    } else {
        c.push(Call(instant::static_call(
            class,
            LIST,
            "of",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;",
            l,
        )?));
    }
    c.extend([W::Return, W::End]);
    Ok(())
}

// A region ID is not part of the Java ZoneRules value. Expand its two
// timelines when comparing, hashing or serializing the complete rule set.
pub(in crate::wasm::bytecode) fn materialize<Rd: Read + Seek>(
    owner: u32,
    value: u32,
    scratch: u32,
    l: &mut Linker<Rd>,
    c: &mut Code,
) -> Result<[ValType; 5]> {
    let class = l.builtin_instance(RULES_CLASS);
    let [base, before, changes, epoch, after] = std::array::from_fn(|n| scratch + n as u32);
    let start = -62_135_596_800; // Same lower bound as getTransitions().
    let instant = instant::static_call(
        owner,
        Builtin::Instant,
        "ofEpochSecond",
        "(J)Ljava/time/Instant;",
        l,
    )?;
    let list = Builtin::Collections(collections::Class::ArrayList);
    let (array, init) = collections::constructor(owner, list, "()V", l)?;
    field(class, STD, value, c);
    c.extend([
        W::RefIsNull,
        W::If(E),
        Get(value),
        W::I64Const(start),
        Call(instant),
        Call(virtual_call(
            RULES_CLASS,
            "getStandardOffset",
            OFFSET_AT,
            l,
        )?),
        Tee(base),
        Set(before),
        W::StructNewDefault(array),
        Tee(changes),
        Call(init),
        W::I64Const(start),
        Set(epoch),
        W::Block(E),
        W::Loop(E),
    ]);
    field(class, RULE_ZONE, value, c);
    zone_text(l, c)?;
    c.extend([
        Get(epoch),
        W::I32Const(0),
        W::I32Const(abi::TRANSITION_STANDARD),
        Call(l.import(Import::ZonedTransition)),
        Set(after),
        W::Drop,
        Set(epoch),
        W::I32Eqz,
        W::BrIf(1),
        Get(changes),
        Get(epoch),
        Get(epoch),
        W::I32Const(0),
        Get(before),
        Call(instant::static_call(
            owner,
            Builtin::LocalDateTime,
            "ofEpochSecond",
            "(JILjava/time/ZoneOffset;)Ljava/time/LocalDateTime;",
            l,
        )?),
        Get(before),
    ]);
    new_offset(after, l, c)?;
    c.extend([
        Tee(before),
        W::StructNew(l.builtin_instance(T)),
        Call(virtual_call(list, "add", "(Ljava/lang/Object;)Z", l)?),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
        Get(value),
        W::I64Const(start),
        Call(instant),
        Call(virtual_call(RULES_CLASS, "getOffset", OFFSET_AT, l)?),
        Get(base),
        Get(changes),
        Get(value),
        Call(virtual_call(
            RULES_CLASS,
            "getTransitions",
            "()Ljava/util/List;",
            l,
        )?),
        Get(value),
        Call(virtual_call(
            RULES_CLASS,
            "getTransitionRules",
            "()Ljava/util/List;",
            l,
        )?),
        W::StructNew(class),
        Set(value),
        W::End,
    ]);
    Ok([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I64, ValType::I32])
}

// Arrays.hashCode on the separate epoch and offset arrays used by ZoneRules.
fn hash<Rd: Read + Seek>(class: u32, l: &mut Linker<Rd>, c: &mut Code) -> Result<Vec<ValType>> {
    c.extend([
        Get(0),
        Call(virtual_call(RULES_CLASS, "isFixedOffset", "()Z", l)?),
        W::If(E),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    let scratch = materialize(class, 0, 7, l, c)?;
    field(class, LAST, 0, c);
    c.extend([Call(virtual_call(LIST, "hashCode", "()I", l)?), Set(1)]);
    for (base, slot) in [(STD, STANDARDS), (RULE_ZONE, WALLS)] {
        c.extend([W::I32Const(1), Set(2), W::I32Const(31)]);
        field(class, base, 0, c);
        let seconds = virtual_call(OFFSET_CLASS, "getTotalSeconds", "()I", l)?;
        c.extend([
            Call(seconds),
            W::I32Add,
            Set(3),
            W::I32Const(0),
            Set(4),
            W::Block(E),
            W::Loop(E),
            Get(4),
        ]);
        field(class, slot, 0, c);
        c.extend([
            Call(virtual_call(LIST, "size", "()I", l)?),
            W::I32GeU,
            W::BrIf(1),
        ]);
        field(class, slot, 0, c);
        c.extend([
            Get(4),
            Call(virtual_call(LIST, "get", GET, l)?),
            Tee(5),
            Call(virtual_call(T, "toEpochSecond", "()J", l)?),
            Set(6),
            Get(2),
            W::I32Const(31),
            W::I32Mul,
            Get(6),
            Get(6),
            W::I64Const(32),
            W::I64ShrU,
            W::I64Xor,
            W::I32WrapI64,
            W::I32Add,
            Set(2),
            Get(3),
            W::I32Const(31),
            W::I32Mul,
            Get(5),
            Call(virtual_call(T, "getOffsetAfter", GET_OFFSET, l)?),
            Call(seconds),
            W::I32Add,
            Set(3),
            Get(4),
            W::I32Const(1),
            W::I32Add,
            Set(4),
            W::Br(0),
            W::End,
            W::End,
            Get(1),
            Get(2),
            W::I32Xor,
            Get(3),
            W::I32Xor,
            Set(1),
        ]);
    }
    c.push(Get(1));
    let mut locals = vec![
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I64,
    ];
    locals.extend(scratch);
    Ok(locals)
}

pub(super) fn value<Rd: Read + Seek>(
    method: Method,
    class: u32,
    l: &mut Linker<Rd>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if matches!(method, Method::Hash) {
        return hash(class, l, c);
    }
    if matches!(method, Method::Equals) {
        let fixed = virtual_call(RULES_CLASS, "isFixedOffset", "()Z", l)?;
        c.extend([
            Get(1),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::I32Eqz,
            W::If(E),
            W::I32Const(0),
            W::Return,
            W::End,
            Get(0),
            Call(fixed),
            Get(1),
            Call(fixed),
            W::I32And,
            W::If(E),
        ]);
        for slot in 0..=1 {
            c.extend([
                Get(slot),
                W::RefNull(NULL_REF),
                Call(virtual_call(RULES_CLASS, "getOffset", OFFSET_AT, l)?),
            ]);
        }
        c.extend([
            Call(virtual_call(OFFSET_CLASS, "equals", EQUALS, l)?),
            W::Return,
            W::End,
        ]);
        let scratch = materialize(class, 0, 2, l, c)?;
        materialize(class, 1, 2, l, c)?;
        for i in RULE_ZONE..=LAST {
            field(class, i, 0, c);
            field(class, i, 1, c);
            c.push(Call(instant::static_call(
                class,
                Builtin::Objects,
                "equals",
                "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                l,
            )?));
            if i != RULE_ZONE {
                c.push(W::I32And);
            }
        }
        return Ok(scratch.to_vec());
    }
    c.push(Call(concat::word("ZoneRules[currentStandardOffset=", l)));
    field(class, STD, 0, c);
    c.extend([
        W::RefIsNull,
        W::If(R),
        Get(0),
        Call(instant::static_call(
            class,
            Builtin::Instant,
            "now",
            "()Ljava/time/Instant;",
            l,
        )?),
        Call(virtual_call(
            RULES_CLASS,
            "getStandardOffset",
            OFFSET_AT,
            l,
        )?),
        W::Else,
    ]);
    field(class, STANDARDS, 0, c);
    c.extend([
        Call(virtual_call(LIST, "size", "()I", l)?),
        Tee(1),
        W::If(R),
    ]);
    field(class, STANDARDS, 0, c);
    c.extend([
        Get(1),
        W::I32Const(1),
        W::I32Sub,
        Call(virtual_call(LIST, "get", GET, l)?),
        Call(virtual_call(T, "getOffsetAfter", GET_OFFSET, l)?),
        W::Else,
    ]);
    field(class, STD, 0, c);
    c.extend([
        W::End,
        W::End,
        Call(virtual_call(OFFSET_CLASS, "getId", GET_ID, l)?),
        Call(concat::word("]", l)),
        Call(l.concatenate_strings(3)),
    ]);
    Ok(vec![ValType::I32])
}
