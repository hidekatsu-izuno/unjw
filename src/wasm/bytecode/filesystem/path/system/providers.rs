use super::*;
use crate::wasm::{
    archive_runtime::{filesystem::path as path_abi, uri as uri_abi},
    bytecode::{http, resource, services},
};
use wasm_encoder::HeapType;

const PROVIDER_CLASS: Builtin = Builtin::NioPath(Provider);
const SERVICE_CLASS: Builtin = Builtin::Services(services::Class::Loader);
const URI: Builtin = Builtin::Http(http::Class::Uri);
const ITERATE: &str = "()Ljava/util/Iterator;";
const LOAD: &str = "(Ljava/lang/Class;Ljava/lang/ClassLoader;)Ljava/util/ServiceLoader;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum UriDispatch {
    Path(u16),
    Open,
    Create(bool),
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum UriOperation {
    Path,
    Open,
    Create,
}

pub(super) fn select<R: Read + Seek>(
    dispatch: UriDispatch,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let parameter_count = match dispatch {
        UriDispatch::Create(loader) => 2 + u32::from(loader),
        _ => 1,
    };
    let scheme = parameter_count;
    let normalized = scheme + 1;
    let iterator = normalized + 1;
    let entry = iterator + 1;
    let detail = entry + 1;
    let (method, descriptor) = match dispatch {
        UriDispatch::Path(_) => ("getPath", URI_PATH),
        UriDispatch::Open => ("getFileSystem", URI_FS),
        UriDispatch::Create(_) => ("newFileSystem", URI_NEW_FS),
    };
    let call = virtual_call(PROVIDER_CLASS, method, descriptor, linker)?;
    nonnull(0, linker, code);
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(URI, "getScheme", STRING, linker)?),
        W::LocalSet(scheme),
    ]);
    if matches!(dispatch, UriDispatch::Path(_)) {
        code.extend([W::LocalGet(scheme), W::RefIsNull, W::If(BlockType::Empty)]);
        code.extend([
            W::Call(concat::word("Missing scheme", linker)),
            W::LocalSet(detail),
        ]);
        message_error(Builtin::IllegalArgumentException, detail, linker, code);
        code.push(W::End);
    } else if matches!(dispatch, UriDispatch::Open) && linker.classes.target_release() >= 17 {
        code.extend([
            W::LocalGet(scheme),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(virtual_call(URI, "toString", STRING, linker)?),
            W::LocalSet(detail),
        ]);
        message_error(Builtin::IllegalArgumentException, detail, linker, code);
        code.push(W::End);
    } else {
        nonnull(scheme, linker, code);
    }
    code.push(W::LocalGet(scheme));
    lower_scheme(linker, code)?;
    code.push(W::LocalSet(normalized));
    if matches!(dispatch, UriDispatch::Path(_)) {
        code.extend([
            W::LocalGet(normalized),
            W::Call(concat::word("file", linker)),
            W::Call(linker.string_equals()),
            W::If(BlockType::Empty),
        ]);
        default_provider(linker, code);
        code.extend([W::LocalGet(0), W::Call(call), W::Return, W::End]);
    }
    let lookup = ProviderLookup {
        env: matches!(dispatch, UriDispatch::Create(_)).then_some(1),
        call,
        normalized: Some(normalized),
        iterator,
        entry,
        caught: detail,
    };
    lookup.search(
        matches!(dispatch, UriDispatch::Create(true)).then_some(2),
        linker,
        code,
    )?;
    let (error, suffix) = if matches!(dispatch, UriDispatch::Path(_)) {
        (FileSystemNotFound, "\" not installed")
    } else {
        (ProviderNotFound, "\" not found")
    };
    code.extend([
        W::Call(concat::word("Provider \"", linker)),
        W::LocalGet(scheme),
        W::Call(concat::word(suffix, linker)),
        W::Call(linker.concatenate_strings(3)),
        W::LocalSet(detail),
    ]);
    message_error(Builtin::NioPath(error), detail, linker, code);
    Ok(vec![PAYLOAD; 5])
}

pub(super) fn open_path<R: Read + Seek>(
    env: bool,
    loader: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(0, linker, code);
    let count = 1 + u32::from(env) + u32::from(loader);
    let environment = if env {
        1
    } else {
        let (owner, name) = if linker.classes.target_release() >= 13 {
            (collections::Class::Map, "of")
        } else {
            (collections::Class::Collections, "emptyMap")
        };
        code.extend([
            W::Call(static_call(
                Builtin::Collections(owner),
                name,
                "()Ljava/util/Map;",
                linker,
            )?),
            W::LocalSet(count),
        ]);
        count
    };
    let iterator = count + u32::from(!env);
    let detail = iterator + 2;
    let lookup = ProviderLookup {
        env: Some(environment),
        call: virtual_call(PROVIDER_CLASS, "newFileSystem", PATH_ENV, linker)?,
        normalized: None,
        iterator,
        entry: iterator + 1,
        caught: detail,
    };
    lookup.search(loader.then_some(count - 1), linker, code)?;
    code.extend([
        W::Call(concat::word("Provider not found", linker)),
        W::LocalSet(detail),
    ]);
    message_error(Builtin::NioPath(ProviderNotFound), detail, linker, code);
    Ok(vec![PAYLOAD; 3 + usize::from(!env)])
}

struct ProviderLookup {
    env: Option<u32>,
    call: u32,
    // Paths are offered to every provider. Only URI lookups filter by scheme.
    normalized: Option<u32>,
    iterator: u32,
    entry: u32,
    caught: u32,
}

impl ProviderLookup {
    fn search<R: Read + Seek>(
        &self,
        loader: Option<u32>,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let iterator = self.iterator;
        code.extend([
            W::Call(static_call(
                PROVIDER_CLASS,
                "installedProviders",
                LIST,
                linker,
            )?),
            W::Call(virtual_call(
                Builtin::Collections(collections::Class::List),
                "iterator",
                ITERATE,
                linker,
            )?),
            W::LocalSet(iterator),
        ]);
        self.scan(linker, code)?;
        if let Some(loader) = loader {
            code.extend([
                W::LocalGet(loader),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            let provider = linker.classes.load_builtin(PROVIDER_CLASS);
            code.extend([
                W::Call(linker.class_mirror(provider).1),
                W::LocalGet(loader),
                W::Call(static_call(SERVICE_CLASS, "load", LOAD, linker)?),
                W::Call(virtual_call(SERVICE_CLASS, "iterator", ITERATE, linker)?),
                W::LocalSet(iterator),
            ]);
            self.scan(linker, code)?;
            code.push(W::End);
        }
        Ok(())
    }

    fn scan<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        // Path lookup probes multiple providers. A URI scheme already
        // identifies the provider, so propagate its failure to the caller.
        let recover = self.env.is_some() && self.normalized.is_none();
        let iterator = Builtin::Collections(collections::Class::Iterator);
        code.extend([
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(self.iterator),
            W::Call(virtual_call(iterator, "hasNext", BOOL, linker)?),
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(self.iterator),
            W::Call(virtual_call(
                iterator,
                "next",
                "()Ljava/lang/Object;",
                linker,
            )?),
            W::LocalSet(self.entry),
        ]);
        if let Some(normalized) = self.normalized {
            code.extend([
                W::LocalGet(self.entry),
                W::Call(virtual_call(PROVIDER_CLASS, "getScheme", STRING, linker)?),
                W::LocalTee(self.caught),
                W::RefIsNull,
                W::BrIf(0),
                W::LocalGet(self.caught),
            ]);
            lower_scheme(linker, code)?;
            code.extend([
                W::LocalGet(normalized),
                W::Call(linker.string_equals()),
                W::If(BlockType::Empty),
            ]);
        }
        if recover {
            exceptions::open_catch(code);
        }
        code.extend([W::LocalGet(self.entry), W::LocalGet(0)]);
        if let Some(env) = self.env {
            code.push(W::LocalGet(env));
        }
        code.extend([W::Call(self.call), W::Return]);
        if recover {
            exceptions::close_catch(code);
            code.push(W::LocalTee(self.caught));
            let unsupported = linker.exception(Builtin::UnsupportedOperationException);
            linker.type_test(unsupported, code);
            code.extend([
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(self.caught),
                W::Throw(exceptions::TAG),
                W::End,
            ]);
        }
        if self.normalized.is_some() {
            code.push(W::End);
        }
        code.extend([W::Br(0), W::End, W::End]);
        Ok(())
    }
}

pub(super) fn local_uri<R: Read + Seek>(
    operation: UriOperation,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let path = matches!(operation, UriOperation::Path);
    let temp = if matches!(operation, UriOperation::Create) {
        3
    } else {
        2
    };
    let status = temp + 1;
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    nonnull(1, linker, code);
    http::uri::read_text(1, linker, code)?;
    code.extend([
        W::I32Const(i32::from(!path)),
        W::Call(linker.import(Import::FileUriPath)),
        W::LocalSet(temp),
        W::LocalTee(status),
        W::I32Const(uri_abi::FILE_NULL_SCHEME),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::NullPointerException),
    ));
    code.extend([
        W::End,
        W::LocalGet(status),
        W::I32Const(uri_abi::FILE_OK),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::LocalGet(temp),
        cast(chars),
        W::StructNew(string),
        W::LocalSet(temp),
    ]);
    message_error(Builtin::IllegalArgumentException, temp, linker, code);
    code.push(W::End);
    let mut locals = vec![PAYLOAD, ValType::I32];
    match operation {
        UriOperation::Open => default_file_system(linker, code),
        UriOperation::Create => {
            let class = linker.exception(Builtin::NioPath(FileSystemAlreadyExists));
            code.extend(exceptions::throw_new(class));
        }
        UriOperation::Path => {
            let layout = super::super::Layout::new(linker)?;
            code.extend([
                W::LocalGet(temp),
                cast(chars),
                W::StructNew(string),
                W::RefNull(HeapType::Concrete(chars)),
            ]);
            layout.new_path(temp, status, linker, code);
            locals.extend([PAYLOAD, PAYLOAD]);
        }
    }
    Ok(locals)
}

pub(super) fn path_uri<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::NioPath(Path),
            "toString",
            STRING,
            linker,
        )?),
    ]);
    code.extend(standard::backing(string, chars));
    code.extend([
        W::RefNull(HeapType::Concrete(chars)),
        W::I32Const(path_abi::TO_URI),
        W::I32Const(0),
        W::I32Const(0),
        W::Call(linker.import(Import::NioPathText)),
        cast(chars),
        W::StructNew(string),
    ]);
    http::uri::from_text(linker, code);
    Ok(Vec::new())
}

fn lower_scheme<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend(standard::backing(string, chars));
    code.extend([
        W::Call(linker.import(Import::NioSchemeLowercase)),
        cast(chars),
        W::StructNew(string),
    ]);
    Ok(())
}

fn message_error<R: Read + Seek>(
    error: Builtin,
    detail: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(exceptions::new_throwable(
        linker.exception(error),
        W::RefNull(NULL_REF),
        W::LocalGet(detail),
        false,
    ));
    code.push(W::Throw(exceptions::TAG));
}

pub(super) fn installed<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use collections::Class::{
        ArrayList, Collections, HashSet, Iterator, List, Set, UnmodifiableList,
    };
    const RESULT: u32 = 0;
    const SCHEMES: u32 = 1;
    const SERVICES: u32 = 2;
    const ENTRY: u32 = 3;
    const ERROR: u32 = 4;
    const ADD: &str = "(Ljava/lang/Object;)Z";
    const ITERATE: &str = "()Ljava/util/Iterator;";
    const WRAP: &str = "(Ljava/util/List;)Ljava/util/List;";
    const LOAD: &str = "(Ljava/lang/Class;Ljava/lang/ClassLoader;)Ljava/util/ServiceLoader;";

    let global =
        linker.filesystem_singleton(Singleton::Installed, Builtin::Collections(UnmodifiableList));
    let loading = linker.loading_filesystem_providers();
    code.extend([
        W::GlobalGet(global),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::GlobalGet(global),
        W::Return,
        W::End,
        W::GlobalGet(loading),
        W::If(BlockType::Empty),
        W::Call(concat::word(
            "Circular loading of installed providers detected",
            linker,
        )),
        W::LocalSet(ERROR),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::Error),
        W::RefNull(NULL_REF),
        W::LocalGet(ERROR),
        false,
    ));
    code.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::I32Const(1),
        W::GlobalSet(loading),
    ]);
    exceptions::open_catch(code);

    let provider = Builtin::NioPath(Provider);
    let loader = Builtin::Services(services::Class::Loader);
    let (list, init_list) = constructor(Builtin::Collections(ArrayList), "()V", linker)?;
    let (set, init_set) = constructor(Builtin::Collections(HashSet), "()V", linker)?;
    let add_list = virtual_call(Builtin::Collections(List), "add", ADD, linker)?;
    let add_set = virtual_call(Builtin::Collections(Set), "add", ADD, linker)?;
    let (mounts, init_mounts) = constructor(
        Builtin::Collections(collections::Class::HashMap),
        "()V",
        linker,
    )?;
    let class = linker.classes.load_builtin(provider);
    let mirror = linker.class_mirror(class).1;
    code.extend([
        W::StructNewDefault(list),
        W::LocalTee(RESULT),
        W::Call(init_list),
        W::LocalGet(RESULT),
    ]);
    default_provider(linker, code);
    code.extend([
        W::Call(add_list),
        W::Drop,
        W::StructNewDefault(set),
        W::LocalTee(SCHEMES),
        W::Call(init_set),
        W::LocalGet(SCHEMES),
        W::Call(concat::word("file", linker)),
        W::Call(add_set),
        W::Drop,
        W::StructNewDefault(mounts),
        W::LocalTee(ENTRY),
        W::Call(init_mounts),
        W::LocalGet(RESULT),
        W::LocalGet(ENTRY),
        W::StructNew(linker.builtin_instance(Builtin::NioPath(ZipProvider))),
        W::Call(add_list),
        W::Drop,
        W::LocalGet(SCHEMES),
        W::Call(concat::word("jar", linker)),
        W::Call(add_set),
        W::Drop,
    ]);
    if linker.classes.target_release() >= 11 {
        code.extend([
            W::LocalGet(RESULT),
            W::StructNewDefault(linker.builtin_instance(Builtin::NioPath(JrtProvider))),
            W::Call(add_list),
            W::Drop,
            W::LocalGet(SCHEMES),
            W::Call(concat::word("jrt", linker)),
            W::Call(add_set),
            W::Drop,
        ]);
    }
    code.extend([
        W::Call(mirror),
        W::Call(linker.loader(resource::SYSTEM)),
        W::Call(static_call(loader, "load", LOAD, linker)?),
        W::Call(virtual_call(loader, "iterator", ITERATE, linker)?),
        W::LocalSet(SERVICES),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(SERVICES),
        W::Call(virtual_call(
            Builtin::Collections(Iterator),
            "hasNext",
            BOOL,
            linker,
        )?),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(SERVICES),
        W::Call(virtual_call(
            Builtin::Collections(Iterator),
            "next",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::LocalTee(ENTRY),
        W::Call(virtual_call(provider, "getScheme", STRING, linker)?),
    ]);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend(standard::backing(string, chars));
    code.extend([
        W::Call(linker.import(Import::NioSchemeLowercase)),
        cast(chars),
        W::StructNew(string),
        W::LocalSet(ERROR),
        W::LocalGet(SCHEMES),
        W::LocalGet(ERROR),
        W::Call(add_set),
        W::If(BlockType::Empty),
    ]);
    linker.publish_shared_object(ENTRY, code);
    code.extend([
        W::LocalGet(RESULT),
        W::LocalGet(ENTRY),
        W::Call(add_list),
        W::Drop,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(RESULT),
        W::Call(static_call(
            Builtin::Collections(Collections),
            "unmodifiableList",
            WRAP,
            linker,
        )?),
        W::GlobalSet(global),
        W::I32Const(0),
        W::GlobalSet(loading),
        W::GlobalGet(global),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(ERROR),
        W::I32Const(0),
        W::GlobalSet(loading),
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
    ]);
    Ok(vec![PAYLOAD; 5])
}
