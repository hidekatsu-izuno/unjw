//! Lazy stream sources for Pattern.splitAsStream and Matcher.results.
use super::*;
use crate::wasm::bytecode::{collections, instant::static_call, streams};

const MATCHER: u32 = 2;
const PENDING: u32 = 3;
const CURSOR: u32 = 4;
const EMPTIES: u32 = 5;
const EXPECTED: u32 = 6;
const DONE: u32 = 7;
pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
];

pub(super) fn stream<R: Read + Seek>(
    class: u32,
    results: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let split = static_call(
        class,
        Builtin::Collections(collections::Class::Spliterators),
        "spliteratorUnknownSize",
        "(Ljava/util/Iterator;I)Ljava/util/Spliterator;",
        linker,
    )?;
    let stream = static_call(
        class,
        Builtin::Streams(streams::Class::StreamSupport),
        "stream",
        "(Ljava/util/Spliterator;Z)Ljava/util/stream/Stream;",
        linker,
    )?;
    if results {
        code.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF), W::LocalGet(0)]);
    } else {
        code.extend([W::LocalGet(0), W::LocalGet(1)]);
        // Java 8 binds the matcher at stream creation. Later releases
        // observe changes to a mutable source until traversal begins.
        if linker.classes.target_release() == 8 {
            code.extend([
                W::LocalGet(0),
                W::LocalGet(1),
                W::Call(call_virtual(
                    RegexPattern.builtin(),
                    "matcher",
                    NEW_MATCHER,
                    linker,
                )?),
            ]);
        } else {
            code.push(W::RefNull(NULL_REF));
        }
    }
    code.extend([
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::I32Const(0),
        W::I32Const(-1),
        W::I32Const(0),
        W::StructNew(linker.builtin_instance(RegexIterator.builtin())),
        W::I32Const(0x10 | 0x100), // ORDERED | NONNULL
        W::Call(split),
        W::I32Const(0),
        W::Call(stream),
    ]);
    Ok(())
}

pub(super) fn next<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let iter = Builtin::Collections(collections::Class::Iterator);
    code.extend([
        W::LocalGet(0),
        W::Call(call_virtual(iter, "hasNext", BOOL, linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NoSuchElementException),
    ));
    code.push(W::End);
    read(class, 0, EMPTIES, code);
    code.extend([W::If(BlockType::Empty), W::LocalGet(0), cast(class)]);
    read(class, 0, EMPTIES, code);
    code.extend([
        W::I32Const(1),
        W::I32Sub,
        write(class, EMPTIES),
        W::Call(concat::word("", linker)),
        W::Return,
        W::End,
    ]);
    read(class, 0, PENDING, code);
    put(class, 0, PENDING, W::RefNull(NULL_REF), code);
    Ok(())
}

fn check_version<R: Read + Seek>(
    class: u32,
    matcher: u32,
    current: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    read(class, 0, EXPECTED, code);
    code.extend([W::I32Const(0), W::I32GeS, W::If(BlockType::Empty)]);
    read(class, 0, EXPECTED, code);
    read(matcher, current, VERSION, code);
    code.extend([W::I32Ne, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::ConcurrentModificationException),
    ));
    code.extend([W::End, W::End]);
}

// Matcher.results claims the rest of the iterator before invoking user code.
// An exception or reentrant traversal must not expose a second cursor.
pub(super) fn each<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const MATCH: u32 = 2;
    const VERSION_BEFORE: u32 = 3;
    let matcher = linker.classes.load_builtin(RegexMatcher.builtin());
    let find = call_virtual(RegexMatcher.builtin(), "find", BOOL, linker)?;
    let snapshot = call_virtual(RegexMatcher.builtin(), "toMatchResult", NEW_RESULT, linker)?;
    let accept = call_virtual(
        Builtin::Sam(crate::wasm::bytecode::sam::CONSUMER),
        "accept",
        "(Ljava/lang/Object;)V",
        linker,
    )?;
    // Pattern.splitAsStream uses the same iterator class and ordinary traversal.
    let (default_each, _) = linker.special_call(
        class,
        &MethodRef {
            class: collections::Class::Iterator.name().into(),
            name: "forEachRemaining".into(),
            descriptor: "(Ljava/util/function/Consumer;)V".into(),
        },
        true,
    )?;
    read(class, 0, PATTERN, code);
    code.extend([
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(default_each),
        W::Return,
        W::End,
    ]);
    nonnull(1, linker, code);
    read(class, 0, MATCHER, code);
    code.push(W::LocalSet(MATCH));
    check_version(class, matcher, MATCH, linker, code);
    read(class, 0, DONE, code);
    code.extend([W::If(BlockType::Empty), W::Return, W::End]);
    put(class, 0, DONE, W::I32Const(1), code);
    put(class, 0, EXPECTED, W::I32Const(-1), code);
    read(class, 0, PENDING, code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(MATCH),
        W::Call(find),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::Else,
    ]);
    put(class, 0, PENDING, W::RefNull(NULL_REF), code);
    code.extend([W::End, W::Loop(BlockType::Empty)]);
    read(matcher, MATCH, VERSION, code);
    code.extend([
        W::LocalSet(VERSION_BEFORE),
        W::LocalGet(1),
        W::LocalGet(MATCH),
        W::Call(snapshot),
        W::Call(accept),
    ]);
    read(matcher, MATCH, VERSION, code);
    code.extend([
        W::LocalGet(VERSION_BEFORE),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::ConcurrentModificationException),
    ));
    code.extend([
        W::End,
        W::LocalGet(MATCH),
        W::Call(find),
        W::BrIf(0),
        W::End,
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}

pub(super) fn has_next<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const MATCH: u32 = 1;
    const TEXT: u32 = 2;
    const START: u32 = 3;
    const END: u32 = 4;
    const LENGTH: u32 = 5;
    let matcher = linker.classes.load_builtin(RegexMatcher.builtin());
    let find = call_virtual(RegexMatcher.builtin(), "find", BOOL, linker)?;
    read(class, 0, DONE, code);
    code.extend([W::If(BlockType::Empty), W::I32Const(0), W::Return, W::End]);
    read(class, 0, MATCHER, code);
    code.push(W::LocalSet(MATCH));

    // Matcher.results continues from the current matcher, binding its
    // modification count on the first find rather than at stream creation.
    check_version(class, matcher, MATCH, linker, code);
    read(class, 0, PENDING, code);
    code.push(W::RefIsNull);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    read(class, 0, PATTERN, code);
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(MATCH),
        W::Call(find),
        // A failed find also advances the version observed by a later bulk read.
        W::LocalGet(0),
        cast(class),
    ]);
    read(matcher, MATCH, VERSION, code);
    code.extend([
        write(class, EXPECTED),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(MATCH),
        W::Call(call_virtual(
            RegexMatcher.builtin(),
            "toMatchResult",
            NEW_RESULT,
            linker,
        )?),
        write(class, PENDING),
        W::I32Const(1),
        W::Return,
        W::End,
    ]);
    put(class, 0, DONE, W::I32Const(1), code);
    code.extend([W::I32Const(0), W::Return, W::End]);

    // Defer binding the CharSequence so pre-traversal mutations are visible.
    read(class, 0, INPUT, code);
    code.extend([
        W::LocalSet(TEXT),
        W::LocalGet(MATCH),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    read(class, 0, PATTERN, code);
    code.extend([
        W::LocalGet(TEXT),
        W::Call(call_virtual(
            RegexPattern.builtin(),
            "matcher",
            NEW_MATCHER,
            linker,
        )?),
        W::LocalSet(MATCH),
    ]);
    put(class, 0, MATCHER, W::LocalGet(MATCH), code);
    code.extend([
        W::End,
        W::LocalGet(TEXT),
        W::Call(call_virtual(CHAR_SEQUENCE, "length", INT, linker)?),
        W::LocalTee(LENGTH),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    if linker.classes.target_release() != 8 {
        read(class, 0, CURSOR, code);
        code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
        put(class, 0, PENDING, W::Call(concat::word("", linker)), code);
        put(class, 0, CURSOR, W::I32Const(1), code);
        code.extend([W::I32Const(1), W::Return, W::End]);
    }
    code.extend([W::I32Const(0), W::Return, W::End]);

    // Delay empty elements until a following non-empty element proves they
    // are internal. This keeps only a count even for long runs of delimiters.
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    read(class, 0, CURSOR, code);
    code.extend([
        W::LocalTee(START),
        W::LocalGet(LENGTH),
        W::I32GeS,
        W::BrIf(1),
        W::LocalGet(MATCH),
        W::Call(find),
        W::If(BlockType::Empty),
        W::LocalGet(MATCH),
        W::Call(call_virtual(RegexMatcher.builtin(), "start", INT, linker)?),
        W::LocalSet(END),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(MATCH),
        W::Call(call_virtual(RegexMatcher.builtin(), "end", INT, linker)?),
        write(class, CURSOR),
        W::LocalGet(START),
        W::LocalGet(END),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    read(class, 0, CURSOR, code);
    code.extend([W::If(BlockType::Empty), W::LocalGet(0), cast(class)]);
    read(class, 0, EMPTIES, code);
    code.extend([
        W::I32Const(1),
        W::I32Add,
        write(class, EMPTIES),
        W::End,
        W::Br(2),
        W::End,
        W::Else,
        W::LocalGet(LENGTH),
        W::LocalSet(END),
    ]);
    put(class, 0, CURSOR, W::LocalGet(LENGTH), code);
    code.extend([
        W::End,
        W::LocalGet(0),
        cast(class),
        W::LocalGet(TEXT),
        W::LocalGet(START),
        W::LocalGet(END),
        W::Call(call_virtual(
            CHAR_SEQUENCE,
            "subSequence",
            "(II)Ljava/lang/CharSequence;",
            linker,
        )?),
        W::Call(call_virtual(Builtin::Object, "toString", STRING, linker)?),
        write(class, PENDING),
        W::I32Const(1),
        W::Return,
        W::End,
        W::End,
    ]);
    put(class, 0, DONE, W::I32Const(1), code);
    code.push(W::I32Const(0));
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ])
}
