//! A read channel streams through the existing ZipFile decoder. A backward
//! seek reopens the entry, avoiding a second uncompressed copy in memory.
use super::*;
const ZIP_FILE: u32 = 0;
const ZIP_ENTRY: u32 = 1;
const STREAM: u32 = 2;
const READER: u32 = 3;
const POSITION: u32 = 4;
const ADAPTERS: Builtin = Builtin::NioPath(Class::Channel(Kind::Adapters));
const READABLE: Builtin = Builtin::NioPath(Class::Channel(Kind::Readable));

pub(super) fn adapt<R: Read + Seek>(l: &mut Linker<R>) -> Result<u32> {
    static_call(
        ADAPTERS,
        "newChannel",
        "(Ljava/io/InputStream;)Ljava/nio/channels/ReadableByteChannel;",
        l,
    )
}

pub(super) fn open<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const FS_LOCAL: u32 = 4;
    const ZIP_LOCAL: u32 = 5;
    const ENTRY_LOCAL: u32 = 6;
    const IN: u32 = 7;
    nonnull(1, l, c);
    nonnull(2, l, c);
    let path = l.builtin_instance(MEMBER);
    c.push(W::LocalGet(1));
    l.type_test(path, c);
    c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    throw(Builtin::NioPath(ProviderMismatch), l, c);
    c.push(W::End);
    field(path, MOUNT, 1, c);
    c.push(W::LocalSet(FS_LOCAL));
    check(FS_LOCAL, l, c);
    output::try_open(l, c)?;
    field(l.builtin_instance(FILE), ARCHIVE, FS_LOCAL, c);
    c.extend([
        W::LocalTee(ZIP_LOCAL),
        W::LocalGet(1),
        W::Call(virtual_call(PATH, "toAbsolutePath", TO_PATH, l)?),
        W::Call(virtual_call(PATH, "normalize", TO_PATH, l)?),
        W::Call(virtual_call(PATH, "toString", STRING, l)?),
        W::LocalTee(IN),
        W::I32Const(1),
        W::Call(virtual_call(
            Builtin::String,
            "substring",
            "(I)Ljava/lang/String;",
            l,
        )?),
        W::Call(virtual_call(
            ZIP,
            "getEntry",
            "(Ljava/lang/String;)Ljava/util/zip/ZipEntry;",
            l,
        )?),
        W::LocalTee(ENTRY_LOCAL),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    path_error(false, IN, ENTRY_LOCAL, l, c)?;
    c.extend([
        W::End,
        W::LocalGet(ENTRY_LOCAL),
        W::Call(virtual_call(ENTRY, "isDirectory", BOOL, l)?),
        W::If(BlockType::Empty),
    ]);
    path_error(true, IN, ENTRY_LOCAL, l, c)?;
    c.extend([
        W::End,
        W::LocalGet(ZIP_LOCAL),
        W::LocalGet(ENTRY_LOCAL),
        W::LocalGet(ZIP_LOCAL),
        W::LocalGet(ENTRY_LOCAL),
        W::Call(virtual_call(ZIP, "getInputStream", GET_STREAM, l)?),
        W::LocalTee(IN),
        W::LocalGet(IN),
        W::Call(adapt(l)?),
        W::I64Const(0),
        W::StructNew(l.builtin_instance(CHANNEL)),
    ]);
    let mut locals = vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, EXTERN];
    if l.classes.target_release() >= 13 {
        locals.extend(posix::MODE_LOCALS);
    }
    Ok(locals)
}

pub(super) fn emit<R: Read + Seek>(
    kind: Class,
    op: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if kind == ZipWriteChannel {
        return output::emit(op, l, c);
    }
    let ty = l.builtin_instance(Builtin::NioPath(kind));
    let set = |index| W::StructSet {
        struct_type_index: ty,
        field_index: index,
    };
    if kind == JrtChannel {
        match op {
            "seek" => throw(Builtin::UnsupportedOperationException, l, c),
            "size" => field(ty, 1, 0, c),
            "position" => field(ty, POSITION, 0, c),
            _ => {}
        }
        if matches!(op, "seek" | "size" | "position") {
            return Ok(vec![]);
        }
    }
    field(ty, STREAM, 0, c);
    c.push(W::RefIsNull);
    if kind == ZipChannel && op != "close" {
        // Closing the mount clears the shared ZipFile handle. Explicit
        // channel close must still release the stream and adapter.
        field(ty, ZIP_FILE, 0, c);
        let zip = l.builtin_instance(ZIP);
        c.extend([
            cast(zip),
            W::StructGet {
                struct_type_index: zip,
                field_index: zip_reader::ZIP_HANDLE,
            },
            W::RefIsNull,
            W::I32Or,
        ]);
    }
    if op == "isOpen" {
        c.push(W::I32Eqz);
        return Ok(vec![]);
    }
    c.push(W::If(BlockType::Empty));
    if op == "close" {
        c.push(W::Return);
    } else {
        throw(Builtin::IoException(io::Class::ClosedChannel), l, c);
    }
    c.push(W::End);
    match op {
        "size" => {
            field(ty, ZIP_ENTRY, 0, c);
            c.push(W::Call(virtual_call(ENTRY, "getSize", "()J", l)?));
        }
        "position" => field(ty, POSITION, 0, c),
        "close" => {
            field(ty, STREAM, 0, c);
            c.extend([
                W::LocalGet(0),
                cast(ty),
                W::RefNull(NULL_REF),
                set(STREAM),
                W::LocalGet(0),
                cast(ty),
                W::RefNull(NULL_REF),
                set(READER),
                W::Call(virtual_call(Builtin::InputStream, "close", "()V", l)?),
            ]);
        }
        "read" => {
            field(ty, READER, 0, c);
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(READABLE, "read", BUFFER, l)?),
                W::LocalTee(2),
                W::I32Const(0),
                W::I32GtS,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                cast(ty),
            ]);
            field(ty, POSITION, 0, c);
            c.extend([
                W::LocalGet(2),
                W::I64ExtendI32U,
                W::I64Add,
                set(POSITION),
                W::End,
                W::LocalGet(2),
            ]);
            return Ok(vec![ValType::I32]);
        }
        "seek" => {
            c.extend([
                W::LocalGet(1),
                W::I64Const(0),
                W::I64LtS,
                W::If(BlockType::Empty),
            ]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.extend([W::End, W::LocalGet(1)]);
            field(ty, POSITION, 0, c);
            c.extend([W::I64LtS, W::If(BlockType::Empty)]);
            field(ty, STREAM, 0, c);
            c.extend([
                W::Call(virtual_call(Builtin::InputStream, "close", "()V", l)?),
                W::LocalGet(0),
                cast(ty),
            ]);
            field(ty, ZIP_FILE, 0, c);
            field(ty, ZIP_ENTRY, 0, c);
            c.push(W::Call(virtual_call(ZIP, "getInputStream", GET_STREAM, l)?));
            c.extend([set(STREAM), W::LocalGet(0), cast(ty)]);
            field(ty, STREAM, 0, c);
            c.extend([
                W::Call(adapt(l)?),
                set(READER),
                W::LocalGet(0),
                cast(ty),
                W::I64Const(0),
                set(POSITION),
                W::End,
                W::LocalGet(1),
            ]);
            field(ty, POSITION, 0, c);
            c.extend([
                W::I64Sub,
                W::LocalSet(2),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(2),
                W::I64Eqz,
                W::BrIf(1),
            ]);
            field(ty, STREAM, 0, c);
            c.extend([
                W::LocalGet(2),
                W::Call(virtual_call(Builtin::InputStream, "skip", "(J)J", l)?),
                W::LocalTee(3),
                W::I64Eqz,
                W::BrIf(1),
                W::LocalGet(2),
                W::LocalGet(3),
                W::I64Sub,
                W::LocalSet(2),
                W::Br(0),
                W::End,
                W::End,
                W::LocalGet(0),
                cast(ty),
                W::LocalGet(1),
                set(POSITION),
                W::LocalGet(0),
            ]);
            return Ok(vec![ValType::I64; 2]);
        }
        _ => throw(Builtin::IoException(io::Class::NonWritableChannel), l, c),
    }
    Ok(vec![])
}

pub(super) fn path_error<R: Read + Seek>(
    directory: bool,
    name: u32,
    temp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let kind = if directory {
        io::Class::FileSystem
    } else {
        io::Class::NoSuchFile
    };
    let (ty, init) = constructor(
        Builtin::IoException(kind),
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
        l,
    )?;
    c.extend([
        W::StructNewDefault(ty),
        W::LocalTee(temp),
        W::LocalGet(name),
    ]);
    if l.classes.target_release() == 8 {
        c.extend([
            W::I32Const(1),
            W::Call(virtual_call(
                Builtin::String,
                "substring",
                "(I)Ljava/lang/String;",
                l,
            )?),
        ]);
    }
    c.push(W::RefNull(NULL_REF));
    c.push(if directory && l.classes.target_release() >= 21 {
        W::Call(concat::word("is a directory", l))
    } else {
        W::RefNull(NULL_REF)
    });
    c.extend([W::Call(init), W::LocalGet(temp), W::Throw(exceptions::TAG)]);
    Ok(())
}

pub(super) fn require_read_only<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    for flag in ["WRITE", "APPEND", "DELETE_ON_CLOSE"] {
        let option = l.object_constant(Builtin::NioPath(StandardOpenOption), flag);
        c.extend([
            W::Call(l.initialize(option.owner)),
            W::LocalGet(2),
            W::GlobalGet(option.index),
            W::Call(virtual_call(
                Builtin::Collections(collections::Class::Set),
                "contains",
                "(Ljava/lang/Object;)Z",
                l,
            )?),
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::ReadOnlyFileSystemException, l, c);
        c.push(W::End);
    }
    Ok(())
}
