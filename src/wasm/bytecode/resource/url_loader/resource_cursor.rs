//! A resource enumeration retains at most one prefetched match.

use super::*;

pub(super) const CURSOR: Builtin = Builtin::UrlLoaderResources;
const OWNER: u32 = 0;
const NAME: u32 = 1;
const NEXT: u32 = 2;
const PENDING: u32 = 3;
const CANDIDATES: u32 = 4;
const PREFIX: u32 = 5;
const SEEN: u32 = 6;
const EXHAUSTED: u32 = 7;
const CLASS_BYTES: u32 = 8;
const DEPENDENCIES: u32 = 9;
pub(super) const ROOT: u32 = 10;
pub(super) const WEB_SOURCE: u32 = 11;
const PEEK: &str = "()Ljava/net/URL;";

pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Peek,
    Has,
    Take,
}

impl Method {
    pub(super) fn find(name: &str, descriptor: &str) -> Option<Self> {
        Some(match (name, descriptor) {
            ("peek", PEEK) => Self::Peek,
            ("hasMoreElements", "()Z") => Self::Has,
            ("nextElement", "()Ljava/lang/Object;") => Self::Take,
            _ => return None,
        })
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Peek => peek(class, linker, code),
            Self::Has => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(peek_method(linker)?),
                    W::RefIsNull,
                    W::I32Eqz,
                ]);
                Ok(Vec::new())
            }
            Self::Take => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(peek_method(linker)?),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                ]);
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::NoSuchElementException),
                ));
                code.push(W::End);
                store(class, PENDING, W::RefNull(NULL_REF), code);
                code.push(W::LocalGet(1));
                Ok(vec![PAYLOAD])
            }
        }
    }
}

pub(super) fn create<R: Read + Seek>(
    loader: u32,
    many: bool,
    class_entry: Option<(u32, u32)>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    code.extend([
        W::LocalGet(0),
        W::LocalGet(class_entry.map_or(1, |(name, _)| name)),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]);
    let list = linker.builtin_instance(LIST);
    let ctor = constructor(loader, LIST, "()V", list, linker)?;
    code.extend([
        W::StructNewDefault(list),
        W::LocalTee(2),
        W::Call(ctor),
        W::LocalGet(2),
    ]);
    let cursor = linker.builtin_instance(CURSOR);
    code.extend([
        W::I32Const(0),
        W::I32Const(i32::from(class_entry.is_some())),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::StructNew(cursor),
    ]);
    if let Some((_, local)) = class_entry {
        code.push(W::LocalTee(local));
    }
    if !many {
        code.push(W::Call(peek_method(linker)?));
    }
    Ok(vec![PAYLOAD])
}

fn peek_method<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    virtual_call(CURSOR, "peek", PEEK, linker)
}

fn peek<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const LOADER_LOCAL: u32 = 1;
    const CANDIDATE: u32 = 2;
    const ENTRIES: u32 = 3;
    const URLS_LOCAL: u32 = 4;
    const INDEX: u32 = 5;
    const BASE_ADDRESS: u32 = 6;
    const NAME_LOCAL: u32 = 7;
    const FILE: u32 = 9;

    let array = linker.classes.load(URLS)?;
    let loader = linker.classes.load_builtin(LOADER);
    let address = virtual_call(Builtin::Url, "toExternalForm", STRING, linker)?;
    let starts_with = virtual_call(
        Builtin::String,
        "startsWith",
        "(Ljava/lang/String;)Z",
        linker,
    )?;
    field(class, PENDING, 0, code);
    code.extend([
        W::LocalTee(CANDIDATE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CANDIDATE),
        W::Return,
        W::End,
    ]);
    field(class, OWNER, 0, code);
    code.push(W::LocalSet(LOADER_LOCAL));
    field(loader, CLOSED, LOADER_LOCAL, code);
    field(class, EXHAUSTED, 0, code);
    code.extend([
        W::I32Or,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);

    field(class, CANDIDATES, 0, code);
    code.extend([
        W::LocalTee(ENTRIES),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(ENTRIES),
        W::Call(virtual_call(ENUMERATION, "hasMoreElements", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(ENTRIES),
        W::Call(virtual_call(
            ENUMERATION,
            "nextElement",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::LocalTee(CANDIDATE),
        W::Call(address),
    ]);
    field(class, PREFIX, 0, code);
    code.extend([W::Call(starts_with), W::If(BlockType::Empty)]);
    apply_jar_handler(
        class,
        LOADER_LOCAL,
        CANDIDATE,
        BASE_ADDRESS,
        NAME_LOCAL,
        linker,
        code,
    )?;
    publish(class, CANDIDATE, INDEX, linker, code)?;
    code.extend([W::End, W::Br(0), W::End, W::End, W::End]);

    // Each cursor owns its pending dependencies. Pop them before reading
    // the next explicit root so addURL and getURLs keep their normal behavior.
    let list = linker.builtin_instance(LIST);
    let init = constructor(class, LIST, "()V", list, linker)?;
    field(class, DEPENDENCIES, 0, code);
    code.extend([
        W::LocalTee(ENTRIES),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(list),
        W::LocalTee(ENTRIES),
        W::Call(init),
    ]);
    store(class, DEPENDENCIES, W::LocalGet(ENTRIES), code);
    code.extend([
        W::End,
        W::LocalGet(ENTRIES),
        W::Call(virtual_call(LIST, "size", "()I", linker)?),
        W::LocalTee(INDEX),
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(ENTRIES),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Sub,
        W::Call(virtual_call(
            LIST,
            "remove",
            "(I)Ljava/lang/Object;",
            linker,
        )?),
        W::Else,
    ]);
    field(loader, URL_PATH, LOADER_LOCAL, code);
    code.push(W::LocalSet(URLS_LOCAL));
    field(class, NEXT, 0, code);
    code.extend([
        W::LocalTee(INDEX),
        W::LocalGet(URLS_LOCAL),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(2),
        W::LocalGet(0),
        cast(class),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::StructSet {
            struct_type_index: class,
            field_index: NEXT,
        },
        W::LocalGet(URLS_LOCAL),
        cast(array),
        W::LocalGet(INDEX),
        W::ArrayGet(array),
    ]);
    code.push(W::End);
    code.extend([W::LocalTee(CANDIDATE), W::RefIsNull, W::BrIf(0)]);
    // URLClassPath uses a fragment-free search key. Preserve the URL
    // object itself for getURLs() and for the defining code source.
    code.extend([
        W::LocalGet(CANDIDATE),
        W::Call(address),
        W::LocalTee(BASE_ADDRESS),
        W::I32Const(i32::from(b'#')),
        W::Call(virtual_call(Builtin::String, "indexOf", "(I)I", linker)?),
        W::LocalTee(INDEX),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(BASE_ADDRESS),
        W::I32Const(0),
        W::LocalGet(INDEX),
        W::Call(virtual_call(
            Builtin::String,
            "substring",
            "(II)Ljava/lang/String;",
            linker,
        )?),
        W::LocalSet(BASE_ADDRESS),
        W::End,
    ]);
    if linker.classes.separate_application_loader() {
        // The Boot nested: URL exposes the archive bytes. Only a jar:
        // URL with an entry separator selects the nested search path.
        code.extend([
            W::LocalGet(BASE_ADDRESS),
            W::Call(concat::word("nested:/deployment/!", linker)),
            W::Call(starts_with),
            W::BrIf(0),
        ]);
    }
    // URLClassPath visits each search root once. Distinct roots may
    // legitimately resolve a relative name to the same entry.
    field(class, SEEN, 0, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, SEEN, 0, code);
    code.extend([
        W::LocalGet(BASE_ADDRESS),
        W::Call(virtual_call(
            LIST,
            "contains",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::BrIf(1),
    ]);
    field(class, SEEN, 0, code);
    code.extend([
        W::LocalGet(BASE_ADDRESS),
        W::Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", linker)?),
        W::Drop,
        W::End,
    ]);
    let ends_with = virtual_call(Builtin::String, "endsWith", "(Ljava/lang/String;)Z", linker)?;
    let chars = linker.classes.load("[C")?;
    let string = linker.runtime_string();
    let web = linker.web_payload.is_some();
    if web {
        store(class, WEB_SOURCE, W::RefNull(NULL_REF), code);
    }
    // Normalize only default-handler deployment URLs. Keep the original
    // URL for the code source of a directory, including a JAR subdirectory.
    code.extend([
        W::LocalGet(BASE_ADDRESS),
        W::Call(concat::word("jar:unjw:/deployment", linker)),
        W::Call(starts_with),
    ]);
    let url = linker.classes.load_builtin(Builtin::Url);
    field(url, super::super::url::HANDLER, CANDIDATE, code);
    code.extend([
        W::RefIsNull,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(BASE_ADDRESS),
    ]);
    code.extend(standard::backing(string, chars));
    code.extend([
        W::I32Const(if web {
            crate::wasm::archive_runtime::url::WEB_LOADER_ROOT
        } else {
            crate::wasm::archive_runtime::url::LOADER_ROOT
        }),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::UrlText)),
        W::LocalTee(BASE_ADDRESS),
        cast(chars),
        W::ArrayLen,
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(BASE_ADDRESS),
        cast(chars),
        W::StructNew(string),
        W::LocalSet(BASE_ADDRESS),
    ]);
    if web {
        // Keep the original ServletContext URL for ProtectionDomain.
        code.extend([
            W::LocalGet(BASE_ADDRESS),
            W::Call(concat::word("unjw:/deployment/WEB-INF/", linker)),
            W::Call(starts_with),
            W::If(BlockType::Empty),
        ]);
        store(class, WEB_SOURCE, W::LocalGet(CANDIDATE), code);
        code.push(W::End);
    }
    code.push(W::End);
    if !linker.classes.manifest_links().is_empty() {
        push_dependencies(BASE_ADDRESS, ENTRIES, linker, code)?;
    }
    field(class, NAME, 0, code);
    code.push(W::LocalSet(NAME_LOCAL));
    nonnull(NAME_LOCAL, linker, code);
    // Mounted files live outside the deployment index. Directory roots
    // supply the code source directly, while JARs use JarURLConnection.
    let url_instance = linker.builtin_instance(Builtin::Url);
    let init = constructor(class, Builtin::Url, "(Ljava/lang/String;)V", url_instance, linker)?;
    code.extend([
        W::LocalGet(BASE_ADDRESS),
        W::Call(concat::word("file:", linker)),
        W::Call(starts_with),
    ]);
    field(url, super::super::url::HANDLER, CANDIDATE, code);
    code.extend([
        W::RefIsNull,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(BASE_ADDRESS),
        W::Call(concat::word("/", linker)),
        W::Call(ends_with),
        W::If(BlockType::Empty),
    ]);
    code.extend(standard::text(BASE_ADDRESS, string, chars));
    code.extend(standard::text(NAME_LOCAL, string, chars));
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::MountedDirectoryResource)),
        W::LocalTee(ENTRIES),
        W::RefIsNull,
        W::BrIf(2),
    ]);
    store(class, ROOT, W::LocalGet(CANDIDATE), code);
    code.extend([
        W::StructNewDefault(url_instance),
        W::LocalTee(CANDIDATE),
        W::LocalGet(ENTRIES),
        cast(chars),
        W::StructNew(string),
        W::Call(init),
    ]);
    store(class, PENDING, W::LocalGet(CANDIDATE), code);
    code.extend([W::LocalGet(CANDIDATE), W::Return, W::End]);
    store(class, ROOT, W::RefNull(NULL_REF), code);
    let runtime = linker.classes.target_release() > 8;
    let mounted = linker.import(Import::MountedJarResource);
    // Open the root first. Dependencies must be queued even when the
    // current archive does not contain the requested entry.
    use crate::wasm::bytecode::zip_reader::Class as Zip;
    let close = virtual_call(Builtin::ZipReader(Zip::File), "close", "()V", linker)?;
    code.extend([W::RefNull(NULL_REF), W::LocalSet(FILE)]);
    exceptions::open_catch(code);
    code.extend([
        W::StructNewDefault(url_instance),
        W::LocalTee(ENTRIES),
    ]);
    code.extend(standard::text(BASE_ADDRESS, string, chars));
    code.push(W::Call(concat::word("", linker)));
    code.extend(standard::backing(string, chars));
    code.extend([W::Call(mounted), cast(chars), W::StructNew(string)]);
    if runtime {
        code.extend([W::Call(concat::word("#runtime", linker)), W::Call(linker.concatenate_strings(2))]);
    }
    code.extend([
        W::Call(init),
        W::LocalGet(ENTRIES),
        W::Call(virtual_call(Builtin::Url, "openConnection", "()Ljava/net/URLConnection;", linker)?),
        W::LocalTee(ENTRIES),
        W::I32Const(0),
        W::Call(virtual_call(Builtin::UrlConnection, "setUseCaches", "(Z)V", linker)?),
        W::LocalGet(ENTRIES),
        W::Call(virtual_call(Builtin::JarUrlConnection, "getJarFile", "()Ljava/util/jar/JarFile;", linker)?),
        W::LocalSet(FILE),
    ]);
    mounted_dependencies(class, CANDIDATE, FILE, INDEX, linker, code)?;
    code.extend([
        W::LocalGet(FILE),
        W::LocalGet(NAME_LOCAL),
        W::Call(virtual_call(Builtin::ZipReader(Zip::JarFile), "getJarEntry", "(Ljava/lang/String;)Ljava/util/jar/JarEntry;", linker)?),
        W::LocalSet(ENTRIES),
        W::LocalGet(FILE),
        W::Call(close),
        W::RefNull(NULL_REF),
        W::LocalSet(FILE),
        W::LocalGet(ENTRIES),
        W::RefIsNull,
        W::BrIf(3),
    ]);
    if runtime {
        // Expose the physical entry to callers, without the private selector.
        code.extend([
            W::LocalGet(ENTRIES),
            W::Call(virtual_call(Builtin::ZipReader(Zip::JarEntry), "getRealName", STRING, linker)?),
            W::LocalSet(NAME_LOCAL),
        ]);
    }
    code.extend([W::StructNewDefault(url_instance), W::LocalTee(CANDIDATE)]);
    code.extend(standard::text(BASE_ADDRESS, string, chars));
    code.extend(standard::text(NAME_LOCAL, string, chars));
    code.extend([W::Call(mounted), cast(chars), W::StructNew(string), W::Call(init)]);
    store(class, PENDING, W::LocalGet(CANDIDATE), code);
    code.extend([W::LocalGet(CANDIDATE), W::Return]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(CANDIDATE),
        W::LocalGet(FILE),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FILE),
        W::Call(close),
        W::End,
        W::LocalGet(CANDIDATE),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(Builtin::IOException))),
        W::BrIf(1),
        W::LocalGet(CANDIDATE),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(BASE_ADDRESS),
        W::Call(concat::word("jar:", linker)),
        W::Call(starts_with),
        W::LocalGet(BASE_ADDRESS),
        W::Call(concat::word("/", linker)),
        W::Call(ends_with),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    store(class, ROOT, W::LocalGet(CANDIDATE), code);
    resolve_directory(
        Import::JarLoaderResource,
        BASE_ADDRESS,
        NAME_LOCAL,
        string,
        chars,
        linker,
        code,
    );
    code.extend([
        W::LocalGet(BASE_ADDRESS),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(NAME_LOCAL),
        cast(chars),
        W::StructNew(string),
        W::LocalSet(NAME_LOCAL),
        W::LocalGet(BASE_ADDRESS),
        cast(chars),
        W::StructNew(string),
        W::Else,
    ]);
    store(class, ROOT, W::RefNull(NULL_REF), code);
    if web {
        // WEB-INF/classes is a directory even though the index treats
        // it as an application unit. It has no library manifest.
        code.extend([
            W::LocalGet(BASE_ADDRESS),
            W::Call(concat::word("unjw:/deployment/WEB-INF/classes/", linker)),
            W::Call(linker.string_equals()),
            W::If(BlockType::Empty),
        ]);
        store(class, ROOT, W::LocalGet(CANDIDATE), code);
        code.push(W::End);
    }
    archive_prefix(BASE_ADDRESS, linker, code);
    code.extend([
        W::End,
        W::StructSet {
            struct_type_index: class,
            field_index: PREFIX,
        },
    ]);
    code.extend([
        W::LocalGet(0),
        cast(class),
        W::LocalGet(NAME_LOCAL),
        W::RefNull(NULL_REF),
        W::I32Const(i32::from(APPLICATION)),
        W::I32Const(0),
        W::Call(linker.indexed_resources(Lookup::All)),
        W::StructSet {
            struct_type_index: class,
            field_index: CANDIDATES,
        },
        W::Br(0),
        W::End,
        W::End,
    ]);
    store(class, EXHAUSTED, W::I32Const(1), code);
    code.push(W::RefNull(NULL_REF));
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD, // mounted JarFile
        PAYLOAD, // manifest or Class-Path
        PAYLOAD, // tokenizer
        PAYLOAD, // pending URLs
        PAYLOAD, // child URL
    ])
}

fn resolve_directory<R: Read + Seek>(
    import: Import,
    base: u32,
    name: u32,
    string: u32,
    chars: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::LocalGet(base));
    code.extend(standard::backing(string, chars));
    code.push(W::LocalGet(name));
    code.extend(standard::backing(string, chars));
    code.extend([
        W::Call(linker.import(import)),
        W::LocalSet(name),
        W::LocalSet(base),
    ]);
}

fn publish<R: Read + Seek>(
    class: u32,
    candidate: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    super::super::url::mark_zip_resource(candidate, scratch, linker, code)?;
    store(class, PENDING, W::LocalGet(candidate), code);
    code.extend([W::LocalGet(candidate), W::Return]);
    Ok(())
}

// JarLoader creates its base URL from components, then resolves each encoded
// entry through the supplied handler. Directory URLs retain their own handler.
fn apply_jar_handler<R: Read + Seek>(
    cursor: u32,
    owner: u32,
    candidate: u32,
    root: u32,
    handler: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const ENTRY_URL: u32 = 8;
    let loader = linker.classes.load_builtin(LOADER);
    let url = linker.builtin_instance(Builtin::Url);
    let base_init = constructor(
        cursor,
        Builtin::Url,
        "(Ljava/lang/String;Ljava/lang/String;ILjava/lang/String;Ljava/net/URLStreamHandler;)V",
        url,
        linker,
    )?;
    let relative_init = constructor(
        cursor,
        Builtin::Url,
        "(Ljava/net/URL;Ljava/lang/String;Ljava/net/URLStreamHandler;)V",
        url,
        linker,
    )?;
    let substring = virtual_call(
        Builtin::String,
        "substring",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    code.push(W::Block(BlockType::Empty));
    field(cursor, ROOT, 0, code);
    code.extend([W::RefIsNull, W::I32Eqz, W::BrIf(0)]);
    field(loader, JAR_HANDLER, owner, code);
    code.extend([W::LocalTee(handler), W::RefIsNull, W::BrIf(0)]);
    for (method, text) in [("startsWith", "jar:"), ("endsWith", "!/")] {
        field(cursor, PREFIX, 0, code);
        code.extend([
            W::Call(concat::word(text, linker)),
            W::Call(virtual_call(
                Builtin::String,
                method,
                "(Ljava/lang/String;)Z",
                linker,
            )?),
            W::I32Eqz,
            W::BrIf(0),
        ]);
    }
    exceptions::open_catch(code);
    code.extend([
        W::StructNewDefault(url),
        W::LocalTee(root),
        W::Call(concat::word("jar", linker)),
        W::Call(concat::word("", linker)),
        W::I32Const(-1),
    ]);
    field(cursor, PREFIX, 0, code);
    code.extend([
        W::I32Const(4),
        W::Call(substring),
        W::LocalGet(handler),
        W::Call(base_init),
        W::StructNewDefault(url),
        W::LocalTee(ENTRY_URL),
        W::LocalGet(root),
        W::LocalGet(candidate),
        W::Call(virtual_call(
            Builtin::Url,
            "toExternalForm",
            STRING,
            linker,
        )?),
    ]);
    field(cursor, PREFIX, 0, code);
    code.extend([
        W::Call(virtual_call(Builtin::String, "length", "()I", linker)?),
        W::Call(substring),
        W::LocalGet(handler),
        W::Call(relative_init),
    ]);
    // Class loading constructs the URL too, but obtains the class bytes
    // and manifest directly from the original archive entry.
    field(cursor, CLASS_BYTES, 0, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ENTRY_URL),
        W::LocalSet(candidate),
        W::End,
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    // URLClassPath skips entries whose resource URL could not be built.
    code.extend([
        W::LocalTee(ENTRY_URL),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(Builtin::IOException))),
        W::BrIf(1),
        W::LocalGet(ENTRY_URL),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    Ok(())
}

fn push_dependencies<R: Read + Seek>(
    base: u32,
    stack: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::archive_runtime::web;
    let add = virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", linker)?;
    let equal = linker.string_equals();
    code.push(W::Block(BlockType::Empty));
    for (origin, children) in linker.classes.manifest_links().clone() {
        let address = web::deployment_address(Some(&origin));
        code.extend([
            W::LocalGet(base),
            W::Call(concat::word(&address, linker)),
            W::Call(equal),
            W::If(BlockType::Empty),
        ]);
        // Push in reverse manifest order. The cursor checks SEEN when
        // popping, including for single-result lookups through cycles.
        for child in children.iter().rev() {
            let address = if child.ends_with('/') {
                web::resource_address(Some(child), "")
            } else {
                web::deployment_address(Some(child))
            };
            code.push(W::LocalGet(stack));
            super::super::url::location_url(&address, linker, code);
            code.extend([W::Call(add), W::Drop]);
        }
        code.extend([W::Br(1), W::End]);
    }
    code.push(W::End);
    Ok(())
}

// Resolve the complete attribute before publishing any child. A malformed
// URL invalidates this root, including siblings preceding the bad token.
fn mounted_dependencies<R: Read + Seek>(
    class: u32,
    root: u32,
    file: u32,
    index: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::zip_reader::Class as Zip;
    let path = file + 1;
    let tokens = file + 2;
    let pending = file + 3;
    let child = file + 4;
    let tokenizer = Builtin::Collections(collections::Class::StringTokenizer);
    let instance = linker.builtin_instance(tokenizer);
    let url = linker.builtin_instance(Builtin::Url);
    let array = linker.classes.load(URLS)?;
    code.extend([
        W::Block(BlockType::Empty),
        W::LocalGet(file),
        W::Call(virtual_call(Builtin::ZipReader(Zip::JarFile), "getManifest", "()Ljava/util/jar/Manifest;", linker)?),
        W::LocalTee(path),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(path),
        W::Call(virtual_call(Builtin::ZipReader(Zip::Manifest), "getMainAttributes", "()Ljava/util/jar/Attributes;", linker)?),
        W::Call(concat::word("Class-Path", linker)),
        W::Call(virtual_call(Builtin::ZipReader(Zip::Attributes), "getValue", "(Ljava/lang/String;)Ljava/lang/String;", linker)?),
        W::LocalTee(path),
        W::RefIsNull,
        W::BrIf(0),
        W::StructNewDefault(instance),
        W::LocalTee(tokens),
        W::LocalGet(path),
        W::Call(constructor(class, tokenizer, "(Ljava/lang/String;)V", instance, linker)?),
        W::LocalGet(tokens),
        W::Call(virtual_call(tokenizer, "countTokens", "()I", linker)?),
        W::ArrayNewDefault(array),
        W::LocalSet(pending),
        W::I32Const(0),
        W::LocalSet(index),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(tokens),
        W::Call(virtual_call(tokenizer, "hasMoreTokens", "()Z", linker)?),
        W::I32Eqz,
        W::BrIf(1),
        W::StructNewDefault(url),
        W::LocalTee(child),
        W::LocalGet(root),
        W::LocalGet(tokens),
        W::Call(virtual_call(tokenizer, "nextToken", STRING, linker)?),
        W::Call(constructor(class, Builtin::Url, "(Ljava/net/URL;Ljava/lang/String;)V", url, linker)?),
        W::LocalGet(child),
        W::Call(virtual_call(Builtin::Url, "getProtocol", STRING, linker)?),
        W::Call(concat::word("file", linker)),
        W::Call(linker.string_equals()),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(pending),
        cast(array),
        W::LocalGet(index),
        W::LocalGet(child),
        W::ArraySet(array),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::Br(0),
        W::End,
        W::End,
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::I32Eqz,
        W::BrIf(1),
    ]);
    field(class, DEPENDENCIES, 0, code);
    code.extend([
        W::LocalGet(pending),
        cast(array),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(index),
        W::ArrayGet(array),
        W::Call(virtual_call(LIST, "add", "(Ljava/lang/Object;)Z", linker)?),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}
