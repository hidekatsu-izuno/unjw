//! InputStreamReader operations that call a decoder supplied by the archive.
use super::*;
use crate::wasm::bytecode::{instant::static_call, nio::Class as Nio};

const DEC: Builtin = Builtin::Nio(Nio::Decoder(charset_decoder::Class::Decoder));
const BYTE: Builtin = Builtin::Nio(Nio::ByteBuffer);
const CHAR: Builtin = Builtin::Nio(Nio::CharBuffer);
const BUF: Builtin = Builtin::Nio(Nio::Buffer);
const RESULT: Builtin = Builtin::Nio(Nio::CoderResult);

pub(super) fn factory<R: Read + Seek>(
    class: u32,
    cs: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let init = linker
        .construct(
            class,
            &MethodRef {
                class: InputStreamReader.name().into(),
                name: "<init>".into(),
                descriptor: "(Ljava/io/InputStream;Ljava/nio/charset/CharsetDecoder;)V".into(),
            },
            class,
            class,
        )?
        .expect("decoder constructor");
    code.extend([W::LocalGet(0), W::LocalGet(1), W::LocalGet(cs)]);
    charset_decoder::replacing_decoder(linker, code)?;
    code.extend([W::Call(init), W::Return, W::End]);
    Ok(())
}

pub(super) fn initialize<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    charset_decoder::begin_custom_reader(2, linker, code);
    store(class, IN, [W::LocalGet(1)], code);
    store(class, DECODER, [W::LocalGet(2)], code);
    charset_decoder::is_auto_reader(2, linker, code);
    code.push(W::If(BlockType::Empty));
    store(
        class,
        NAME,
        [W::Call(crate::wasm::bytecode::concat::word(
            "JISAutoDetect",
            linker,
        ))],
        code,
    );
    code.push(W::Else);
    store(
        class,
        NAME,
        [
            W::LocalGet(2),
            W::Call(virtual_call(
                DEC,
                "charset",
                "()Ljava/nio/charset/Charset;",
                linker,
            )?),
            W::Call(virtual_call(
                Builtin::Document(Charset),
                "name",
                "()Ljava/lang/String;",
                linker,
            )?),
        ],
        code,
    );
    code.push(W::End);
    // A null host state selects the guest path. Keep the same byte buffer
    // across calls, initially flipped to an empty window.
    store(
        class,
        BUFFER,
        [
            W::I32Const(abi::BUFFER_SIZE),
            W::Call(static_call(
                class,
                BYTE,
                "allocate",
                "(I)Ljava/nio/ByteBuffer;",
                linker,
            )?),
            W::Call(virtual_call(BUF, "flip", "()Ljava/nio/Buffer;", linker)?),
        ],
        code,
    );
    store(class, LEFTOVER, [W::I32Const(-1)], code);
    code.extend([W::Return, W::End]);
    Ok(())
}

pub(super) fn buffered<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, STATE, 0, code);
    code.extend([W::RefIsNull, W::If(BlockType::Result(ValType::I32))]);
    field(class, BUFFER, 0, code);
    code.extend([
        W::Call(virtual_call(BUF, "hasRemaining", "()Z", linker)?),
        W::Else,
    ]);
    handle(class, code);
    code.extend([W::Call(linker.import(Import::InputReaderBuffered)), W::End]);
    Ok(())
}

pub(super) fn read<R: Read + Seek>(
    class: u32,
    read_bytes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    // Persist the phase across reads when decode or flush fills the destination.
    const FINAL: i32 = 1;
    const FLUSH: i32 = 2;
    const DONE: i32 = 3;
    field(class, DECODER_PHASE, 0, code);
    code.push(W::LocalSet(PHASE));
    let pos = virtual_call(BUF, "position", "()I", linker)?;
    let remaining = virtual_call(BUF, "hasRemaining", "()Z", linker)?;
    let flip = virtual_call(BUF, "flip", "()Ljava/nio/Buffer;", linker)?;
    field(class, BUFFER, 0, code);
    code.extend([
        W::LocalSet(INPUT),
        W::LocalGet(DEST),
        W::LocalGet(START),
        W::LocalGet(WANTED),
        W::Call(static_call(
            class,
            CHAR,
            "wrap",
            "([CII)Ljava/nio/CharBuffer;",
            linker,
        )?),
        W::LocalSet(OUTPUT),
        W::LocalGet(START),
        W::If(BlockType::Empty),
        W::LocalGet(OUTPUT),
        W::Call(virtual_call(
            CHAR,
            "slice",
            "()Ljava/nio/CharBuffer;",
            linker,
        )?),
        W::LocalSet(OUTPUT),
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(PHASE),
        W::I32Const(DONE),
        W::I32Eq,
        W::BrIf(1),
        W::LocalGet(PHASE),
        W::I32Const(FLUSH),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(CONFIG),
        W::LocalGet(OUTPUT),
        W::Call(virtual_call(
            DEC,
            "flush",
            "(Ljava/nio/CharBuffer;)Ljava/nio/charset/CoderResult;",
            linker,
        )?),
        W::Else,
        W::LocalGet(CONFIG),
        W::LocalGet(INPUT),
        W::LocalGet(OUTPUT),
        W::LocalGet(PHASE),
        W::Call(virtual_call(
            DEC,
            "decode",
            "(Ljava/nio/ByteBuffer;Ljava/nio/CharBuffer;Z)Ljava/nio/charset/CoderResult;",
            linker,
        )?),
        W::End,
        W::LocalTee(OUTCOME),
        W::Call(virtual_call(RESULT, "isUnderflow", "()Z", linker)?),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(OUTCOME),
        W::Call(virtual_call(RESULT, "isOverflow", "()Z", linker)?),
        W::BrIf(2),
        W::LocalGet(OUTCOME),
        W::Call(virtual_call(RESULT, "throwException", "()V", linker)?),
        W::Unreachable,
        W::End,
        W::LocalGet(PHASE),
        W::If(BlockType::Empty),
        W::LocalGet(PHASE),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(PHASE),
        W::Br(1),
        W::End,
        W::LocalGet(OUTPUT),
        W::Call(remaining),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(OUTPUT),
        W::Call(pos),
        W::If(BlockType::Empty),
    ]);
    available(class, ERROR, linker, code)?;
    code.extend([W::I32Eqz, W::BrIf(2), W::End]);

    // Compact the incomplete prefix. Flip even after a failed read so a
    // retry cannot decode unused capacity as zero-filled input.
    code.extend([
        W::LocalGet(INPUT),
        W::Call(virtual_call(
            BYTE,
            "compact",
            "()Ljava/nio/ByteBuffer;",
            linker,
        )?),
        W::Call(pos),
        W::LocalSet(PENDING),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    field(class, IN, 0, code);
    code.extend([
        W::LocalGet(INPUT),
        W::Call(virtual_call(BYTE, "array", "()[B", linker)?),
        W::LocalGet(PENDING),
        W::LocalGet(INPUT),
        W::Call(virtual_call(BUF, "capacity", "()I", linker)?),
        W::LocalGet(PENDING),
        W::I32Sub,
        W::Call(read_bytes),
        W::LocalSet(BYTES),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(ERROR),
        W::LocalGet(INPUT),
        W::Call(flip),
        W::Drop,
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(BYTES),
        W::I32Const(0),
        W::I32GtS,
        W::If(BlockType::Empty),
        W::LocalGet(INPUT),
        W::LocalGet(PENDING),
        W::LocalGet(BYTES),
        W::I32Add,
        W::Call(virtual_call(
            BUF,
            "position",
            "(I)Ljava/nio/Buffer;",
            linker,
        )?),
        W::Drop,
        W::End,
        W::LocalGet(INPUT),
        W::Call(flip),
        W::Drop,
        W::LocalGet(BYTES),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw_message(
        Builtin::IOException,
        "Underlying input stream returned zero bytes",
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(BYTES),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::I32Const(FINAL),
        W::LocalSet(PHASE),
        W::End,
        W::Br(0),
        W::End,
        W::End,
    ]);
    store(class, DECODER_PHASE, [W::LocalGet(PHASE)], code);
    code.extend([
        W::LocalGet(OUTPUT),
        W::Call(pos),
        W::LocalSet(WRITTEN),
    ]);
    Ok(())
}
