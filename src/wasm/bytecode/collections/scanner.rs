//! Scanner over strings and incrementally buffered Readable sources with Java line, delimiter, and iterator behavior.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, RefType, ValType};

use crate::{
    java::classfile::{BRIDGE, MethodRef, PRIVATE, PUBLIC, SYNTHETIC},
    wasm::{
        archive_runtime::{Import, regex as abi},
        bytecode::{
            Body,
            concat::word,
            documents::{self, cast, field, nonnull, virtual_call},
            exceptions::{self, Builtin, PAYLOAD},
            filesystem::path,
            instant::static_call,
            link::{Linker, NULL_REF},
            nio, standard,
            text::{self, regular},
        },
    },
};

use super::Class;
mod numeric;
mod pipeline;
const MOD_COUNT: u32 = 15;
const WINDOW: u32 = 16;
const SOURCE_CLOSED: u32 = 17;
const NEED_INPUT: u32 = 18;
const SKIPPED: u32 = 19;
const EMPTY_HORIZON: u32 = 20;
const WINDOW_BASE: u32 = 21;
pub(super) const STREAM_FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32];
use numeric::{Kind, Number};

const OWNER: Builtin = Builtin::Collections(Class::Scanner);
const PATTERN: Builtin = Builtin::Text(text::Class::RegexPattern);
const MATCHER: Builtin = Builtin::Text(text::Class::RegexMatcher);
const RADIX: u32 = 12;
const LOCALE: u32 = 13;
const SYMBOLS: u32 = 14;
const READABLE: u32 = 9;
const OPEN: u32 = 10;
const FAILURE: u32 = 11;
const BUFFER: Builtin = Builtin::Nio(nio::Class::CharBuffer);
const LAST_MATCH: u32 = 5;
const PLAIN_KIND: u32 = 6;
const PLAIN_START: u32 = 7;
const PLAIN_END: u32 = 8;
const FIND_PATTERN: &str = "(Ljava/util/regex/Pattern;I)Ljava/lang/String;";
const FIND_STRING: &str = "(Ljava/lang/String;I)Ljava/lang/String;";
const LINE_STRING: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const HAS_PATTERN: &str = "(Ljava/util/regex/Pattern;)Z";
const NEXT_PATTERN: &str = "(Ljava/util/regex/Pattern;)Ljava/lang/String;";
const MATCH_RESULT: &str = "()Ljava/util/regex/MatchResult;";
const EXTERN: ValType = ValType::Ref(RefType::EXTERNREF);
const SOURCE: u32 = 0;
const INPUT: u32 = 1;
const DELIMITER: u32 = 2;
const POSITION: u32 = 3;
const CLOSED: u32 = 4;
const STRING: &str = "()Ljava/lang/String;";
const COMPILE: &str = "(Ljava/lang/String;)Ljava/util/regex/Pattern;";
const PATTERN_REF: &str = "()Ljava/util/regex/Pattern;";
const USE_PATTERN: &str = "(Ljava/util/regex/Pattern;)Ljava/util/Scanner;";
const USE_STRING: &str = "(Ljava/lang/String;)Ljava/util/Scanner;";
pub(super) const FIELDS: &[ValType] = &[
    PAYLOAD,
    EXTERN,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    ValType::I32,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Source {
    Input,
    File,
    Path,
    Channel,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Stream {
    Default,
    Name,
    Charset,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Search {
    Skip,
    Line,
    Horizon,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Pipeline(pipeline::Operation),
    Number(Number),
    Radix(bool),
    Locale(bool),
    Stream(Source, Stream),
    Readable,
    ReadInput,
    Description,
    Init,
    Scan { line: bool, consume: bool },
    Pattern(bool),
    StringPattern(bool),
    Boolean(bool),
    Match,
    Bridge,
    Delimiter,
    SetDelimiter(bool),
    Search(Search, bool),
    Reset,
    Close,
    IOException,
    Remove,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::Scanner, "<init>", "(Ljava/io/InputStream;)V") => Self::Stream(Source::Input, Stream::Default),
        (Class::Scanner, "<init>", "(Ljava/io/InputStream;Ljava/lang/String;)V") => Self::Stream(Source::Input, Stream::Name),
        (Class::Scanner, "<init>", "(Ljava/io/InputStream;Ljava/nio/charset/Charset;)V") => Self::Stream(Source::Input, Stream::Charset),
        (Class::Scanner, "<init>", "(Ljava/io/File;)V") => Self::Stream(Source::File, Stream::Default),
        (Class::Scanner, "<init>", "(Ljava/io/File;Ljava/lang/String;)V") => Self::Stream(Source::File, Stream::Name),
        (Class::Scanner, "<init>", "(Ljava/io/File;Ljava/nio/charset/Charset;)V") => Self::Stream(Source::File, Stream::Charset),
        (Class::Scanner, "<init>", "(Ljava/nio/file/Path;)V") => Self::Stream(Source::Path, Stream::Default),
        (Class::Scanner, "<init>", "(Ljava/nio/file/Path;Ljava/lang/String;)V") => Self::Stream(Source::Path, Stream::Name),
        (Class::Scanner, "<init>", "(Ljava/nio/file/Path;Ljava/nio/charset/Charset;)V") => Self::Stream(Source::Path, Stream::Charset),
        (Class::Scanner, "<init>", "(Ljava/nio/channels/ReadableByteChannel;)V") => Self::Stream(Source::Channel, Stream::Default),
        (Class::Scanner, "<init>", "(Ljava/nio/channels/ReadableByteChannel;Ljava/lang/String;)V") => Self::Stream(Source::Channel, Stream::Name),
        (Class::Scanner, "<init>", "(Ljava/nio/channels/ReadableByteChannel;Ljava/nio/charset/Charset;)V") => Self::Stream(Source::Channel, Stream::Charset),
        (Class::Scanner, "<init>", "(Ljava/lang/Readable;)V") => Self::Readable,
        (Class::Scanner, "toString", STRING) => Self::Description,
        (Class::Scanner, "radix", "()I") => Self::Radix(false),
        (Class::Scanner, "useRadix", "(I)Ljava/util/Scanner;") => Self::Radix(true),
        (Class::Scanner, "locale", "()Ljava/util/Locale;") => Self::Locale(false),
        (Class::Scanner, "useLocale", "(Ljava/util/Locale;)Ljava/util/Scanner;") => Self::Locale(true),
        (Class::Scanner, "nextByte", "()B" | "(I)B") => Self::Number(Number {kind: Kind::Byte, consume: true, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "hasNextByte", "()Z" | "(I)Z") => Self::Number(Number {kind: Kind::Byte, consume: false, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "nextShort", "()S" | "(I)S") => Self::Number(Number {kind: Kind::Short, consume: true, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "hasNextShort", "()Z" | "(I)Z") => Self::Number(Number {kind: Kind::Short, consume: false, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "nextInt", "()I" | "(I)I") => Self::Number(Number {kind: Kind::Int, consume: true, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "hasNextInt", "()Z" | "(I)Z") => Self::Number(Number {kind: Kind::Int, consume: false, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "nextLong", "()J" | "(I)J") => Self::Number(Number {kind: Kind::Long, consume: true, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "hasNextLong", "()Z" | "(I)Z") => Self::Number(Number {kind: Kind::Long, consume: false, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "nextBigInteger", "()Ljava/math/BigInteger;" | "(I)Ljava/math/BigInteger;") => Self::Number(Number {kind: Kind::BigInteger, consume: true, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "hasNextBigInteger", "()Z" | "(I)Z") => Self::Number(Number {kind: Kind::BigInteger, consume: false, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "nextFloat", "()F") => Self::Number(Number {kind: Kind::Float, consume: true, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "hasNextFloat", "()Z") => Self::Number(Number {kind: Kind::Float, consume: false, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "nextDouble", "()D") => Self::Number(Number {kind: Kind::Double, consume: true, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "hasNextDouble", "()Z") => Self::Number(Number {kind: Kind::Double, consume: false, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "nextBigDecimal", "()Ljava/math/BigDecimal;") => Self::Number(Number {kind: Kind::BigDecimal, consume: true, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "hasNextBigDecimal", "()Z") => Self::Number(Number {kind: Kind::BigDecimal, consume: false, explicit: descriptor.starts_with("(I")}),
        (Class::Scanner, "tokens", "()Ljava/util/stream/Stream;") => Self::Pipeline(pipeline::Operation::Tokens),
        (Class::Scanner, "findAll", "(Ljava/lang/String;)Ljava/util/stream/Stream;") => Self::Pipeline(pipeline::Operation::Find(true)),
        (Class::Scanner, "findAll", "(Ljava/util/regex/Pattern;)Ljava/util/stream/Stream;") => Self::Pipeline(pipeline::Operation::Find(false)),
        (Class::ScannerStream, "tryAdvance", "(Ljava/util/function/Consumer;)Z") => Self::Pipeline(pipeline::Operation::Advance),
        (Class::ScannerStream, "trySplit", "()Ljava/util/Spliterator;") => Self::Pipeline(pipeline::Operation::Split),
        (Class::ScannerStream, "estimateSize", "()J") => Self::Pipeline(pipeline::Operation::Estimate),
        (Class::ScannerStream, "characteristics", "()I") => Self::Pipeline(pipeline::Operation::Characteristics),
        (Class::ScannerStream, "run", "()V") => Self::Pipeline(pipeline::Operation::Close),
        (Class::Scanner, "readInput", "(I)V") => Self::ReadInput,
        (Class::Scanner, "<init>", "(Ljava/lang/String;)V") => Self::Init,
        (Class::Scanner, "hasNext" | "hasNextLine", "()Z") =>
            Self::Scan { line: name == "hasNextLine", consume: false },
        (Class::Scanner, "next" | "nextLine", STRING) =>
            Self::Scan { line: name == "nextLine", consume: true },
        (Class::Scanner, "hasNext", HAS_PATTERN) => Self::Pattern(false),
        (Class::Scanner, "next", NEXT_PATTERN) => Self::Pattern(true),
        (Class::Scanner, "hasNext", "(Ljava/lang/String;)Z") => Self::StringPattern(false),
        (Class::Scanner, "next", "(Ljava/lang/String;)Ljava/lang/String;") => Self::StringPattern(true),
        (Class::Scanner, "hasNextBoolean" | "nextBoolean", "()Z") => Self::Boolean(name == "nextBoolean"),
        (Class::Scanner, "match", MATCH_RESULT) => Self::Match,
        (Class::Scanner, "next", "()Ljava/lang/Object;") => Self::Bridge,
        (Class::Scanner, "delimiter", PATTERN_REF) => Self::Delimiter,
        (Class::Scanner, "skip", USE_PATTERN | USE_STRING) => Self::Search(Search::Skip, descriptor == USE_STRING),
        (Class::Scanner, "findWithinHorizon", FIND_PATTERN | FIND_STRING) => Self::Search(Search::Horizon, descriptor == FIND_STRING),
        (Class::Scanner, "findInLine", NEXT_PATTERN | LINE_STRING) => Self::Search(Search::Line, descriptor == LINE_STRING),
        (Class::Scanner, "useDelimiter", USE_PATTERN | USE_STRING) => Self::SetDelimiter(descriptor == USE_STRING),
        (Class::Scanner, "reset", "()Ljava/util/Scanner;") => Self::Reset,
        (Class::Scanner, "close", "()V") => Self::Close,
        (Class::Scanner, "ioException", "()Ljava/io/IOException;") => Self::IOException,
        (Class::Scanner, "remove", "()V") => Self::Remove,
    }

    pub(super) fn flags(self) -> u16 {
        if matches!(self, Self::ReadInput) {
            return PRIVATE;
        }
        PUBLIC
            | if matches!(self, Self::Bridge) {
                BRIDGE | SYNTHETIC
            } else {
                0
            }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Pipeline(method) => method.emit(class, linker, &mut code)?,
            Self::Number(number) => scan(
                class,
                false,
                number.consume,
                false,
                Some(number),
                linker,
                &mut code,
            )?,
            Self::Radix(set) => {
                if set {
                    numeric::check_radix(class, true, linker, &mut code)?;
                    field(class, RADIX, 0, &mut code);
                    code.extend([W::LocalGet(1), W::I32Ne, W::If(BlockType::Empty)]);
                    modified(class, &mut code);
                    code.push(W::End);
                    set_field(class, RADIX, &mut code, |code| code.push(W::LocalGet(1)));
                    code.push(W::LocalGet(0));
                } else {
                    field(class, RADIX, 0, &mut code);
                }
                Vec::new()
            }
            Self::Locale(set) => {
                if set {
                    nonnull(1, linker, &mut code);
                    field(class, LOCALE, 0, &mut code);
                    code.extend([
                        W::LocalGet(1),
                        W::Call(virtual_call(
                            Builtin::Object,
                            "equals",
                            "(Ljava/lang/Object;)Z",
                            linker,
                        )?),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                    ]);
                    modified(class, &mut code);
                    code.push(W::End);
                    set_field(class, LOCALE, &mut code, |code| code.push(W::LocalGet(1)));
                    set_field(class, SYMBOLS, &mut code, |code| {
                        code.push(W::RefNull(NULL_REF))
                    });
                    code.push(W::LocalGet(0));
                } else {
                    field(class, LOCALE, 0, &mut code);
                }
                Vec::new()
            }
            Self::Description => {
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                field(class, DELIMITER, 0, &mut code);
                code.push(W::Call(static_call(class, Builtin::String, "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", linker)?));
                code.extend(standard::backing(string, chars));
                field(class, POSITION, 0, &mut code);
                field(class, LAST_MATCH, 0, &mut code);
                code.push(W::RefIsNull);
                field(class, PLAIN_KIND, 0, &mut code);
                code.extend([W::I32Eqz, W::I32And, W::I32Eqz]);
                field(class, SOURCE_CLOSED, 0, &mut code);
                for (bit, slot) in [(1, NEED_INPUT), (2, SKIPPED)] {
                    field(class, slot, 0, &mut code);
                    code.extend([W::I32Const(bit), W::I32Shl, W::I32Or]);
                }
                field(class, LOCALE, 0, &mut code);
                code.extend([cast(linker.classes.load("java/util/Locale")?),
                    W::I32Const(i32::from(linker.classes.target_release())),
                    W::Call(linker.import(Import::ScannerText)), W::StructNew(string)]);
                Vec::new()
            }
            Self::ReadInput => read_input(class, linker, &mut code)?,
            Self::Stream(..) | Self::Readable => {
                nonnull(1, linker, &mut code);
                let locals = if let Self::Stream(source, stream) = self {
                    stream_reader(class, source, stream, linker, &mut code)?
                } else {
                    set_field(class, READABLE, &mut code, |code| code.push(W::LocalGet(1)));
                    Vec::new()
                };
                set_field(class, OPEN, &mut code, |code| code.push(W::I32Const(1)));
                code.extend([W::Call(word("", linker)), W::LocalSet(1)]);
                init(class, linker, &mut code)?;
                locals
            }
            Self::Init => {
                source_nonnull(linker, &mut code);
                init(class, linker, &mut code)?;
                Vec::new()
            }
            Self::Scan { line, consume } => {
                scan(class, line, consume, false, None, linker, &mut code)?
            }
            Self::Pattern(consume) => scan(class, false, consume, true, None, linker, &mut code)?,
            Self::Search(search, true) => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(static_call(class, PATTERN, "compile", COMPILE, linker)?),
                ]);
                let (name, descriptor) = match search {
                    Search::Skip => ("skip", USE_PATTERN),
                    Search::Line => ("findInLine", NEXT_PATTERN),
                    Search::Horizon => {
                        code.push(W::LocalGet(2));
                        ("findWithinHorizon", FIND_PATTERN)
                    }
                };
                code.push(W::Call(virtual_call(OWNER, name, descriptor, linker)?));
                Vec::new()
            }
            Self::Search(mode, false) => search(class, mode, linker, &mut code)?,
            Self::Match => match_result(class, linker, &mut code)?,
            Self::StringPattern(consume) | Self::Boolean(consume) => {
                code.push(W::LocalGet(0));
                let boolean = matches!(self, Self::Boolean(_));
                if boolean {
                    code.push(W::Call(word("(?i:true|false)", linker)));
                } else {
                    code.push(W::LocalGet(1));
                }
                let (name, desc) = if consume {
                    ("next", NEXT_PATTERN)
                } else {
                    ("hasNext", HAS_PATTERN)
                };
                code.extend([
                    W::Call(static_call(class, PATTERN, "compile", COMPILE, linker)?),
                    W::Call(virtual_call(OWNER, name, desc, linker)?),
                ]);
                if boolean && consume {
                    code.extend([
                        W::Call(word("true", linker)),
                        W::Call(virtual_call(
                            Builtin::String,
                            "equalsIgnoreCase",
                            "(Ljava/lang/String;)Z",
                            linker,
                        )?),
                    ]);
                }
                Vec::new()
            }
            Self::Bridge => {
                let next = virtual_call(OWNER, "next", STRING, linker)?;
                code.extend([W::LocalGet(0), W::Call(next)]);
                Vec::new()
            }
            Self::Delimiter => {
                field(class, DELIMITER, 0, &mut code);
                Vec::new()
            }
            Self::SetDelimiter(compile) => {
                modified(class, &mut code);
                let compile = compile
                    .then(|| static_call(class, PATTERN, "compile", COMPILE, linker))
                    .transpose()?;
                set_field(class, DELIMITER, &mut code, |code| {
                    code.push(W::LocalGet(1));
                    code.extend(compile.map(W::Call));
                });
                code.push(W::LocalGet(0));
                Vec::new()
            }
            Self::Reset => {
                modified(class, &mut code);
                numeric::reset(class, linker, &mut code);
                let default = default_delimiter(class, linker)?;
                set_field(class, DELIMITER, &mut code, |code| code.extend(default));
                code.push(W::LocalGet(0));
                Vec::new()
            }
            Self::Close => {
                field(class, CLOSED, 0, &mut code);
                code.extend([W::If(BlockType::Empty), W::Return, W::End]);
                set_field(class, CLOSED, &mut code, |code| code.push(W::I32Const(1)));
                close_input(class, linker, &mut code)?;
                set_field(class, SOURCE_CLOSED, &mut code, |code| code.push(W::I32Const(1)));
                set_field(class, WINDOW, &mut code, |code| {
                    code.push(W::RefNull(NULL_REF))
                });
                // A successful match remains accessible after close().
                field(class, PLAIN_KIND, 0, &mut code);
                code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                set_field(class, SOURCE, &mut code, |code| {
                    code.push(W::RefNull(NULL_REF))
                });
                code.push(W::End);
                field(class, PLAIN_KIND, 0, &mut code);
                code.extend([
                    W::I32Const(abi::SCANNER_INTEGER),
                    W::I32LtU,
                    W::If(BlockType::Empty),
                ]);
                set_field(class, INPUT, &mut code, |code| {
                    code.push(W::RefNull(RefType::EXTERNREF.heap_type))
                });
                code.push(W::End);
                vec![PAYLOAD]
            }
            Self::IOException => {
                field(class, FAILURE, 0, &mut code);
                Vec::new()
            }
            Self::Remove => {
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::UnsupportedOperationException),
                ));
                Vec::new()
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

fn modified(class: u32, code: &mut Vec<W<'static>>) {
    set_field(class, EMPTY_HORIZON, code, |code| code.push(W::RefNull(NULL_REF)));
    increment_version(class, code);
}

fn increment_version(class: u32, code: &mut Vec<W<'static>>) {
    set_field(class, MOD_COUNT, code, |code| {
        field(class, MOD_COUNT, 0, code);
        code.extend([W::I32Const(1), W::I32Add]);
    });
}

fn read_call<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<u32> {
    let read = linker
        .special_call(
            class,
            &MethodRef {
                class: OWNER.name().into(),
                name: "readInput".into(),
                descriptor: "(I)V".into(),
            },
            false,
        )?
        .0;
    Ok(read)
}

fn observe_end<R: Read + Seek>(
    class: u32,
    end: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    // A String source is already buffered. Report EOF only when the
    // equivalent StringReader would have needed an additional read.
    field(class, READABLE, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Empty), W::LocalGet(end)]);
    field(class, SOURCE, 0, code);
    code.extend(standard::backing(linker.runtime_string(), linker.classes.load("[C")?));
    code.extend([W::ArrayLen, W::I32GeU, W::If(BlockType::Empty)]);
    set_field(class, SOURCE_CLOSED, code, |code| code.push(W::I32Const(1)));
    code.extend([W::End, W::End]);
    Ok(())
}

fn search<R: Read + Seek>(
    class: u32,
    mode: Search,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const HORIZON: u32 = 2;
    const BEGIN: u32 = 3;
    const END: u32 = 4;
    const MATCH: u32 = 5;
    const LIMITED: u32 = 6;
    let skip = matches!(mode, Search::Skip);
    field(class, CLOSED, 0, code);
    reject(
        Builtin::IllegalStateException,
        "Scanner closed",
        linker,
        code,
    );
    nonnull(1, linker, code);
    if matches!(mode, Search::Horizon) {
        code.extend([W::LocalGet(HORIZON), W::I32Const(0), W::I32LtS]);
        reject(
            Builtin::IllegalArgumentException,
            "horizon < 0",
            linker,
            code,
        );
    }
    if matches!(mode, Search::Horizon) {
        // The String overload compiles a new Pattern on each call. Compare
        // source and flags so a different search still starts at the cursor.
        let source = virtual_call(PATTERN, "pattern", STRING, linker)?;
        let flags = virtual_call(PATTERN, "flags", "()I", linker)?;
        field(class, EMPTY_HORIZON, 0, code);
        code.extend([
            W::LocalTee(MATCH),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(MATCH),
            W::Call(flags),
            W::LocalGet(1),
            W::Call(flags),
            W::I32Ne,
            W::LocalGet(MATCH),
            W::Call(source),
            W::LocalGet(1),
            W::Call(source),
            W::Call(linker.string_equals()),
            W::I32Eqz,
            W::I32Or,
            W::If(BlockType::Empty),
        ]);
        set_field(class, EMPTY_HORIZON, code, |code| code.push(W::RefNull(NULL_REF)));
        code.extend([W::End, W::End]);
        increment_version(class, code);
    } else {
        modified(class, code);
    }
    set_field(class, LAST_MATCH, code, |code| {
        code.push(W::RefNull(NULL_REF))
    });
    set_field(class, PLAIN_KIND, code, |code| code.push(W::I32Const(0)));
    let read = read_call(class, linker)?;

    // Refilling may compact the scanner buffer, so re-read the cursor.
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    field(class, POSITION, 0, code);
    code.push(W::LocalSet(BEGIN));
    if matches!(mode, Search::Line) {
        // An empty line has END == BEGIN. Only EOF has a negative end.
        // Keep the separator available to the nextLine() call.
        field(class, INPUT, 0, code);
        code.extend([
            W::RefAsNonNull,
            W::RefNull(RefType::EXTERNREF.heap_type),
            W::LocalGet(BEGIN),
        ]);
        field(class, OPEN, 0, code);
        code.extend([
            W::I32Const(abi::SCANNER_OPEN),
            W::I32Mul,
            W::Call(linker.import(Import::ScannerScan)),
            W::LocalSet(LIMITED),
            W::LocalSet(END),
            W::Drop,
            W::LocalGet(END),
            W::I32Const(abi::SCANNER_NEED_INPUT),
            W::I32Eq,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::LocalGet(LIMITED),
            W::Call(read),
            W::Br(1),
            W::End,
        ]);
        observe_end(class, END, linker, code)?;
        code.extend([
            W::LocalGet(END),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
            W::I32Const(1),
            W::LocalSet(LIMITED),
        ]);
    } else {
        field(class, SOURCE, 0, code);
        code.extend([
            W::Call(virtual_call(Builtin::String, "length", "()I", linker)?),
            W::LocalSet(END),
        ]);
        if matches!(mode, Search::Horizon) {
            // The horizon is relative to the current UTF-16 position. A zero
            // horizon searches without a limit, including subsequent chunks.
            code.extend([
                W::LocalGet(HORIZON),
                W::If(BlockType::Empty),
                W::LocalGet(BEGIN),
                W::LocalGet(HORIZON),
                W::I32Add,
                W::LocalGet(END),
                W::I32LeS,
                W::LocalTee(LIMITED),
                W::If(BlockType::Empty),
                W::LocalGet(BEGIN),
                W::LocalGet(HORIZON),
                W::I32Add,
                W::LocalSet(END),
                W::End,
                W::End,
            ]);
        }
    }
    code.push(W::LocalGet(1));
    region_matcher(class, BEGIN, END, matches!(mode, Search::Line), linker, code)?;
    let method = if skip { "lookingAt" } else { "find" };
    let find = virtual_call(MATCHER, method, "()Z", linker)?;
    code.extend([W::LocalTee(MATCH), W::Call(find)]);
    if matches!(mode, Search::Horizon) {
        // Let Matcher.find advance past its own empty match. This keeps
        // the region and horizon intact and does not consume a failed search.
        code.push(W::If(BlockType::Result(ValType::I32)));
        field(class, EMPTY_HORIZON, 0, code);
        code.extend([
            W::RefIsNull,
            W::LocalGet(MATCH),
            W::Call(virtual_call(MATCHER, "end", "()I", linker)?),
            W::LocalGet(BEGIN),
            W::I32Ne,
            W::I32Or,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(1),
            W::Else,
            W::LocalGet(MATCH),
            W::Call(find),
            W::End,
            W::Else,
            W::I32Const(0),
            W::End,
        ]);
    }
    code.push(W::If(BlockType::Empty));
    code.extend([
        W::LocalGet(MATCH),
        W::Call(virtual_call(MATCHER, "hitEnd", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(2),
    ]);
    if !skip {
        // At the horizon a greedy match is final, unless an assertion such
        // as $ depends on whether more input follows the match.
        code.extend([
            W::LocalGet(LIMITED),
            W::If(BlockType::Empty),
            W::LocalGet(MATCH),
            W::Call(virtual_call(MATCHER, "requireEnd", "()Z", linker)?),
            W::I32Eqz,
            W::BrIf(3),
            W::End,
        ]);
    }
    // A match that needs more input and an unsuccessful unbounded
    // search both probe for EOF, even when the source was a String.
    field(class, OPEN, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    set_field(class, SOURCE_CLOSED, code, |code| code.push(W::I32Const(1)));
    code.extend([W::Br(3), W::End, W::Else]);
    field(class, OPEN, 0, code);
    code.push(W::I32Eqz);
    if skip {
        code.push(W::If(BlockType::Empty));
        set_field(class, SOURCE_CLOSED, code, |code| code.push(W::I32Const(1)));
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::NoSuchElementException),
        ));
    } else {
        code.extend([
            W::LocalGet(LIMITED),
            W::I32Or,
            W::If(BlockType::Empty),
            W::LocalGet(LIMITED),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        set_field(class, SOURCE_CLOSED, code, |code| code.push(W::I32Const(1)));
        code.extend([
            W::End,
            W::RefNull(NULL_REF),
            W::Return,
        ]);
    }
    code.extend([
        W::End,
        W::End,
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(read),
        W::Br(0),
        W::End,
        W::End,
    ]);
    let end = virtual_call(MATCHER, "end", "()I", linker)?;
    if matches!(mode, Search::Horizon) {
        let start = virtual_call(MATCHER, "start", "()I", linker)?;
        set_field(class, EMPTY_HORIZON, code, |code| {
            code.extend([
                W::LocalGet(MATCH),
                W::Call(start),
                W::LocalGet(MATCH),
                W::Call(end),
                W::I32Eq,
                W::If(BlockType::Result(PAYLOAD)),
                W::LocalGet(1),
                W::Else,
                W::RefNull(NULL_REF),
                W::End,
            ]);
        });
    }
    set_field(class, POSITION, code, |code| {
        code.extend([W::LocalGet(MATCH), W::Call(end)])
    });
    set_field(class, LAST_MATCH, code, |code| {
        code.push(W::LocalGet(MATCH))
    });
    if skip {
        code.push(W::LocalGet(0));
    } else {
        code.extend([
            W::LocalGet(MATCH),
            W::Call(virtual_call(MATCHER, "group", STRING, linker)?),
        ]);
    }
    let mut locals = Vec::new();
    if !matches!(mode, Search::Horizon) {
        locals.push(ValType::I32);
    }
    locals.extend([ValType::I32, ValType::I32, PAYLOAD, ValType::I32]);
    Ok(locals)
}

fn scan<R: Read + Seek>(
    class: u32,
    line: bool,
    consume: bool,
    patterned: bool,
    number: Option<Number>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let explicit = number.is_some_and(|n| n.explicit);
    if explicit {
        numeric::check_radix(class, false, linker, code)?;
    }
    let begin = 1 + u32::from(patterned || explicit);
    let end = begin + 1;
    let after = end + 1;
    let matcher = after + 1;
    let mut locals = vec![ValType::I32; 3];
    if patterned {
        nonnull(1, linker, code);
        locals.push(PAYLOAD);
    }
    field(class, CLOSED, 0, code);
    reject(
        Builtin::IllegalStateException,
        "Scanner closed",
        linker,
        code,
    );
    modified(class, code);
    set_field(class, LAST_MATCH, code, |code| {
        code.push(W::RefNull(NULL_REF))
    });
    set_field(class, PLAIN_KIND, code, |code| code.push(W::I32Const(0)));
    if !line {
        field(class, DELIMITER, 0, code);
        code.push(W::RefIsNull);
        reject(
            Builtin::IllegalArgumentException,
            "Pattern cannot be null",
            linker,
            code,
        );
    }
    code.push(W::Loop(BlockType::Empty));
    field(class, INPUT, 0, code);
    code.push(W::RefAsNonNull);
    if line {
        code.push(W::RefNull(RefType::EXTERNREF.heap_type));
    } else {
        let pattern = linker.classes.load_builtin(PATTERN);
        field(class, DELIMITER, 0, code);
        code.extend([
            cast(pattern),
            W::StructGet {
                struct_type_index: pattern,
                field_index: regular::PROGRAM,
            },
        ]);
    }
    field(class, POSITION, 0, code);
    let legacy = (consume || patterned) && !line && linker.classes.target_release() <= 11;
    let read = read_call(class, linker)?;
    let presence = !line && !consume && !patterned && number.is_none();
    field(class, OPEN, 0, code);
    code.extend([
        W::I32Const(abi::SCANNER_OPEN),
        W::I32Mul,
        W::I32Const(
            i32::from(legacy) * abi::SCANNER_LEGACY | i32::from(presence) * abi::SCANNER_PRESENCE,
        ),
        W::I32Or,
        W::Call(linker.import(Import::ScannerScan)),
        W::LocalSet(after),
        W::LocalSet(end),
        W::LocalSet(begin),
        W::LocalGet(end),
        W::I32Const(abi::SCANNER_NEED_INPUT),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    code.push(W::LocalGet(0));
    if line {
        code.push(W::LocalGet(after));
    } else {
        // Only the built-in delimiter has a context-free boundary test.
        // An application Pattern must see every newly available prefix.
        let default = linker
            .object_constant(PATTERN, "scannerDefaultDelimiter")
            .index;
        field(class, DELIMITER, 0, code);
        code.extend([
            W::GlobalGet(default),
            W::RefEq,
            W::If(BlockType::Result(ValType::I32)),
        ]);
        if consume && !patterned && number.is_none() {
            set_field(class, POSITION, code, |code| code.push(W::LocalGet(begin)));
        }
        code.extend([W::LocalGet(after), W::Else, W::I32Const(0), W::End]);
    }
    code.extend([W::Call(read), W::Br(1), W::End, W::End]);
    observe_end(class, end, linker, code)?;
    if consume {
        set_field(class, POSITION, code, |code| code.push(W::LocalGet(after)));
        if legacy {
            // Java 8 and 11's token matcher rejects a region ending inside a surrogate pair.
            code.extend([
                W::LocalGet(end),
                W::I32Const(-2),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::InputMismatchException),
            ));
            code.push(W::End);
        }
        code.extend([W::LocalGet(end), W::I32Const(0), W::I32LtS]);
        if line {
            reject(
                Builtin::NoSuchElementException,
                "No line found",
                linker,
                code,
            );
        } else {
            code.push(W::If(BlockType::Empty));
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::NoSuchElementException),
            ));
            code.push(W::End);
        }
    } else {
        code.extend([
            W::LocalGet(end),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::I32Const(0),
            W::Return,
            W::End,
        ]);
    }
    if patterned {
        code.push(W::LocalGet(1));
        region_matcher(class, begin, end, false, linker, code)?;
        code.extend([
            W::LocalTee(matcher),
            W::Call(virtual_call(MATCHER, "matches", "()Z", linker)?),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        if consume {
            // Skip a leading delimiter, but leave the mismatched token unread.
            set_field(class, POSITION, code, |code| code.push(W::LocalGet(begin)));
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::InputMismatchException),
            ));
        } else {
            code.extend([W::I32Const(0), W::Return]);
        }
        code.push(W::End);
        set_field(class, LAST_MATCH, code, |code| {
            code.push(W::LocalGet(matcher))
        });
    } else if consume || line || number.is_some() {
        // Keep bounds for lazy match() without re-running a regex on every next().
        set_field(class, PLAIN_KIND, code, |code| {
            code.push(W::I32Const(if line { 2 } else { 1 }))
        });
        set_field(class, PLAIN_START, code, |code| {
            code.push(W::LocalGet(begin))
        });
        set_field(class, PLAIN_END, code, |code| code.push(W::LocalGet(after)));
    }
    if let Some(number) = number {
        locals.extend(numeric::emit(number, class, begin, linker, code)?);
    } else if consume {
        let substring = virtual_call(
            Builtin::String,
            "substring",
            "(II)Ljava/lang/String;",
            linker,
        )?;
        field(class, SOURCE, 0, code);
        code.extend([W::LocalGet(begin), W::LocalGet(end), W::Call(substring)]);
    } else {
        code.push(W::I32Const(1));
    }
    Ok(locals)
}

fn default_delimiter<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    let cached = linker
        .object_constant(PATTERN, "scannerDefaultDelimiter")
        .index;
    let compile = static_call(class, PATTERN, "compile", COMPILE, linker)?;
    Ok(vec![
        W::GlobalGet(cached),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Call(word("\\p{javaWhitespace}+", linker)),
        W::Call(compile),
        W::GlobalSet(cached),
        W::End,
        W::GlobalGet(cached),
    ])
}

fn set_field(
    class: u32,
    slot: u32,
    code: &mut Vec<W<'static>>,
    value: impl FnOnce(&mut Vec<W<'static>>),
) {
    code.extend([W::LocalGet(0), cast(class)]);
    value(code);
    code.push(W::StructSet {
        struct_type_index: class,
        field_index: slot,
    });
}

fn source_nonnull<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let release = linker.classes.target_release();
    if !matches!(release, 17 | 21) {
        nonnull(1, linker, code);
        return;
    }
    let parameter = if release >= 21 { "s" } else { "<parameter1>" };
    code.extend([W::LocalGet(1), W::RefIsNull]);
    reject(
        Builtin::NullPointerException,
        &format!("Cannot invoke \"String.length()\" because \"{parameter}\" is null"),
        linker,
        code,
    );
}

fn reject<R: Read + Seek>(
    error: Builtin,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::If(BlockType::Empty));
    exceptions::throw_new_with_message(
        linker.exception(error),
        W::Call(word(message, linker)),
        code,
    );
    code.push(W::End);
}

// Scanner matches within a region of the original input. Lookarounds can
// inspect surrounding delimiters, and findInLine anchors to the line being searched.
fn region_matcher<R: Read + Seek>(
    class: u32,
    begin: u32,
    end: u32,
    line: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const CONTROL: &str = "(Z)Ljava/util/regex/Matcher;";
    field(class, SOURCE, 0, code);
    code.extend([
        W::Call(virtual_call(
            PATTERN,
            "matcher",
            "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;",
            linker,
        )?),
        W::LocalGet(begin),
        W::LocalGet(end),
        W::Call(virtual_call(
            MATCHER,
            "region",
            "(II)Ljava/util/regex/Matcher;",
            linker,
        )?),
        W::I32Const(1),
        W::Call(virtual_call(
            MATCHER,
            "useTransparentBounds",
            CONTROL,
            linker,
        )?),
        W::I32Const(i32::from(line)),
        W::Call(virtual_call(
            MATCHER,
            "useAnchoringBounds",
            CONTROL,
            linker,
        )?),
    ]);
    Ok(())
}

fn match_result<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    field(class, LAST_MATCH, 0, code);
    code.extend([W::LocalTee(1), W::RefIsNull, W::If(BlockType::Empty)]);
    field(class, PLAIN_KIND, 0, code);
    code.push(W::I32Eqz);
    reject(
        Builtin::IllegalStateException,
        "No match result available",
        linker,
        code,
    );
    field(class, PLAIN_START, 0, code);
    code.push(W::LocalSet(2));
    field(class, PLAIN_END, 0, code);
    code.push(W::LocalSet(3));
    // Numeric conversion already validated the token. Only materialize
    // capture offsets for callers that actually request a MatchResult.
    field(class, PLAIN_KIND, 0, code);
    code.extend([
        W::I32Const(abi::SCANNER_INTEGER),
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    field(class, INPUT, 0, code);
    code.extend([W::RefAsNonNull, W::LocalGet(2), W::LocalGet(3)]);
    field(class, PLAIN_KIND, 0, code);
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::ScannerNumberMatch)),
        W::LocalSet(4),
        W::Call(word("", linker)),
        W::I32Const(0),
        W::I32Const(0),
        W::StructNew(linker.builtin_instance(PATTERN)),
    ]);
    field(class, SOURCE, 0, code);
    let snapshot = linker.builtin_instance(Builtin::Text(text::Class::ImmutableMatchResult));
    code.push(W::LocalGet(4));
    field(class, WINDOW_BASE, 0, code);
    code.extend([
        W::StructNew(snapshot),
        W::Return,
        W::End,
    ]);
    field(class, PLAIN_KIND, 0, code);
    code.extend([
        W::I32Const(2),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(word(r".*(\r\n|[\n\r\u2028\u2029\u0085])|.+", linker)),
        W::Else,
        W::Call(word("(?s:.*)", linker)),
        W::End,
        W::Call(static_call(class, PATTERN, "compile", COMPILE, linker)?),
    ]);
    region_matcher(class, 2, 3, false, linker, code)?;
    code.extend([
        W::LocalTee(1),
        W::Call(virtual_call(MATCHER, "matches", "()Z", linker)?),
        W::Drop,
    ]);
    set_field(class, LAST_MATCH, code, |code| code.push(W::LocalGet(1)));
    code.extend([
        W::End,
        W::LocalGet(1),
        W::Call(virtual_call(
            MATCHER,
            "toMatchResult",
            MATCH_RESULT,
            linker,
        )?),
        W::LocalTee(1),
        cast(snapshot),
    ]);
    field(class, WINDOW_BASE, 0, code);
    code.extend([
        W::StructSet {
            struct_type_index: snapshot,
            field_index: regular::SNAPSHOT_BASE,
        },
        W::LocalGet(1),
    ]);
    Ok(vec![PAYLOAD, ValType::I32, ValType::I32, EXTERN])
}

fn init<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    set_field(class, SOURCE, code, |code| code.push(W::LocalGet(1)));
    set_field(class, INPUT, code, |code| {
        code.extend(standard::text(1, string, chars));
        code.push(W::Call(linker.import(Import::ScannerSource)));
    });
    numeric::reset(class, linker, code);
    let default = default_delimiter(class, linker)?;
    set_field(class, DELIMITER, code, |code| code.extend(default));
    Ok(())
}

fn stream_reader<R: Read + Seek>(
    class: u32,
    source: Source,
    stream: Stream,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const CHARSET: Builtin = Builtin::Document(documents::Class::Charset);
    // Local 2 holds the resolved charset and local 3 holds the reader.
    // Resolve names before opening the file so failures cannot leak a descriptor.
    match stream {
        Stream::Default => code.extend([
            W::Call(static_call(
                class,
                CHARSET,
                "defaultCharset",
                "()Ljava/nio/charset/Charset;",
                linker,
            )?),
            W::LocalSet(2),
        ]),
        Stream::Charset => nonnull(2, linker, code),
        Stream::Name => {
            nonnull(2, linker, code);
            code.push(W::Block(BlockType::Empty));
            exceptions::open_catch(code);
            code.extend([
                W::LocalGet(2),
                W::Call(static_call(
                    class,
                    CHARSET,
                    "forName",
                    "(Ljava/lang/String;)Ljava/nio/charset/Charset;",
                    linker,
                )?),
                W::LocalSet(2),
                W::Br(2),
            ]);
            exceptions::close_catch(code);
            code.push(W::LocalSet(3));
            for error in [
                Builtin::UnsupportedCharsetException,
                Builtin::IllegalCharsetNameException,
            ] {
                code.extend([
                    W::LocalGet(3),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(linker.exception(error))),
                    W::If(BlockType::Empty),
                ]);
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::IllegalArgumentException),
                    W::LocalGet(2),
                    code,
                );
                code.push(W::End);
            }
            code.extend([W::LocalGet(3), W::Throw(exceptions::TAG), W::End]);
        }
    }
    match source {
        Source::File => {
            let file = Builtin::NioPath(path::Class::FileInput);
            construct_reader(class, file, "(Ljava/io/File;)V", false, linker, code)?;
            code.extend([
                W::LocalGet(3),
                W::Call(virtual_call(
                    file,
                    "getChannel",
                    "()Ljava/nio/channels/FileChannel;",
                    linker,
                )?),
                W::LocalSet(1),
            ]);
        }
        Source::Path => code.extend([
            W::LocalGet(1),
            W::I32Const(0),
            W::ArrayNewDefault(linker.classes.load("[Ljava/nio/file/OpenOption;")?),
            W::Call(static_call(
                class,
                Builtin::NioPath(path::Class::Files),
                "newInputStream",
                "(Ljava/nio/file/Path;[Ljava/nio/file/OpenOption;)Ljava/io/InputStream;",
                linker,
            )?),
            W::LocalSet(1),
        ]),
        _ => {}
    }
    // File and channel scanners report malformed bytes through ioException().
    // Path and InputStream scanners use InputStreamReader replacement decoding.
    if matches!(source, Source::File | Source::Channel) {
        let channels = Builtin::NioPath(path::Class::Channel(path::channel::Kind::Adapters));
        code.extend([W::LocalGet(1), W::LocalGet(2),
            W::Call(virtual_call(CHARSET,"newDecoder","()Ljava/nio/charset/CharsetDecoder;",linker)?),
            W::I32Const(-1),
            W::Call(static_call(class,channels,"newReader","(Ljava/nio/channels/ReadableByteChannel;Ljava/nio/charset/CharsetDecoder;I)Ljava/io/Reader;",linker)?),
            W::LocalSet(3)]);
    } else {
        construct_reader(
            class,
            Builtin::Document(documents::Class::InputStreamReader),
            "(Ljava/io/InputStream;Ljava/nio/charset/Charset;)V",
            true,
            linker,
            code,
        )?;
    }
    set_field(class, READABLE, code, |code| code.push(W::LocalGet(3)));
    Ok(vec![
        PAYLOAD;
        if matches!(stream, Stream::Default) {
            2
        } else {
            1
        }
    ])
}

fn construct_reader<R: Read + Seek>(
    class: u32,
    owner: Builtin,
    desc: &str,
    with_charset: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let implementation = linker.builtin_instance(owner);
    let ctor = linker
        .construct(
            class,
            &MethodRef {
                class: owner.name().into(),
                name: "<init>".into(),
                descriptor: desc.into(),
            },
            implementation,
            implementation,
        )?
        .expect("Scanner source constructor");
    code.extend([
        W::StructNewDefault(implementation),
        W::LocalTee(3),
        W::LocalGet(1),
    ]);
    if with_charset {
        code.push(W::LocalGet(2));
    }
    code.push(W::Call(ctor));
    Ok(())
}

fn finish_io<R: Read + Seek>(
    class: u32,
    error: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::Br(2));
    exceptions::close_catch(code);
    let io = linker.exception(Builtin::IOException);
    code.extend([
        W::LocalTee(error),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(io)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(error),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    set_field(class, FAILURE, code, |code| code.push(W::LocalGet(error)));
    set_field(class, OPEN, code, |code| code.push(W::I32Const(0)));
    code.push(W::End);
}

fn close_input<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, READABLE, 0, code);
    let closeable = linker.classes.load_builtin(Builtin::Closeable);
    linker.type_test(closeable, code);
    code.extend([W::If(BlockType::Empty), W::Block(BlockType::Empty)]);
    exceptions::open_catch(code);
    field(class, READABLE, 0, code);
    code.push(W::Call(virtual_call(
        Builtin::Closeable,
        "close",
        "()V",
        linker,
    )?));
    finish_io(class, 1, linker, code);
    code.push(W::End);
    set_field(class, READABLE, code, |code| {
        code.push(W::RefNull(NULL_REF))
    });
    Ok(())
}

// Keep the undecided token or line, dropping already consumed input once the
// current read window fills. A Readable may provide fewer characters than fit.
fn read_input<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const CHUNK: i32 = 1024;
    const HINT: u32 = 1;
    const BUF: u32 = 2;
    const TEXT: u32 = 3;
    const ERROR: u32 = 4;
    const COUNT: u32 = 5;
    const LENGTH: u32 = 6;
    const DROP: u32 = 7;
    const CAPACITY: u32 = 8;
    const LAST: u32 = 9;
    const PREVIOUS: u32 = 10;
    let readable = Builtin::Nio(nio::Class::Readable);
    let buffer = Builtin::Nio(nio::Class::Buffer);
    let array = virtual_call(BUFFER, "array", "()[C", linker)?;
    let allocate = static_call(
        class,
        BUFFER,
        "allocate",
        "(I)Ljava/nio/CharBuffer;",
        linker,
    )?;
    // Keep the writable window separate from the immutable match snapshot.
    // A full window either slides over consumed text or doubles for long tokens.
    field(class, SOURCE, 0, code);
    code.extend([
        W::LocalTee(TEXT),
        W::Call(virtual_call(Builtin::String, "length", "()I", linker)?),
        W::LocalSet(LENGTH),
    ]);
    field(class, WINDOW, 0, code);
    code.extend([
        W::LocalTee(BUF),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(CHUNK),
        W::Call(allocate),
        W::LocalSet(BUF),
        W::Else,
        W::LocalGet(BUF),
        W::Call(virtual_call(buffer, "capacity", "()I", linker)?),
        W::LocalTee(CAPACITY),
        W::LocalGet(LENGTH),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    field(class, POSITION, 0, code);
    code.extend([
        W::LocalTee(DROP),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CAPACITY),
        W::I32Const(2),
        W::I32Mul,
        W::Call(allocate),
        W::LocalSet(BUF),
        W::End,
        W::LocalGet(TEXT),
        W::LocalGet(DROP),
        W::LocalGet(LENGTH),
        W::LocalGet(BUF),
        W::Call(array),
        W::I32Const(0),
        W::Call(virtual_call(
            Builtin::String,
            "getChars",
            "(II[CI)V",
            linker,
        )?),
        W::End,
        W::End,
        W::LocalGet(LENGTH),
        W::LocalGet(DROP),
        W::I32Sub,
        W::LocalTee(LENGTH),
        W::LocalSet(LAST),
        W::LocalGet(BUF),
        W::Call(virtual_call(buffer, "capacity", "()I", linker)?),
        W::LocalSet(CAPACITY),
    ]);
    set_field(class, WINDOW, code, |code| code.push(W::LocalGet(BUF)));
    set_field(class, NEED_INPUT, code, |code| code.push(W::I32Const(1)));
    set_field(class, SKIPPED, code, |code| {
        code.extend([W::LocalGet(HINT), W::I32Const(abi::REFILL_TOKEN), W::I32Eq]);
    });
    // A short read need not cause a full snapshot or regex search. Stop at
    // the first possible boundary, EOF, exception, zero read or full buffer.
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(BUF),
        W::Call(virtual_call(
            buffer,
            "clear",
            "()Ljava/nio/Buffer;",
            linker,
        )?),
        W::LocalGet(LAST),
        W::Call(virtual_call(
            buffer,
            "position",
            "(I)Ljava/nio/Buffer;",
            linker,
        )?),
        W::Drop,
        W::I32Const(-1),
        W::LocalSet(COUNT),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    field(class, READABLE, 0, code);
    code.extend([
        W::LocalGet(BUF),
        W::Call(virtual_call(
            readable,
            "read",
            "(Ljava/nio/CharBuffer;)I",
            linker,
        )?),
        W::LocalSet(COUNT),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(ERROR),
        W::Br(2),
        W::End,
        W::LocalGet(COUNT),
        W::I32Const(0),
        W::I32LeS,
        W::BrIf(1),
        W::LocalGet(LAST),
        W::LocalTee(PREVIOUS),
        W::LocalGet(COUNT),
        W::I32Add,
        W::LocalTee(LAST),
        W::LocalGet(CAPACITY),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(HINT),
        W::I32Const(0),
        W::I32GeS,
        W::BrIf(1),
        W::LocalGet(BUF),
        W::Call(array),
        cast(linker.classes.load("[C")?),
        W::LocalGet(PREVIOUS),
        W::LocalGet(LAST),
        W::LocalGet(HINT),
        W::Call(linker.import(Import::ScannerAdvance)),
        W::LocalTee(HINT),
        W::BrIf(0),
        W::End,
        W::End,
        // Publish successful reads before handling a subsequent exception.
        W::LocalGet(LAST),
        W::LocalGet(LENGTH),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::LocalGet(DROP),
        W::If(BlockType::Empty),
    ]);
    // Track the UTF-16 units discarded on each successful compaction.
    set_field(class, WINDOW_BASE, code, |code| {
        field(class, WINDOW_BASE, 0, code);
        code.extend([W::LocalGet(DROP), W::I32Add]);
    });
    set_field(class, POSITION, code, |code| code.push(W::I32Const(0)));
    code.extend([
        W::End,
        W::LocalGet(BUF),
        W::Call(array),
        W::I32Const(0),
        W::LocalGet(LAST),
        W::Call(static_call(
            class,
            Builtin::String,
            "valueOf",
            "([CII)Ljava/lang/String;",
            linker,
        )?),
        W::LocalSet(TEXT),
    ]);
    set_field(class, SOURCE, code, |code| code.push(W::LocalGet(TEXT)));
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    set_field(class, INPUT, code, |code| {
        code.extend(standard::text(TEXT, string, chars));
        code.push(W::Call(linker.import(Import::ScannerSource)));
    });
    let io = linker.exception(Builtin::IOException);
    code.extend([
        W::End,
        W::LocalGet(ERROR),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(io)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    set_field(class, FAILURE, code, |code| code.push(W::LocalGet(ERROR)));
    code.extend([
        W::End,
        W::LocalGet(COUNT),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    set_field(class, OPEN, code, |code| code.push(W::I32Const(0)));
    set_field(class, SOURCE_CLOSED, code, |code| code.push(W::I32Const(1)));
    set_field(class, WINDOW, code, |code| code.push(W::RefNull(NULL_REF)));
    code.push(W::End);
    set_field(class, NEED_INPUT, code, |code| code.push(W::I32Const(0)));
    set_field(class, SKIPPED, code, |code| code.push(W::I32Const(0)));
    let mut locals = vec![PAYLOAD; 3];
    locals.extend([ValType::I32; 6]);
    Ok(locals)
}
