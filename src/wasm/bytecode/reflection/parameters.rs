//! Java parameter objects for the executable's JVM descriptor and metadata.

use std::{
    borrow::Cow,
    collections::BTreeSet,
    io::{Read, Seek},
    ops::Range,
};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{MANDATED, SYNTHETIC, VARARGS};
use crate::wasm::bytecode::{
    Body, Signature, Value, annotation,
    arrays::Helper as ArrayHelper,
    builder::TextBuilder,
    concat::word,
    documents::{field, nonnull, virtual_call},
    exceptions::{Builtin, PAYLOAD, throw_new, throw_new_with_message},
    language::access_flags,
    link::{Linker, NULL_REF},
};

use super::{
    Kind, Layout, Member,
    executable_pages::{self, Page},
    metadata,
};

pub(super) const CACHE: u32 = 2;
pub(super) const EXECUTABLE: u32 = 0;
pub(in crate::wasm::bytecode) const TYPE: u32 = 1;
const NAME: u32 = 2;
const ACCESS: u32 = 3;
pub(super) const INDEX: u32 = 4;
const PROPERTIES: u32 = 5;
const HASH: u32 = 6;
const ANNOTATIONS: u32 = 7;
pub(super) const NAME_PRESENT: i32 = 1;
pub(super) const VARIABLE_ARITY: i32 = 2;

pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    ValType::I32,
    PAYLOAD,
];

pub(super) fn metadata_receiver(class: u32, index: u32, code: &mut Vec<W<'static>>) {
    // The executable is already on the stack. These queries use only it and the index.
    code.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::LocalGet(index),
        W::I32Const(0),
        W::I32Const(0),
        W::RefNull(NULL_REF),
        W::StructNew(class),
    ]);
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Field(u32),
    Test(u32, i32),
    Equals,
    Text,
    AccessFlags,
    Annotations,
    FindAnnotation,
    AnnotationsByType,
}

pub(super) const ACCESSORS: [(&str, &str, Method); 17] = [
    (
        "getAnnotationsByType",
        "(Ljava/lang/Class;)[Ljava/lang/annotation/Annotation;",
        Method::AnnotationsByType,
    ),
    (
        "getDeclaredAnnotationsByType",
        "(Ljava/lang/Class;)[Ljava/lang/annotation/Annotation;",
        Method::AnnotationsByType,
    ),
    (
        "getAnnotations",
        "()[Ljava/lang/annotation/Annotation;",
        Method::Annotations,
    ),
    (
        "getDeclaredAnnotations",
        "()[Ljava/lang/annotation/Annotation;",
        Method::Annotations,
    ),
    (
        "getAnnotation",
        "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
        Method::FindAnnotation,
    ),
    (
        "getDeclaredAnnotation",
        "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;",
        Method::FindAnnotation,
    ),
    (
        "getDeclaringExecutable",
        "()Ljava/lang/reflect/Executable;",
        Method::Field(EXECUTABLE),
    ),
    ("getType", "()Ljava/lang/Class;", Method::Field(TYPE)),
    ("getName", "()Ljava/lang/String;", Method::Field(NAME)),
    ("getModifiers", "()I", Method::Field(ACCESS)),
    (
        "isNamePresent",
        "()Z",
        Method::Test(PROPERTIES, NAME_PRESENT),
    ),
    ("isImplicit", "()Z", Method::Test(ACCESS, MANDATED as i32)),
    ("isSynthetic", "()Z", Method::Test(ACCESS, SYNTHETIC as i32)),
    ("isVarArgs", "()Z", Method::Test(PROPERTIES, VARIABLE_ARITY)),
    ("equals", "(Ljava/lang/Object;)Z", Method::Equals),
    ("hashCode", "()I", Method::Field(HASH)),
    ("toString", "()Ljava/lang/String;", Method::Text),
];

impl Method {
    pub(super) fn find(name: &str, descriptor: &str) -> Option<Self> {
        if name == "accessFlags" && descriptor == "()Ljava/util/Set;" {
            return Some(Self::AccessFlags);
        }
        ACCESSORS
            .iter()
            .find_map(|&(candidate, signature, method)| {
                (name == candidate && descriptor == signature).then_some(method)
            })
    }

    pub(in crate::wasm::bytecode) fn since(self) -> u16 {
        if matches!(self, Self::AccessFlags) {
            20
        } else {
            8
        }
    }

    pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Annotations | Self::FindAnnotation | Self::AnnotationsByType => {
                return annotation_methods(self, class, linker, code);
            }
            Self::Field(index) => field(class, index, 0, code),
            Self::Test(index, mask) => {
                field(class, index, 0, code);
                code.extend([W::I32Const(mask), W::I32And, W::I32Eqz, W::I32Eqz]);
            }
            Self::Equals => {
                let equals =
                    virtual_call(Builtin::Object, "equals", "(Ljava/lang/Object;)Z", linker)?;
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::If(BlockType::Result(ValType::I32)),
                ]);
                field(class, INDEX, 0, code);
                field(class, INDEX, 1, code);
                code.extend([W::I32Eq, W::If(BlockType::Result(ValType::I32))]);
                field(class, EXECUTABLE, 0, code);
                field(class, EXECUTABLE, 1, code);
                code.extend([W::Call(equals), W::Else, W::I32Const(0), W::End]);
                code.extend([W::Else, W::I32Const(0), W::End]);
            }
            Self::Text => {
                return parameter_text(class, linker, code);
            }
            Self::AccessFlags => {
                return access_flags::from_field(
                    class,
                    ACCESS,
                    crate::java::access_flags::METHOD_PARAMETER_LOCATION,
                    None,
                    linker,
                    code,
                );
            }
        }
        Ok(Vec::new())
    }
}

pub(in crate::wasm::bytecode) struct Parameters {
    executable: u32,
    parameter: u32,
    array: u32,
    clone: u32,
    malformed: u32,
    registration: Option<u32>,
    members: Vec<std::result::Result<Vec<Parameter>, u32>>,
    pages: Vec<Page>,
    default_names: Vec<u32>,
}

struct Parameter {
    ty: u32,
    name: u32,
    flags: i32,
    properties: i32,
    hash: i32,
}

impl Parameters {
    pub(in crate::wasm::bytecode) fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        Ok(Self {
            executable: linker.classes.load_builtin(Builtin::Executable),
            parameter: linker.builtin_instance(Builtin::ReflectParameter),
            array: linker.classes.load("[Ljava/lang/reflect/Parameter;")?,
            clone: linker.array_helper(ArrayHelper::Clone),
            malformed: linker.exception(Builtin::MalformedParametersException),
            registration: linker.linked_parameter_registration(),
            members: Vec::new(),
            pages: Vec::new(),
            default_names: Vec::new(),
        })
    }

    pub(super) fn scan<R: Read + Seek>(&mut self, members: &[Member], linker: &mut Linker<R>) {
        for member in &members[self.members.len()..] {
            let parameters = linker.classes.file(member.owner).map_or(Ok(None), |file| {
                file.method_parameters(
                    &member.reference.name,
                    &member.reference.descriptor,
                    member.params.len(),
                )
            });
            let parameters = parameters.map_err(|message| linker.string_literal(&message).1);
            let metadata = parameters.map(|parameters| {
                let hash = member.hash_code();
                let arity = member.params.len();
                let varargs = member.access & VARARGS != 0;
                member
                    .param_mirrors
                    .iter()
                    .enumerate()
                    .map(|(index, &ty)| {
                        let data = parameters.as_ref().map(|parameters| &parameters[index]);
                        let (name, present) = match data.and_then(|data| data.name.as_deref()) {
                            Some(name) => (linker.string_literal(name).1, NAME_PRESENT),
                            None => (word(&format!("arg{index}"), linker), 0),
                        };
                        Parameter {
                            ty,
                            name,
                            flags: data.map_or(0, |data| i32::from(data.access)),
                            properties: present
                                | if varargs && index + 1 == arity {
                                    VARIABLE_ARITY
                                } else {
                                    0
                                },
                            hash: hash ^ index as i32,
                        }
                    })
                    .collect()
            });
            self.members.push(metadata);
        }
    }

    fn implicit(row: &std::result::Result<Vec<Parameter>, u32>) -> bool {
        row.as_ref()
            .is_ok_and(|params| params.iter().all(|p| p.flags == 0 && p.properties == 0))
    }

    // Reuse existing columns only. The common loop has a fixed cost plus
    // one literal selector per position, so keep small tables inline.
    fn share_defaults(&mut self, members: &[Member], columns: &BTreeSet<metadata::Column>) {
        if !columns.contains(&metadata::Column::ParameterTypes)
            || !columns.contains(&metadata::Column::Hash)
        {
            return;
        }
        let mut longest = &[][..];
        let mut saved = 0;
        for (member, row) in members.iter().zip(&self.members) {
            if member.kind == Kind::Field || !Self::implicit(row) {
                continue;
            }
            let params = row.as_ref().unwrap();
            if params.len() > longest.len() {
                longest = params.as_slice();
            }
            saved += 12 + 9 * params.len();
        }
        if saved > 160 + 6 * longest.len() {
            self.default_names.extend(longest.iter().map(|p| p.name));
        }
    }

    pub(in crate::wasm::bytecode) fn finalize_pages(
        &mut self,
        members: &[Member],
        columns: &BTreeSet<metadata::Column>,
        mut register: impl FnMut(u32, Signature, Body) -> u32,
    ) {
        self.share_defaults(members, columns);
        let ranges = executable_pages::ranges(members.iter().zip(&self.members).map(
            |(member, parameters)| {
                if member.kind == Kind::Field
                    || (!self.default_names.is_empty() && Self::implicit(parameters))
                {
                    0
                } else {
                    12 + parameters
                        .as_ref()
                        .map_or(5, |parameters| parameters.len() * 9)
                }
            },
        ));
        if ranges.is_empty() {
            return;
        }
        let signature = Signature {
            params: vec![Value::Ref(self.executable), Value::Int],
            result: Some(Value::Ref(self.array)),
        };
        for range in ranges {
            let first = range.start as u32;
            let last_member = (range.end - 1) as u32;
            let mut code = Vec::new();
            self.emit_rows(members, range, 1, &W::Return, &mut code);
            code.push(self.miss());
            code.push(W::End);
            let function = register(first, signature.clone(), Body::new([], code));
            self.pages.push(Page {
                last_member,
                function,
            });
        }
        self.members.clear();
    }

    pub(super) fn emit(
        &self,
        members: &[Member],
        table: Option<&metadata::Table>,
        layout: Layout,
        defined: Option<u32>,
        code: &mut Vec<W<'static>>,
    ) -> Vec<ValType> {
        const ID: u32 = 1;
        // Local 2 is reserved for metadata::Table.
        const ARRAY: u32 = 3;
        field(self.executable, CACHE, 0, code);
        code.extend([W::LocalTee(ARRAY), W::RefIsNull, W::If(BlockType::Empty)]);
        layout.member_id(code);
        code.extend([W::LocalSet(ID), W::Block(BlockType::Result(PAYLOAD))]);
        if let Some(defined) = defined {
            code.extend([
                W::LocalGet(ID),
                W::I32Const(0),
                W::I32LtS,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(defined),
                W::Br(1),
                W::End,
            ]);
        }
        if self.pages.is_empty() {
            self.emit_rows(members, 0..self.members.len(), ID, &W::Br(1), code);
        } else {
            for page in &self.pages {
                page.branch(ID, code);
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(ID),
                    W::Call(page.function),
                    W::Br(1),
                    W::End,
                ]);
            }
        }
        code.extend([self.miss(), W::End, W::LocalSet(ARRAY)]);
        let mut locals = vec![ValType::I32, PAYLOAD, PAYLOAD];
        if !self.default_names.is_empty() {
            locals.extend([ValType::I32; 4]);
            code.extend([W::LocalGet(ARRAY), W::RefIsNull, W::If(BlockType::Empty)]);
            self.defaults(table.expect("linked parameter metadata"), ARRAY, code);
            code.push(W::End);
        }
        code.extend([
            W::LocalGet(0),
            W::RefCastNonNull(HeapType::Concrete(self.executable)),
            W::LocalGet(ARRAY),
            W::StructSet {
                struct_type_index: self.executable,
                field_index: CACHE,
            },
            W::End,
            W::LocalGet(ARRAY),
            W::Call(self.clone),
        ]);
        locals
    }

    fn miss(&self) -> W<'static> {
        if self.default_names.is_empty() {
            W::Unreachable
        } else {
            W::RefNull(NULL_REF)
        }
    }

    fn defaults(&self, table: &metadata::Table, array: u32, code: &mut Vec<W<'static>>) {
        const START: u32 = 4;
        const HASH_CODE: u32 = 5;
        const LEN: u32 = 6;
        const POS: u32 = 7;
        table.parameter_range(START, HASH_CODE, code);
        code.extend([
            W::LocalTee(LEN),
            W::ArrayNewDefault(self.array),
            W::LocalSet(array),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(POS),
            W::LocalGet(LEN),
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(array),
            W::RefCastNonNull(HeapType::Concrete(self.array)),
            W::LocalGet(POS),
            W::LocalGet(0),
        ]);
        table.parameter_mirror(START, POS, code);
        // Select argN without allocating a temporary String[].
        code.push(W::Block(BlockType::Result(PAYLOAD)));
        let last = self.default_names.len() as u32 - 1;
        code.extend(std::iter::repeat_n(
            W::Block(BlockType::Empty),
            self.default_names.len(),
        ));
        code.extend([
            W::LocalGet(POS),
            W::BrTable(Cow::Owned((0..last).collect()), last),
        ]);
        for (i, &name) in self.default_names.iter().enumerate() {
            code.push(W::End);
            code.push(W::Call(name));
            if i as u32 != last {
                code.push(W::Br(last - i as u32));
            }
        }
        code.extend([
            W::End,
            W::I32Const(0),
            W::LocalGet(POS),
            W::I32Const(0),
            W::LocalGet(HASH_CODE),
            W::LocalGet(POS),
            W::I32Xor,
            W::RefNull(NULL_REF),
            W::StructNew(self.parameter),
        ]);
        code.extend(self.registration.map(W::Call));
        code.extend([
            W::ArraySet(self.array),
            W::LocalGet(POS),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(POS),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }

    fn emit_rows(
        &self,
        members: &[Member],
        range: Range<usize>,
        member_id: u32,
        finish: &W<'static>,
        code: &mut Vec<W<'static>>,
    ) {
        for id in range {
            if members[id].kind == Kind::Field
                || (!self.default_names.is_empty() && Self::implicit(&self.members[id]))
            {
                continue;
            }
            code.extend([
                W::LocalGet(member_id),
                W::I32Const(id as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            match &self.members[id] {
                Ok(parameters) => {
                    for (index, parameter) in parameters.iter().enumerate() {
                        code.extend([
                            W::LocalGet(0),
                            W::Call(parameter.ty),
                            W::Call(parameter.name),
                            W::I32Const(parameter.flags),
                            W::I32Const(index as i32),
                            W::I32Const(parameter.properties),
                            W::I32Const(parameter.hash),
                            W::RefNull(NULL_REF),
                            W::StructNew(self.parameter),
                        ]);
                        code.extend(self.registration.map(W::Call));
                    }
                    code.extend([
                        W::ArrayNewFixed {
                            array_type_index: self.array,
                            array_size: parameters.len() as u32,
                        },
                        finish.clone(),
                    ]);
                }
                Err(message) => throw_new_with_message(self.malformed, W::Call(*message), code),
            }
            code.push(W::End);
        }
    }
}

fn parameter_text<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const BUILDER: u32 = 1;
    const TYPE_NAME: u32 = 2;
    let builder = TextBuilder::start(BUILDER, linker, code)?;
    field(class, ACCESS, 0, code);
    code.extend([
        W::I32Const(i32::from(crate::java::classfile::FINAL)),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    builder.append([W::Call(word("final ", linker))], code);
    code.push(W::End);
    let parameterized = virtual_call(
        Builtin::ReflectParameter,
        "getParameterizedType",
        "()Ljava/lang/reflect/Type;",
        linker,
    )?;
    let name = virtual_call(
        Builtin::Generic(super::generic::types::Class::Type),
        "getTypeName",
        "()Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        W::LocalGet(0),
        W::Call(parameterized),
        W::Call(name),
        W::LocalSet(TYPE_NAME),
    ]);
    let mut varargs = Vec::new();
    field(class, PROPERTIES, 0, &mut varargs);
    varargs.extend([W::I32Const(VARIABLE_ARITY), W::I32And]);
    super::method_text::append_vararg_name(&builder, TYPE_NAME, varargs, linker, code)?;
    builder.append([W::Call(word(" ", linker))], code);
    let mut parameter_name = Vec::new();
    field(class, NAME, 0, &mut parameter_name);
    builder.append(parameter_name, code);
    builder.finish(code);
    Ok(vec![PAYLOAD, PAYLOAD])
}

fn annotation_methods<R: Read + Seek>(
    method: Method,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let find = !matches!(method, Method::Annotations);
    let first = if find { 2 } else { 1 };
    let (row, table, index) = (first, first + 1, first + 2);
    let table_array = linker.classes.load("[[Ljava/lang/annotation/Annotation;")?;
    let read = virtual_call(
        Builtin::Executable,
        "getParameterAnnotations",
        "()[[Ljava/lang/annotation/Annotation;",
        linker,
    )?;
    if find {
        nonnull(1, linker, code);
        field(class, ANNOTATIONS, 0, code);
        code.extend([W::LocalTee(row), W::RefIsNull, W::If(BlockType::Empty)]);
        code.extend([W::LocalGet(0), W::RefCastNonNull(HeapType::Concrete(class))]);
    }
    field(class, EXECUTABLE, 0, code);
    code.extend([W::Call(read), W::LocalSet(table)]);
    field(class, INDEX, 0, code);
    code.extend([
        W::LocalTee(index),
        W::LocalGet(table),
        W::RefCastNonNull(HeapType::Concrete(table_array)),
        W::ArrayLen,
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    code.extend(throw_new(
        linker.exception(Builtin::ArrayIndexOutOfBoundsException),
    ));
    code.extend([
        W::End,
        W::LocalGet(table),
        W::RefCastNonNull(HeapType::Concrete(table_array)),
        W::LocalGet(index),
        W::ArrayGet(table_array),
    ]);
    if !find {
        return Ok(vec![PAYLOAD, PAYLOAD, ValType::I32]);
    }
    code.extend([
        W::LocalTee(row),
        W::StructSet {
            struct_type_index: class,
            field_index: ANNOTATIONS,
        },
        W::End,
    ]);
    let query = if matches!(method, Method::AnnotationsByType) {
        annotation::queries::Query::ByType
    } else {
        annotation::queries::Query::Find
    };
    code.extend([
        W::LocalGet(row),
        W::LocalGet(1),
        W::Call(linker.query_annotation(query)),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32])
}
