use super::*;
use wasm_encoder::HeapType;

use crate::wasm::{
    archive_runtime::filesystem::matcher as status, bytecode::exceptions::THROWABLE_FIELDS,
};

const DESCRIPTION: u32 = THROWABLE_FIELDS.len() as u32;
const PATTERN: u32 = DESCRIPTION + 1;
const INDEX: u32 = DESCRIPTION + 2;
const INITIALIZER: &str = "(Ljava/lang/String;Ljava/lang/String;I)V";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum ErrorMethod {
    Constructor,
    Field(u32),
    Message,
}

impl ErrorMethod {
    runtime_methods! {
        class, name, descriptor => Self;
        (PatternSyntax, "<init>", INITIALIZER) => Self::Constructor,
        (PatternSyntax, "getDescription", STRING) => Self::Field(DESCRIPTION),
        (PatternSyntax, "getPattern", STRING) => Self::Field(PATTERN),
        (PatternSyntax, "getIndex", "()I") => Self::Field(INDEX),
        (PatternSyntax, "getMessage", STRING) => Self::Message,
    }

    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor)
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let class = linker.exception(Builtin::NioPath(PatternSyntax));
        match self {
            Self::Constructor => {
                for (field, parameter) in [(DESCRIPTION, 1), (PATTERN, 2), (INDEX, 3)] {
                    code.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::LocalGet(parameter),
                        W::StructSet {
                            struct_type_index: class,
                            field_index: field,
                        },
                    ]);
                }
                Ok(Vec::new())
            }
            Self::Field(field) => {
                read(class, 0, field, code);
                Ok(Vec::new())
            }
            Self::Message => {
                let string = linker.runtime_string();
                let chars = linker.classes.load("[C")?;
                read(class, 0, DESCRIPTION, code);
                read(class, 0, INDEX, code);
                code.extend([
                    W::LocalTee(1),
                    W::I32Const(0),
                    W::I32GeS,
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                code.extend([
                    W::Call(concat::word(" near index ", linker)),
                    W::LocalGet(1),
                    W::Call(static_call(
                        Builtin::Wrapper(crate::wasm::bytecode::boxing::Primitive::Int),
                        "toString",
                        "(I)Ljava/lang/String;",
                        linker,
                    )?),
                    W::Call(linker.concatenate_strings(2)),
                    W::Else,
                    W::Call(concat::word("", linker)),
                    W::End,
                    W::Call(concat::word("\n", linker)),
                ]);
                read(class, 0, PATTERN, code);
                code.extend([
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::I32GeS,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(concat::word("\n", linker)),
                    W::I32Const(32),
                    W::LocalGet(1),
                    W::ArrayNew(chars),
                    W::StructNew(string),
                    W::Call(concat::word("^", linker)),
                    W::Call(linker.concatenate_strings(3)),
                    W::Else,
                    W::Call(concat::word("", linker)),
                    W::End,
                    W::Call(linker.concatenate_strings(5)),
                ]);
                Ok(vec![ValType::I32])
            }
        }
    }
}

pub(super) fn make<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const STATUS: u32 = 2;
    const HANDLE: u32 = 3;
    const REASON: u32 = 4;
    const SOURCE: u32 = 5;
    const AT: u32 = 6;
    const ERROR: u32 = 7;
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    nonnull(1, linker, code);
    code.extend(standard::text(1, string, chars));
    code.extend([
        W::I32Const(i32::from(linker.classes.target_release())),
        W::Call(linker.import(Import::NioMatcherCreate)),
        W::LocalSet(AT),
        W::LocalSet(SOURCE),
        W::LocalSet(REASON),
        W::LocalSet(HANDLE),
        W::LocalTee(STATUS),
        W::I32Const(status::OK),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(HANDLE),
        W::StructNew(linker.builtin_instance(Builtin::NioPath(WasiMatcher))),
        W::Return,
        W::End,
        W::LocalGet(STATUS),
        W::I32Const(status::MISSING_SYNTAX),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::IllegalArgumentException),
    ));
    code.extend([
        W::End,
        W::LocalGet(REASON),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::StructNew(string),
        W::LocalSet(REASON),
        W::LocalGet(STATUS),
        W::I32Const(status::INVALID_PATTERN),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    let (error, init) = constructor(Builtin::NioPath(PatternSyntax), INITIALIZER, linker)?;
    code.extend([
        W::StructNewDefault(error),
        W::LocalTee(ERROR),
        W::LocalGet(REASON),
        W::LocalGet(SOURCE),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::StructNew(string),
        W::LocalGet(AT),
        W::Call(init),
        W::LocalGet(ERROR),
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(STATUS),
        W::I32Const(status::UNKNOWN_SYNTAX),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    throw_reason(Builtin::UnsupportedOperationException, REASON, linker, code);
    code.push(W::End);
    throw_reason(Builtin::IllegalArgumentException, REASON, linker, code);
    Ok(vec![
        ValType::I32,
        EXTERN,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
    ])
}

fn throw_reason<R: Read + Seek>(
    error: Builtin,
    reason: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(exceptions::new_throwable(
        linker.exception(error),
        W::RefNull(NULL_REF),
        W::LocalGet(reason),
        false,
    ));
    code.push(W::Throw(exceptions::TAG));
}

pub(super) fn matches<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let matcher = linker.classes.load_builtin(Builtin::NioPath(WasiMatcher));
    read(matcher, 0, 0, code);
    code.extend([
        W::RefAsNonNull,
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::NioPath(Path),
            "toString",
            STRING,
            linker,
        )?),
    ]);
    let string = linker.runtime_string();
    code.extend(standard::packed_backing(string));
    code.push(W::Call(linker.import(Import::NioMatcherMatches)));
    Ok(Vec::new())
}

fn read(class: u32, local: u32, field_index: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(local),
        cast(class),
        W::StructGet {
            struct_type_index: class,
            field_index,
        },
    ]);
}
