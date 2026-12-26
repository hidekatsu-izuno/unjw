//! Charset lookup outcomes and Java charset-name validation.

mod providers;

use super::*;
use crate::wasm::bytecode::{
    collections::{self, Class as Collection},
    concat::word,
    exceptions::{self, TAG, throw_new_with_message},
    instant::static_call,
    link::NULL_REF,
};

const NAME: u32 = 1;
const LENGTH: u32 = 2;
const INDEX: u32 = 3;
const UNIT: u32 = 4;
// Until aliases() materializes the Set, registry instances can use this
// otherwise null field for a codec ID. Java constructors only store a
// String[] or null. Never infer a codec from a custom Charset's name.
pub(super) const ALIASES: u32 = 1;
const HASH_SET: Builtin = Builtin::Collections(Collection::HashSet);

pub(super) fn construct<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let array = linker.classes.load("[Ljava/lang/String;")?;
    nonnull(1, linker, code);
    let check = static_call(
        class,
        Builtin::Document(Charset),
        "checkName",
        "(Ljava/lang/String;)V",
        linker,
    )?;
    code.extend([
        W::LocalGet(1),
        W::Call(check),
        W::LocalGet(2),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::LocalSet(2),
        W::End,
    ]);
    for_alias(array, 2, 3, code, |code| {
        nonnull(5, linker, code);
        code.extend([W::LocalGet(5), W::Call(check)]);
    });
    if linker.classes.target_release() >= 17 {
        let copy = static_call(
            class,
            Builtin::Streams(crate::wasm::bytecode::streams::Class::Arrays),
            "copyOf",
            "([Ljava/lang/Object;I)[Ljava/lang/Object;",
            linker,
        )?;
        code.extend([
            W::LocalGet(2),
            W::LocalGet(3),
            W::Call(copy),
            W::LocalSet(2),
        ]);
    }
    store(class, 0, 1, code);
    store(class, ALIASES, 2, code);
    Ok(vec![ValType::I32, ValType::I32, PAYLOAD])
}

pub(super) fn registered<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let starts_with = virtual_call(Builtin::String, "startsWith", "(Ljava/lang/String;)Z", linker)?;
    for prefix in ["X-", "x-"] {
        field(class, 0, 0, code);
        code.extend([W::Call(word(prefix, linker)), W::Call(starts_with)]);
    }
    code.extend([W::I32Or, W::I32Eqz]);
    Ok(())
}

pub(super) fn contains<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let get_class = linker.object_class_function();
    // All platform charsets share one runtime class. A user-defined
    // Charset can have exactly the same canonical name as a platform one.
    code.extend([W::LocalGet(1), W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, 0, 1, code);
    code.extend(standard::backing(string, chars));
    code.extend([
        W::LocalSet(2),
        W::LocalGet(0),
        W::Call(get_class),
        W::LocalGet(1),
        W::Call(get_class),
        W::RefEq,
        W::LocalSet(3),
        W::End,
    ]);
    field(class, 0, 0, code);
    code.extend(standard::backing(string, chars));
    code.extend([
        W::LocalGet(2),
        W::RefCastNullable(HeapType::Concrete(chars)),
        W::LocalGet(3),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::CharsetContains)),
        W::LocalTee(3),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(linker.exception(Builtin::NullPointerException)));
    code.extend([W::End, W::LocalGet(3)]);
    Ok(vec![PAYLOAD, ValType::I32])
}

pub(super) fn aliases<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const INPUT: u32 = 1;
    const SET: u32 = 2;
    const NAME: u32 = 3;
    const LOCALS: u32 = 4;
    let array = linker.classes.load("[Ljava/lang/String;")?;
    field(class, ALIASES, 0, code);
    code.extend([
        W::LocalTee(INPUT),
        W::RefTestNonNull(HeapType::I31),
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::LocalSet(INPUT),
        W::End,
        W::LocalGet(INPUT),
        W::RefIsNull,
        W::I32Eqz,
        W::LocalGet(INPUT),
        W::RefTestNonNull(HeapType::Concrete(array)),
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(INPUT),
        W::Return,
        W::End,
    ]);
    if linker.classes.target_release() >= 21 {
        let of = static_call(
            class,
            Builtin::Collections(Collection::Set),
            "of",
            "([Ljava/lang/Object;)Ljava/util/Set;",
            linker,
        )?;
        code.extend([
            W::LocalGet(INPUT),
            W::RefTestNonNull(HeapType::Concrete(array)),
            W::If(BlockType::Empty),
            W::LocalGet(INPUT),
            W::Call(of),
            W::LocalSet(SET),
        ]);
        store(class, ALIASES, SET, code);
        code.extend([W::LocalGet(SET), W::Return, W::End]);
    }
    let (set, init) = collections::constructor(class, HASH_SET, "()V", linker)?;
    let add = virtual_call(HASH_SET, "add", "(Ljava/lang/Object;)Z", linker)?;
    code.extend([
        W::StructNewDefault(set),
        W::LocalTee(SET),
        W::Call(init),
        W::LocalGet(INPUT),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    field(class, 0, 0, code);
    code.push(W::LocalSet(NAME));
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    code.extend(standard::text(NAME, string, chars));
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(0),
        W::ArrayNewDefault(array),
        W::StructNewDefault(string),
        W::Call(linker.import(Import::CharsetAliases)),
        W::LocalSet(INPUT),
        W::End,
    ]);
    for_alias(array, INPUT, LOCALS, code, |code| {
        code.extend([
            W::LocalGet(SET),
            W::LocalGet(LOCALS + 2),
            W::Call(add),
            W::Drop,
        ]);
    });
    let immutable = static_call(
        class,
        Builtin::Collections(Collection::Collections),
        "unmodifiableSet",
        "(Ljava/util/Set;)Ljava/util/Set;",
        linker,
    )?;
    code.extend([W::LocalGet(SET), W::Call(immutable), W::LocalSet(SET)]);
    store(class, ALIASES, SET, code);
    code.push(W::LocalGet(SET));
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
    ])
}

fn for_alias(
    array: u32,
    source: u32,
    locals: u32,
    code: &mut Vec<W<'static>>,
    visit: impl FnOnce(&mut Vec<W<'static>>),
) {
    let (length, index, element) = (locals, locals + 1, locals + 2);
    code.extend([
        W::LocalGet(source),
        cast(array),
        W::ArrayLen,
        W::LocalSet(length),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(length),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(source),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::LocalSet(element),
    ]);
    visit(code);
    code.extend([
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
    ]);
}

fn store(class: u32, slot: u32, local: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(local),
        W::StructSet {
            struct_type_index: class,
            field_index: slot,
        },
    ]);
}

const LOOKUP: &str = "(Ljava/lang/String;)Ljava/nio/charset/Charset;";

pub(super) fn check_name<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(0, linker, code);
    let chars = linker.classes.load("[C")?;
    code.extend(standard::text(0, linker.runtime_string(), chars));
    code.extend([
        W::LocalTee(NAME),
        cast(chars),
        W::ArrayLen,
        W::LocalSet(LENGTH),
    ]);
    validate_name(chars, linker, code);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32, ValType::I32])
}

pub(super) fn public_lookup<R: Read + Seek>(
    operation: Op,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let lookup = static_call(class, Builtin::Document(Charset), "lookup", LOOKUP, linker)?;
    if matches!(operation, Op::CharsetFallback) {
        exceptions::open_catch(code);
        code.extend([
            W::LocalGet(0),
            W::Call(lookup),
            W::LocalTee(2),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Return,
            W::End,
            W::LocalGet(2),
            W::Return,
        ]);
        exceptions::close_catch(code);
        code.extend([
            W::LocalTee(2),
            W::RefTestNonNull(HeapType::Concrete(
                linker.exception(Builtin::IllegalCharsetNameException),
            )),
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Return,
            W::End,
            W::LocalGet(2),
            W::Throw(TAG),
        ]);
        return Ok(vec![PAYLOAD]);
    }
    code.extend([W::LocalGet(0), W::Call(lookup)]);
    if matches!(operation, Op::CharsetSupported) {
        code.extend([W::RefIsNull, W::I32Eqz]);
        return Ok(vec![]);
    }
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    reject_name(Builtin::UnsupportedCharsetException, linker, code);
    code.extend([W::End, W::LocalGet(1)]);
    Ok(vec![PAYLOAD])
}

pub(super) fn lookup<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
    throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(word("Null charset name", linker)),
        code,
    );
    code.push(W::End);
    let cache = linker
        .classes
        .declares_charset_provider()
        .then(|| providers::Cache::new(linker, code));
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend(standard::text(0, string, chars));
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(-1),
        W::Call(linker.import(Import::CharsetEntry)),
        W::LocalSet(COUNT),
        W::LocalSet(KIND),
        W::LocalSet(SLOT),
        W::LocalTee(NAME),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    if cache.is_some() {
        providers::lookup(class, linker, code)?;
    }
    // Providers get the original spelling before name validation.
    code.extend([
        W::LocalGet(NAME),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(static_call(
            class,
            Builtin::Document(Charset),
            "checkName",
            "(Ljava/lang/String;)V",
            linker,
        )?),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::Else,
        W::LocalGet(NAME),
        W::StructNew(string),
        W::LocalSet(NAME),
    ]);
    resolved(NAME, linker, code)?;
    code.extend([W::LocalSet(NAME), W::End]);
    if let Some(cache) = cache {
        cache.insert(code);
    }
    code.push(W::LocalGet(NAME));
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ])
}

pub(super) fn available<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let tree = Builtin::Collections(Collection::TreeMap);
    let (map, init) = collections::constructor(class, tree, "(Ljava/util/Comparator;)V", linker)?;
    let put = virtual_call(
        tree,
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        linker,
    )?;
    let wrap = static_call(
        class,
        Builtin::Collections(Collection::Collections),
        "unmodifiableSortedMap",
        "(Ljava/util/SortedMap;)Ljava/util/SortedMap;",
        linker,
    )?;
    code.extend([W::StructNewDefault(map), W::LocalTee(0)]);
    if linker.classes.target_release() == 8 {
        use crate::wasm::bytecode::{Value, language::comparator::order::ASCII_INSENSITIVE};
        let kind = linker.builtin_instance(ASCII_INSENSITIVE);
        let slot = linker.builtin_global(
            "sun/misc/ASCIICaseInsensitiveComparator/CASE_INSENSITIVE_ORDER",
            Value::Ref(kind),
        );
        crate::wasm::bytecode::resource::load_or_init_default(kind, slot, code);
    } else {
        let order = linker.object_constant(Builtin::String, "CASE_INSENSITIVE_ORDER");
        code.extend([
            W::Call(linker.initialize(order.owner)),
            W::GlobalGet(order.index),
        ]);
    }
    code.push(W::Call(init));
    template("[C", linker, code)?;
    code.extend([
        W::LocalSet(2),
        W::Loop(BlockType::Empty),
        W::LocalGet(2),
        cast(linker.classes.load("[C")?),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::LocalGet(SLOT),
        W::Call(linker.import(Import::CharsetEntry)),
        W::LocalSet(COUNT),
        W::LocalSet(KIND),
        W::LocalSet(SLOT),
        cast(linker.classes.load("[C")?),
        W::StructNew(linker.runtime_string()),
        W::LocalSet(1),
        W::LocalGet(0),
        W::LocalGet(1),
    ]);
    resolved(1, linker, code)?;
    code.extend([
        W::Call(put),
        W::Drop,
        W::LocalGet(SLOT),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(SLOT),
        W::LocalGet(COUNT),
        W::I32LtU,
        W::BrIf(0),
        W::End,
    ]);
    let providers = linker.classes.declares_charset_provider();
    if providers {
        providers::enumerate(class, linker, code)?;
    }
    code.extend([W::LocalGet(0), W::Call(wrap)]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ])
}

pub(super) fn default_charset<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let slot = linker.default_charset();
    let string = linker.runtime_string();
    code.extend([W::GlobalGet(slot), W::RefIsNull, W::If(BlockType::Empty)]);
    template("[C", linker, code)?;
    code.extend([
        W::Call(linker.import(Import::TextDefaultCharset)),
        W::StructNew(string),
        W::LocalSet(0),
    ]);
    code.extend(standard::text(0, string, linker.classes.load("[C")?));
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(-1),
        W::Call(linker.import(Import::CharsetEntry)),
        W::LocalSet(COUNT),
        W::LocalSet(KIND),
        W::LocalSet(SLOT),
        W::Drop,
    ]);
    resolved(0, linker, code)?;
    code.extend([W::GlobalSet(slot), W::End, W::GlobalGet(slot)]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ])
}

// Shared local layout in lookup, availableCharsets and defaultCharset.
const SLOT: u32 = 4;
const KIND: u32 = 5;
const COUNT: u32 = 6;

fn resolved<R: Read + Seek>(
    name: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let equals = linker.string_equals();
    let charset = instance(Charset, linker);
    let array = linker.classes.load("[Ljava/nio/charset/Charset;")?;
    let cache = linker.charset_instances(array);
    code.push(W::Block(BlockType::Result(PAYLOAD)));
    for &standard in charsets(linker.classes.target_release()) {
        let constant = linker.object_constant(Builtin::Document(StandardCharsets), standard);
        code.extend([
            W::LocalGet(name),
            W::Call(word(&standard.replace('_', "-"), linker)),
            W::Call(equals),
            W::If(BlockType::Empty),
            W::Call(linker.initialize(constant.owner)),
            W::GlobalGet(constant.index),
            W::Br(1),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(SLOT),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(name),
        W::RefNull(NULL_REF),
        W::StructNew(charset),
        W::Br(1),
        W::End,
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(COUNT),
        W::ArrayNewDefault(array),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
        cast(array),
        W::LocalGet(SLOT),
        W::ArrayGet(array),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::GlobalGet(cache),
        cast(array),
        W::LocalGet(SLOT),
        W::LocalGet(name),
        W::LocalGet(KIND),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(KIND),
        W::RefI31,
        W::Else,
        W::RefNull(NULL_REF),
        W::End,
        W::StructNew(charset),
        W::ArraySet(array),
        W::End,
        W::GlobalGet(cache),
        cast(array),
        W::LocalGet(SLOT),
        W::ArrayGet(array),
        W::End,
    ]);
    Ok(())
}

fn validate_name<R: Read + Seek>(chars: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::Block(BlockType::Empty),
        W::Block(BlockType::Empty),
        W::LocalGet(LENGTH),
        W::I32Eqz,
        W::BrIf(0),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LENGTH),
        W::I32GeU,
        W::BrIf(2),
        W::LocalGet(NAME),
        cast(chars),
        W::LocalGet(INDEX),
        W::ArrayGetU(chars),
        W::LocalSet(UNIT),
        W::LocalGet(UNIT),
        W::I32Const(i32::from(b' ')),
        W::I32Or,
        W::I32Const(i32::from(b'a')),
        W::I32Sub,
        W::I32Const(i32::from(b'z' - b'a')),
        W::I32LeU,
        W::LocalGet(UNIT),
        W::I32Const(i32::from(b'0')),
        W::I32Sub,
        W::I32Const(9),
        W::I32LeU,
        W::I32Or,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    for (index, &punctuation) in b"-+._:".iter().enumerate() {
        code.extend([
            W::LocalGet(UNIT),
            W::I32Const(i32::from(punctuation)),
            W::I32Eq,
        ]);
        if index != 0 {
            code.push(W::I32Or);
        }
    }
    code.extend([
        W::LocalGet(INDEX),
        W::I32Const(0),
        W::I32GtU,
        W::I32And,
        W::End,
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
    ]);
    reject_name(Builtin::IllegalCharsetNameException, linker, code);
    code.push(W::End);
}

fn reject_name<R: Read + Seek>(
    builtin: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let class = linker.exception(builtin);
    let [cause, suppress, detail, flags, trace, allocate] =
        exceptions::new_throwable(class, W::RefNull(NULL_REF), W::LocalGet(0), false);
    code.extend([
        cause,
        suppress,
        detail,
        flags,
        trace,
        W::LocalGet(0),
        allocate,
        W::Throw(TAG),
    ]);
}
