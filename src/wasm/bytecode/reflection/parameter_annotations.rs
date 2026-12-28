//! Declaration annotations stored on JVM executable parameters.

use std::{
    borrow::Cow,
    collections::BTreeMap,
    io::{Read, Seek},
    ops::Range,
};

use anyhow::{Result, bail};
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::java::classfile::{
    ClassFile, ClassNesting, ENUM, MANDATED, RuntimeAnnotation, STATIC, SYNTHETIC,
};
use crate::wasm::bytecode::{
    Body, Signature, Value,
    annotation::{self, instances::Instances},
    exceptions::{Builtin, throw_new, throw_new_with_message},
    link::Linker,
};

use super::{
    Kind, Layout, Member,
    executable_pages::{self, Page},
};

type Row = Option<Vec<Vec<W<'static>>>>;

pub(in crate::wasm::bytecode) struct ParameterAnnotations {
    row_array: u32,
    table_array: u32,
    malformed: u32,
    dynamic: u32,
    parsed_empty: u32,
    tables: Vec<std::result::Result<Vec<Row>, u32>>,
    pages: Vec<Page>,
}

// A local constructor may have an enclosing instance before its declared
// parameters and captured variables after them. A static method can also
// declare a local class whose first explicit parameter has the owner's type.
pub(super) fn local_outer_parameter<R: Read + Seek>(
    file: &ClassFile,
    member: &Member,
    linker: &Linker<R>,
) -> bool {
    let Some(enclosing) = &file.enclosing_method else {
        return false;
    };
    let outer = format!("L{};", enclosing.class);
    if !member.reference.descriptor[1..].starts_with(&outer) {
        return false;
    }
    if let Some(parameters) = file
        .methods
        .iter()
        .find(|m| m.name == "<init>" && m.descriptor == member.reference.descriptor)
        .and_then(|m| m.parameters.as_ref())
        && let Some((_, flags)) = parameters.first()
    {
        return flags & MANDATED != 0;
    }
    if let Some((name, descriptor)) = &enclosing.method
        && let Some(owner) = linker.classes.loaded(&enclosing.class)
        && let Some(parent) = linker.classes.file(owner)
        && let Some(method) = parent
            .methods
            .iter()
            .find(|m| &m.name == name && &m.descriptor == descriptor)
    {
        return method.access & STATIC == 0;
    }
    file.fields.iter().any(|field| {
        field.access & SYNTHETIC != 0
            && field.name.starts_with("this$")
            && field.descriptor == outer
    })
}

impl ParameterAnnotations {
    pub(in crate::wasm::bytecode) fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        Ok(Self {
            row_array: linker.classes.load("[Ljava/lang/annotation/Annotation;")?,
            table_array: linker.classes.load("[[Ljava/lang/annotation/Annotation;")?,
            malformed: linker.exception(Builtin::Annotation(annotation::Class::FormatError)),
            dynamic: linker.exception(Builtin::UnsupportedOperationException),
            parsed_empty: linker.empty_annotations(),
            tables: Vec::new(),
            pages: Vec::new(),
        })
    }

    pub(super) fn scan<R: Read + Seek>(&mut self, members: &[Member], linker: &mut Linker<R>) {
        let mut instances = std::mem::take(&mut linker.annotation_instances);
        for member in &members[self.tables.len()..] {
            let result = Self::read(member, linker)
                .and_then(|rows| {
                    rows.into_iter()
                        .map(|row| Self::link(row, &mut instances, linker))
                        .collect()
                })
                .map_err(|error| {
                    let message = error.to_string().encode_utf16().collect::<Vec<_>>();
                    linker.string_literal(&message).1
                });
            self.tables.push(result);
        }
        linker.annotation_instances = instances;
    }

    fn read<R: Read + Seek>(
        member: &Member,
        linker: &Linker<R>,
    ) -> Result<Vec<Option<Vec<RuntimeAnnotation>>>> {
        let arity = member.params.len();
        let Some(file) = linker.classes.file(member.owner) else {
            return Ok(vec![None; arity]);
        };
        let Some(rows) = file
            .runtime_parameter_annotations(&member.reference.name, &member.reference.descriptor)?
        else {
            return Ok(vec![None; arity]);
        };
        let mut rows: Vec<_> = rows.into_iter().map(Some).collect();
        if rows.len() == arity {
            return Ok(rows);
        }
        let release = linker.classes.target_release();
        if member.kind == Kind::Constructor {
            if file.access & ENUM != 0 {
                if release >= 17
                    && rows.len() + 2 == arity
                    && member
                        .reference
                        .descriptor
                        .starts_with("(Ljava/lang/String;I")
                {
                    rows.splice(0..0, [None, None]);
                }
                return Ok(rows);
            }
            match file.nesting {
                ClassNesting::LocalOrAnonymous if rows.len() < arity => {
                    if local_outer_parameter(&file, member, linker) {
                        rows.insert(0, None);
                    }
                    rows.resize(arity, None);
                    return Ok(rows);
                }
                ClassNesting::Member { access, .. }
                    if access & STATIC == 0 && rows.len() + 1 == arity =>
                {
                    if release >= 11 {
                        rows.insert(0, None);
                    }
                    return Ok(rows);
                }
                ClassNesting::Member { access, .. } if access & STATIC != 0 && release == 8 => {
                    return Ok(rows);
                }
                _ => {}
            }
        }
        bail!("Parameter annotations don't match number of parameters");
    }

    fn link<R: Read + Seek>(
        annotations: Option<Vec<RuntimeAnnotation>>,
        instances: &mut Instances,
        linker: &mut Linker<R>,
    ) -> Result<Row> {
        let Some(annotations) = annotations else {
            return Ok(None);
        };
        let mut row = Vec::new();
        for annotation in annotations {
            if let Some(owner) = instances.declaration(&annotation, linker)? {
                let mut value = Vec::new();
                instances.emit_instance(owner, &annotation, linker, &mut value)?;
                row.push(value);
            }
        }
        Ok(Some(row))
    }

    pub(in crate::wasm::bytecode) fn finalize_pages(
        &mut self,
        mut register: impl FnMut(u32, Signature, Body) -> u32,
    ) {
        let ranges = executable_pages::ranges(self.tables.iter().map(|table| {
            12 + table.as_ref().map_or(5, |rows| {
                rows.len() + rows.iter().flatten().flatten().map(Vec::len).sum::<usize>()
            })
        }));
        if ranges.is_empty() {
            return;
        }
        let signature = Signature {
            params: vec![Value::Int],
            result: Some(Value::Ref(self.table_array)),
        };
        for range in ranges {
            let first = range.start as u32;
            let last_member = (range.end - 1) as u32;
            let mut code = Vec::new();
            if !self.absent_page(range.clone(), &mut code) {
                self.emit_rows(range, 0, &mut code);
            }
            code.extend(throw_new(self.dynamic));
            code.push(W::End);
            let function = register(first, signature.clone(), Body::new([], code));
            self.pages.push(Page {
                last_member,
                function,
            });
        }
        self.tables.clear();
    }

    pub(super) fn emit(&self, layout: Layout, code: &mut Vec<W<'static>>) -> Vec<ValType> {
        const MEMBER: u32 = 1;
        layout.member_id(code);
        code.push(W::LocalSet(MEMBER));
        if self.pages.is_empty() {
            self.emit_rows(0..self.tables.len(), MEMBER, code);
        } else {
            for page in &self.pages {
                page.branch(MEMBER, code);
                code.extend([
                    W::LocalGet(MEMBER),
                    W::Call(page.function),
                    W::Return,
                    W::End,
                ]);
            }
        }
        code.extend(throw_new(self.dynamic));
        vec![ValType::I32]
    }

    // An absent attribute needs fresh arrays, but the allocation sequence
    // depends only on arity. Never conflate it with a parsed empty row.
    fn absent_page(&self, range: Range<usize>, code: &mut Vec<W<'static>>) -> bool {
        #[cfg(test)]
        if crate::wasm::bytecode::link::size_profile::baseline() {
            return false;
        }
        let mut arms = BTreeMap::new();
        let mut labels = Vec::with_capacity(range.len());
        for table in &self.tables[range.clone()] {
            let Ok(rows) = table else { return false };
            if !rows.iter().all(Option::is_none) {
                return false;
            }
            let next = arms.len() as u32;
            labels.push(*arms.entry(rows.len()).or_insert(next));
        }
        if labels.len() < arms.len() * 2 {
            return false;
        }
        let mut arities = vec![0; arms.len()];
        for (arity, label) in arms {
            arities[label as usize] = arity;
        }
        code.extend(std::iter::repeat_n(
            W::Block(BlockType::Empty),
            arities.len() + 1,
        ));
        code.extend([
            W::LocalGet(0),
            W::I32Const(range.start as i32),
            W::I32Sub,
            W::BrTable(Cow::Owned(labels), arities.len() as u32),
        ]);
        for arity in arities {
            code.push(W::End);
            code.extend(std::iter::repeat_n(
                W::ArrayNewFixed {
                    array_type_index: self.row_array,
                    array_size: 0,
                },
                arity,
            ));
            code.extend([
                W::ArrayNewFixed {
                    array_type_index: self.table_array,
                    array_size: arity as u32,
                },
                W::Return,
            ]);
        }
        code.push(W::End);
        true
    }

    fn emit_rows(&self, range: Range<usize>, member: u32, code: &mut Vec<W<'static>>) {
        for id in range {
            code.extend([
                W::LocalGet(member),
                W::I32Const(id as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            match &self.tables[id] {
                Ok(rows) => {
                    for row in rows {
                        // Parsed empty lists share an array in OpenJDK. Absent
                        // attributes and constructor padding allocate fresh rows.
                        if row.as_ref().is_some_and(Vec::is_empty) {
                            code.push(W::Call(self.parsed_empty));
                            continue;
                        }
                        for annotation in row.iter().flatten() {
                            code.extend(annotation.iter().cloned());
                        }
                        code.push(W::ArrayNewFixed {
                            array_type_index: self.row_array,
                            array_size: row
                                .as_ref()
                                .map_or(0, |annotations| annotations.len() as u32),
                        });
                    }
                    code.extend([
                        W::ArrayNewFixed {
                            array_type_index: self.table_array,
                            array_size: rows.len() as u32,
                        },
                        W::Return,
                    ]);
                }
                Err(message) => throw_new_with_message(self.malformed, W::Call(*message), code),
            }
            code.push(W::End);
        }
    }
}
