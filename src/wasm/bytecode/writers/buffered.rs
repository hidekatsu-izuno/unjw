use super::*;

const BUFFER: u32 = OUT + 1;
const COUNT: u32 = OUT + 2;
const CAPACITY: i32 = 8192;

pub(super) fn init<R: Read + Seek>(
    class: u32,
    sized: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    documents::nonnull(1, linker, code);
    init_lock(class, 1, code);
    if sized {
        code.extend([
            W::LocalGet(2),
            W::I32Const(0),
            W::I32LeS,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalArgumentException),
            W::Call(concat::word("Buffer size <= 0", linker)),
            code,
        );
        code.push(W::End);
    }
    code.extend([W::LocalGet(0), cast(class), W::LocalGet(1), set(class, OUT)]);
    code.extend([
        W::LocalGet(0),
        cast(class),
        if sized {
            W::LocalGet(2)
        } else {
            W::I32Const(CAPACITY)
        },
        W::ArrayNewDefault(chars),
        set(class, BUFFER),
    ]);
    Ok(Vec::new())
}

pub(super) fn wrap<R: Read + Seek>(
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let class = linker.builtin_instance(Builtin::Writer(BufferedWriter));
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::LocalTee(scratch),
        W::RefNull(NULL_REF),
        W::LocalGet(scratch),
        W::I32Const(CAPACITY),
        W::ArrayNewDefault(chars),
        W::I32Const(0),
        W::StructNew(class),
    ]);
    Ok(())
}

/// A single-character write drains only a previously full buffer. Unlike
/// bulk writes it may leave the buffer full until the next call.
pub(super) fn unit<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = linker.classes.load("[C")?;
    let write = writer(class, "write", CHAR_RANGE, linker)?;
    open(class, linker, code);
    code.extend(get(class, COUNT, 0));
    code.extend(get(class, BUFFER, 0));
    code.extend([cast(chars), W::ArrayLen, W::I32GeU, W::If(BlockType::Empty)]);
    flush(class, write, code);
    code.push(W::End);
    code.extend(get(class, BUFFER, 0));
    code.push(cast(chars));
    code.extend(get(class, COUNT, 0));
    code.extend([
        W::LocalTee(2),
        W::LocalGet(1),
        W::ArraySet(chars),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(2),
        W::I32Const(1),
        W::I32Add,
        set(class, COUNT),
    ]);
    Ok(vec![ValType::I32])
}

pub(super) fn write<R: Read + Seek>(
    class: u32,
    text: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (capacity, count, amount) = (4, 5, 6);
    let chars = linker.classes.load("[C")?;
    let write = writer(class, "write", CHAR_RANGE, linker)?;
    open(class, linker, code);
    code.extend(get(class, BUFFER, 0));
    code.extend([cast(chars), W::ArrayLen, W::LocalSet(capacity)]);
    if text {
        // OpenJDK compares offset to offset + length using signed int
        // arithmetic. Empty and reversed ranges never dereference the string.
        code.extend([
            W::LocalGet(2),
            W::LocalGet(3),
            W::I32Add,
            W::LocalGet(2),
            W::I32LeS,
            W::If(BlockType::Empty),
            W::Return,
            W::End,
        ]);
        check_nonnull(
            1,
            r#"Cannot invoke "String.getChars(int, int, char[], int)""#,
            "s",
            linker,
            code,
        );
    } else {
        check_nonnull(1, "Cannot read the array length", "cbuf", linker, code);
        if linker.classes.target_release() >= 21 {
            let check = crate::wasm::bytecode::instant::static_call(
                class,
                Builtin::Objects,
                "checkFromIndexSize",
                "(III)I",
                linker,
            )?;
            code.extend([
                W::LocalGet(2),
                W::LocalGet(3),
                W::LocalGet(1),
                cast(chars),
                W::ArrayLen,
                W::Call(check),
                W::Drop,
            ]);
        } else {
            check_range(1, 2, 3, chars, linker, code);
        }
        code.extend([
            W::LocalGet(capacity),
            W::LocalGet(3),
            W::I32LeU,
            W::If(BlockType::Empty),
        ]);
        flush(class, write, code);
        code.extend(get(class, OUT, 0));
        code.extend([
            W::LocalGet(1),
            W::LocalGet(2),
            W::LocalGet(3),
            W::Call(write),
            W::Return,
            W::End,
        ]);
    }

    code.extend([
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(3),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    code.extend(get(class, COUNT, 0));
    code.extend([
        W::LocalSet(count),
        W::LocalGet(capacity),
        W::LocalGet(count),
        W::I32Sub,
        W::LocalTee(amount),
        W::LocalGet(3),
        W::LocalGet(amount),
        W::LocalGet(3),
        W::I32LtU,
        W::Select,
        W::LocalSet(amount),
    ]);
    if text {
        // Validate each chunk separately: a later invalid endpoint must not
        // undo characters already delivered to the underlying writer.
        code.extend([
            W::LocalGet(1),
            W::LocalGet(2),
            W::LocalGet(2),
            W::LocalGet(amount),
            W::I32Add,
        ]);
        code.extend(get(class, BUFFER, 0));
        code.extend([
            W::LocalGet(count),
            W::Call(call(
                class,
                Builtin::String,
                "getChars",
                "(II[CI)V",
                linker,
            )?),
        ]);
    } else {
        code.extend(get(class, BUFFER, 0));
        code.extend([
            cast(chars),
            W::LocalGet(count),
            W::LocalGet(1),
            cast(chars),
            W::LocalGet(2),
            W::LocalGet(amount),
            W::ArrayCopy {
                array_type_index_dst: chars,
                array_type_index_src: chars,
            },
        ]);
    }
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(count),
        W::LocalGet(amount),
        W::I32Add,
        W::LocalTee(count),
        set(class, COUNT),
        W::LocalGet(count),
        W::LocalGet(capacity),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    flush(class, write, code);
    code.extend([
        W::End,
        W::LocalGet(2),
        W::LocalGet(amount),
        W::I32Add,
        W::LocalSet(2),
        W::LocalGet(3),
        W::LocalGet(amount),
        W::I32Sub,
        W::LocalSet(3),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(vec![ValType::I32; 3])
}

fn flush(class: u32, target: u32, code: &mut Vec<W<'static>>) {
    code.extend(get(class, COUNT, 0));
    code.push(W::If(BlockType::Empty));
    code.extend(get(class, OUT, 0));
    code.extend(get(class, BUFFER, 0));
    code.push(W::I32Const(0));
    code.extend(get(class, COUNT, 0));
    code.extend([
        W::Call(target),
        W::LocalGet(0),
        cast(class),
        W::I32Const(0),
        set(class, COUNT),
        W::End,
    ]);
}

pub(super) fn change<R: Read + Seek>(
    class: u32,
    change: Change,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let write = writer(class, "write", CHAR_RANGE, linker)?;
    if matches!(change, Change::Close) {
        let mut drain = Vec::new();
        flush(class, write, &mut drain);
        let release = [
            W::LocalGet(0),
            cast(class),
            W::RefNull(NULL_REF),
            set(class, BUFFER),
        ];
        return close_target(
            class,
            Builtin::Writer(Writer),
            drain,
            Vec::new(),
            release,
            linker,
            code,
        );
    }
    open(class, linker, code);
    // A coding failure may follow a partially encoded prefix. Retrying the
    // same buffer on close would duplicate that prefix and repeat the error.
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    flush(class, write, code);
    code.push(W::Br(2));
    exceptions::close_catch(code);
    let coding = linker.exception(Builtin::IoException(exceptions::io::Class::CharacterCoding));
    code.extend([
        W::LocalTee(1),
        W::RefTestNonNull(HeapType::Concrete(coding)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        cast(class),
        W::I32Const(0),
        set(class, COUNT),
        W::End,
        W::LocalGet(1),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    code.extend(get(class, OUT, 0));
    code.push(W::Call(writer(class, "flush", "()V", linker)?));
    Ok(vec![PAYLOAD])
}
