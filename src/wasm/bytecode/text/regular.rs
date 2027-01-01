//! Java Pattern and Matcher use UTF-16 offsets over packed strings or char sequences.

use super::super::{documents::virtual_call as call_virtual, filesystem::path, language};
use super::*;
use crate::wasm::archive_runtime::regex as abi;

pub(super) const PATTERN_FIELDS: &[ValType] = &[EXTERN, PAYLOAD, ValType::I32, ValType::I32];
mod names;
mod pipeline;
pub(in crate::wasm::bytecode) mod straight;
const GROUP_MAP: &str = "()Ljava/util/Map;";
pub(super) const ITERATOR_FIELDS: &[ValType] = pipeline::FIELDS;
pub(super) const SNAPSHOT_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, EXTERN, ValType::I32];
pub(in crate::wasm::bytecode) const SNAPSHOT_BASE: u32 = 3;
pub(super) const MATCHER_FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    EXTERN,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
];
const VERSION: u32 = 3;
pub(in crate::wasm::bytecode) const GROUPS: u32 = 4;
pub(in crate::wasm::bytecode) const FAST_MODE: u32 = 5;

pub(in crate::wasm::bytecode) const PROGRAM: u32 = 0;
const SOURCE: u32 = 1;
const FLAGS: u32 = 2;
const GROUP_COUNT: u32 = 3;
pub(in crate::wasm::bytecode) const PATTERN: u32 = 0;
pub(in crate::wasm::bytecode) const INPUT: u32 = 1;
pub(in crate::wasm::bytecode) const STATE: u32 = 2;
const INT: &str = "()I";
const BOOL: &str = "()Z";
const INT_BOOL: &str = "(I)Z";
const INT_INT: &str = "(I)I";
const STRING_INT: &str = "(Ljava/lang/String;)I";
const INT_STRING: &str = "(I)Ljava/lang/String;";
const STR_STR: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const COMPILE: &str = "(Ljava/lang/String;)Ljava/util/regex/Pattern;";
const COMPILE_FLAGS: &str = "(Ljava/lang/String;I)Ljava/util/regex/Pattern;";
const PATTERN_REF: &str = "()Ljava/util/regex/Pattern;";
const NEW_MATCHER: &str = "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;";
const NEW_RESULT: &str = "()Ljava/util/regex/MatchResult;";
const PREDICATE: &str = "()Ljava/util/function/Predicate;";
const TEST: &str = "(Ljava/lang/Object;)Z";
const STATIC_MATCH: &str = "(Ljava/lang/String;Ljava/lang/CharSequence;)Z";
const SPLIT: &str = "(Ljava/lang/CharSequence;)[Ljava/lang/String;";
const SPLIT_LIMIT: &str = "(Ljava/lang/CharSequence;I)[Ljava/lang/String;";
const MATCHER_REF: &str = "()Ljava/util/regex/Matcher;";
const REGION: &str = "(II)Ljava/util/regex/Matcher;";
const USE_PATTERN: &str = "(Ljava/util/regex/Pattern;)Ljava/util/regex/Matcher;";
const BOOL_MATCHER: &str = "(Z)Ljava/util/regex/Matcher;";
const BUILDER_REPLACE: &str =
    "(Ljava/lang/StringBuilder;Ljava/lang/String;)Ljava/util/regex/Matcher;";
const BUFFER_REPLACE: &str =
    "(Ljava/lang/StringBuffer;Ljava/lang/String;)Ljava/util/regex/Matcher;";
const BUILDER_TAIL: &str = "(Ljava/lang/StringBuilder;)Ljava/lang/StringBuilder;";
const BUFFER_TAIL: &str = "(Ljava/lang/StringBuffer;)Ljava/lang/StringBuffer;";
const SYNTAX_INIT: &str = "(Ljava/lang/String;Ljava/lang/String;I)V";
const CHAR_SEQUENCE: Builtin = Builtin::Language(language::Class::CharSequence);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Compile(bool),
    StaticMatch,
    Predicate(bool),
    Test,
    Source,
    Flags,
    NewMatcher,
    Stream(bool),
    HasNext,
    Next,
    Each,
    Split(bool, bool),
    Quote(i32),
    Pattern,
    MatcherText,
    Step(i32),
    Control(i32, bool),
    Property(i32),
    Offsets(i32, i32, bool),
    Replace(i32),
    FunctionalReplace(bool),
    Append { tail: bool, builder: bool },
    Snapshot,
    Abstract,
    DefaultUnsupported(&'static str),
    NamedGroups(bool),
    NamedLookup(&'static str),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (RegexPattern, "compile", COMPILE | COMPILE_FLAGS) => Self::Compile(descriptor == COMPILE_FLAGS),
        (RegexPattern, "matches", STATIC_MATCH) => Self::StaticMatch,
        (RegexPattern, "asPredicate" | "asMatchPredicate", PREDICATE) => Self::Predicate(name == "asMatchPredicate"),
        (RegexPredicate, "test", TEST) => Self::Test,
        (RegexPattern, "pattern" | "toString", STRING) => Self::Source,
        (RegexPattern, "flags", INT) => Self::Flags,
        (RegexPattern, "splitAsStream", "(Ljava/lang/CharSequence;)Ljava/util/stream/Stream;") => Self::Stream(false),
        (RegexMatcher, "results", "()Ljava/util/stream/Stream;") => Self::Stream(true),
        (RegexIterator, "hasNext", BOOL) => Self::HasNext,
        (RegexIterator, "forEachRemaining", "(Ljava/util/function/Consumer;)V") => Self::Each,
        (RegexIterator, "next", "()Ljava/lang/Object;") => Self::Next,
        (RegexPattern, "matcher", NEW_MATCHER) => Self::NewMatcher,
        (RegexPattern, "split", SPLIT | SPLIT_LIMIT) => Self::Split(descriptor == SPLIT_LIMIT, false),
        (RegexPattern, "splitWithDelimiters", SPLIT_LIMIT) => Self::Split(true, true),
        (RegexPattern, "quote", STR_STR) => Self::Quote(abi::QUOTE),
        (MatchResult, "start" | "end" | "groupCount", INT) => Self::Abstract,
        (MatchResult, "start" | "end", INT_INT) => Self::Abstract,
        (MatchResult, "group", STRING | INT_STRING) => Self::Abstract,
        (MatchResult, "start", STRING_INT) => Self::NamedLookup("start"),
        (MatchResult, "end", STRING_INT) => Self::NamedLookup("end"),
        (MatchResult, "group", STR_STR) => Self::NamedLookup("group"),
        (MatchResult, "hasMatch", BOOL) => Self::DefaultUnsupported("hasMatch()"),
        (MatchResult, "namedGroups", GROUP_MAP) => Self::DefaultUnsupported("namedGroups()"),
        (RegexPattern, "namedGroups", GROUP_MAP) => Self::NamedGroups(true),
        (RegexMatcher | ImmutableMatchResult, "namedGroups", GROUP_MAP) => Self::NamedGroups(false),
        (RegexMatcher, "quoteReplacement", STR_STR) => Self::Quote(abi::QUOTE_REPLACEMENT),
        (RegexMatcher, "toString", STRING) => Self::MatcherText,
        (RegexMatcher, "pattern", PATTERN_REF) => Self::Pattern,
        (RegexMatcher, "find", BOOL) => Self::Step(abi::FIND),
        (RegexMatcher, "find", INT_BOOL) => Self::Step(abi::FIND_AT),
        (RegexMatcher, "matches", BOOL) => Self::Step(abi::MATCHES),
        (RegexMatcher, "lookingAt", BOOL) => Self::Step(abi::LOOKING_AT),
        (RegexMatcher, "reset", MATCHER_REF | NEW_MATCHER) => Self::Control(abi::RESET, descriptor == NEW_MATCHER),
        (RegexMatcher, "region", REGION) => Self::Control(abi::REGION, false),
        (RegexMatcher, "usePattern", USE_PATTERN) => Self::Control(abi::USE_PATTERN, false),
        (RegexMatcher, "useAnchoringBounds", BOOL_MATCHER) => Self::Control(abi::SET_ANCHORING, false),
        (RegexMatcher, "useTransparentBounds", BOOL_MATCHER) => Self::Control(abi::SET_TRANSPARENT, false),
        (RegexMatcher, "regionStart", INT) => Self::Property(abi::REGION_START),
        (RegexMatcher, "regionEnd", INT) => Self::Property(abi::REGION_END),
        (RegexMatcher, "hasAnchoringBounds", BOOL) => Self::Property(abi::ANCHORING),
        (RegexMatcher, "hasTransparentBounds", BOOL) => Self::Property(abi::TRANSPARENT),
        (RegexMatcher, "hitEnd", BOOL) => Self::Property(abi::HIT_END),
        (RegexMatcher, "requireEnd", BOOL) => Self::Property(abi::REQUIRE_END),
        (RegexMatcher | ImmutableMatchResult, "hasMatch", BOOL) => Self::Property(abi::HAS_MATCH),
        (RegexMatcher | ImmutableMatchResult, "groupCount", INT) => Self::Property(abi::GROUP_COUNT),
        (RegexMatcher | ImmutableMatchResult, "start" | "end", INT | INT_INT | STRING_INT) =>
            Self::Offsets(if descriptor == INT { abi::WHOLE_MATCH } else if descriptor == STRING_INT { abi::NAME } else { abi::GROUP }, i32::from(name == "end"), descriptor != INT),
        (RegexMatcher | ImmutableMatchResult, "group", STRING | INT_STRING | STR_STR) =>
            Self::Offsets(if descriptor == STR_STR { abi::NAME } else { abi::GROUP }, 2, descriptor != STRING),
        (RegexMatcher, "replaceAll" | "replaceFirst", "(Ljava/util/function/Function;)Ljava/lang/String;") =>
            Self::FunctionalReplace(name == "replaceAll"),
        (RegexMatcher, "replaceAll" | "replaceFirst", STR_STR) =>
            Self::Replace(if name == "replaceAll" { abi::REPLACE_ALL } else { abi::REPLACE_FIRST }),
        (RegexMatcher, "appendReplacement", BUILDER_REPLACE | BUFFER_REPLACE) =>
            Self::Append { tail: false, builder: descriptor == BUILDER_REPLACE },
        (RegexMatcher, "appendTail", BUILDER_TAIL | BUFFER_TAIL) =>
            Self::Append { tail: true, builder: descriptor == BUILDER_TAIL },
        (RegexMatcher, "toMatchResult", NEW_RESULT) => Self::Snapshot,
    }

    pub(super) fn since(self) -> u16 {
        match self {
            Self::Split(_, true) => 21,
            Self::Predicate(true) => 11,
            Self::NamedLookup(_)
            | Self::NamedGroups(_)
            | Self::DefaultUnsupported(_)
            | Self::Property(abi::HAS_MATCH) => 20,
            Self::FunctionalReplace(_)
            | Self::Each
            | Self::Stream(true)
            | Self::Append { builder: true, .. } => 9,
            _ => 8,
        }
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Compile(_) | Self::StaticMatch | Self::Quote(_) => PUBLIC | STATIC,
            Self::Abstract => PUBLIC | ABSTRACT,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        if matches!(
            self,
            Self::Step(_)
                | Self::Control(abi::RESET | abi::REGION | abi::USE_PATTERN, _)
                | Self::Replace(_)
                | Self::Append { tail: false, .. }
        ) {
            code.extend([W::LocalGet(0), cast(class)]);
            read(class, 0, VERSION, code);
            code.extend([W::I32Const(1), W::I32Add, write(class, VERSION)]);
        }
        match self {
            Self::Compile(flags) => return compile(flags, linker, code),
            Self::StaticMatch => static_match(class, linker, code)?,
            Self::Predicate(full) => code.extend([
                W::LocalGet(0),
                W::I32Const(i32::from(full)),
                W::StructNew(linker.builtin_instance(RegexPredicate.builtin())),
            ]),
            Self::Test => predicate_test(class, linker, code)?,
            Self::Source => read(class, 0, SOURCE, code),
            Self::Flags => read(class, 0, FLAGS, code),
            Self::NewMatcher => new_matcher(linker, code)?,
            Self::Stream(results) => pipeline::stream(class, results, linker, code)?,
            Self::HasNext => return pipeline::has_next(class, linker, code),
            Self::Next => pipeline::next(class, linker, code)?,
            Self::Each => return pipeline::each(class, linker, code),
            Self::Split(limited, delimiters) => {
                return split(class, limited, delimiters, linker, code);
            }
            Self::Quote(mode) => return quote(mode, linker, code),
            Self::Pattern => read(class, 0, PATTERN, code),
            Self::MatcherText => matcher_text(class, linker, code)?,
            Self::Step(operation) => return step(class, operation, linker, code),
            Self::Control(operation, new_input) => {
                control(class, operation, new_input, linker, code)?
            }
            Self::Property(operation) => query(class, operation, linker, code)?,
            Self::Offsets(kind, result, argument) => {
                return offsets(class, kind, result, argument, linker, code);
            }
            Self::FunctionalReplace(all) => return functional_replace(class, all, linker, code),
            Self::Replace(operation) => return replace(class, operation, linker, code),
            Self::Append { tail, builder } => return append(class, tail, builder, linker, code),
            Self::Snapshot => return snapshot(class, linker, code),
            Self::Abstract => code.push(W::Unreachable),
            Self::NamedGroups(pattern) => return names::emit(class, pattern, linker, code),
            Self::NamedLookup(method) => return names::lookup(method, linker, code),
            Self::DefaultUnsupported(message) => raise(
                Builtin::UnsupportedOperationException,
                message,
                linker,
                code,
            ),
        }
        Ok(Vec::new())
    }
}

fn compile<R: Read + Seek>(
    has_flags: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let next = if has_flags { 2 } else { 1 };
    let (handle, reason, index, flags, error) = (next, next + 1, next + 2, next + 3, next + 4);
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let pattern = linker.builtin_instance(RegexPattern.builtin());
    nonnull(0, linker, code);
    if has_flags {
        code.extend([
            W::LocalGet(1),
            W::I32Const(!abi::ALL_FLAGS),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalArgumentException),
        ));
        code.push(W::End);
    }
    code.extend(standard::text(0, string, chars));
    code.extend([
        if has_flags {
            W::LocalGet(1)
        } else {
            W::I32Const(0)
        },
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::RegexCompile)),
        W::LocalSet(flags),
        W::LocalSet(index),
        W::LocalSet(reason),
        W::LocalTee(handle),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    if has_flags {
        code.extend([
            W::LocalGet(1),
            W::I32Const(abi::CANON_EQ),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        code.extend(standard::text(0, string, chars));
        code.extend([
            W::I32Const(i32::from(linker.classes.target_release())),
            W::Call(linker.import(Import::RegexDiagnosticPattern)),
            cast(chars),
            W::StructNew(string),
            W::LocalSet(0),
            W::End,
        ]);
    }
    let (syntax_type, init) = syntax_constructor(pattern, linker)?;
    code.extend([
        W::StructNewDefault(syntax_type),
        W::LocalTee(error),
        W::LocalGet(reason),
        cast(chars),
        W::StructNew(string),
        W::LocalGet(0),
        W::LocalGet(index),
        W::Call(init),
        W::LocalGet(error),
        W::Throw(TAG),
        W::End,
        W::LocalGet(handle),
        W::LocalGet(0),
        W::LocalGet(flags),
        W::LocalGet(index),
        W::StructNew(pattern),
    ]);
    Ok(vec![EXTERN, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD])
}

// Only String can safely defer recording the initial region. A mutable
// CharSequence can change length before the first matcher operation.
fn initial_state<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let string = linker.classes.load_builtin(Builtin::String);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(string)),
        W::If(BlockType::Result(EXTERN)),
        W::RefNull(HeapType::EXTERN),
        W::Else,
        W::LocalGet(1),
        W::Call(call_virtual(CHAR_SEQUENCE, "length", INT, linker)?),
        W::Call(linker.import(Import::RegexState)),
        W::End,
    ]);
    Ok(())
}

fn new_matcher<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    nonnull(1, linker, code);
    let matcher = linker.builtin_instance(RegexMatcher.builtin());
    code.extend([W::LocalGet(0), W::LocalGet(1)]);
    initial_state(linker, code)?;
    code.extend([
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::StructNew(matcher),
    ]);
    Ok(())
}

fn predicate_test<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    // Predicate.test erases String to Object. The adapter's cast precedes
    // matcher creation, so a non-String CharSequence must also be rejected.
    let string = linker.classes.load_builtin(Builtin::String);
    code.extend([
        W::LocalGet(1),
        W::RefTestNullable(HeapType::Concrete(string)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::ClassCastException),
    ));
    code.push(W::End);
    let matcher = call_virtual(RegexPattern.builtin(), "matcher", NEW_MATCHER, linker)?;
    let matches = call_virtual(RegexMatcher.builtin(), "matches", BOOL, linker)?;
    let find = call_virtual(RegexMatcher.builtin(), "find", BOOL, linker)?;
    read(class, 0, 1, code);
    code.push(W::If(BlockType::Result(ValType::I32)));
    for (i, method) in [matches, find].into_iter().enumerate() {
        if i != 0 {
            code.push(W::Else);
        }
        read(class, 0, 0, code);
        code.extend([W::LocalGet(1), W::Call(matcher), W::Call(method)]);
    }
    code.push(W::End);
    Ok(())
}

fn static_match<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let compile = compile_call(class, linker)?;
    let matcher = call_virtual(RegexPattern.builtin(), "matcher", NEW_MATCHER, linker)?;
    let matches = call_virtual(RegexMatcher.builtin(), "matches", BOOL, linker)?;
    code.extend([
        W::LocalGet(0),
        W::Call(compile),
        W::LocalGet(1),
        W::Call(matcher),
        W::Call(matches),
    ]);
    Ok(())
}

fn split<R: Read + Seek>(
    class: u32,
    limited: bool,
    delimiters: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let scratch = if limited { 3 } else { 2 };
    let array = linker.classes.load("[Ljava/lang/String;")?;
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let bytes = linker.classes.load("[B")?;
    let ints = linker.classes.load("[I")?;
    let (start, i, source) = (scratch, scratch + 1, scratch + 2);
    let (ranges, result, part, size) = (scratch + 3, scratch + 4, scratch + 5, scratch + 6);
    compiled(class, 0, code);
    sequence(1, scratch, linker, code)?;
    code.extend([
        W::LocalTee(source),
        W::RefCastNonNull(super::super::arrays::ARRAY_HEAP),
        if limited {
            W::LocalGet(2)
        } else {
            W::I32Const(0)
        },
        W::I32Const(i32::from(delimiters)),
        W::I32Const(0),
        W::ArrayNewDefault(ints),
        W::Call(linker.import(Import::RegexSplitOffsets)),
        W::LocalTee(ranges),
        W::RefIsNull,
        W::If(BlockType::Empty),
        // Keep an unsplit String's identity. Mutable CharSequences have
        // already been copied by sequence, so reuse that detached snapshot.
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(string)),
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(1),
        W::Else,
        W::LocalGet(source),
        W::StructNew(string),
        W::End,
        cast(string),
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: 1,
        },
        W::Return,
        W::End,
        W::LocalGet(ranges),
        cast(ints),
        W::ArrayLen,
        W::I32Const(1),
        W::I32ShrU,
        W::ArrayNewDefault(array),
        W::LocalSet(result),
        W::I32Const(0),
        W::LocalSet(i),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(i),
        W::LocalGet(ranges),
        cast(ints),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(ranges),
        cast(ints),
        W::LocalGet(i),
        W::ArrayGet(ints),
        W::LocalSet(start),
        W::LocalGet(ranges),
        cast(ints),
        W::LocalGet(i),
        W::I32Const(1),
        W::I32Add,
        W::ArrayGet(ints),
        W::LocalGet(start),
        W::I32Sub,
        W::LocalSet(size),
    ]);
    standard::copy_storage_range([bytes, chars], source, start, size, part, code);
    code.extend([
        W::LocalGet(result),
        cast(array),
        W::LocalGet(i),
        W::I32Const(1),
        W::I32ShrU,
        W::LocalGet(part),
        W::StructNew(string),
        W::ArraySet(array),
        W::LocalGet(i),
        W::I32Const(2),
        W::I32Add,
        W::LocalSet(i),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(result),
    ]);
    let mut locals = sequence_locals();
    locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
    Ok(locals)
}

fn quote<R: Read + Seek>(
    mode: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let string = linker.runtime_string();
    nonnull(0, linker, code);
    code.extend(standard::string_storage(0, string));
    code.extend([
        W::I32Const(mode),
        W::Call(linker.import(Import::RegexQuote)),
    ]);
    if mode == abi::QUOTE_REPLACEMENT {
        // The runtime returns the original array when nothing was escaped.
        // Preserve the input String identity in that case, as OpenJDK does.
        code.push(W::LocalTee(1));
        code.extend(standard::string_storage(0, string));
        code.extend([
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Return,
            W::End,
            W::LocalGet(1),
        ]);
    }
    code.push(W::StructNew(string));
    Ok(if mode == abi::QUOTE_REPLACEMENT {
        vec![PAYLOAD]
    } else {
        vec![]
    })
}

fn step<R: Read + Seek>(
    class: u32,
    operation: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let input = if operation == abi::FIND_AT { 2 } else { 1 };
    let status = input + 4;
    let groups_local = status + 1;
    let slots_local = status + 2;
    let chars = linker.classes.load("[C")?;
    let ints = linker.classes.load("[I")?;
    let string = linker.classes.load_builtin(Builtin::String);
    let pattern = linker.classes.load_builtin(RegexPattern.builtin());
    if operation == abi::MATCHES || operation == abi::FIND {
        // Stateless fast path: avoid ExternRef allocation and Rust heap copies
        // for ASCII/Latin-1 String inputs on a pristine Matcher.
        read(class, 0, STATE, code);
        code.push(W::RefIsNull);
        read(class, 0, FAST_MODE, code);
        code.extend([W::I32Eqz, W::I32And]);
        read(class, 0, INPUT, code);
        code.extend([
            W::LocalTee(input),
            W::RefTestNonNull(HeapType::Concrete(string)),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        read(class, 0, PATTERN, code);
        code.extend([
            cast(pattern),
            W::StructGet {
                struct_type_index: pattern,
                field_index: GROUP_COUNT,
            },
            W::I32Const(1),
            W::I32Add,
            W::I32Const(1),
            W::I32Shl,
            W::LocalSet(slots_local),
        ]);
        read(class, 0, GROUPS, code);
        code.extend([
            W::LocalTee(groups_local),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(slots_local),
            W::ArrayNewDefault(ints),
            W::LocalTee(groups_local),
            W::Drop,
            W::LocalGet(0),
            cast(class),
            W::LocalGet(groups_local),
            write(class, GROUPS),
            W::Else,
            W::LocalGet(groups_local),
            cast(ints),
            W::ArrayLen,
            W::LocalGet(slots_local),
            W::I32Ne,
            W::If(BlockType::Empty),
            W::LocalGet(slots_local),
            W::ArrayNewDefault(ints),
            W::LocalSet(groups_local),
            W::LocalGet(0),
            cast(class),
            W::LocalGet(groups_local),
            write(class, GROUPS),
            W::End,
            W::End,
        ]);
        if operation == abi::MATCHES {
            straight::emit(class, pattern, string, chars, ints, linker, code);
        }
        read(class, 0, PATTERN, code);
        code.extend([
            cast(pattern),
            W::StructGet {
                struct_type_index: pattern,
                field_index: PROGRAM,
            },
            W::RefAsNonNull,
        ]);
        code.extend(standard::string_storage(input, string));
        code.extend([
            W::LocalGet(groups_local),
            cast(ints),
            W::I32Const(operation),
            W::Call(linker.import(Import::RegexFastMatch)),
            W::LocalTee(status),
            W::I32Const(0),
            W::I32GeS,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            cast(class),
            W::I32Const((operation + 1) << 1),
            W::LocalGet(status),
            W::I32Or,
            write(class, FAST_MODE),
            W::LocalGet(status),
            W::Return,
            W::End,
            W::End,
        ]);
    }
    ensure_state(class, linker, code)?;
    handles(class, linker, code);
    input_chars(class, input, input + 1, linker, code)?;
    code.extend([
        W::RefCastNonNull(super::super::arrays::ARRAY_HEAP),
        W::LocalGet(input),
        W::RefTestNonNull(HeapType::Concrete(string)),
        W::I32Const(abi::STRING_INPUT),
        W::I32Mul,
        W::I32Const(operation),
        W::I32Or,
        if operation == abi::FIND_AT {
            W::LocalGet(1)
        } else {
            W::I32Const(0)
        },
        W::Call(linker.import(Import::RegexStep)),
        W::LocalSet(status),
    ]);
    check_status(status, linker, code);
    code.push(W::LocalGet(status));
    let mut locals: Vec<_> = [PAYLOAD]
        .into_iter()
        .chain(sequence_locals())
        .chain([ValType::I32, PAYLOAD, ValType::I32])
        .collect();
    if operation == abi::MATCHES && !linker.match_literals.is_empty() {
        locals.extend([chars, ints].map(|id| {
            ValType::Ref(wasm_encoder::RefType {
                nullable: true,
                heap_type: HeapType::Concrete(id),
            })
        }));
    }
    Ok(locals)
}

fn control<R: Read + Seek>(
    class: u32,
    operation: i32,
    new_input: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if operation == abi::RESET {
        if new_input {
            nonnull(1, linker, code);
        }
        // reset clears groups but preserves hitEnd/requireEnd. Replay a cached
        // match while the original input is still available.
        read(class, 0, FAST_MODE, code);
        code.push(W::If(BlockType::Empty));
        ensure_state(class, linker, code)?;
        code.push(W::End);
        if new_input {
            put(class, 0, INPUT, W::LocalGet(1), code);
        }
        read(class, 0, STATE, code);
        code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
        if new_input {
            code.extend([W::LocalGet(0), cast(class)]);
            initial_state(linker, code)?;
            code.push(write(class, STATE));
        }
        code.extend([W::LocalGet(0), W::Return, W::End]);
        state(class, code);
        code.extend([
            W::I32Const(abi::RESET),
            W::I32Const(i32::from(new_input)),
            W::I32Const(0),
        ]);
        read(class, 0, INPUT, code);
        code.extend([
            W::Call(call_virtual(CHAR_SEQUENCE, "length", INT, linker)?),
            W::Call(linker.import(Import::RegexControl)),
            W::Drop,
            W::LocalGet(0),
        ]);
        return Ok(());
    }
    if operation == abi::USE_PATTERN {
        code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
        raise(
            Builtin::IllegalArgumentException,
            "Pattern cannot be null",
            linker,
            code,
        );
        code.push(W::End);
        ensure_state(class, linker, code)?;
        put(class, 0, PATTERN, W::LocalGet(1), code);
    } else {
        ensure_state(class, linker, code)?;
    }
    if new_input {
        nonnull(1, linker, code);
        put(class, 0, INPUT, W::LocalGet(1), code);
    }
    state(class, code);
    code.extend([
        W::I32Const(operation),
        if matches!(
            operation,
            abi::REGION | abi::SET_ANCHORING | abi::SET_TRANSPARENT
        ) {
            W::LocalGet(1)
        } else {
            // reset(CharSequence) replaces the input even when its length is unchanged.
            W::I32Const(i32::from(new_input))
        },
        if operation == abi::REGION {
            W::LocalGet(2)
        } else {
            W::I32Const(0)
        },
    ]);
    if matches!(operation, abi::RESET | abi::REGION) {
        read(class, 0, INPUT, code);
        code.push(W::Call(call_virtual(CHAR_SEQUENCE, "length", INT, linker)?));
    } else {
        code.push(W::I32Const(0));
    }
    code.extend([
        W::Call(linker.import(Import::RegexControl)),
        W::If(BlockType::Empty),
    ]);
    raise(
        Builtin::IndexOutOfBoundsException,
        "Illegal region",
        linker,
        code,
    );
    code.extend([W::End, W::LocalGet(0)]);
    Ok(())
}

fn query<R: Read + Seek>(
    class: u32,
    operation: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if operation == abi::GROUP_COUNT {
        let pattern = linker.classes.load_builtin(RegexPattern.builtin());
        read(class, 0, PATTERN, code);
        code.extend([
            cast(pattern),
            W::StructGet {
                struct_type_index: pattern,
                field_index: GROUP_COUNT,
            },
        ]);
        return Ok(());
    }
    let is_matcher = class == linker.builtin_instance(RegexMatcher.builtin());
    if is_matcher && operation == abi::HAS_MATCH {
        read(class, 0, STATE, code);
        code.extend([W::RefIsNull, W::If(BlockType::Result(ValType::I32))]);
        read(class, 0, FAST_MODE, code);
        code.extend([W::I32Const(1), W::I32And, W::Else]);
        handles(class, linker, code);
        code.extend([
            W::I32Const(operation),
            W::Call(linker.import(Import::RegexProperty)),
            W::End,
        ]);
        return Ok(());
    }
    if is_matcher {
        ensure_state(class, linker, code)?;
    }
    handles(class, linker, code);
    code.extend([
        W::I32Const(operation),
        W::Call(linker.import(Import::RegexProperty)),
    ]);
    Ok(())
}

fn matcher_text<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use super::super::{boxing::Primitive, instant::static_call};
    let number = static_call(
        class,
        Builtin::Wrapper(Primitive::Int),
        "toString",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    let group = call_virtual(RegexMatcher.builtin(), "group", STRING, linker)?;
    code.push(W::Call(concat::word(
        "java.util.regex.Matcher[pattern=",
        linker,
    )));
    read(class, 0, PATTERN, code);
    code.push(W::Call(call_virtual(
        RegexPattern.builtin(),
        "pattern",
        STRING,
        linker,
    )?));
    for (label, property) in [(" region=", abi::REGION_START), (",", abi::REGION_END)] {
        code.push(W::Call(concat::word(label, linker)));
        query(class, property, linker, code)?;
        code.push(W::Call(number));
    }
    code.push(W::Call(concat::word(" lastmatch=", linker)));
    query(class, abi::HAS_MATCH, linker, code)?;
    // usePattern clears the groups but can leave the last match position.
    // The two group reads are observable for user-defined CharSequences.
    code.extend([
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(0),
        W::Call(group),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("", linker)),
        W::Else,
        W::LocalGet(0),
        W::Call(group),
        W::End,
        W::Else,
        W::Call(concat::word("", linker)),
        W::End,
        W::Call(concat::word("]", linker)),
        W::Call(linker.concatenate_strings(9)),
    ]);
    Ok(())
}

fn offsets<R: Read + Seek>(
    class: u32,
    kind: i32,
    result: i32,
    argument: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let start = if argument { 2 } else { 1 };
    let end = start + 1;
    let input_local = end + 1;
    let dst_local = input_local + 1;
    let chars = linker.classes.load("[C")?;
    let ints = linker.classes.load("[I")?;
    let string = linker.runtime_string();
    let is_matcher = class == linker.builtin_instance(RegexMatcher.builtin());
    if is_matcher && kind != abi::NAME {
        read(class, 0, STATE, code);
        code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
        // Pure-Wasm fast path from the cached int[] group offsets.
        read(class, 0, FAST_MODE, code);
        code.extend([
            W::I32Const(1),
            W::I32And,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        raise(
            Builtin::IllegalStateException,
            "No match found",
            linker,
            code,
        );
        code.push(W::End);
        if argument && kind == abi::GROUP {
            let pattern = linker.classes.load_builtin(RegexPattern.builtin());
            code.push(W::LocalGet(1));
            read(class, 0, PATTERN, code);
            code.extend([
                cast(pattern),
                W::StructGet {
                    struct_type_index: pattern,
                    field_index: GROUP_COUNT,
                },
                W::I32GtU,
                W::If(BlockType::Empty),
            ]);
            raise(
                Builtin::IndexOutOfBoundsException,
                "Illegal regex index",
                linker,
                code,
            );
            code.push(W::End);
            read(class, 0, GROUPS, code);
            code.extend([
                cast(ints),
                W::LocalGet(1),
                W::I32Const(1),
                W::I32Shl,
                W::ArrayGet(ints),
                W::LocalSet(start),
            ]);
            read(class, 0, GROUPS, code);
            code.extend([
                cast(ints),
                W::LocalGet(1),
                W::I32Const(1),
                W::I32Shl,
                W::I32Const(1),
                W::I32Add,
                W::ArrayGet(ints),
                W::LocalSet(end),
            ]);
        } else {
            read(class, 0, GROUPS, code);
            code.extend([
                cast(ints),
                W::I32Const(0),
                W::ArrayGet(ints),
                W::LocalSet(start),
            ]);
            read(class, 0, GROUPS, code);
            code.extend([
                cast(ints),
                W::I32Const(1),
                W::ArrayGet(ints),
                W::LocalSet(end),
            ]);
        }
        code.push(W::Else);
    } else if is_matcher {
        ensure_state(class, linker, code)?;
    }
    handles(class, linker, code);
    if kind == abi::NAME {
        nonnull(1, linker, code);
        code.extend(standard::text(1, string, chars));
    } else {
        code.push(W::RefNull(HeapType::Concrete(chars)));
    }
    code.push(W::I32Const(kind));
    if argument && kind == abi::GROUP && result != 2 {
        // start(0) and end(0) retain the match position after usePattern,
        // while group(0) still reads the cleared capture.
        code.extend([W::I32Const(abi::WHOLE_MATCH), W::LocalGet(1), W::Select]);
    }
    code.extend([
        if argument && kind == abi::GROUP {
            W::LocalGet(1)
        } else {
            W::I32Const(0)
        },
        W::Call(linker.import(Import::RegexOffsets)),
        W::LocalSet(end),
        W::LocalSet(start),
    ]);
    check_status(start, linker, code);
    if is_matcher && kind != abi::NAME {
        code.push(W::End);
    }
    let locals = vec![ValType::I32, ValType::I32, PAYLOAD, PAYLOAD];
    if result == 2 {
        code.extend([
            W::LocalGet(start),
            W::I32Const(-1),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ]);
        // Reuse the input and end locals as the packed source and count.
        let bytes = linker.classes.load("[B")?;
        read(class, 0, INPUT, code);
        code.extend([
            W::LocalTee(input_local),
            W::RefTestNonNull(HeapType::Concrete(string)),
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(end),
            W::LocalGet(start),
            W::I32Sub,
            W::LocalSet(end),
        ]);
        code.extend(standard::string_storage(input_local, string));
        code.push(W::LocalSet(input_local));
        standard::copy_storage_range([bytes, chars], input_local, start, end, dst_local, code);
        code.extend([
            W::LocalGet(dst_local),
            W::StructNew(string),
            W::Else,
            W::LocalGet(input_local),
            W::LocalGet(start),
            W::LocalGet(end),
            W::Call(call_virtual(
                CHAR_SEQUENCE,
                "subSequence",
                "(II)Ljava/lang/CharSequence;",
                linker,
            )?),
            W::Call(call_virtual(CHAR_SEQUENCE, "toString", STRING, linker)?),
            W::End,
        ]);
    } else {
        let offset = if result == 0 { start } else { end };
        code.push(W::LocalGet(offset));
        if !is_matcher {
            // Only public indices are absolute. group() slices the retained
            // input window, and unmatched captures keep their -1 sentinel.
            code.extend([
                W::LocalGet(offset),
                W::I32Const(0),
                W::I32GeS,
                W::If(BlockType::Result(ValType::I32)),
            ]);
            read(class, 0, SNAPSHOT_BASE, code);
            code.extend([W::Else, W::I32Const(0), W::End, W::I32Add]);
        }
    }
    Ok(locals)
}

fn functional_replace<R: Read + Seek>(
    class: u32,
    all: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const OUTPUT: u32 = 2;
    const REPLACEMENT: u32 = 3;
    const EXPECTED: u32 = 4;
    let matcher = RegexMatcher.builtin();
    let find = call_virtual(matcher, "find", BOOL, linker)?;
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(0),
        W::Call(call_virtual(matcher, "reset", MATCHER_REF, linker)?),
        W::Drop,
        W::LocalGet(0),
        W::Call(find),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    read(class, 0, INPUT, code);
    code.extend([
        W::Call(call_virtual(CHAR_SEQUENCE, "toString", STRING, linker)?),
        W::Return,
        W::End,
    ]);
    super::super::joiner::create(Builtin::StringBuilder, "()V", [], OUTPUT, linker, code)?;
    code.push(W::Loop(BlockType::Empty));
    // The callback observes the live matcher. Reject mutations before expanding groups.
    read(class, 0, VERSION, code);
    code.extend([
        W::LocalSet(EXPECTED),
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(call_virtual(
            Builtin::Sam(super::super::sam::FUNCTION),
            "apply",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
    ]);
    let string = linker.classes.load_builtin(Builtin::String);
    linker.checked_cast(string, REPLACEMENT, code);
    code.push(W::LocalSet(REPLACEMENT));
    read(class, 0, VERSION, code);
    code.extend([W::LocalGet(EXPECTED), W::I32Ne, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::ConcurrentModificationException),
    ));
    code.push(W::End);
    nonnull(REPLACEMENT, linker, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(OUTPUT),
        W::LocalGet(REPLACEMENT),
        W::Call(call_virtual(
            matcher,
            "appendReplacement",
            BUILDER_REPLACE,
            linker,
        )?),
        W::Drop,
    ]);
    if all {
        code.extend([W::LocalGet(0), W::Call(find), W::BrIf(0)]);
    }
    code.extend([
        W::End,
        W::LocalGet(0),
        W::LocalGet(OUTPUT),
        W::Call(call_virtual(matcher, "appendTail", BUILDER_TAIL, linker)?),
        W::Call(call_virtual(
            Builtin::StringBuilder,
            "toString",
            STRING,
            linker,
        )?),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32])
}

// The replacement also supplies the host with the result's char[] type.
fn replacement_chars(local: u32, string: u32, chars: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::Ref(RefType {
            nullable: true,
            heap_type: HeapType::Concrete(chars),
        }))),
        W::RefNull(HeapType::Concrete(chars)),
        W::Else,
    ]);
    code.extend(standard::text(local, string, chars));
    code.push(W::End);
}

fn replace<R: Read + Seek>(
    class: u32,
    operation: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const INPUT_LOCAL: u32 = 2;
    const RESULT: u32 = 6;
    const STATUS: u32 = 7;
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    ensure_state(class, linker, code)?;
    handles(class, linker, code);
    input_chars(class, INPUT_LOCAL, 3, linker, code)?;
    code.push(W::RefCastNonNull(super::super::arrays::ARRAY_HEAP));
    replacement_chars(1, string, chars, code);
    code.extend([
        W::I32Const(operation),
        W::Call(linker.import(Import::RegexReplace)),
        W::LocalSet(STATUS),
        W::LocalSet(RESULT),
    ]);
    check_status(STATUS, linker, code);
    code.extend([
        W::LocalGet(RESULT),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    read(class, 0, INPUT, code);
    code.extend([
        W::Call(call_virtual(CHAR_SEQUENCE, "toString", STRING, linker)?),
        W::Else,
        W::LocalGet(RESULT),
        cast(chars),
        W::StructNew(string),
        W::End,
    ]);
    Ok([PAYLOAD]
        .into_iter()
        .chain(sequence_locals())
        .chain([PAYLOAD, ValType::I32])
        .collect())
}

fn append<R: Read + Seek>(
    class: u32,
    tail: bool,
    builder: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let input = if tail { 2 } else { 3 };
    let chars = linker.classes.load("[C")?;
    let container = if builder {
        Builtin::StringBuilder
    } else {
        Builtin::StringBuffer
    };
    nonnull(1, linker, code);
    ensure_state(class, linker, code)?;
    handles(class, linker, code);
    input_chars(class, input, input + 1, linker, code)?;
    code.push(W::RefCastNonNull(super::super::arrays::ARRAY_HEAP));
    if tail {
        // Only the cursor lives on the host. Reuse the sequence scratch
        // locals and copy the suffix directly into the destination buffer.
        let (length, start, source) = (input + 1, input + 2, input + 3);
        code.extend([
            W::LocalTee(source),
            W::RefCastNonNull(super::super::arrays::ARRAY_HEAP),
            W::ArrayLen,
            W::LocalSet(length),
            W::I32Const(abi::APPEND_POSITION),
            W::Call(linker.import(Import::RegexProperty)),
            W::LocalTee(start),
            W::LocalGet(length),
            W::I32GtU,
            W::If(BlockType::Empty),
        ]);
        raise(
            Builtin::IndexOutOfBoundsException,
            "Illegal regex index",
            linker,
            code,
        );
        let descriptor = if builder {
            "([CII)Ljava/lang/StringBuilder;"
        } else {
            "([CII)Ljava/lang/StringBuffer;"
        };
        let bytes = linker.classes.load("[B")?;
        code.extend([
            W::End,
            W::LocalGet(length),
            W::LocalGet(start),
            W::I32Sub,
            W::LocalSet(length),
            W::LocalGet(source),
            W::RefTestNonNull(HeapType::Concrete(bytes)),
            W::If(BlockType::Empty),
            // Reuse the now-dead input reference as the widened suffix.
            W::LocalGet(length),
            W::ArrayNewDefault(chars),
            W::LocalSet(input),
        ]);
        standard::convert_storage_range(
            [bytes, chars],
            source,
            Some(start),
            length,
            input,
            input + 4,
            code,
        );
        code.extend([
            W::LocalGet(input),
            W::LocalSet(source),
            W::I32Const(0),
            W::LocalSet(start),
            W::End,
            W::LocalGet(1),
            W::LocalGet(source),
            W::LocalGet(start),
            W::LocalGet(length),
            W::Call(call_virtual(container, "append", descriptor, linker)?),
        ]);
        return Ok([PAYLOAD]
            .into_iter()
            .chain(sequence_locals())
            .chain([ValType::I32])
            .collect());
    }
    let (result, status) = (input + 4, input + 5);
    let string = linker.runtime_string();
    replacement_chars(2, string, chars, code);
    code.extend([
        W::I32Const(abi::APPEND_REPLACEMENT),
        W::Call(linker.import(Import::RegexReplace)),
        W::LocalSet(status),
        W::LocalSet(result),
    ]);
    check_status(status, linker, code);
    let descriptor = if builder {
        "([C)Ljava/lang/StringBuilder;"
    } else {
        "([C)Ljava/lang/StringBuffer;"
    };
    let emit = call_virtual(container, "append", descriptor, linker)?;
    code.extend([W::LocalGet(1), W::LocalGet(result), W::Call(emit), W::Drop]);
    state(class, code);
    code.extend([
        W::I32Const(abi::COMMIT_APPEND),
        W::I32Const(0),
        W::I32Const(0),
        W::I32Const(0),
        W::Call(linker.import(Import::RegexControl)),
        W::Drop,
        W::LocalGet(0),
    ]);
    Ok([PAYLOAD]
        .into_iter()
        .chain(sequence_locals())
        .chain([PAYLOAD, ValType::I32])
        .collect())
}

fn snapshot<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    ensure_state(class, linker, code)?;
    let snapshot = linker.builtin_instance(ImmutableMatchResult.builtin());
    let string = linker.runtime_string();
    read(class, 0, PATTERN, code);
    input_chars(class, 1, 2, linker, code)?;
    code.push(W::StructNew(string));
    state(class, code);
    code.extend([
        W::Call(linker.import(Import::RegexSnapshot)),
        W::I32Const(0),
        W::StructNew(snapshot),
    ]);
    Ok([PAYLOAD].into_iter().chain(sequence_locals()).collect())
}

fn ensure_state<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let length = call_virtual(CHAR_SEQUENCE, "length", INT, linker)?;
    let pattern = linker.classes.load_builtin(RegexPattern.builtin());
    let string = linker.runtime_string();
    read(class, 0, STATE, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
    code.extend([W::LocalGet(0), cast(class)]);
    read(class, 0, INPUT, code);
    code.extend([
        W::Call(length),
        W::Call(linker.import(Import::RegexState)),
        write(class, STATE),
    ]);
    read(class, 0, FAST_MODE, code);
    code.extend([W::If(BlockType::Empty)]);
    read(class, 0, PATTERN, code);
    code.extend([
        cast(pattern),
        W::StructGet {
            struct_type_index: pattern,
            field_index: PROGRAM,
        },
        W::RefAsNonNull,
    ]);
    state(class, code);
    read(class, 0, INPUT, code);
    code.extend(standard::packed_backing(string));
    read(class, 0, FAST_MODE, code);
    code.extend([
        W::I32Const(1),
        W::I32ShrU,
        W::I32Const(1),
        W::I32Sub,
        W::I32Const(abi::STRING_INPUT),
        W::I32Or,
        W::I32Const(0),
        W::Call(linker.import(Import::RegexStep)),
        W::Drop,
    ]);
    put(class, 0, FAST_MODE, W::I32Const(0), code);
    code.extend([W::End, W::End]);
    Ok(())
}

fn handles<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let pattern = linker.classes.load_builtin(RegexPattern.builtin());
    read(class, 0, PATTERN, code);
    code.extend([
        cast(pattern),
        W::StructGet {
            struct_type_index: pattern,
            field_index: PROGRAM,
        },
        W::RefAsNonNull,
    ]);
    state(class, code);
}

fn state(class: u32, code: &mut Vec<W<'static>>) {
    read(class, 0, STATE, code);
    code.push(W::RefAsNonNull);
}

fn compiled(class: u32, local: u32, code: &mut Vec<W<'static>>) {
    read(class, local, PROGRAM, code);
    code.push(W::RefAsNonNull);
}

fn input_chars<R: Read + Seek>(
    class: u32,
    input: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    read(class, 0, INPUT, code);
    code.push(W::LocalSet(input));
    sequence(input, scratch, linker, code)
}

fn sequence_locals() -> Vec<ValType> {
    vec![ValType::I32, ValType::I32, PAYLOAD]
}

fn sequence<R: Read + Seek>(
    input: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (length, index, output) = (scratch, scratch + 1, scratch + 2);
    let chars = linker.classes.load("[C")?;
    let string = linker.classes.load_builtin(Builtin::String);
    let sequence_len = call_virtual(CHAR_SEQUENCE, "length", INT, linker)?;
    let char_at = call_virtual(CHAR_SEQUENCE, "charAt", "(I)C", linker)?;
    nonnull(input, linker, code);
    code.extend([
        W::LocalGet(input),
        W::RefTestNonNull(HeapType::Concrete(string)),
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    code.extend(standard::string_storage(input, string));
    code.extend([
        W::Else,
        W::LocalGet(input),
        W::Call(sequence_len),
        W::LocalTee(length),
        W::ArrayNewDefault(chars),
        W::LocalSet(output),
        W::I32Const(0),
        W::LocalSet(index),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(length),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(output),
        cast(chars),
        W::LocalGet(index),
        W::LocalGet(input),
        W::LocalGet(index),
        W::Call(char_at),
        W::ArraySet(chars),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(output),
        W::End,
    ]);
    Ok(())
}

fn raise<R: Read + Seek>(
    error: Builtin,
    message: &'static str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let message = concat::word(message, linker);
    throw_message(error, W::Call(message), linker, code);
}

fn check_status<R: Read + Seek>(local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    for (status, exception, message) in [
        (
            abi::UNMATCHED,
            Builtin::IllegalStateException,
            "No match found",
        ),
        (
            abi::BAD_INDEX,
            Builtin::IndexOutOfBoundsException,
            "Illegal regex index",
        ),
        (
            abi::BAD_NAME,
            Builtin::IllegalArgumentException,
            "No group with the given name",
        ),
        (
            abi::BAD_REPLACEMENT,
            Builtin::IllegalArgumentException,
            "Illegal group reference",
        ),
        (
            abi::NULL_REPLACEMENT,
            Builtin::NullPointerException,
            "replacement",
        ),
    ] {
        code.extend([
            W::LocalGet(local),
            W::I32Const(status),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        raise(exception, message, linker, code);
        code.push(W::End);
    }
}

fn compile_call<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    linker.call(
        class,
        &MethodRef {
            class: RegexPattern.name().into(),
            name: "compile".into(),
            descriptor: COMPILE.into(),
        },
        false,
    )
}

pub(in crate::wasm::bytecode) fn syntax_constructor<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
) -> Result<(u32, u32)> {
    let syntax = Builtin::NioPath(path::Class::PatternSyntax);
    let target = linker.exception(syntax);
    Ok((
        target,
        constructor(class, syntax, target, SYNTAX_INIT, linker)?,
    ))
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum StringOperation {
    Matches,
    Replace(bool),
    Split { limit: bool, delimiters: bool },
}

impl StringOperation {
    pub(in crate::wasm::bytecode) fn since(self) -> u16 {
        if matches!(
            self,
            Self::Split {
                delimiters: true,
                ..
            }
        ) {
            21
        } else {
            8
        }
    }

    pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        code.extend([
            W::LocalGet(1),
            W::Call(compile_call(class, linker)?),
            W::LocalGet(0),
        ]);
        match self {
            Self::Split { limit, delimiters } => {
                let method = match (limit, delimiters) {
                    (_, true) => ("splitWithDelimiters", SPLIT_LIMIT),
                    (true, false) => ("split", SPLIT_LIMIT),
                    (false, false) => ("split", SPLIT),
                };
                if limit {
                    code.push(W::LocalGet(2));
                }
                code.push(W::Call(call_virtual(
                    RegexPattern.builtin(),
                    method.0,
                    method.1,
                    linker,
                )?));
            }
            Self::Matches | Self::Replace(_) => {
                code.push(W::Call(call_virtual(
                    RegexPattern.builtin(),
                    "matcher",
                    NEW_MATCHER,
                    linker,
                )?));
                let method = match self {
                    Self::Matches => ("matches", BOOL),
                    Self::Replace(all) => {
                        code.push(W::LocalGet(2));
                        (if all { "replaceAll" } else { "replaceFirst" }, STR_STR)
                    }
                    _ => unreachable!(),
                };
                code.push(W::Call(call_virtual(
                    RegexMatcher.builtin(),
                    method.0,
                    method.1,
                    linker,
                )?));
            }
        }
        Ok(())
    }
}
