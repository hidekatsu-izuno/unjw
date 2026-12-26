//! ResourceBundle.Control policies and candidate enumeration.
use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        Value,
        collections::{list, set::call},
        documents::nonnull,
        link::NULL_REF,
        standard,
    },
};

pub(super) const CONTROL: Builtin = Builtin::Collections(BundleControl);
const LOCALE: Builtin = Builtin::Collections(Locale);
pub(super) const NEEDS_RELOAD: &str = "(Ljava/lang/String;Ljava/util/Locale;Ljava/lang/String;Ljava/lang/ClassLoader;Ljava/util/ResourceBundle;J)Z";
const FORMATS: [&str; 3] = ["FORMAT_DEFAULT", "FORMAT_CLASS", "FORMAT_PROPERTIES"];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init,
    Factory(bool),
    Formats,
    Candidates,
    Fallback,
    Ttl,
    BundleName,
    ResourceName,
    NewBundle,
    NeedsReload,
}

fn static_method<R: Read + Seek>(
    owner: &str,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        0,
        &MethodRef {
            class: owner.into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}

pub(in crate::wasm::bytecode) fn format_list<R: Read + Seek>(
    field: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    if field != "FORMAT_PROPERTIES" {
        code.push(W::Call(concat::word("java.class", linker)));
    }
    if field != "FORMAT_CLASS" {
        code.push(W::Call(concat::word("java.properties", linker)));
    }
    code.extend([
        W::ArrayNewFixed {
            array_type_index: array,
            array_size: if field == "FORMAT_DEFAULT" { 2 } else { 1 },
        },
        W::Call(static_method(
            "java/util/Arrays",
            "asList",
            "([Ljava/lang/Object;)Ljava/util/List;",
            linker,
        )?),
        W::Call(static_method(
            "java/util/Collections",
            "unmodifiableList",
            "(Ljava/util/List;)Ljava/util/List;",
            linker,
        )?),
    ]);
    Ok(())
}

impl Method {
    pub(super) fn access(self) -> u16 {
        match self {
            Self::Init => PROTECTED,
            Self::Factory(_) => PUBLIC | STATIC | FINAL,
            Self::ResourceName => PUBLIC | FINAL,
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        if !matches!(self, Self::Init | Self::Factory(_)) {
            nonnull(1, linker, code);
            if !matches!(self, Self::Formats) {
                nonnull(2, linker, code);
            }
        }
        match self {
            Self::Init => {
                let field = linker.object_constant(CONTROL, FORMATS[0]).index;
                code.extend([
                    W::Call(linker.initialize(class)),
                    W::LocalGet(0),
                    cast(class),
                    W::GlobalGet(field),
                    set(class, 0),
                ]);
            }
            Self::Factory(no_fallback) => {
                nonnull(0, linker, code);
                let equals = call(linker, List, "equals", "(Ljava/lang/Object;)Z")?;
                code.push(W::Call(linker.initialize(class)));
                for name in FORMATS {
                    let formats = linker.object_constant(CONTROL, name).index;
                    let key = format!("java/util/ResourceBundle$Control/{name}/{no_fallback}");
                    let singleton = linker.builtin_global(&key, Value::Ref(class));
                    code.extend([
                        W::LocalGet(0),
                        W::GlobalGet(formats),
                        W::Call(equals),
                        W::If(BlockType::Empty),
                        W::GlobalGet(singleton),
                        W::RefIsNull,
                        W::If(BlockType::Empty),
                        W::GlobalGet(formats),
                        W::I32Const(i32::from(no_fallback)),
                        W::StructNew(class),
                        W::GlobalSet(singleton),
                        W::End,
                        W::GlobalGet(singleton),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend(exceptions::throw_new(
                    linker.exception(Builtin::IllegalArgumentException),
                ));
            }
            Self::Formats => code.extend(get(class, 0, 0)),
            Self::Fallback => {
                code.extend(get(class, 1, 0));
                code.extend([
                    W::If(BlockType::Empty),
                    W::RefNull(NULL_REF),
                    W::Return,
                    W::End,
                    W::LocalGet(2),
                    W::Call(static_method(
                        LOCALE.name(),
                        "getDefault",
                        "()Ljava/util/Locale;",
                        linker,
                    )?),
                    W::LocalTee(3),
                    W::Call(virtual_call(
                        LOCALE,
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        linker,
                    )?),
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                    W::LocalGet(3),
                    W::End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Ttl => code.push(W::I64Const(-2)),
            Self::ResourceName => code.extend([
                W::LocalGet(1),
                W::I32Const(46),
                W::I32Const(47),
                W::Call(virtual_call(
                    Builtin::String,
                    "replace",
                    "(CC)Ljava/lang/String;",
                    linker,
                )?),
                W::Call(concat::word(".", linker)),
                W::LocalGet(2),
                W::Call(linker.concatenate_strings(3)),
            ]),
            Self::BundleName => {
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                let locale = linker.classes.load_builtin(LOCALE);
                code.extend(standard::text(1, string, chars));
                code.extend([
                    W::LocalGet(2),
                    cast(locale),
                    W::Call(linker.import(Import::BundleName)),
                    W::StructNew(string),
                ]);
            }
            Self::Candidates => {
                let array = list::arrays(linker)?;
                let (list, init) =
                    constructor(class, Builtin::Collections(ArrayList), "()V", linker)?;
                let add = call(linker, ArrayList, "add", "(Ljava/lang/Object;)Z")?;
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                let locale = linker.classes.load_builtin(LOCALE);
                // The host returns (name, alias, locale) triples in parent-first order.
                code.extend(standard::text(1, string, chars));
                code.extend([
                    W::LocalGet(2),
                    cast(locale),
                    W::Call(concat::word("", linker)),
                    cast(string),
                    W::I32Const(0),
                    W::ArrayNewDefault(array),
                    W::Call(linker.import(if linker.classes.target_release() == 8 {
                        Import::BundleCandidates8
                    } else {
                        Import::BundleCandidates
                    })),
                    W::LocalTee(3),
                    cast(array),
                    W::ArrayLen,
                    W::LocalSet(4),
                    W::StructNewDefault(list),
                    W::LocalTee(5),
                    W::Call(init),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(4),
                    W::I32Eqz,
                    W::BrIf(1),
                    W::LocalGet(5),
                    W::LocalGet(3),
                    cast(array),
                    W::LocalGet(4),
                    W::I32Const(1),
                    W::I32Sub,
                    W::ArrayGet(array),
                    W::Call(add),
                    W::Drop,
                    W::LocalGet(4),
                    W::I32Const(3),
                    W::I32Sub,
                    W::LocalSet(4),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::LocalGet(5),
                ]);
                return Ok(vec![PAYLOAD, ValType::I32, PAYLOAD]);
            }
            Self::NeedsReload => return needs_reload(linker, code),
            Self::NewBundle => return load::loader::new_bundle(linker, code),
        }
        Ok(Vec::new())
    }
}

// The public toResourceName method only converts separators. The private
// lookup paths additionally reject URL-shaped bundle names before delegation.
pub(super) fn reject_url<R: Read + Seek>(
    name: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(name),
        W::Call(concat::word("://", linker)),
        W::Call(virtual_call(
            Builtin::String,
            "contains",
            "(Ljava/lang/CharSequence;)Z",
            linker,
        )?),
    ]);
    Ok(())
}

fn needs_reload<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    use crate::wasm::bytecode::zip_reader;
    const CONNECTION: u32 = 7;
    const MODIFIED: u32 = 8;
    for local in 3..=5 {
        nonnull(local, linker, code);
    }
    for suffix in ["class", "properties"] {
        code.extend([
            W::LocalGet(3),
            W::Call(concat::word(&format!("java.{suffix}"), linker)),
            W::Call(linker.string_equals()),
            W::If(BlockType::Empty),
            W::Call(concat::word(suffix, linker)),
            W::LocalSet(3),
            W::End,
        ]);
    }
    let connection = Builtin::UrlConnection;
    let jar = Builtin::JarUrlConnection;
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(4),
        W::LocalGet(0),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(
            CONTROL,
            "toBundleName",
            "(Ljava/lang/String;Ljava/util/Locale;)Ljava/lang/String;",
            linker,
        )?),
        W::LocalSet(CONNECTION),
    ]);
    nonnull(CONNECTION, linker, code);
    reject_url(CONNECTION, linker, code)?;
    code.extend([
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(CONNECTION),
        W::LocalGet(3),
        W::Call(virtual_call(
            CONTROL,
            "toResourceName",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            linker,
        )?),
        W::Call(virtual_call(
            Builtin::ClassLoader,
            "getResource",
            "(Ljava/lang/String;)Ljava/net/URL;",
            linker,
        )?),
        W::LocalTee(CONNECTION),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(CONNECTION),
        W::Call(virtual_call(
            Builtin::Url,
            "openConnection",
            "()Ljava/net/URLConnection;",
            linker,
        )?),
        W::LocalTee(CONNECTION),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CONNECTION),
        W::I32Const(0),
        W::Call(virtual_call(connection, "setUseCaches", "(Z)V", linker)?),
        W::LocalGet(CONNECTION),
    ]);
    let ty = linker.classes.load_builtin(jar);
    linker.type_test(ty, code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(CONNECTION),
        W::Call(virtual_call(
            jar,
            "getJarEntry",
            "()Ljava/util/jar/JarEntry;",
            linker,
        )?),
        W::LocalTee(CONNECTION),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(CONNECTION),
        W::Call(virtual_call(
            Builtin::ZipReader(zip_reader::Class::Entry),
            "getTime",
            "()J",
            linker,
        )?),
        W::LocalTee(MODIFIED),
        W::I64Const(-1),
        W::I64Eq,
        W::If(BlockType::Empty),
        W::I64Const(0),
        W::LocalSet(MODIFIED),
        W::End,
        W::End,
        W::Else,
        W::LocalGet(CONNECTION),
        W::Call(virtual_call(connection, "getLastModified", "()J", linker)?),
        W::LocalSet(MODIFIED),
        W::End,
        W::End,
        W::LocalGet(MODIFIED),
        W::LocalGet(6),
        W::I64GeS,
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalTee(CONNECTION));
    let exception = linker.exception(Builtin::Exception);
    linker.type_test(exception, code);
    code.extend([W::I32Eqz, W::LocalGet(CONNECTION)]);
    let npe = linker.exception(Builtin::NullPointerException);
    linker.type_test(npe, code);
    code.extend([
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(CONNECTION),
        W::Throw(exceptions::TAG),
        W::End,
        W::I32Const(0),
    ]);
    Ok(vec![PAYLOAD, ValType::I64])
}
