use std::{
    collections::HashMap,
    io::{Read, Seek},
};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::wasm::{
    archive_runtime::Import,
    dynamic_class::{ANONYMOUS_CLASS_KIND, CLASS_ID_BASE, LOCAL_CLASS_KIND},
};

use super::{
    super::{
        Body, Signature, Value, classes::Classes, concat, documents, link::NULL_REF,
        resource::class_type::CLASS_KIND,
    },
    Builtin, CLASS_ID, Kind, Linker, MethodRef, PAYLOAD, Registry,
    class_lookup::{self, Row, Table, Text},
    declared_ids, defined, exceptions, generic, method_object, method_object_with_id,
};

pub(in crate::wasm::bytecode) struct Linked {
    pub kind: Kind,
    mirror: u32,
    executable: u32,
    enclosing: u32,
    executable_factory: Option<u32>,
    not_found: Vec<W<'static>>,
}

impl Linked {
    pub fn new<R: Read + Seek>(kind: Kind, linker: &mut Linker<R>) -> Result<Self> {
        Ok(Self {
            kind,
            mirror: linker.classes.load_builtin(Builtin::Class),
            executable: linker.builtin_instance(kind.builtin()),
            executable_factory: linker.linked_member_factory(kind),
            enclosing: documents::virtual_call(
                Builtin::Class,
                "getEnclosingClass",
                "()Ljava/lang/Class;",
                linker,
            )?,
            not_found: missing_executable(kind, linker),
        })
    }

    pub fn signature(&self) -> Signature {
        Signature {
            params: vec![Value::Ref(self.mirror)],
            result: Some(Value::Ref(self.executable)),
        }
    }

    pub fn emit<R: Read + Seek>(
        &self,
        classes: &Classes<R>,
        generics: &generic::Plan,
        runtime: Option<u32>,
    ) -> Body {
        const ID: u32 = 1;
        const OWNER: u32 = 2;
        let mut code = Vec::new();
        documents::field(self.mirror, CLASS_KIND, 0, &mut code);
        code.extend([
            W::I32Const(LOCAL_CLASS_KIND | ANONYMOUS_CLASS_KIND),
            W::I32And,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
            W::LocalGet(0),
            W::Call(self.enclosing),
            W::LocalSet(OWNER),
        ]);
        documents::field(self.mirror, CLASS_ID, 0, &mut code);
        code.push(W::LocalSet(ID));
        if let Some(function) = runtime {
            runtime_class(ID, &mut code);
            code.extend([
                W::If(BlockType::Empty),
                W::LocalGet(ID),
                W::LocalGet(OWNER),
                W::Call(function),
                W::Return,
                W::End,
            ]);
        }
        for class in classes.java_types() {
            let Some(file) = classes.file(class) else {
                continue;
            };
            let Some(enclosing) = &file.enclosing_method else {
                continue;
            };
            let Some((name, descriptor)) = &enclosing.method else {
                continue;
            };
            if name == "<clinit>" || (self.kind == Kind::Constructor) != (name == "<init>") {
                continue;
            }
            code.extend([
                W::LocalGet(ID),
                W::I32Const(class as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            let reference = MethodRef {
                class: enclosing.class.clone(),
                name: name.clone(),
                descriptor: descriptor.clone(),
            };
            if let Some((id, kind)) = generics.enclosing_member(&reference) {
                method_object(
                    kind,
                    self.executable,
                    id,
                    self.executable_factory,
                    &mut code,
                );
                code.push(W::Return);
            } else {
                code.extend_from_slice(&self.not_found);
            }
            code.push(W::End);
        }
        code.extend([W::RefNull(NULL_REF), W::End]);
        Body::new([ValType::I32, PAYLOAD], code)
    }
}

pub(in crate::wasm::bytecode) struct Runtime {
    pub kind: Kind,
    mirror: u32,
    executable: u32,
    executable_factory: Option<u32>,
    chars: u32,
    not_found: Vec<W<'static>>,
    code: Vec<W<'static>>,
    locals: Vec<ValType>,
}

impl Runtime {
    const OWNER: u32 = 1;
    const NAME: u32 = 2;
    const DESCRIPTOR: u32 = 3;
    const OWNER_ID: u32 = 4;

    pub fn new<R: Read + Seek>(kind: Kind, linker: &mut Linker<R>) -> Result<Self> {
        let mirror = linker.classes.load_builtin(Builtin::Class);
        let executable = linker.builtin_instance(kind.builtin());
        let not_found = missing_executable(kind, linker);
        linker.classes.load("[I")?;
        let chars = linker.classes.load("[C")?;
        let string = linker.runtime_string();
        let mut code = vec![
            W::LocalGet(0),
            W::I32Const(i32::from(kind == Kind::Constructor)),
            W::I32Const(0),
            W::ArrayNewDefault(chars),
            W::Call(linker.import(Import::DefinedEnclosingExecutable)),
            W::LocalSet(Self::DESCRIPTOR),
            W::LocalTee(Self::NAME),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::Return,
            W::End,
        ];
        documents::field(mirror, CLASS_ID, Self::OWNER, &mut code);
        code.push(W::LocalSet(Self::OWNER_ID));
        runtime_class(Self::OWNER_ID, &mut code);
        code.push(W::If(BlockType::Empty));
        for local in [Self::NAME, Self::DESCRIPTOR] {
            code.extend([
                W::LocalGet(local),
                W::RefCastNonNull(HeapType::Concrete(chars)),
                W::StructNew(string),
                W::LocalSet(local),
            ]);
        }
        let mut locals = vec![PAYLOAD, PAYLOAD, ValType::I32];
        locals.extend(defined::enclosing(
            kind,
            defined::EnclosingLocals {
                owner: Self::OWNER,
                owner_id: Self::OWNER_ID,
                name: Self::NAME,
                descriptor: Self::DESCRIPTOR,
                first: Self::OWNER_ID + 1,
            },
            &not_found,
            linker,
            &mut code,
        )?);
        code.push(W::End);
        Ok(Self {
            kind,
            mirror,
            executable,
            executable_factory: linker.linked_member_factory(kind),
            chars,
            not_found,
            code,
            locals,
        })
    }

    pub fn signature(&self) -> Signature {
        Signature {
            params: vec![Value::Int, Value::Ref(self.mirror)],
            result: Some(Value::Ref(self.executable)),
        }
    }

    pub fn pack(&self, registry: &Registry, owners: u32) -> Vec<u32> {
        let mut words = class_lookup::owner_rows(owners, |owner| {
            declared_ids(&registry.by_owner, owner, self.kind).collect()
        });
        let mut strings = HashMap::new();
        class_lookup::append_records(&mut words, owners, registry.members.len(), |id, words| {
            let reference = &registry.members[id as usize].reference;
            let descriptor_slot = words.len();
            words.push(0);
            if self.kind == Kind::Method {
                words.push(0);
                words[descriptor_slot + 1] =
                    class_lookup::text_offset(words, &mut strings, &reference.name);
            }
            words[descriptor_slot] =
                class_lookup::text_offset(words, &mut strings, &reference.descriptor);
        });
        words
    }

    pub fn emit(self, table: Table) -> Body {
        let mut code = self.code;
        let mut locals = self.locals;
        let first = locals.len() as u32 + 2;
        let row = Row {
            table: first,
            start: first + 1,
            end: first + 2,
        };
        let (record, text_start, offset) = (first + 3, first + 4, first + 5);
        locals.extend([
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I32,
            ValType::I32,
        ]);
        table.open_row(Self::OWNER_ID, &row, &mut code);
        row.open_loop(&mut code);
        table.word(row.table, [W::LocalGet(row.start)], &mut code);
        code.extend([W::LocalSet(record), W::Block(BlockType::Empty)]);
        if self.kind == Kind::Method {
            table.word(
                row.table,
                [W::LocalGet(record), W::I32Const(2), W::I32Add],
                &mut code,
            );
            code.push(W::LocalSet(text_start));
            table.match_text(
                row.table,
                text_start,
                Text {
                    array: self.chars,
                    value: Self::NAME,
                    offset,
                },
                &mut code,
            );
        }
        table.word(
            row.table,
            [W::LocalGet(record), W::I32Const(1), W::I32Add],
            &mut code,
        );
        code.push(W::LocalSet(text_start));
        table.match_text(
            row.table,
            text_start,
            Text {
                array: self.chars,
                value: Self::DESCRIPTOR,
                offset,
            },
            &mut code,
        );
        table.word(row.table, [W::LocalGet(record)], &mut code);
        code.push(W::LocalSet(record));
        method_object_with_id(
            self.kind,
            self.executable,
            W::LocalGet(record),
            self.executable_factory,
            &mut code,
        );
        code.extend([W::Return, W::End]);
        row.close_loop(&mut code);
        code.push(W::End);
        code.extend(self.not_found);
        code.push(W::End);
        Body::new(locals, code)
    }
}

fn runtime_class(id: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(id),
        W::I32Const(CLASS_ID_BASE),
        W::I32GeS,
        W::LocalGet(id),
        W::I32Const(i32::MAX),
        W::I32Ne,
        W::I32And,
    ]);
}

fn missing_executable<R: Read + Seek>(kind: Kind, linker: &mut Linker<R>) -> Vec<W<'static>> {
    let mut code = Vec::new();
    let message = if kind == Kind::Constructor {
        "Enclosing constructor not found"
    } else {
        "Enclosing method not found"
    };
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NoSuchMethodError),
        W::Call(concat::word(message, linker)),
        &mut code,
    );
    code
}
