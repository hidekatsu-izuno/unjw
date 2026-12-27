//! Direct files have their own cursor. Cache streams fill on demand and only
//! publish the newly flushed prefix to their caller-owned output stream.
use super::*;
fn raf() -> Builtin {
    contract("java/io/RandomAccessFile")
}
fn file() -> Builtin {
    contract("java/io/File")
}
pub(super) fn init<R: Read + Seek>(
    k: Class,
    d: &str,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let tmp = 1 + d.matches(';').count() as u32;
    let bytes = l.classes.load("[B")?;
    c.extend([W::LocalGet(0), cast(class)]);
    order(l, c);
    c.push(store(class, ORDER));
    for (slot, len) in [(SCRATCH, 8), (CACHE, 8192)] {
        if slot == CACHE && !k.memory() {
            continue;
        }
        c.extend([
            W::LocalGet(0),
            cast(class),
            W::I32Const(len),
            l.new_array(bytes),
            store(class, slot),
        ])
    }
    let (t, init) = collections::constructor(class, LIST, "()V", l)?;
    c.extend([W::StructNewDefault(t), W::LocalTee(tmp), W::Call(init)]);
    set(class, MARKS, W::LocalGet(tmp), c);
    if d != "()V" {
        c.extend([W::LocalGet(1), W::RefIsNull]);
        reject(BAD, l, c);
        if k.memory() || k.cached_file() {
            set(class, STREAM, W::LocalGet(1), c)
        }
        if !k.memory() {
            if d.contains("RandomAccessFile") {
                set(class, FILE, W::LocalGet(1), c)
            } else {
                if k.cached_file() {
                    c.extend([
                        W::LocalGet(2),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::LocalGet(2),
                        call(file(), "isDirectory", "()Z", l)?,
                        W::I32Eqz,
                    ]);
                    reject(BAD, l, c);
                    c.push(W::End);
                    c.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::Call(concat::word("imageio", l)),
                        W::Call(concat::word(".tmp", l)),
                        W::LocalGet(2),
                        W::Call(static_call(
                            class,
                            file(),
                            "createTempFile",
                            "(Ljava/lang/String;Ljava/lang/String;Ljava/io/File;)Ljava/io/File;",
                            l,
                        )?),
                        store(class, TEMP),
                    ])
                }
                let (t, init) = collections::constructor(
                    class,
                    raf(),
                    "(Ljava/io/File;Ljava/lang/String;)V",
                    l,
                )?;
                c.extend([W::StructNewDefault(t), W::LocalTee(tmp)]);
                if k.cached_file() {
                    field(class, TEMP, 0, c)
                } else {
                    c.push(W::LocalGet(1))
                }
                c.extend([
                    W::Call(concat::word(
                        if k.output() || k.cached_file() {
                            "rw"
                        } else {
                            "r"
                        },
                        l,
                    )),
                    W::Call(init),
                ]);
                set(class, FILE, W::LocalGet(tmp), c);
            }
        }
    }
    Ok(vec![PAYLOAD])
}
fn seek_file<R: Read + Seek>(
    class: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, FILE, 0, c);
    field(class, slot, 0, c);
    c.push(call(raf(), "seek", "(J)V", l)?);
    Ok(())
}
fn increment(class: u32, slot: u32, c: &mut Vec<W<'static>>) {
    c.extend([W::LocalGet(0), cast(class)]);
    field(class, slot, 0, c);
    c.extend([W::I64Const(1), W::I64Add, store(class, slot)])
}
fn flush_bits<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, BIT, 0, c);
    c.extend([
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(
            l.virtual_call(
                class,
                &crate::java::classfile::MethodRef {
                    class: OUTPUT.name().into(),
                    name: "flushBits".into(),
                    descriptor: "()V".into(),
                },
                false,
            )?
            .0,
        ),
        W::End,
    ]);
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Method(k, n, d, _) = m;
    let bytes = l.classes.load("[B")?;
    if n == "finalize" {
        return Ok(vec![]);
    }
    if n == "length" {
        if k.memory() || k.cached_file() {
            field(class, SIZE, 0, c)
        } else if k == ImageInputStreamImpl {
            c.push(W::I64Const(-1))
        } else {
            field(class, CLOSED, 0, c);
            c.extend([W::If(BlockType::Empty), W::I64Const(-1), W::Return, W::End]);
            field(class, FILE, 0, c);
            c.push(call(raf(), "length", "()J", l)?)
        }
        return Ok(vec![]);
    }
    check(class, l, c);
    match n {
        "seek" => {
            c.push(W::LocalGet(1));
            field(class, FLUSHED, 0, c);
            c.push(W::I64LtS);
            reject(BOUNDS, l, c);
            set(class, POS, W::LocalGet(1), c);
            set(class, BIT, W::I32Const(0), c);
            if k != ImageInputStreamImpl {
                seek_file(class, POS, l, c)?
            }
        }
        "skipBytes" => {
            // Local 2 holds the request, local 3 the actual distance.
            set(class, BIT, W::I32Const(0), c);
            c.push(W::LocalGet(1));
            if d == "(I)I" {
                c.push(W::I64ExtendI32S)
            }
            c.extend([
                W::LocalTee(2),
                W::I64Const(0),
                W::I64GtS,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                call(INPUT, "length", "()J", l)?,
                W::LocalTee(3),
                W::I64Const(0),
                W::I64LtS,
                W::If(BlockType::Empty),
                // Lazy caches have unknown length. Read through the virtual
                // stream so skipped bytes remain available after a seek.
                W::I64Const(0),
                W::LocalSet(3),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(0),
                call(INPUT, "read", "()I", l)?,
                W::I32Const(0),
                W::I32LtS,
                W::BrIf(1),
                W::LocalGet(3),
                W::I64Const(1),
                W::I64Add,
                W::LocalTee(3),
                W::LocalGet(2),
                W::I64LtS,
                W::BrIf(0),
                W::End,
                W::End,
                W::Else,
                // Clamp before addition to avoid overflow at Long.MAX_VALUE.
                W::LocalGet(3),
            ]);
            field(class, POS, 0, c);
            c.extend([
                W::I64Sub,
                W::LocalTee(3),
                W::I64Const(0),
                W::I64GtS,
                W::If(BlockType::Empty),
                W::LocalGet(2),
                W::LocalGet(3),
                W::LocalGet(2),
                W::LocalGet(3),
                W::I64LtS,
                W::Select,
                W::LocalSet(3),
                W::LocalGet(0),
            ]);
            field(class, POS, 0, c);
            c.extend([
                W::LocalGet(3),
                W::I64Add,
                call(INPUT, "seek", "(J)V", l)?,
                W::Else,
                W::I64Const(0),
                W::LocalSet(3),
                W::End,
                W::End,
                W::End,
                W::LocalGet(3),
            ]);
            if d == "(I)I" {
                c.push(W::I32WrapI64)
            }
            return Ok(vec![LONG, LONG]);
        }
        "flush" => {
            c.push(W::LocalGet(0));
            field(class, POS, 0, c);
            c.push(call(INPUT, "flushBefore", "(J)V", l)?)
        }
        "flushBefore" => {
            c.push(W::LocalGet(1));
            field(class, FLUSHED, 0, c);
            c.push(W::I64LtS);
            reject(BOUNDS, l, c);
            c.push(W::LocalGet(1));
            field(class, POS, 0, c);
            c.push(W::I64GtS);
            reject(BOUNDS, l, c);
            if k.output() && (k.memory() || k.cached_file()) {
                if k.cached_file() {
                    seek_file(class, FLUSHED, l, c)?
                }
                c.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
                field(class, FLUSHED, 0, c);
                c.extend([W::LocalGet(1), W::I64GeS, W::BrIf(1)]);
                field(class, FLUSHED, 0, c);
                field(class, SIZE, 0, c);
                c.extend([W::I64GeS, W::BrIf(1)]);
                field(class, STREAM, 0, c);
                if k.memory() {
                    field(class, CACHE, 0, c);
                    c.push(cast(bytes));
                    field(class, FLUSHED, 0, c);
                    c.extend([W::I32WrapI64, W::ArrayGetU(bytes)])
                } else {
                    field(class, FILE, 0, c);
                    c.push(call(raf(), "read", "()I", l)?)
                }
                c.push(call(Builtin::OutputStream, "write", "(I)V", l)?);
                increment(class, FLUSHED, c);
                c.extend([W::Br(0), W::End, W::End]);
                field(class, STREAM, 0, c);
                c.push(call(Builtin::OutputStream, "flush", "()V", l)?)
            }
            set(class, FLUSHED, W::LocalGet(1), c)
        }
        "close" => {
            if k.output() && (k.memory() || k.cached_file()) {
                c.push(W::LocalGet(0));
                field(class, SIZE, 0, c);
                c.push(call(INPUT, "seek", "(J)V", l)?);
                c.push(W::LocalGet(0));
                field(class, SIZE, 0, c);
                c.push(call(INPUT, "flushBefore", "(J)V", l)?)
            }
            if !k.memory() && k != ImageInputStreamImpl {
                field(class, FILE, 0, c);
                c.push(call(raf(), "close", "()V", l)?)
            }
            if k.cached_file() {
                field(class, TEMP, 0, c);
                c.extend([call(file(), "delete", "()Z", l)?, W::Drop])
            }
            set(class, CLOSED, W::I32Const(1), c);
            for slot in [STREAM, CACHE, FILE, TEMP, MARKS, SCRATCH] {
                set(class, slot, NIL, c)
            }
        }
        "read" | "write" if d.starts_with("([B") => {
            let read = n == "read";
            if d.starts_with("([B)") {
                nonnull(1, l, c);
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::LocalGet(1),
                    cast(bytes),
                    W::ArrayLen,
                    if read {
                        call(INPUT, "read", "([BII)I", l)?
                    } else {
                        call(OUTPUT, "write", "([BII)V", l)?
                    },
                ]);
                return Ok(vec![]);
            }
            // Direct file streams have no cache to synchronize. Flush
            // pending bits even before an empty or invalid range write.
            if matches!(k, FileImageInputStream | FileImageOutputStream) {
                if read {
                    set(class, BIT, W::I32Const(0), c);
                } else {
                    flush_bits(class, l, c)?;
                }
                field(class, FILE, 0, c);
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(3),
                    call(raf(), n, d, l)?,
                ]);
                if read {
                    c.extend([
                        W::LocalTee(4),
                        W::I32Const(0),
                        W::I32LtS,
                        W::If(BlockType::Empty),
                        W::LocalGet(4),
                        W::Return,
                        W::End,
                    ]);
                }
                c.extend([W::LocalGet(0), cast(class)]);
                field(class, POS, 0, c);
                c.extend([
                    W::LocalGet(if read { 4 } else { 3 }),
                    W::I64ExtendI32U,
                    W::I64Add,
                    store(class, POS),
                ]);
                if read {
                    c.push(W::LocalGet(4));
                    return Ok(vec![INT]);
                }
                return Ok(vec![]);
            }
            scalar::bounds(bytes, l, c);
            scalar::start(4, 3, c);
            if read {
                c.extend([
                    W::LocalGet(0),
                    call(INPUT, "read", "()I", l)?,
                    W::LocalTee(5),
                    W::I32Const(0),
                    W::I32LtS,
                    W::If(BlockType::Empty),
                    W::LocalGet(4),
                    W::I32Const(-1),
                    W::LocalGet(4),
                    W::Select,
                    W::Return,
                    W::End,
                ])
            } else {
                c.push(W::LocalGet(0))
            }
            c.extend([
                W::LocalGet(1),
                cast(bytes),
                W::LocalGet(2),
                W::LocalGet(4),
                W::I32Add,
            ]);
            if read {
                c.extend([W::LocalGet(5), W::ArraySet(bytes)])
            } else {
                c.extend([W::ArrayGetU(bytes), call(OUTPUT, "write", "(I)V", l)?])
            }
            scalar::end(4, c);
            if read {
                c.push(W::LocalGet(4))
            }
            return Ok(vec![INT, INT]);
        }
        "read" => {
            set(class, BIT, W::I32Const(0), c);
            if !k.output() && (k.memory() || k.cached_file()) {
                if k.cached_file() {
                    seek_file(class, SIZE, l, c)?
                }
                c.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
                field(class, POS, 0, c);
                field(class, SIZE, 0, c);
                c.extend([W::I64LtS, W::BrIf(1)]);
                field(class, STREAM, 0, c);
                c.extend([
                    call(Builtin::InputStream, "read", "()I", l)?,
                    W::LocalTee(1),
                    W::I32Const(0),
                    W::I32LtS,
                    W::If(BlockType::Empty),
                    W::I32Const(-1),
                    W::Return,
                    W::End,
                ]);
                put(k, class, SIZE, bytes, l, c)?;
                increment(class, SIZE, c);
                c.extend([W::Br(0), W::End, W::End])
            }
            if k.memory() {
                field(class, POS, 0, c);
                field(class, SIZE, 0, c);
                c.extend([
                    W::I64GeS,
                    W::If(BlockType::Empty),
                    W::I32Const(-1),
                    W::Return,
                    W::End,
                ]);
                field(class, CACHE, 0, c);
                c.push(cast(bytes));
                field(class, POS, 0, c);
                c.extend([W::I32WrapI64, W::ArrayGetU(bytes)])
            } else {
                if k.cached_file() {
                    seek_file(class, POS, l, c)?
                }
                field(class, FILE, 0, c);
                c.extend([
                    call(raf(), "read", "()I", l)?,
                    W::LocalTee(1),
                    W::I32Const(0),
                    W::I32LtS,
                    W::If(BlockType::Empty),
                    W::I32Const(-1),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                ])
            }
            increment(class, POS, c);
            return Ok(vec![INT, PAYLOAD]);
        }
        "write" => {
            flush_bits(class, l, c)?;
            if k.cached_file() {
                seek_file(class, POS, l, c)?
            }
            put(k, class, POS, bytes, l, c)?;
            increment(class, POS, c);
            field(class, POS, 0, c);
            field(class, SIZE, 0, c);
            c.extend([
                W::I64GtS,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                cast(class),
            ]);
            field(class, POS, 0, c);
            c.extend([store(class, SIZE), W::End]);
            return Ok(vec![PAYLOAD]);
        }
        _ => unreachable!("{n}"),
    }
    Ok(vec![])
}
fn put<R: Read + Seek>(
    k: Class,
    class: u32,
    slot: u32,
    bytes: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    if !k.memory() {
        field(class, FILE, 0, c);
        c.extend([W::LocalGet(1), call(raf(), "write", "(I)V", l)?]);
        return Ok(());
    }
    field(class, slot, 0, c);
    c.extend([W::I64Const(i32::MAX as i64), W::I64GeU]);
    reject(IO, l, c);
    c.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    field(class, slot, 0, c);
    field(class, CACHE, 0, c);
    c.extend([
        cast(bytes),
        W::ArrayLen,
        W::I64ExtendI32U,
        W::I64LtU,
        W::BrIf(1),
    ]);
    // Allocate first, then copy the populated prefix.
    field(class, CACHE, 0, c);
    c.extend([
        cast(bytes),
        W::ArrayLen,
        W::I32Const(1),
        W::I32Shl,
        l.new_array(bytes),
        W::LocalTee(2),
        cast(bytes),
        W::I32Const(0),
    ]);
    field(class, CACHE, 0, c);
    c.extend([cast(bytes), W::I32Const(0)]);
    field(class, CACHE, 0, c);
    c.extend([
        cast(bytes),
        W::ArrayLen,
        W::ArrayCopy {
            array_type_index_src: bytes,
            array_type_index_dst: bytes,
        },
    ]);
    set(class, CACHE, W::LocalGet(2), c);
    c.extend([W::Br(0), W::End, W::End]);
    field(class, CACHE, 0, c);
    c.push(cast(bytes));
    field(class, slot, 0, c);
    c.extend([W::I32WrapI64, W::LocalGet(1), W::ArraySet(bytes)]);
    Ok(())
}
