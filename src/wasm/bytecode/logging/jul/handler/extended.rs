//! JUL stream lifetimes and bounded in-memory log history.
use super::*;
use crate::wasm::bytecode::{
    concat::word,
    crypto::Class as Crypto,
    documents::{cast, virtual_call_from},
    link::NULL_REF,
    writers,
};
use W::{Call, I32Const as I, LocalGet as Get, LocalSet as Set, LocalTee as Tee};
mod formats;
const STREAM: Builtin = Builtin::Logging(StreamHandler);
const MEMORY: Builtin = Builtin::Logging(MemoryHandler);
const FMT: Builtin = Builtin::Logging(Formatter);
const SIMPLE: Builtin = Builtin::Logging(SimpleFormatter);
const WRITER: Builtin = Builtin::Writer(writers::Class::OutputStreamWriter);
const E: BlockType = BlockType::Empty;
const WR: u32 = 6;
const HEAD: u32 = 7;
const TARGET: u32 = 5;
const PUSH: u32 = 6;
const ITEMS: u32 = 7;
const START: u32 = 8;
const COUNT: u32 = 9;
const FORMAT: &str = "(Ljava/util/logging/LogRecord;)Ljava/lang/String;";
const BOUNDARY: &str = "(Ljava/util/logging/Handler;)Ljava/lang/String;";
use crate::wasm::bytecode::Code;
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Stream(bool),
    Output,
    Encoding,
    Publish,
    Close,
    Loggable(bool),
    Memory(bool),
    Buffer,
    Push,
    Target(bool),
    SetLevel,
    GetLevel,
    SimpleInit,
    Simple,
    XmlInit,
    Xml,
    Head,
    Tail,
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class,name,descriptor=>Self;
        (StreamHandler,"<init>","()V"|"(Ljava/io/OutputStream;Ljava/util/logging/Formatter;)V")=>Self::Stream(descriptor!="()V"),
        (StreamHandler,"setOutputStream","(Ljava/io/OutputStream;)V")=>Self::Output,
        (StreamHandler,"setEncoding","(Ljava/lang/String;)V")=>Self::Encoding,
        (StreamHandler,"publish",PUT_RECORD)=>Self::Publish,
        (StreamHandler,"close","()V")=>Self::Close,
        (StreamHandler|MemoryHandler,"isLoggable",GET_RECORD)=>Self::Loggable(class==StreamHandler),
        (MemoryHandler,"<init>","()V"|"(Ljava/util/logging/Handler;ILjava/util/logging/Level;)V")=>Self::Memory(descriptor!="()V"),
        (MemoryHandler,"publish",PUT_RECORD)=>Self::Buffer,
        (MemoryHandler,"push","()V")=>Self::Push,
        (MemoryHandler,"close"|"flush","()V")=>Self::Target(name=="close"),
        (MemoryHandler,"getPushLevel",LEVEL)=>Self::GetLevel,
        (MemoryHandler,"setPushLevel",PUT_LEVEL)=>Self::SetLevel,
        (SimpleFormatter,"<init>","()V")=>Self::SimpleInit,
        (SimpleFormatter,"format",FORMAT)=>Self::Simple,
        (XMLFormatter,"<init>","()V")=>Self::XmlInit,
        (XMLFormatter,"format",FORMAT)=>Self::Xml,
        (XMLFormatter,"getHead",BOUNDARY)=>Self::Head,
        (XMLFormatter,"getTail",BOUNDARY)=>Self::Tail,
    }
    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Output => PROTECTED | SYNCHRONIZED,
            Self::Encoding | Self::Close | Self::Buffer | Self::Push | Self::SetLevel => {
                PUBLIC | SYNCHRONIZED
            }
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Stream(explicit) | Self::Memory(explicit) => {
                let memory = matches!(self, Self::Memory(_));
                super::Method::Init.emit(class, l, c)?;
                if !memory {
                    let mut level = vec![];
                    level_constant("INFO", l, &mut level);
                    put(class, 0, LEVEL_FIELD, level, c);
                }
                if explicit && !memory {
                    nonnull(2, l, c);
                    put(class, 0, FORMATTER_FIELD, [Get(2)], c);
                } else {
                    let (ty, init) = collections::constructor(class, SIMPLE, "()V", l)?;
                    let tmp = if explicit { 4 } else { 1 };
                    c.extend([W::StructNewDefault(ty), Tee(tmp), Call(init)]);
                    put(class, 0, FORMATTER_FIELD, [Get(tmp)], c);
                }
                if memory {
                    if !explicit {
                        return configured_memory(class, l, c);
                    } else {
                        nonnull(1, l, c);
                        nonnull(3, l, c);
                        c.extend([Get(2), I(0), W::I32LeS, W::If(E)]);
                        c.extend(exceptions::throw_new(
                            l.exception(Builtin::IllegalArgumentException),
                        ));
                        c.push(W::End);
                        put(class, 0, TARGET, [Get(1)], c);
                        put(class, 0, PUSH, [Get(3)], c);
                        put(
                            class,
                            0,
                            ITEMS,
                            [
                                Get(2),
                                W::ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
                            ],
                            c,
                        );
                    }
                } else if explicit {
                    c.extend([
                        Get(0),
                        Get(1),
                        Call(virtual_call_from(
                            class,
                            STREAM,
                            "setOutputStream",
                            "(Ljava/io/OutputStream;)V",
                            l,
                        )?),
                    ]);
                    return Ok(vec![]);
                }
                return Ok(vec![PAYLOAD]);
            }
            Self::Loggable(stream) => {
                if stream {
                    field(class, OUTPUT, 0, c);
                    c.extend([W::RefIsNull, W::If(E), I(0), W::Return, W::End]);
                }
                return loggable(class, l, c);
            }
            Self::SetLevel => {
                nonnull(1, l, c);
                put(class, 0, PUSH, [Get(1)], c);
            }
            Self::GetLevel => field(class, PUSH, 0, c),
            Self::Buffer | Self::Push => return memory(class, matches!(self, Self::Buffer), l, c),
            Self::Target(close) => {
                field(class, TARGET, 0, c);
                c.push(Call(virtual_call(
                    HANDLER,
                    if close { "close" } else { "flush" },
                    "()V",
                    l,
                )?));
                if close {
                    c.push(Get(0));
                    level_constant("OFF", l, c);
                    c.push(Call(virtual_call(HANDLER, "setLevel", PUT_LEVEL, l)?));
                }
            }
            Self::Output | Self::Encoding => {
                if matches!(self, Self::Output) {
                    nonnull(1, l, c);
                    close(class, l, c)?;
                    put(class, 0, OUTPUT, [Get(1)], c);
                    put(class, 0, HEAD, [I(0)], c);
                } else {
                    encoding(class, l, c)?;
                    field(class, OUTPUT, 0, c);
                    c.extend([
                        W::RefIsNull,
                        W::If(E),
                        W::Return,
                        W::End,
                        Get(0),
                        Call(virtual_call(STREAM, "flush", "()V", l)?),
                    ]);
                }
                field(class, ENCODING_FIELD, 0, c);
                c.extend([Tee(2), W::RefIsNull, W::If(E)]);
                for encoded in [false, true] {
                    if encoded {
                        c.push(W::Else);
                    }
                    let (writer, init) = collections::constructor(
                        class,
                        WRITER,
                        if encoded {
                            "(Ljava/io/OutputStream;Ljava/lang/String;)V"
                        } else {
                            "(Ljava/io/OutputStream;)V"
                        },
                        l,
                    )?;
                    c.extend([W::StructNewDefault(writer), Tee(3)]);
                    field(class, OUTPUT, 0, c);
                    if encoded {
                        c.push(Get(2));
                    }
                    c.push(Call(init));
                }
                c.push(W::End);
                put(class, 0, WR, [Get(3)], c);
                return Ok(vec![PAYLOAD; 3]);
            }
            Self::Publish => {
                check(l, c)?;
                protect(c);
                field(class, FORMATTER_FIELD, 0, c);
                c.extend([
                    Get(1),
                    Call(virtual_call(FMT, "format", FORMAT, l)?),
                    Set(2),
                ]);
                report(class, 5, true, l, c)?;
                protect(c);
                header(class, l, c)?;
                field(class, WR, 0, c);
                c.extend([Get(2), Call(write(l)?)]);
                report(class, 1, false, l, c)?;
                return Ok(vec![PAYLOAD; 3]);
            }
            Self::Close => {
                close(class, l, c)?;
                return Ok(vec![PAYLOAD; 4]);
            }
            _ => return formats::emit(self, class, l, c),
        }
        Ok(vec![])
    }
}
fn check<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    c.extend([
        Get(0),
        Get(1),
        Call(virtual_call(HANDLER, "isLoggable", GET_RECORD, l)?),
        W::I32Eqz,
        W::If(E),
        W::Return,
        W::End,
    ]);
    Ok(())
}
fn memory<R: Read + Seek>(
    class: u32,
    append: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let array = l.classes.load("[Ljava/lang/Object;")?;
    if append {
        check(l, c)?;
    }
    field(class, ITEMS, 0, c);
    c.extend([Tee(2), cast(array), W::ArrayLen, Set(3)]);
    field(class, START, 0, c);
    c.push(Set(4));
    field(class, COUNT, 0, c);
    c.push(Set(5));
    if append {
        c.extend([
            Get(2),
            cast(array),
            Get(4),
            Get(5),
            W::I32Add,
            Get(3),
            W::I32RemU,
            Get(1),
            W::ArraySet(array),
            Get(5),
            Get(3),
            W::I32LtU,
            W::If(E),
        ]);
        put(class, 0, COUNT, [Get(5), I(1), W::I32Add], c);
        c.push(W::Else);
        put(
            class,
            0,
            START,
            [Get(4), I(1), W::I32Add, Get(3), W::I32RemU],
            c,
        );
        c.extend([
            W::End,
            Get(1),
            Call(virtual_call(RECORD, "getLevel", LEVEL, l)?),
            Set(2),
        ]);
        level_number(2, l, c);
        field(class, PUSH, 0, c);
        c.push(Set(2));
        level_number(2, l, c);
        c.extend([
            W::I32GeS,
            W::If(E),
            Get(0),
            Call(virtual_call(MEMORY, "push", "()V", l)?),
            W::End,
        ]);
    } else {
        c.extend([
            W::Block(E),
            W::Loop(E),
            Get(1),
            Get(5),
            W::I32GeU,
            W::BrIf(1),
        ]);
        field(class, TARGET, 0, c);
        c.extend([
            Get(2),
            cast(array),
            Get(4),
            Get(1),
            W::I32Add,
            Get(3),
            W::I32RemU,
            W::ArrayGet(array),
            Call(virtual_call(HANDLER, "publish", PUT_RECORD, l)?),
            Get(1),
            I(1),
            W::I32Add,
            Set(1),
            W::Br(0),
            W::End,
            W::End,
        ]);
        put(class, 0, COUNT, [I(0)], c);
        put(class, 0, START, [I(0)], c);
        c.extend([
            Get(2),
            cast(array),
            I(0),
            W::RefNull(NULL_REF),
            Get(3),
            W::ArrayFill(array),
        ]);
    }
    let mut locals = vec![PAYLOAD, ValType::I32, ValType::I32, ValType::I32];
    if !append {
        locals.insert(0, ValType::I32);
    }
    Ok(locals)
}

fn protect(c: &mut Code) {
    c.push(W::Block(E));
    exceptions::open_catch(c);
}
fn report<R: Read + Seek>(
    class: u32,
    kind: i32,
    stop: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.push(W::Br(2));
    exceptions::close_catch(c);
    c.extend([
        Tee(4),
        W::RefTestNonNull(HeapType::Concrete(
            l.classes.load_builtin(Builtin::Exception),
        )),
        W::I32Eqz,
        W::If(E),
        Get(4),
        W::Throw(TAG),
        W::End,
        Get(4),
        W::RefTestNonNull(HeapType::Concrete(l.exception(Builtin::Crypto(Crypto::InterruptedIo)))),
        // Socket timeouts share the exception hierarchy but do not interrupt the thread.
        Get(4),
        W::RefTestNonNull(HeapType::Concrete(l.exception(Builtin::Crypto(Crypto::SocketTimeout)))),
        W::I32Eqz,
        W::I32And,
        W::If(E),
        Call(l.current_thread()),
        Call(virtual_call_from(class, Builtin::Thread, "interrupt", "()V", l)?),
        W::End,
        Get(0),
        W::RefNull(NULL_REF),
        Get(4),
        I(kind),
        Call(virtual_call_from(class, HANDLER, "reportError", ERROR, l)?),
    ]);
    if stop {
        c.push(W::Return);
    }
    c.push(W::End);
    Ok(())
}
fn write<R: Read + Seek>(l: &mut Linker<R>) -> Result<u32> {
    virtual_call(
        Builtin::Writer(writers::Class::Writer),
        "write",
        "(Ljava/lang/String;)V",
        l,
    )
}
fn boundary<R: Read + Seek>(class: u32, name: &str, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(class, WR, 0, c);
    field(class, FORMATTER_FIELD, 0, c);
    c.extend([
        Get(0),
        Call(virtual_call(FMT, name, BOUNDARY, l)?),
        Call(write(l)?),
    ]);
    Ok(())
}
fn header<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(class, HEAD, 0, c);
    c.extend([W::I32Eqz, W::If(E)]);
    boundary(class, "getHead", l, c)?;
    put(class, 0, HEAD, [I(1)], c);
    c.push(W::End);
    Ok(())
}
fn close<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(class, WR, 0, c);
    c.extend([W::RefIsNull, W::I32Eqz, W::If(E)]);
    protect(c);
    header(class, l, c)?;
    boundary(class, "getTail", l, c)?;
    for method in ["flush", "close"] {
        field(class, WR, 0, c);
        c.push(Call(virtual_call(WRITER, method, "()V", l)?));
    }
    report(class, 3, false, l, c)?;
    for slot in [OUTPUT, WR] {
        put(class, 0, slot, [W::RefNull(NULL_REF)], c);
    }
    c.push(W::End);
    Ok(())
}
pub(super) fn flush<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    protect(c);
    field(class, WR, 0, c);
    c.extend([Tee(1), W::RefIsNull, W::If(E)]);
    field(class, OUTPUT, 0, c);
    c.extend([
        Tee(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(E),
        Get(1),
        Call(virtual_call(Builtin::OutputStream, "flush", "()V", l)?),
        W::End,
        W::Else,
        Get(1),
        Call(virtual_call(WRITER, "flush", "()V", l)?),
        W::End,
    ]);
    report(class, 2, false, l, c)?;
    Ok(vec![PAYLOAD; 4])
}

fn configured_memory<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let manager = Builtin::Logging(LogManager);
    let get = virtual_call(
        manager,
        "getProperty",
        "(Ljava/lang/String;)Ljava/lang/String;",
        l,
    )?;
    c.extend([
        Call(static_call(
            class,
            manager,
            "getLogManager",
            "()Ljava/util/logging/LogManager;",
            l,
        )?),
        Set(1),
        Get(1),
        Call(word("java.util.logging.MemoryHandler.target", l)),
        Call(get),
        Tee(2),
        W::RefIsNull,
        W::If(E),
    ]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::RuntimeException),
        Call(word(
            "The handler java.util.logging.MemoryHandler does not specify a target",
            l,
        )),
        c,
    );
    c.push(W::End);
    protect(c);
    c.extend([Get(2), Set(3)]);
    configuration::handler_instance(class, 3, l, c)?;
    c.push(W::Br(2));
    exceptions::close_catch(c);
    c.push(Set(3));
    c.extend(exceptions::new_throwable(
        l.exception(Builtin::RuntimeException),
        Get(3),
        Call(word("MemoryHandler can't load handler target", l)),
        true,
    ));
    c.extend([W::Throw(TAG), W::End]);
    put(class, 0, TARGET, [Get(3)], c);
    let mut level = vec![];
    level_constant("SEVERE", l, &mut level);
    put(class, 0, PUSH, level, c);
    c.extend([I(1000), Set(4)]);
    for (name, owner, parse, desc) in [
        (
            "push",
            Builtin::LoggingLevel,
            "parse",
            "(Ljava/lang/String;)Ljava/util/logging/Level;",
        ),
        (
            "size",
            Builtin::Wrapper(crate::wasm::bytecode::boxing::Primitive::Int),
            "parseInt",
            "(Ljava/lang/String;)I",
        ),
    ] {
        c.extend([
            Get(1),
            Call(word(&format!("java.util.logging.MemoryHandler.{name}"), l)),
            Call(get),
            Tee(2),
            W::RefIsNull,
            W::I32Eqz,
            W::If(E),
        ]);
        protect(c);
        c.extend([Get(2), Call(static_call(class, owner, parse, desc, l)?)]);
        if name == "push" {
            c.push(Set(3));
            put(class, 0, PUSH, [Get(3)], c);
        } else {
            c.extend([Tee(4), I(0), W::I32LeS, W::If(E), I(1000), Set(4), W::End]);
        }
        c.push(W::Br(2));
        exceptions::close_catch(c);
        c.extend([
            Tee(3),
            W::RefTestNonNull(HeapType::Concrete(
                l.exception(Builtin::IllegalArgumentException),
            )),
            W::I32Eqz,
            W::If(E),
            Get(3),
            W::Throw(TAG),
            W::End,
            W::End,
            W::End,
        ]);
    }
    put(
        class,
        0,
        ITEMS,
        [
            Get(4),
            W::ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
        ],
        c,
    );
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}
