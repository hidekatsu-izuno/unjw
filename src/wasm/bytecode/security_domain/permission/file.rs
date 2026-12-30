//! FilePermission values retain a comparison path and explicit action bits.

mod grants;

use super::*;
use crate::{
    java::classfile::MethodRef,
    wasm::{
        archive_runtime::{Import, filesystem::file_permission::*},
        bytecode::{Value, standard},
    },
};

const FILE_PERMISSION: Builtin = Builtin::SecurityDomain(Class::FilePermission);
const FILE_COLLECTION: Builtin = Builtin::SecurityDomain(Class::FilePermissionCollection);
const COMPARISON_PATH: u32 = 1;
const FLAGS: u32 = 2;
const MASK: u32 = 3;
const PATH_HASH: u32 = 4;

pub(in crate::wasm::bytecode::security_domain) const FIELDS: &[ValType] =
    &[PAYLOAD, ValType::I32, ValType::I32, ValType::I32];
pub(in crate::wasm::bytecode::security_domain) use grants::FIELDS as COLLECTION_STORAGE;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init,
    Implies,
    Equals,
    Hash,
    Actions,
    NewCollection,
    Grants(grants::Method),
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Class::FilePermission, "<init>", STRINGS) => Self::Init,
        (Class::FilePermission, "implies", IMPLIES) => Self::Implies,
        (Class::FilePermission, "equals", EQUALS) => Self::Equals,
        (Class::FilePermission, "hashCode", "()I") => Self::Hash,
        (Class::FilePermission, "getActions", TEXT) => Self::Actions,
        (Class::FilePermission, "newPermissionCollection", COLLECTION) => Self::NewCollection,
    }

    pub(in crate::wasm::bytecode::security_domain) fn find(
        class: Class,
        name: &str,
        descriptor: &str,
    ) -> Option<Self> {
        Self::operation(class, name, descriptor)
            .or_else(|| grants::Method::operation(class, name, descriptor).map(Self::Grants))
    }

    pub(in crate::wasm::bytecode::security_domain) fn signatures(
        class: Class,
    ) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class).chain(grants::Method::operation_signatures(class))
    }

    pub(in crate::wasm::bytecode::security_domain) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init => return initialize(class, linker, code),
            Self::Implies => {
                reject_other(class, linker, code);
                field(class, MASK, 0, code);
                field(class, MASK, 1, code);
                code.push(W::I32And);
                field(class, MASK, 1, code);
                code.extend([
                    W::I32Ne,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                implies_path(class, 0, 1, linker, code)?;
            }
            Self::Equals => {
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                ]);
                reject_other(class, linker, code);
                field(class, FLAGS, 0, code);
                field(class, FLAGS, 1, code);
                code.extend([W::I32Or, W::I32Const(INVALID), W::I32And]);
                field(class, FLAGS, 0, code);
                field(class, FLAGS, 1, code);
                code.extend([W::I32Xor, W::I32Or]);
                field(class, MASK, 0, code);
                field(class, MASK, 1, code);
                code.extend([
                    W::I32Xor,
                    W::I32Or,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                field(class, COMPARISON_PATH, 0, code);
                field(class, COMPARISON_PATH, 1, code);
                code.push(W::Call(linker.string_equals()));
            }
            Self::Hash => hash(class, code),
            Self::Actions => return actions(class, linker, code),
            Self::NewCollection => return grants::create(linker, code),
            Self::Grants(method) => return method.emit(class, linker, code),
        }
        Ok(Vec::new())
    }
}

fn reject_other<R: Read + Seek>(class: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.push(W::LocalGet(1));
    linker.type_test(class, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
}

fn initialize<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const MODE: u32 = 3;
    const VALUE: u32 = 4;
    const BITS: u32 = 5;
    const PATH: u32 = 6;
    const PATH_FLAGS: u32 = 7;
    const HASH: u32 = 8;
    canonical_mode(class, VALUE, linker, code)?;
    code.push(W::LocalSet(MODE));
    store(class, NAME, 0, W::LocalGet(1), code);
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::LocalGet(2),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(0),
        W::Else,
    ]);
    code.extend(standard::text(2, string, chars));
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::FilePermissionActions)),
        W::End,
        W::LocalTee(BITS),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    error(
        Builtin::IllegalArgumentException,
        "invalid actions mask",
        linker,
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(BITS),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    code.extend([
        W::Call(concat::word("invalid permission: ", linker)),
        W::LocalGet(2),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(VALUE),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(VALUE),
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    error(
        Builtin::NullPointerException,
        "name can't be null",
        linker,
        code,
    );
    code.push(W::End);
    code.extend(standard::text(1, string, chars));
    code.extend([
        W::LocalGet(MODE),
        W::Call(linker.import(Import::FilePermissionPath)),
        cast(chars),
        W::StructNew(string),
        W::LocalSet(PATH),
        W::LocalSet(HASH),
        W::LocalSet(PATH_FLAGS),
    ]);
    store(class, COMPARISON_PATH, 0, W::LocalGet(PATH), code);
    store(class, FLAGS, 0, W::LocalGet(PATH_FLAGS), code);
    store(class, MASK, 0, W::LocalGet(BITS), code);
    store(class, PATH_HASH, 0, W::LocalGet(HASH), code);
    Ok(vec![
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
    ])
}

fn canonical_mode<R: Read + Seek>(
    class: u32,
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if linker.classes.target_release() == 8 {
        code.push(W::I32Const(1));
        return Ok(());
    }
    let property = linker.call(
        class,
        &MethodRef {
            class: "java/lang/System".into(),
            name: "getProperty".into(),
            descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;".into(),
        },
        false,
    )?;
    let choice = linker.builtin_global("java/io/FilePermission/canonicalMode", Value::Int);
    let equals = linker.string_equals();
    code.extend([W::GlobalGet(choice), W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend([
        W::Call(concat::word("jdk.io.permissionsUseCanonicalPath", linker)),
        W::Call(concat::word("false", linker)),
        W::Call(property),
        W::LocalTee(local),
        W::Call(concat::word("true", linker)),
        W::Call(equals),
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(2),
        W::Else,
        W::LocalGet(local),
        W::Call(concat::word("false", linker)),
        W::Call(equals),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(concat::word(
            "Invalid jdk.io.permissionsUseCanonicalPath: ",
            linker,
        )),
        W::LocalGet(local),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(local),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::RuntimeException),
        W::RefNull(NULL_REF),
        W::LocalGet(local),
        false,
    ));
    code.push(W::LocalSet(local));
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::ExceptionInInitializerError),
        W::LocalGet(local),
        W::RefNull(NULL_REF),
        true,
    ));
    code.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::I32Const(1),
        W::End,
        W::GlobalSet(choice),
        W::End,
        W::GlobalGet(choice),
        W::I32Const(2),
        W::I32Eq,
    ]);
    Ok(())
}

fn implies_path<R: Read + Seek>(
    class: u32,
    grant: u32,
    query: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    code.extend([
        W::LocalGet(grant),
        W::LocalGet(query),
        W::RefEq,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    field(class, COMPARISON_PATH, grant, code);
    code.extend(standard::backing(string, chars));
    field(class, FLAGS, grant, code);
    field(class, COMPARISON_PATH, query, code);
    code.extend(standard::backing(string, chars));
    field(class, FLAGS, query, code);
    code.extend([
        W::Call(linker.import(Import::FilePermissionContains)),
        W::End,
    ]);
    Ok(())
}

fn hash(class: u32, code: &mut Vec<W<'static>>) {
    field(class, FLAGS, 0, code);
    code.extend([
        W::I32Const(CANONICAL),
        W::I32And,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::I32Const(31),
    ]);
    field(class, MASK, 0, code);
    code.push(W::I32Add);
    for flag in [ALL_FILES, DIRECTORY, RECURSIVE, 0, INVALID] {
        code.extend([W::I32Const(31), W::I32Mul]);
        if flag == 0 {
            field(class, PATH_HASH, 0, code);
            code.extend([W::I32Add, W::I32Const(31), W::I32Mul]);
        } else {
            code.extend([W::I32Const(1231), W::I32Const(1237)]);
            field(class, FLAGS, 0, code);
            code.extend([W::I32Const(flag), W::I32And, W::Select, W::I32Add]);
        }
    }
}

fn actions<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let comma = concat::word(",", linker);
    let empty = concat::word("", linker);
    let join = linker.concatenate_strings(3);
    code.extend([W::Call(empty), W::LocalSet(1)]);
    for (flag, name) in [
        (READ, "read"),
        (WRITE, "write"),
        (EXECUTE, "execute"),
        (DELETE, "delete"),
        (READ_LINK, "readlink"),
    ] {
        field(class, MASK, 0, code);
        code.extend([
            W::I32Const(flag),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(1),
        ]);
        code.extend([
            W::Call(empty),
            W::Call(comma),
            W::LocalGet(1),
            W::Call(empty),
            W::RefEq,
            W::TypedSelect(PAYLOAD),
            W::Call(concat::word(name, linker)),
            W::Call(join),
            W::LocalSet(1),
            W::End,
        ]);
    }
    code.push(W::LocalGet(1));
    Ok(vec![PAYLOAD])
}
