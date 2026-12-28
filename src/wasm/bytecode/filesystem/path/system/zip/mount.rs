use super::*;

const SOURCE_PATH: u32 = 3;
const RAW: u32 = 4;
const ENTRYPATH: u32 = 5;
const TABLE: u32 = 6;
const HANDLE: u32 = 7;
const RESULT: u32 = 8;
const INDEX: u32 = 9;
const MOUNT_OPTIONS: u32 = 13;
const CREATE_URI: &str = "(Ljava/lang/String;)Ljava/net/URI;";

fn split<R: Read + Seek>(path: bool, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let create = static_call(URI, "create", CREATE_URI, l)?;
    c.extend([
        W::LocalGet(1),
        W::Call(virtual_call(URI, "getScheme", STRING, l)?),
        W::Call(concat::word("jar", l)),
        W::Call(virtual_call(
            Builtin::String,
            "equalsIgnoreCase",
            "(Ljava/lang/String;)Z",
            l,
        )?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.extend([
        W::End,
        W::LocalGet(1),
        W::Call(virtual_call(URI, "getRawSchemeSpecificPart", STRING, l)?),
        W::LocalTee(RAW),
        W::Call(concat::word("!/", l)),
        W::Call(virtual_call(
            Builtin::String,
            "indexOf",
            "(Ljava/lang/String;)I",
            l,
        )?),
        W::LocalTee(INDEX),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
    ]);
    if path {
        // Split before decoding so escaped exclamation marks in the archive
        // name are never interpreted as the boundary of a member path.
        c.extend([
            // Decode as an opaque URI so '?' and brackets remain member
            // characters. The sentinel keeps a leading slash opaque.
            W::Call(concat::word("jar:x", l)),
            W::LocalGet(RAW),
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::Call(virtual_call(
                Builtin::String,
                "substring",
                "(I)Ljava/lang/String;",
                l,
            )?),
            W::Call(l.concatenate_strings(2)),
            W::Call(create),
            W::Call(virtual_call(URI, "getSchemeSpecificPart", STRING, l)?),
            W::I32Const(1),
            W::Call(virtual_call(
                Builtin::String,
                "substring",
                "(I)Ljava/lang/String;",
                l,
            )?),
            W::LocalSet(ENTRYPATH),
        ]);
    }
    c.extend([
        W::LocalGet(RAW),
        W::I32Const(0),
        W::LocalGet(INDEX),
        W::Call(virtual_call(
            Builtin::String,
            "substring",
            "(II)Ljava/lang/String;",
            l,
        )?),
        W::LocalSet(RAW),
    ]);
    if path {
        c.push(W::Else);
        throw(Builtin::IllegalArgumentException, l, c);
    }
    c.extend([
        W::End,
        W::LocalGet(RAW),
        W::Call(create),
        W::LocalSet(RAW),
        // Refuse remote and nested schemes before consulting custom providers.
        W::Call(concat::word("file", l)),
        W::LocalGet(RAW),
        W::Call(virtual_call(URI, "getScheme", STRING, l)?),
        W::Call(virtual_call(
            Builtin::String,
            "equalsIgnoreCase",
            "(Ljava/lang/String;)Z",
            l,
        )?),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::NioPath(ProviderNotFound), l, c);
    c.extend([
        W::End,
        W::LocalGet(RAW),
        W::Call(static_call(Builtin::NioPath(Paths), "get", URI_PATH, l)?),
        W::LocalSet(SOURCE_PATH),
    ]);
    Ok(())
}

// During creation the member path slot is free until the archive opens.
const CHARSET: u32 = ENTRYPATH;
const ENV: Builtin = Builtin::Collections(collections::Class::Map);

// Java 8 only recognizes the literal string. Later versions also accept
// Boolean.TRUE. Never call toString on an application-provided option.
fn flag<R: Read + Seek>(
    name: &'static str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let equals = "(Ljava/lang/Object;)Z";
    c.extend([
        W::Call(concat::word("true", l)),
        W::LocalGet(2),
        W::Call(concat::word(name, l)),
        W::Call(virtual_call(
            ENV,
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::LocalTee(RESULT),
        W::Call(virtual_call(Builtin::String, "equals", equals, l)?),
    ]);
    if l.classes.target_release() >= 9 {
        let boolean = Builtin::Wrapper(crate::wasm::bytecode::boxing::Primitive::Boolean);
        c.extend([
            W::I32Const(1),
            W::Call(static_call(
                boolean,
                "valueOf",
                "(Z)Ljava/lang/Boolean;",
                l,
            )?),
            W::LocalGet(RESULT),
            W::Call(virtual_call(boolean, "equals", equals, l)?),
            W::I32Or,
        ]);
    }
    Ok(())
}

// Validate the mode before any exclusive create. The host enforces the
// resulting restriction on every mutation, including inter-mount copies.
fn configure<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    if l.classes.target_release() >= 25 {
        c.extend([
            W::LocalGet(2),
            W::Call(concat::word("accessMode", l)),
            W::Call(virtual_call(
                ENV,
                "get",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            W::LocalTee(RESULT),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        let equals = virtual_call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", l)?;
        c.extend([
            W::Call(concat::word("readOnly", l)),
            W::LocalGet(RESULT),
            W::Call(equals),
            W::If(BlockType::Empty),
        ]);
        flag("create", l, c)?;
        c.push(W::If(BlockType::Empty));
        throw(Builtin::IllegalArgumentException, l, c);
        c.extend([
            W::End,
            W::I32Const(abi::MOUNT_READ_ONLY),
            W::LocalSet(MOUNT_OPTIONS),
            W::Else,
            W::Call(concat::word("readWrite", l)),
            W::LocalGet(RESULT),
            W::Call(equals),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalArgumentException, l, c);
        c.extend([
            W::End,
            W::I32Const(abi::MOUNT_READ_WRITE),
            W::LocalSet(MOUNT_OPTIONS),
            W::End,
            W::End,
        ]);
    }
    flag("useTempFile", l, c)?;
    c.extend([
        W::I32Const(abi::MOUNT_TEMP_FILE),
        W::I32Mul,
        W::LocalGet(MOUNT_OPTIONS),
        W::I32Or,
        W::LocalSet(MOUNT_OPTIONS),
    ]);
    flag("forceZIP64End", l, c)?;
    c.extend([
        W::I32Const(abi::MOUNT_ZIP64),
        W::I32Mul,
        W::LocalGet(MOUNT_OPTIONS),
        W::I32Or,
        W::LocalSet(MOUNT_OPTIONS),
    ]);
    Ok(())
}

fn empty_archive(array: u32, zip64: bool, c: &mut Vec<W<'static>>) {
    // With no entries both the central directory length and offset are zero.
    let mut end = [0u8; 98];
    end[76..80].copy_from_slice(b"PK\x05\x06");
    if zip64 {
        end[..4].copy_from_slice(b"PK\x06\x06");
        end[4] = 44;
        end[12] = 45;
        end[14] = 45;
        end[56..60].copy_from_slice(b"PK\x06\x07");
        end[72] = 1;
    }
    let data = if zip64 { &end[..] } else { &end[76..] };
    c.extend(data.iter().map(|&b| W::I32Const(i32::from(b))));
    c.push(W::ArrayNewFixed {
        array_type_index: array,
        array_size: data.len() as u32,
    });
}

fn create_empty<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let bytes = l.classes.load("[B")?;
    c.push(W::LocalGet(SOURCE_PATH));
    c.extend([
        W::LocalGet(MOUNT_OPTIONS),
        W::I32Const(abi::MOUNT_ZIP64),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    empty_archive(bytes, true, c);
    c.push(W::Else);
    empty_archive(bytes, false, c);
    c.push(W::End);
    // Use the guest provider's exclusive open even after checking notExists.
    for name in ["CREATE_NEW", "WRITE"] {
        let option = l.object_constant(Builtin::NioPath(StandardOpenOption), name);
        c.extend([
            W::Call(l.initialize(option.owner)),
            W::GlobalGet(option.index),
        ]);
    }
    c.extend([
        W::ArrayNewFixed {
            array_type_index: l.classes.load("[Ljava/nio/file/OpenOption;")?,
            array_size: 2,
        },
        W::Call(static_call(
            Builtin::NioPath(Files),
            "write",
            "(Ljava/nio/file/Path;[B[Ljava/nio/file/OpenOption;)Ljava/nio/file/Path;",
            l,
        )?),
        W::Drop,
    ]);
    Ok(())
}

fn mount_charset<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend([
        W::LocalGet(2),
        W::Call(concat::word("encoding", l)),
        W::Call(concat::word("UTF-8", l)),
        W::Call(virtual_call(
            ENV,
            "getOrDefault",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
    ]);
    let string = l.runtime_string();
    l.checked_cast(string, RESULT, c);
    c.push(W::LocalSet(CHARSET));
    let legacy = l.classes.target_release() == 8;
    if legacy {
        // ZipCoder.get in 8 wraps invalid and unsupported names alike.
        c.push(W::Block(BlockType::Empty));
        exceptions::open_catch(c);
    }
    c.extend([
        W::LocalGet(CHARSET),
        W::Call(static_call(
            Builtin::Document(crate::wasm::bytecode::documents::Class::Charset),
            "forName",
            "(Ljava/lang/String;)Ljava/nio/charset/Charset;",
            l,
        )?),
        W::LocalSet(CHARSET),
    ]);
    if legacy {
        c.push(W::Br(2));
        exceptions::close_catch(c);
        c.push(W::LocalTee(RESULT));
        let error = l.exception(Builtin::IllegalArgumentException);
        l.type_test(error, c);
        c.push(W::If(BlockType::Empty));
        throw(Builtin::IllegalArgumentException, l, c);
        c.extend([
            W::End,
            W::LocalGet(RESULT),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
    }
    Ok(())
}

// The provider validates compressionMethod even when opening an existing
// archive for reading. noCompression never masks an explicit invalid method.
fn check_compression<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let key = concat::word("compressionMethod", l);
    c.extend([
        W::LocalGet(2),
        W::Call(key),
        W::Call(virtual_call(
            ENV,
            "containsKey",
            "(Ljava/lang/Object;)Z",
            l,
        )?),
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(key),
        W::Call(virtual_call(
            ENV,
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::LocalTee(RESULT),
    ]);
    let string = l.runtime_string();
    l.type_test(string, c);
    c.push(W::If(BlockType::Empty));
    let equal = virtual_call(
        Builtin::String,
        "equalsIgnoreCase",
        "(Ljava/lang/String;)Z",
        l,
    )?;
    for method in ["STORED", "DEFLATED"] {
        c.extend([
            W::LocalGet(RESULT),
            W::Call(concat::word(method, l)),
            W::Call(equal),
            W::BrIf(1),
        ]);
    }
    c.push(W::End);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(W::End);
    Ok(())
}

pub(super) fn access<R: Read + Seek>(
    uri: bool,
    create: bool,
    path: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    if uri {
        split(path, l, c)?;
    } else {
        c.extend([W::LocalGet(1), W::LocalSet(SOURCE_PATH)]);
    }
    let local = l.classes.load_builtin(Builtin::NioPath(UnixPath));
    c.push(W::LocalGet(SOURCE_PATH));
    l.type_test(local, c);
    c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    throw(Builtin::UnsupportedOperationException, l, c);
    c.push(W::End);
    let filesystem = l.builtin_instance(FILE);
    let options = l.classes.load("[Ljava/nio/file/LinkOption;")?;
    if uri {
        field(l.builtin_instance(PROVIDER_CLASS), 0, 0, c);
        c.extend([
            W::LocalSet(TABLE),
            W::LocalGet(SOURCE_PATH),
            W::Call(virtual_call(PATH, "toAbsolutePath", TO_PATH, l)?),
            W::Call(virtual_call(PATH, "normalize", TO_PATH, l)?),
            W::LocalSet(RAW),
            W::LocalGet(TABLE),
            W::LocalGet(RAW),
            W::Call(virtual_call(
                MAP,
                "get",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?),
            W::LocalTee(RESULT),
            W::RefIsNull,
        ]);
        if create {
            c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
            throw(Builtin::NioPath(FileSystemAlreadyExists), l, c);
            c.push(W::End);
        } else {
            c.push(W::If(BlockType::Empty));
            throw(Builtin::NioPath(FileSystemNotFound), l, c);
            c.extend([W::End, W::LocalGet(RESULT)]);
            if path {
                c.extend([
                    W::LocalGet(ENTRYPATH),
                    W::I32Const(0),
                    W::ArrayNewDefault(l.classes.load("[Ljava/lang/String;")?),
                    W::Call(virtual_call(
                        Builtin::NioPath(FileSystem),
                        "getPath",
                        PATH_FACTORY,
                        l,
                    )?),
                ]);
            }
        }
    }
    if create {
        nonnull(2, l, c);
        configure(l, c)?;
        // A Path is offered to every installed provider. Never try to
        // parse a directory, FIFO or device as a ZIP.
        let probe = "(Ljava/nio/file/Path;[Ljava/nio/file/LinkOption;)Z";
        c.extend([
            W::LocalGet(SOURCE_PATH),
            W::I32Const(0),
            W::ArrayNewDefault(options),
            W::Call(static_call(
                Builtin::NioPath(Files),
                "isRegularFile",
                probe,
                l,
            )?),
            W::I32Eqz,
            W::LocalTee(INDEX), // Reuse the URI split position as the create flag.
            W::If(BlockType::Empty),
            W::LocalGet(SOURCE_PATH),
            W::I32Const(0),
            W::ArrayNewDefault(options),
            W::Call(static_call(Builtin::NioPath(Files), "notExists", probe, l)?),
            W::If(BlockType::Empty),
        ]);
        flag("create", l, c)?;
        c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
        missing(l, c)?;
        c.extend([W::End, W::Else]);
        throw(Builtin::UnsupportedOperationException, l, c);
        c.extend([W::End, W::End]);
        if l.classes.target_release() >= 17 {
            check_compression(l, c)?;
        }
        mount_charset(l, c)?;
        c.extend([W::LocalGet(INDEX), W::If(BlockType::Empty)]);
        create_empty(l, c)?;
        c.extend([W::End, W::I32Const(0), W::LocalSet(INDEX)]);
        if l.classes.target_release() >= 9 {
            release::option(RESULT, INDEX, l, c)?;
        }
        if l.classes.target_release() >= 13 {
            posix::defaults(SOURCE_PATH, l, c)?;
        }
        let (archive, init) =
            constructor(ZIP, "(Ljava/lang/String;Ljava/nio/charset/Charset;)V", l)?;
        c.push(W::Block(BlockType::Empty));
        exceptions::open_catch(c);
        c.extend([
            W::StructNewDefault(archive),
            W::LocalTee(HANDLE),
            W::LocalGet(SOURCE_PATH),
            W::Call(virtual_call(PATH, "toString", STRING, l)?),
            W::LocalGet(CHARSET),
            W::Call(init),
            W::Br(2),
        ]);
        exceptions::close_catch(c);
        c.push(W::LocalSet(RESULT));
        if l.classes.target_release() <= 11 {
            let kind = if l.classes.target_release() == 8 {
                Builtin::FileNotFoundException
            } else {
                Builtin::IoException(io::Class::NoSuchFile)
            };
            c.push(W::LocalGet(RESULT));
            let ty = l.exception(kind);
            l.type_test(ty, c);
            c.push(W::If(BlockType::Empty));
            missing(l, c)?;
            c.push(W::End);
        }
        let invalid = l.exception(Builtin::ZipReader(zip_reader::Class::Error));
        c.push(W::LocalGet(RESULT));
        l.type_test(invalid, c);
        c.push(W::If(BlockType::Empty));
        // Only Path lookup needs a signal to try other providers.
        // A jar: URI explicitly requests this provider even for a custom suffix.
        if !uri {
            for suffix in [".zip", ".jar"] {
                c.extend([
                    W::LocalGet(SOURCE_PATH),
                    W::Call(virtual_call(PATH, "toString", STRING, l)?),
                    W::Call(concat::word(suffix, l)),
                    W::Call(virtual_call(
                        Builtin::String,
                        "endsWith",
                        "(Ljava/lang/String;)Z",
                        l,
                    )?),
                ]);
            }
            c.extend([W::I32Or, W::I32Eqz, W::If(BlockType::Empty)]);
            throw(Builtin::UnsupportedOperationException, l, c);
            c.push(W::End);
        }
        if l.classes.target_release() == 8 {
            exceptions::throw_new_with_message(
                l.exception(Builtin::ZipReader(zip_reader::Class::ZipError)),
                W::Call(concat::word("zip END header not found", l)),
                c,
            );
        }
        c.extend([
            W::End,
            W::LocalGet(RESULT),
            W::Throw(exceptions::TAG),
            W::End,
        ]);
        if l.classes.target_release() >= 9 {
            release::apply(HANDLE, RESULT, INDEX, l, c)?;
        }
        c.extend([
            W::LocalGet(0),
            W::LocalGet(HANDLE),
            W::LocalGet(RAW),
            W::LocalGet(SOURCE_PATH),
            W::RefNull(NULL_REF),
            W::LocalGet(posix::DEFAULT_LOCAL),
        ]);
        if l.classes.target_release() >= 21 {
            field(l.builtin_instance(ZIP), zip_reader::ZIP_HANDLE, HANDLE, c);
            c.extend([W::RefAsNonNull, W::Call(l.import(Import::ZipFsAliases))]);
        } else {
            c.push(W::RefNull(wasm_encoder::RefType::EXTERNREF.heap_type));
        }
        attributes::implicit(l, c)?;
        field(l.builtin_instance(ZIP), zip_reader::ZIP_HANDLE, HANDLE, c);
        c.extend([
            W::RefAsNonNull,
            W::LocalGet(MOUNT_OPTIONS),
            W::Call(l.import(Import::ZipFsConfigure)),
            W::LocalTee(INDEX),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Empty),
            W::LocalGet(HANDLE),
            W::Call(virtual_call(ZIP, "close", "()V", l)?),
        ]);
        c.extend([
            W::LocalGet(INDEX),
            W::I32Const(abi::FS_EXISTS),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(
            invalid,
            W::Call(concat::word("Conflicting ZIP entry paths", l)),
            c,
        );
        c.push(W::End);
        throw(Builtin::IOException, l, c);
        c.extend([W::End, W::LocalGet(INDEX), W::I32Eqz]);
        // An explicit compressionMethod takes precedence over noCompression.
        if l.classes.target_release() >= 17 {
            c.extend([
                W::LocalGet(2),
                W::Call(concat::word("compressionMethod", l)),
                W::Call(virtual_call(
                    ENV,
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
                W::LocalTee(RESULT),
                W::RefIsNull,
                W::If(BlockType::Result(ValType::I32)),
            ]);
        }
        if l.classes.target_release() >= 9 {
            flag("noCompression", l, c)?;
        } else {
            c.push(W::I32Const(0));
        }
        if l.classes.target_release() >= 17 {
            c.extend([
                W::Else,
                W::LocalGet(RESULT),
                W::Call(concat::word("STORED", l)),
                W::Call(virtual_call(
                    Builtin::String,
                    "equalsIgnoreCase",
                    "(Ljava/lang/String;)Z",
                    l,
                )?),
                W::End,
            ]);
        }
        c.extend([
            W::RefNull(NULL_REF),
            W::StructNew(filesystem),
            W::LocalSet(RESULT),
        ]);
        if uri {
            c.extend([
                W::LocalGet(TABLE),
                W::LocalGet(RAW),
                W::LocalGet(RESULT),
                W::Call(virtual_call(
                    MAP,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?),
                W::Drop,
            ]);
        }
        c.push(W::LocalGet(RESULT));
    }
    let mut locals = vec![PAYLOAD; if create { 6 } else { 7 }];
    locals.push(ValType::I32);
    if create {
        locals.extend([PAYLOAD; 3]);
        locals.push(ValType::I32);
    }
    Ok(locals)
}

pub(super) fn close<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let fs = l.builtin_instance(FILE);
    field(fs, ARCHIVE, 0, c);
    c.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::LocalGet(0),
        cast(fs),
        W::RefNull(NULL_REF),
        W::StructSet {
            struct_type_index: fs,
            field_index: ARCHIVE,
        },
    ]);
    c.extend([
        W::LocalGet(0),
        cast(fs),
        W::RefNull(NULL_REF),
        W::StructSet {
            struct_type_index: fs,
            field_index: directory::INDEX,
        },
        W::LocalGet(0),
        cast(fs),
        W::RefNull(NULL_REF),
        W::StructSet {
            struct_type_index: fs,
            field_index: PRINCIPALS,
        },
    ]);
    field(fs, KEY, 0, c);
    c.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    field(fs, OWNER, 0, c);
    c.push(W::LocalSet(3));
    field(l.builtin_instance(PROVIDER_CLASS), 0, 3, c);
    c.extend([
        W::LocalGet(2),
        W::Call(virtual_call(
            MAP,
            "remove",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::Drop,
        W::End,
    ]);
    field(l.builtin_instance(ZIP), zip_reader::ZIP_HANDLE, 1, c);
    c.extend([
        W::RefAsNonNull,
        W::Call(l.import(Import::ZipFsCommit)),
        W::LocalGet(1),
        W::Call(virtual_call(ZIP, "close", "()V", l)?),
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IOException, l, c);
    c.push(W::End);
    Ok(vec![PAYLOAD; 3])
}

fn missing<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    if l.classes.target_release() <= 11 {
        throw(Builtin::NioPath(FileSystemNotFound), l, c);
    } else {
        let (ty, init) = constructor(
            Builtin::IoException(io::Class::NoSuchFile),
            "(Ljava/lang/String;)V",
            l,
        )?;
        c.extend([
            W::StructNewDefault(ty),
            W::LocalTee(RESULT),
            W::LocalGet(SOURCE_PATH),
            W::Call(virtual_call(PATH, "toString", STRING, l)?),
            W::Call(init),
            W::LocalGet(RESULT),
            W::Throw(exceptions::TAG),
        ]);
    }

    Ok(())
}
