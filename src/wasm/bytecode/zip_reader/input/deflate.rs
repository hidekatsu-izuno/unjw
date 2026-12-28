use super::*;

const USED: u32 = 10;
const WRITTEN: u32 = 11;
const DONE: u32 = 12;
const CRC: u32 = 13;
const STATUS: u32 = 14;
const LENGTH: u32 = 15;
const LEFT: u32 = 16;
const EXPECTED_CRC: u32 = 17;
const EXPECTED_SIZE: u32 = 18;
const EXPECTED_COMPRESSED: u32 = 19;
const WIDE: u32 = 20;
const DESCRIPTOR_SIZE: u32 = 21;
const DESCRIPTOR_USED: u32 = 22;
const HANDLE: u32 = 23;

pub(super) fn close<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    field(class, INFLATER, 0, code);
    code.extend([W::I64Eqz, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, INFLATER, 0, code);
    code.push(W::Call(linker.import(Import::ZipInflateClose)));
    set(class, 0, INFLATER, [W::I64Const(0)], code);
    code.push(W::End);
}

pub(super) fn read<R: Read + Seek>(
    class: u32,
    entry: u32,
    bytes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.push(W::Block(BlockType::Empty));
    field(class, FINISHED, 0, code);
    code.push(W::BrIf(0));

    field(class, INFLATER, 0, code);
    code.extend([W::I64Eqz, W::If(BlockType::Empty)]);
    code.extend([
        W::Call(linker.import(Import::ZipInflateOpen)),
        W::LocalTee(HANDLE),
        W::I64Const(0),
        W::I64LtS,
    ]);
    reject(Builtin::OutOfMemoryError, "", linker, code);
    set(class, 0, INFLATER, [W::LocalGet(HANDLE)], code);
    code.push(W::End);

    // Let zlib drain pending output even when the last input chunk is exhausted.
    // The unread tail may start with a data descriptor or the next local header.
    code.push(W::Loop(BlockType::Empty));
    field(class, INFLATER, 0, code);
    field(class, BUFFER, 0, code);
    code.push(cast(bytes));
    field(class, POSITION, 0, code);
    field(class, BUFFER_LEN, 0, code);
    field(class, POSITION, 0, code);
    code.extend([
        W::I32Sub,
        W::LocalGet(1),
        cast(bytes),
        W::LocalGet(2),
        W::LocalGet(3),
    ]);
    field(class, CHECKSUM, 0, code);
    code.push(W::Call(linker.import(Import::ZipInflateStep)));
    code.extend([STATUS, CRC, DONE, WRITTEN, USED].map(W::LocalSet));
    code.extend([W::LocalGet(STATUS), W::I32Const(-4), W::I32Eq]);
    reject(Builtin::OutOfMemoryError, "", linker, code);
    code.push(W::LocalGet(STATUS));
    reject(ZIP_ERROR, "invalid compressed data", linker, code);

    field(class, POSITION, 0, code);
    code.extend([W::LocalGet(USED), W::I32Add, W::LocalSet(LEFT)]);
    set(class, 0, POSITION, [W::LocalGet(LEFT)], code);
    set(class, 0, CHECKSUM, [W::LocalGet(CRC)], code);
    for (total, delta) in [(COMPRESSED, USED), (INFLATED, WRITTEN)] {
        let mut sum = get_field(class, total, 0);
        sum.extend([W::LocalGet(delta), W::I64ExtendI32U, W::I64Add]);
        set(class, 0, total, sum, code);
    }
    code.extend([W::LocalGet(DONE), W::If(BlockType::Empty)]);
    close(class, linker, code);
    set(class, 0, FINISHED, [W::I32Const(1)], code);
    code.push(W::End);
    code.extend([
        W::LocalGet(WRITTEN),
        W::If(BlockType::Empty),
        W::LocalGet(WRITTEN),
        W::Return,
        W::End,
        W::LocalGet(DONE),
        W::BrIf(1),
    ]);

    field(class, BUFFER_LEN, 0, code);
    code.extend([W::LocalGet(LEFT), W::I32Eq, W::If(BlockType::Empty)]);
    let source_read = virtual_call(SOURCE, "read", RANGE, linker)?;
    // The previous entry may already have read the complete next entry.
    // A larger request would make PushbackInputStream wait on the source
    // after copying the buffered bytes, even on a live request/reply pipe.
    let pushback = linker.classes.load_builtin(Builtin::PushbackInputStream);
    code.push(W::I32Const(BUFFER_SIZE));
    field(class, IN, 0, code);
    code.extend([
        cast(pushback),
        W::StructGet {
            struct_type_index: pushback,
            field_index: crate::wasm::bytecode::resource::data_input::pushback::POSITION,
        },
        W::I32Sub,
        W::LocalSet(LENGTH),
    ]);
    field(class, IN, 0, code);
    field(class, BUFFER, 0, code);
    code.extend([
        W::I32Const(0),
        W::LocalGet(LENGTH),
        W::I32Const(BUFFER_SIZE),
        W::LocalGet(LENGTH),
        W::Select,
        W::Call(source_read),
        W::LocalTee(LENGTH),
        W::I32Const(0),
        W::I32LtS,
    ]);
    reject(
        Builtin::EOFException,
        "Unexpected end of ZLIB input stream",
        linker,
        code,
    );
    set(class, 0, BUFFER_LEN, [W::LocalGet(LENGTH)], code);
    set(class, 0, POSITION, [W::I32Const(0)], code);
    code.push(W::Else);
    code.extend([W::LocalGet(USED), W::I32Eqz]);
    reject(ZIP_ERROR, "invalid compressed data", linker, code);
    code.extend([W::End, W::Br(0), W::End, W::End]);

    finish(class, entry, bytes, linker, code)?;
    Ok(vec![
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I64,
        ValType::I64,
        ValType::I64,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I64,
    ])
}

fn finish<R: Read + Seek>(
    class: u32,
    entry: u32,
    bytes: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let unread = virtual_call(Builtin::PushbackInputStream, "unread", "([BII)V", linker)?;
    field(class, BUFFER_LEN, 0, code);
    field(class, POSITION, 0, code);
    code.extend([W::I32Sub, W::LocalTee(LEFT), W::If(BlockType::Empty)]);
    field(class, IN, 0, code);
    field(class, BUFFER, 0, code);
    field(class, POSITION, 0, code);
    code.extend([W::LocalGet(LEFT), W::Call(unread), W::End]);
    field(class, FLAGS, 0, code);
    code.extend([
        W::I32Const(DATA_DESCRIPTOR),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    read_descriptor(class, entry, bytes, unread, linker, code)?;
    code.push(W::End);

    for (expected, actual, message) in [
        (entry::SIZE, INFLATED, "invalid entry size (expected "),
        (
            entry::COMPRESSED,
            COMPRESSED,
            "invalid entry compressed size (expected ",
        ),
        (entry::CRC, CHECKSUM, "invalid entry CRC (expected 0x"),
    ] {
        let mut value = get_field(class, actual, 0);
        let crc = actual == CHECKSUM;
        if crc {
            value.push(W::I64ExtendI32U);
        }
        check_value(
            READ_BUILDER,
            message,
            get_field(entry, expected, READ_ACTIVE),
            value,
            crc,
            linker,
            code,
        )?;
    }
    set(class, 0, CURRENT, [W::RefNull(NULL_REF)], code);
    set(class, 0, END_OF_ENTRY, [W::I32Const(1)], code);
    code.extend([W::I32Const(-1), W::Return]);
    Ok(())
}

fn read_descriptor<R: Read + Seek>(
    class: u32,
    entry: u32,
    bytes: u32,
    unread: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    for total in [INFLATED, COMPRESSED] {
        field(class, total, 0, code);
        code.extend([W::I64Const(ZIP64_MARKER), W::I64GtU]);
    }
    code.push(W::I32Or);
    field(class, ZIP64_DESCRIPTOR, 0, code);
    code.extend([
        W::I32Or,
        W::LocalSet(WIDE),
        W::I32Const(24),
        W::I32Const(16),
        W::LocalGet(WIDE),
        W::Select,
        W::LocalSet(DESCRIPTOR_SIZE),
    ]);

    let read = virtual_call(Builtin::DataInputStream, "readFully", READ_FULLY, linker)?;
    field(class, DATA, 0, code);
    field(class, SCRATCH, 0, code);
    code.extend([W::I32Const(0), W::LocalGet(DESCRIPTOR_SIZE), W::Call(read)]);
    field(class, SCRATCH, 0, code);
    code.extend([
        cast(bytes),
        W::LocalGet(WIDE),
        W::Call(linker.import(Import::ZipDataDescriptor)),
    ]);
    code.extend(
        [
            DESCRIPTOR_USED,
            EXPECTED_COMPRESSED,
            EXPECTED_SIZE,
            EXPECTED_CRC,
        ]
        .map(W::LocalSet),
    );
    for (field, local) in [
        (entry::CRC, EXPECTED_CRC),
        (entry::SIZE, EXPECTED_SIZE),
        (entry::COMPRESSED, EXPECTED_COMPRESSED),
    ] {
        set(entry, READ_ACTIVE, field, [W::LocalGet(local)], code);
    }
    code.extend([
        W::LocalGet(DESCRIPTOR_SIZE),
        W::LocalGet(DESCRIPTOR_USED),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    field(class, IN, 0, code);
    field(class, SCRATCH, 0, code);
    code.push(W::LocalGet(DESCRIPTOR_USED));
    if linker.classes.target_release() == 8 {
        // Java 8 starts one byte before the end of an unsigned descriptor.
        code.extend([W::I32Const(1), W::I32Sub]);
    }
    code.extend([W::I32Const(4), W::Call(unread), W::End]);
    Ok(())
}
