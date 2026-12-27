//! Pull compressed bytes from an input stream or push compressed bytes to an inflater.
use super::{
    Builtin, Class, Linker, Read, Result, Seek, ValType, W, checksum,
    codec::{DEFLATER, INFLATER},
    inflating::{self, raise},
    output, set,
};
use crate::{
    java::classfile::MethodRef,
    wasm::bytecode::{
        documents::{cast, field, virtual_call},
        exceptions::{self, PAYLOAD, TAG},
        link::NULL_REF,
    },
};
use wasm_encoder::BlockType;

const INPUT: Builtin = Builtin::ZipReader(Class::DeflaterInput);
const OUTPUT: Builtin = Builtin::ZipReader(Class::InflaterOutput);
const READ: &str = "([BII)I";
const WRITE: &str = "([BII)V";
const IN_INIT: &str = "(Ljava/io/InputStream;)V";
const IN_CODEC: &str = "(Ljava/io/InputStream;Ljava/util/zip/Deflater;)V";
const IN_SIZE: &str = "(Ljava/io/InputStream;Ljava/util/zip/Deflater;I)V";
const OUT_INIT: &str = "(Ljava/io/OutputStream;)V";
const OUT_CODEC: &str = "(Ljava/io/OutputStream;Ljava/util/zip/Inflater;)V";
const OUT_SIZE: &str = "(Ljava/io/OutputStream;Ljava/util/zip/Inflater;I)V";
const SINGLE: u32 = output::BUFFER + 1;
const OWNED: u32 = SINGLE + 1;
const CLOSED: u32 = OWNED + 1;
const INFLATER_CLOSED: u32 = CLOSED + 1;
const STARTED: u32 = INFLATER_CLOSED + 1;
pub(super) const OUTPUT_FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init {
        input: bool,
        supplied: bool,
        sized: bool,
    },
    ReadOne,
    Read,
    Skip,
    Available,
    Mark,
    SupportsMark,
    Reset,
    WriteOne,
    Write,
    Flush,
    Finish,
    Close(bool),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, _name, descriptor => Self;
        (Class::DeflaterInput,"<init>",IN_INIT | IN_CODEC | IN_SIZE) => Self::Init{input:true,supplied:descriptor!=IN_INIT,sized:descriptor==IN_SIZE},
        (Class::InflaterOutput,"<init>",OUT_INIT | OUT_CODEC | OUT_SIZE) => Self::Init{input:false,supplied:descriptor!=OUT_INIT,sized:descriptor==OUT_SIZE},
        (Class::DeflaterInput,"read","()I") => Self::ReadOne,
        (Class::DeflaterInput,"read",READ) => Self::Read,
        (Class::DeflaterInput,"skip","(J)J") => Self::Skip,
        (Class::DeflaterInput,"available","()I") => Self::Available,
        (Class::DeflaterInput,"mark","(I)V") => Self::Mark,
        (Class::DeflaterInput,"markSupported","()Z") => Self::SupportsMark,
        (Class::DeflaterInput,"reset","()V") => Self::Reset,
        (Class::InflaterOutput,"write","(I)V") => Self::WriteOne,
        (Class::InflaterOutput,"write",WRITE) => Self::Write,
        (Class::InflaterOutput,"flush","()V") => Self::Flush,
        (Class::InflaterOutput,"finish","()V") => Self::Finish,
        (Class::DeflaterInput | Class::InflaterOutput,"close","()V") => Self::Close(class==Class::DeflaterInput),
    }
    pub(super) fn throws_io(self) -> bool {
        !matches!(self, Self::Init { .. } | Self::Mark | Self::SupportsMark)
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let bytes = linker.classes.load("[B")?;
        match self {
            Self::Init {
                input,
                supplied,
                sized,
            } => {
                let (codec, slot, buf, single, owned) = if input {
                    (
                        DEFLATER,
                        inflating::DEF,
                        inflating::BUFFER,
                        inflating::SINGLE,
                        inflating::OWNED,
                    )
                } else {
                    (INFLATER, output::DEF, output::BUFFER, SINGLE, OWNED)
                };
                check_null(
                    1,
                    if input { "Null input" } else { "Null output" },
                    linker,
                    code,
                );
                if supplied {
                    check_null(
                        2,
                        if input {
                            "Null deflater"
                        } else {
                            "Null inflater"
                        },
                        linker,
                        code,
                    );
                } else {
                    let ty = linker.builtin_instance(codec);
                    let init = MethodRef {
                        class: codec.name().into(),
                        name: "<init>".into(),
                        descriptor: "()V".into(),
                    };
                    let ctor = linker
                        .construct(class, &init, ty, ty)?
                        .expect("ZIP codec constructor");
                    code.extend([W::StructNewDefault(ty), W::LocalTee(2), W::Call(ctor)]);
                    set(class, 0, owned, [W::I32Const(1)], code);
                }
                if sized {
                    code.extend([
                        W::LocalGet(3),
                        W::I32Const(0),
                        W::I32LeS,
                        W::If(BlockType::Empty),
                    ]);
                    raise(
                        Builtin::IllegalArgumentException,
                        "Buffer size < 1",
                        linker,
                        code,
                    );
                    code.push(W::End);
                }
                set(class, 0, 0, [W::LocalGet(1)], code);
                set(class, 0, slot, [W::LocalGet(2)], code);
                set(
                    class,
                    0,
                    buf,
                    [
                        if sized {
                            W::LocalGet(3)
                        } else {
                            W::I32Const(512)
                        },
                        W::ArrayNewDefault(bytes),
                    ],
                    code,
                );
                set(
                    class,
                    0,
                    single,
                    [W::I32Const(1), W::ArrayNewDefault(bytes)],
                    code,
                );
                if !supplied {
                    return Ok(vec![PAYLOAD]);
                }
            }
            Self::ReadOne => return inflating::one(class, bytes, INPUT, linker, code),
            Self::Skip => return inflating::skip(class, bytes, INPUT, linker, code),
            Self::Read => {
                inflating::require_open(class, linker, code);
                range(bytes, true, linker, code);
                return read(class, bytes, linker, code);
            }
            Self::Available => {
                inflating::require_open(class, linker, code);
                field(class, inflating::EOF, 0, code);
                code.push(W::I32Eqz);
            }
            Self::Mark => {}
            Self::SupportsMark => code.push(W::I32Const(0)),
            Self::Reset => raise(
                Builtin::IOException,
                "mark/reset not supported",
                linker,
                code,
            ),
            Self::WriteOne => {
                field(class, SINGLE, 0, code);
                code.extend([
                    cast(bytes),
                    W::I32Const(0),
                    W::LocalGet(1),
                    W::ArraySet(bytes),
                    W::LocalGet(0),
                ]);
                field(class, SINGLE, 0, code);
                code.extend([
                    W::I32Const(0),
                    W::I32Const(1),
                    W::Call(virtual_call(OUTPUT, "write", WRITE, linker)?),
                ]);
            }
            Self::Write | Self::Flush | Self::Finish => {
                field(class, CLOSED, 0, code);
                code.push(W::If(BlockType::Empty));
                raise(Builtin::IOException, "Stream closed", linker, code);
                code.push(W::End);
                if matches!(self, Self::Finish) {
                    code.extend([
                        W::LocalGet(0),
                        W::Call(virtual_call(OUTPUT, "flush", "()V", linker)?),
                    ]);
                    // Empty streams may be finished without starting a member.
                    // Once input was accepted, flush alone cannot prove that
                    // the final block and checksum were received.
                    field(class, STARTED, 0, code);
                    code.push(W::If(BlockType::Empty));
                    set(class, 0, STARTED, [W::I32Const(0)], code);
                    inflater_test(class, "finished", linker, code)?;
                    code.push(W::I32Eqz);
                    code.push(W::If(BlockType::Empty));
                    end_owned(class, false, linker, code)?;
                    raise(
                        Builtin::EOFException,
                        "Unexpected end of ZLIB input stream",
                        linker,
                        code,
                    );
                    code.extend([W::End, W::End]);
                    end_owned(class, false, linker, code)?;
                } else {
                    let flush = matches!(self, Self::Flush);
                    if !flush {
                        field(class, INFLATER_CLOSED, 0, code);
                        code.push(W::If(BlockType::Empty));
                        raise(Builtin::IOException, "Inflater closed", linker, code);
                        code.push(W::End);
                        range(bytes, false, linker, code);
                    }
                    return inflate(class, bytes, flush, linker, code);
                }
            }
            Self::Close(input) => return close(class, input, linker, code),
        }
        Ok(vec![])
    }
}

fn check_null<R: Read + Seek>(
    local: u32,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([W::LocalGet(local), W::RefIsNull, W::If(BlockType::Empty)]);
    raise(Builtin::NullPointerException, message, linker, code);
    code.push(W::End);
}

fn range<R: Read + Seek>(
    bytes: u32,
    input: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    check_null(1, "Null buffer for read", linker, code);
    checksum::range(bytes, Builtin::IndexOutOfBoundsException, linker, code);
    code.extend([W::LocalGet(3), W::I32Eqz, W::If(BlockType::Empty)]);
    if input {
        code.push(W::I32Const(0));
    }
    code.extend([W::Return, W::End]);
}

fn read<R: Read + Seek>(
    class: u32,
    bytes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use inflating::{BUFFER, DEF, EOF};
    const COUNT: u32 = 4;
    const N: u32 = 5;
    let finished = virtual_call(DEFLATER, "finished", "()Z", linker)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(3),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    field(class, DEF, 0, code);
    code.extend([W::Call(finished), W::BrIf(1)]);
    field(class, DEF, 0, code);
    code.extend([
        W::Call(virtual_call(DEFLATER, "needsInput", "()Z", linker)?),
        W::If(BlockType::Empty),
    ]);
    field(class, 0, 0, code);
    field(class, BUFFER, 0, code);
    code.push(W::I32Const(0));
    field(class, BUFFER, 0, code);
    code.extend([
        cast(bytes),
        W::ArrayLen,
        W::Call(virtual_call(Builtin::InputStream, "read", READ, linker)?),
        W::LocalTee(N),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    field(class, DEF, 0, code);
    code.extend([
        W::Call(virtual_call(DEFLATER, "finish", "()V", linker)?),
        W::Else,
        W::LocalGet(N),
        W::If(BlockType::Empty),
    ]);
    field(class, DEF, 0, code);
    field(class, BUFFER, 0, code);
    code.extend([
        W::I32Const(0),
        W::LocalGet(N),
        W::Call(virtual_call(DEFLATER, "setInput", WRITE, linker)?),
        W::End,
        W::End,
        W::End,
    ]);
    field(class, DEF, 0, code);
    code.extend([
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(3),
        W::Call(virtual_call(DEFLATER, "deflate", READ, linker)?),
        W::LocalSet(N),
    ]);
    for local in [COUNT, 2, 3] {
        code.extend([
            W::LocalGet(local),
            W::LocalGet(N),
            if local == 3 { W::I32Sub } else { W::I32Add },
            W::LocalSet(local),
        ]);
    }
    code.extend([
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(COUNT),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    set(class, 0, EOF, [W::I32Const(1)], code);
    code.extend([W::I32Const(-1), W::Return, W::End, W::LocalGet(COUNT)]);
    Ok(vec![ValType::I32; 2])
}

fn inflater_test<R: Read + Seek>(
    class: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, output::DEF, 0, code);
    code.push(W::Call(virtual_call(INFLATER, name, "()Z", linker)?));
    Ok(())
}

fn inflate<R: Read + Seek>(
    class: u32,
    bytes: u32,
    flush: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let count = if flush { 1 } else { 4 };
    let error = count + 1;
    if flush {
        inflater_test(class, "finished", linker, code)?;
        code.extend([W::If(BlockType::Empty), W::Return, W::End]);
    }
    exceptions::open_catch(code);
    code.push(W::Loop(BlockType::Empty));
    if !flush {
        // Drain pending input from a caller-supplied inflater before feeding this write.
        inflater_test(class, "needsInput", linker, code)?;
        code.push(W::If(BlockType::Empty));
        field(class, output::DEF, 0, code);
        code.extend([
            W::LocalGet(1),
            W::LocalGet(2),
            W::LocalGet(3),
            W::Call(virtual_call(INFLATER, "setInput", WRITE, linker)?),
            W::I32Const(0),
            W::LocalSet(3),
            W::End,
        ]);
    }
    code.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    if flush {
        inflater_test(class, "finished", linker, code)?;
        code.push(W::BrIf(1));
        inflater_test(class, "needsInput", linker, code)?;
        code.push(W::BrIf(1));
    }
    field(class, output::DEF, 0, code);
    field(class, output::BUFFER, 0, code);
    code.push(W::I32Const(0));
    field(class, output::BUFFER, 0, code);
    code.extend([
        cast(bytes),
        W::ArrayLen,
        W::Call(virtual_call(INFLATER, "inflate", READ, linker)?),
        W::LocalTee(count),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    field(class, 0, 0, code);
    field(class, output::BUFFER, 0, code);
    code.extend([
        W::I32Const(0),
        W::LocalGet(count),
        W::Call(virtual_call(Builtin::OutputStream, "write", WRITE, linker)?),
        W::Br(0),
        W::End,
        W::End,
    ]);
    if flush {
        field(class, 0, 0, code);
        code.push(W::Call(virtual_call(
            Builtin::OutputStream,
            "flush",
            "()V",
            linker,
        )?));
    } else {
        inflater_test(class, "needsDictionary", linker, code)?;
        code.push(W::If(BlockType::Empty));
        raise(
            Builtin::ZipReader(Class::Error),
            "ZLIB dictionary missing",
            linker,
            code,
        );
        code.push(W::End);
        inflater_test(class, "finished", linker, code)?;
        code.extend([
            W::I32Eqz,
            W::LocalGet(3),
            W::I32Eqz,
            W::I32Eqz,
            W::I32And,
            W::BrIf(0),
        ]);
    }
    code.push(W::End);
    if !flush {
        set(class, 0, STARTED, [W::I32Const(1)], code);
    }
    code.push(W::Return);
    exceptions::close_catch(code);
    inflating::format_error(error, linker, code)?;
    Ok(vec![ValType::I32, PAYLOAD])
}

fn end_owned<R: Read + Seek>(
    class: u32,
    input: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (owner, slot, owned) = if input {
        (DEFLATER, inflating::DEF, inflating::OWNED)
    } else {
        (INFLATER, output::DEF, OWNED)
    };
    field(class, owned, 0, code);
    code.push(W::If(BlockType::Empty));
    field(class, slot, 0, code);
    code.push(W::Call(virtual_call(owner, "end", "()V", linker)?));
    if !input {
        // finish() ends only an owned inflater. The output still needs close().
        set(class, 0, INFLATER_CLOSED, [W::I32Const(1)], code);
    }
    code.push(W::End);
    Ok(())
}

fn close<R: Read + Seek>(
    class: u32,
    input: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let closed = if input { inflating::CLOSED } else { CLOSED };
    field(class, closed, 0, code);
    code.extend([W::If(BlockType::Empty), W::Return, W::End]);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    if input {
        end_owned(class, true, linker, code)?;
        field(class, 0, 0, code);
        code.push(W::Call(virtual_call(
            Builtin::InputStream,
            "close",
            "()V",
            linker,
        )?));
    } else {
        code.extend([
            W::LocalGet(0),
            W::Call(virtual_call(OUTPUT, "finish", "()V", linker)?),
        ]);
    }
    code.push(W::Br(2));
    exceptions::close_catch(code);
    code.extend([W::LocalSet(1), W::End]);
    if input {
        set(class, 0, 0, [W::RefNull(NULL_REF)], code);
    } else {
        field(class, 0, 0, code);
        code.push(W::Call(virtual_call(
            Builtin::OutputStream,
            "close",
            "()V",
            linker,
        )?));
    }
    set(class, 0, closed, [W::I32Const(1)], code);
    code.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Throw(TAG),
        W::End,
    ]);
    Ok(vec![PAYLOAD])
}
