//! Mutable UTF-16 storage for archive-compiled StringBuilder.

mod decimal;
mod extra;
mod mutations;
mod reads;
mod sequence;

use std::io::{Read, Seek};

use anyhow::{Context, Result};
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::java::classfile::MethodRef;

use super::{
    Body,
    boxing::Primitive,
    classes::OBJECT,
    concat::{self, Argument},
    documents::virtual_call,
    exceptions::{self, Builtin, PAYLOAD},
    language::character,
    link::Linker,
    standard,
};

pub(super) const VALUE: u32 = 0;
pub(super) const LENGTH: u32 = 1;
pub(super) const UTF16: u32 = 2;
const DEFAULT_CAPACITY: i32 = 16;

pub(super) struct TextBuilder {
    local: u32,
    append: u32,
    finish: u32,
}

impl TextBuilder {
    pub(super) fn start<R: Read + Seek>(
        local: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Self> {
        let builder = Builtin::StringBuilder;
        let class = linker.builtin_instance(builder);
        let constructor = linker
            .construct(
                OBJECT,
                &MethodRef {
                    class: builder.name().to_owned(),
                    name: "<init>".into(),
                    descriptor: "()V".into(),
                },
                class,
                class,
            )?
            .context("StringBuilder constructor")?;
        let append = virtual_call(
            builder,
            "append",
            "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
            linker,
        )?;
        let finish = virtual_call(builder, "toString", "()Ljava/lang/String;", linker)?;
        code.extend([
            W::StructNewDefault(class),
            W::LocalTee(local),
            W::Call(constructor),
        ]);
        Ok(Self {
            local,
            append,
            finish,
        })
    }

    pub(super) fn append(
        &self,
        value: impl IntoIterator<Item = W<'static>>,
        code: &mut Vec<W<'static>>,
    ) {
        code.push(W::LocalGet(self.local));
        code.extend(value);
        code.extend([W::Call(self.append), W::Drop]);
    }

    pub(super) fn finish(&self, code: &mut Vec<W<'static>>) {
        code.extend([W::LocalGet(self.local), W::Call(self.finish)]);
    }
}

#[derive(Clone, Copy)]
pub(super) enum Method {
    Empty,
    WithCapacity,
    FromString,
    FromSequence,
    Append(Argument),
    AppendChars,
    AppendCharRange,
    AppendCodePoint,
    AppendSequence(bool),
    AppendBridge(Bridge),
    DeleteRange,
    DeleteCharAt,
    InsertString,
    InsertValue(&'static str),
    InsertSequence(bool),
    Reverse,
    Repeat(bool),
    Compare(bool),
    Resize(bool),
    CodePointAt { before: bool },
    CodePointCount,
    OffsetByCodePoints,
    GetChars,
    Replace,
    InsertChar,
    Length,
    SetLength,
    CharAt,
    SetCharAt,
    Search { backwards: bool, offset: bool },
    Substring { end: bool },
    Capacity,
    ToString,
}

#[derive(Clone, Copy)]
pub(super) enum Bridge {
    Char,
    Sequence,
    Range,
}

impl Method {
    const BRIDGES: &[(&str, Self)] = &[
        (
            "(C)Ljava/lang/Appendable;",
            Self::AppendBridge(Bridge::Char),
        ),
        (
            "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;",
            Self::AppendBridge(Bridge::Sequence),
        ),
        (
            "(Ljava/lang/CharSequence;II)Ljava/lang/Appendable;",
            Self::AppendBridge(Bridge::Range),
        ),
    ];

    fn bridge(descriptor: &str) -> Option<Self> {
        Self::BRIDGES
            .iter()
            .find_map(|&(signature, method)| (signature == descriptor).then_some(method))
    }

    const BUFFER_APPEND: &[(&str, Self)] = &[
        ("(Ljava/lang/StringBuffer;)Ljava/lang/StringBuffer;", Self::AppendSequence(false)),
        (
            "(Ljava/lang/String;)Ljava/lang/StringBuffer;",
            Self::Append(Argument::String),
        ),
        (
            "(Ljava/lang/Object;)Ljava/lang/StringBuffer;",
            Self::Append(Argument::Object),
        ),
        ("([C)Ljava/lang/StringBuffer;", Self::AppendChars),
        ("([CII)Ljava/lang/StringBuffer;", Self::AppendCharRange),
        (
            "(Ljava/lang/CharSequence;)Ljava/lang/StringBuffer;",
            Self::AppendSequence(false),
        ),
        (
            "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuffer;",
            Self::AppendSequence(true),
        ),
        (
            "(Z)Ljava/lang/StringBuffer;",
            Self::Append(Argument::Primitive(Primitive::Boolean)),
        ),
        (
            "(C)Ljava/lang/StringBuffer;",
            Self::Append(Argument::Primitive(Primitive::Char)),
        ),
        (
            "(I)Ljava/lang/StringBuffer;",
            Self::Append(Argument::Primitive(Primitive::Int)),
        ),
        (
            "(J)Ljava/lang/StringBuffer;",
            Self::Append(Argument::Primitive(Primitive::Long)),
        ),
        (
            "(F)Ljava/lang/StringBuffer;",
            Self::Append(Argument::Primitive(Primitive::Float)),
        ),
        (
            "(D)Ljava/lang/StringBuffer;",
            Self::Append(Argument::Primitive(Primitive::Double)),
        ),
    ];

    const BUFFER_MUTATIONS: &[(&str, &str, Self)] = &[
        (
            "appendCodePoint",
            "(I)Ljava/lang/StringBuffer;",
            Self::AppendCodePoint,
        ),
        (
            "replace",
            "(IILjava/lang/String;)Ljava/lang/StringBuffer;",
            Self::Replace,
        ),
        (
            "delete",
            "(II)Ljava/lang/StringBuffer;",
            Self::DeleteRange,
        ),
        (
            "deleteCharAt",
            "(I)Ljava/lang/StringBuffer;",
            Self::DeleteCharAt,
        ),
        (
            "insert",
            "(ILjava/lang/String;)Ljava/lang/StringBuffer;",
            Self::InsertString,
        ),
        ("insert", "(IC)Ljava/lang/StringBuffer;", Self::InsertChar),
        ("insert", "(ID)Ljava/lang/StringBuffer;", Self::InsertValue("D")),
        ("insert", "(IF)Ljava/lang/StringBuffer;", Self::InsertValue("F")),
        ("insert", "(II)Ljava/lang/StringBuffer;", Self::InsertValue("I")),
        ("insert", "(IJ)Ljava/lang/StringBuffer;", Self::InsertValue("J")),
        ("insert", "(IZ)Ljava/lang/StringBuffer;", Self::InsertValue("Z")),
        ("insert", "(ILjava/lang/Object;)Ljava/lang/StringBuffer;", Self::InsertValue("Ljava/lang/Object;")),
        ("insert", "(I[C)Ljava/lang/StringBuffer;", Self::InsertValue("[C")),
        ("insert", "(I[CII)Ljava/lang/StringBuffer;", Self::InsertValue("[CII")),
        ("insert", "(ILjava/lang/CharSequence;)Ljava/lang/StringBuffer;", Self::InsertSequence(false)),
        ("insert", "(ILjava/lang/CharSequence;II)Ljava/lang/StringBuffer;", Self::InsertSequence(true)),
        ("compareTo", "(Ljava/lang/StringBuffer;)I", Self::Compare(false)),
        ("compareTo", "(Ljava/lang/Object;)I", Self::Compare(true)),
        ("reverse", "()Ljava/lang/StringBuffer;", Self::Reverse),
        ("repeat", "(II)Ljava/lang/StringBuffer;", Self::Repeat(true)),
        ("repeat", "(Ljava/lang/CharSequence;I)Ljava/lang/StringBuffer;", Self::Repeat(false)),
    ];

    pub(super) fn buffer_signatures() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::signatures()
            .filter(|&(name, _)| {
                name != "append"
                    && !Self::BUFFER_MUTATIONS
                        .iter()
                        .any(|&(method, _, _)| name == method)
            })
            .chain(
                Self::BUFFER_APPEND
                    .iter()
                    .chain(Self::BRIDGES)
                    .map(|&(descriptor, _)| ("append", descriptor)),
            )
            .chain(
                Self::BUFFER_MUTATIONS
                    .iter()
                    .map(|&(name, descriptor, _)| (name, descriptor)),
            )
    }

    pub(super) fn buffer_find(name: &str, descriptor: &str) -> Option<Self> {
        if name == "append" {
            Self::BUFFER_APPEND
                .iter()
                .find_map(|&(signature, method)| (signature == descriptor).then_some(method))
                .or_else(|| Self::bridge(descriptor))
        } else if Self::BUFFER_MUTATIONS
            .iter()
            .any(|&(method, _, _)| name == method)
        {
            Self::BUFFER_MUTATIONS
                .iter()
                .find_map(|&(method, signature, operation)| {
                    ((name, descriptor) == (method, signature)).then_some(operation)
                })
        } else {
            Self::find(name, descriptor)
        }
    }

    pub(super) fn buffer_synchronized(self) -> bool {
        !matches!(
            self,
            Self::Empty
                | Self::WithCapacity
                | Self::FromString
                | Self::FromSequence
                | Self::AppendBridge(_)
                | Self::Search { offset: false, .. }
        )
    }

    const OPERATIONS: &[(&str, &str, Self)] = &[
        ("<init>", "()V", Self::Empty),
        ("<init>", "(I)V", Self::WithCapacity),
        ("<init>", "(Ljava/lang/String;)V", Self::FromString),
        ("<init>", "(Ljava/lang/CharSequence;)V", Self::FromSequence),
        ("length", "()I", Self::Length),
        ("setLength", "(I)V", Self::SetLength),
        ("charAt", "(I)C", Self::CharAt),
        ("setCharAt", "(IC)V", Self::SetCharAt),
        ("indexOf", "(Ljava/lang/String;)I", Self::Search { backwards: false, offset: false }),
        ("indexOf", "(Ljava/lang/String;I)I", Self::Search { backwards: false, offset: true }),
        ("lastIndexOf", "(Ljava/lang/String;)I", Self::Search { backwards: true, offset: false }),
        ("lastIndexOf", "(Ljava/lang/String;I)I", Self::Search { backwards: true, offset: true }),
        (
            "substring",
            "(I)Ljava/lang/String;",
            Self::Substring { end: false },
        ),
        (
            "substring",
            "(II)Ljava/lang/String;",
            Self::Substring { end: true },
        ),
        (
            "subSequence",
            "(II)Ljava/lang/CharSequence;",
            Self::Substring { end: true },
        ),
        (
            "replace",
            "(IILjava/lang/String;)Ljava/lang/StringBuilder;",
            Self::Replace,
        ),
        (
            "delete",
            "(II)Ljava/lang/StringBuilder;",
            Self::DeleteRange,
        ),
        (
            "deleteCharAt",
            "(I)Ljava/lang/StringBuilder;",
            Self::DeleteCharAt,
        ),
        (
            "insert",
            "(ILjava/lang/String;)Ljava/lang/StringBuilder;",
            Self::InsertString,
        ),
        ("insert", "(IC)Ljava/lang/StringBuilder;", Self::InsertChar),
        ("insert", "(ID)Ljava/lang/StringBuilder;", Self::InsertValue("D")),
        ("insert", "(IF)Ljava/lang/StringBuilder;", Self::InsertValue("F")),
        ("insert", "(II)Ljava/lang/StringBuilder;", Self::InsertValue("I")),
        ("insert", "(IJ)Ljava/lang/StringBuilder;", Self::InsertValue("J")),
        ("insert", "(IZ)Ljava/lang/StringBuilder;", Self::InsertValue("Z")),
        ("insert", "(ILjava/lang/Object;)Ljava/lang/StringBuilder;", Self::InsertValue("Ljava/lang/Object;")),
        ("insert", "(I[C)Ljava/lang/StringBuilder;", Self::InsertValue("[C")),
        ("insert", "(I[CII)Ljava/lang/StringBuilder;", Self::InsertValue("[CII")),
        ("insert", "(ILjava/lang/CharSequence;)Ljava/lang/StringBuilder;", Self::InsertSequence(false)),
        ("insert", "(ILjava/lang/CharSequence;II)Ljava/lang/StringBuilder;", Self::InsertSequence(true)),
        ("compareTo", "(Ljava/lang/StringBuilder;)I", Self::Compare(false)),
        ("compareTo", "(Ljava/lang/Object;)I", Self::Compare(true)),
        ("reverse", "()Ljava/lang/StringBuilder;", Self::Reverse),
        ("repeat", "(II)Ljava/lang/StringBuilder;", Self::Repeat(true)),
        ("repeat", "(Ljava/lang/CharSequence;I)Ljava/lang/StringBuilder;", Self::Repeat(false)),
        ("capacity", "()I", Self::Capacity),
        ("append", "(Ljava/lang/StringBuffer;)Ljava/lang/StringBuilder;", Self::AppendSequence(false)),
        ("ensureCapacity", "(I)V", Self::Resize(false)),
        ("trimToSize", "()V", Self::Resize(true)),
        ("codePointAt", "(I)I", Self::CodePointAt { before: false }),
        ("codePointBefore", "(I)I", Self::CodePointAt { before: true }),
        ("codePointCount", "(II)I", Self::CodePointCount),
        ("offsetByCodePoints", "(II)I", Self::OffsetByCodePoints),
        ("getChars", "(II[CI)V", Self::GetChars),
        ("toString", "()Ljava/lang/String;", Self::ToString),
        (
            "append",
            "(Ljava/lang/String;)Ljava/lang/StringBuilder;",
            Self::Append(Argument::String),
        ),
        (
            "append",
            "(Ljava/lang/Object;)Ljava/lang/StringBuilder;",
            Self::Append(Argument::Object),
        ),
        ("append", "([C)Ljava/lang/StringBuilder;", Self::AppendChars),
        (
            "append",
            "([CII)Ljava/lang/StringBuilder;",
            Self::AppendCharRange,
        ),
        (
            "appendCodePoint",
            "(I)Ljava/lang/StringBuilder;",
            Self::AppendCodePoint,
        ),
        (
            "append",
            "(Ljava/lang/CharSequence;)Ljava/lang/StringBuilder;",
            Self::AppendSequence(false),
        ),
        (
            "append",
            "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;",
            Self::AppendSequence(true),
        ),
        (
            "append",
            "(Z)Ljava/lang/StringBuilder;",
            Self::Append(Argument::Primitive(Primitive::Boolean)),
        ),
        (
            "append",
            "(C)Ljava/lang/StringBuilder;",
            Self::Append(Argument::Primitive(Primitive::Char)),
        ),
        (
            "append",
            "(I)Ljava/lang/StringBuilder;",
            Self::Append(Argument::Primitive(Primitive::Int)),
        ),
        (
            "append",
            "(J)Ljava/lang/StringBuilder;",
            Self::Append(Argument::Primitive(Primitive::Long)),
        ),
        (
            "append",
            "(F)Ljava/lang/StringBuilder;",
            Self::Append(Argument::Primitive(Primitive::Float)),
        ),
        (
            "append",
            "(D)Ljava/lang/StringBuilder;",
            Self::Append(Argument::Primitive(Primitive::Double)),
        ),
    ];

    pub fn signatures() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::OPERATIONS
            .iter()
            .map(|&(name, descriptor, _)| (name, descriptor))
            .chain(
                Self::BRIDGES
                    .iter()
                    .map(|&(descriptor, _)| ("append", descriptor)),
            )
    }

    pub fn find(name: &str, descriptor: &str) -> Option<Self> {
        Self::OPERATIONS
            .iter()
            .find(|&&(method, signature, _)| (method, signature) == (name, descriptor))
            .map(|&(_, _, operation)| operation)
            .or_else(|| {
                (name == "append")
                    .then(|| Self::bridge(descriptor))
                    .flatten()
            })
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let string = linker.runtime_string();
        let chars = linker.classes.load("[C")?;
        let layout = Layout { class, chars };
        let mut locals = Vec::new();
        match self {
            Self::InsertValue(_) | Self::Reverse | Self::Compare(_) | Self::Resize(_) | Self::Repeat(_) => {
                locals = extra::emit(self, layout, linker, &mut code)?;
            }
            Self::Empty | Self::WithCapacity => {
                layout.receiver(&mut code);
                if matches!(self, Self::WithCapacity) {
                    code.extend([
                        W::LocalGet(1),
                        W::I32Const(0),
                        W::I32LtS,
                        W::If(BlockType::Empty),
                    ]);
                    code.extend(exceptions::throw_new(
                        linker.exception(Builtin::NegativeArraySizeException),
                    ));
                    code.extend([W::End, W::LocalGet(1)]);
                } else {
                    code.push(W::I32Const(DEFAULT_CAPACITY));
                }
                code.extend([W::ArrayNewDefault(chars), layout.set(VALUE)]);
            }
            Self::FromString => {
                let (source, length, capacity, dest) = (2, 3, 4, 5);
                code.push(W::LocalGet(1));
                exceptions::check_nonnull(
                    &mut code,
                    1,
                    linker.exception(Builtin::NullPointerException),
                );
                code.push(W::Drop);
                code.extend(standard::text(1, string, chars));
                code.extend([
                    W::LocalTee(source),
                    layout.cast_chars(),
                    W::ArrayLen,
                    W::LocalTee(length),
                    W::I32Const(DEFAULT_CAPACITY),
                ]);
                checked_add(
                    capacity,
                    linker.exception(Builtin::OutOfMemoryError),
                    &mut code,
                );
                code.extend([
                    W::LocalGet(capacity),
                    W::ArrayNewDefault(chars),
                    W::LocalSet(dest),
                ]);
                layout.copy(dest, W::I32Const(0), source, length, &mut code);
                layout.store(VALUE, dest, &mut code);
                layout.store(LENGTH, length, &mut code);
                if tracks_encoding(linker.classes.target_release()) {
                    sequence::track_encoding(
                        layout,
                        source,
                        W::I32Const(0),
                        length,
                        capacity,
                        &mut code,
                    );
                }
                locals.extend([PAYLOAD, ValType::I32, ValType::I32, PAYLOAD]);
            }
            Self::FromSequence => {
                locals.extend(sequence::construct(layout, string, linker, &mut code)?);
            }
            Self::Append(Argument::Primitive(Primitive::Char)) => {
                locals.extend(append_char(
                    layout,
                    linker.exception(Builtin::OutOfMemoryError),
                    linker.classes.target_release(),
                    &mut code,
                ));
            }
            Self::Append(Argument::Primitive(Primitive::Int)) => {
                locals.extend(append_int(
                    layout,
                    linker.exception(Builtin::OutOfMemoryError),
                    &mut code,
                ));
            }
            Self::Append(Argument::Primitive(Primitive::Long)) => {
                locals.extend(append_long(
                    layout,
                    linker.exception(Builtin::OutOfMemoryError),
                    &mut code,
                ));
            }
            Self::Append(Argument::Primitive(primitive @ (Primitive::Float | Primitive::Double))) => {
                locals.extend(append_floating(
                    layout,
                    primitive == Primitive::Double,
                    linker,
                    &mut code,
                ));
            }
            Self::Append(_) | Self::AppendChars => {
                if let Self::Append(argument) = self {
                    concat::argument_chars(argument, 1, string, chars, linker, &mut code)?;
                } else {
                    code.push(W::LocalGet(1));
                    exceptions::check_nonnull(
                        &mut code,
                        1,
                        linker.exception(Builtin::NullPointerException),
                    );
                }
                locals.extend(append(
                    layout,
                    linker.exception(Builtin::OutOfMemoryError),
                    tracks_encoding(linker.classes.target_release())
                        && !matches!(self, Self::Append(Argument::Primitive(kind)) if kind != Primitive::Char),
                    linker.classes.target_release() >= 25
                        && matches!(self, Self::Append(Argument::String | Argument::Object)),
                    &mut code,
                ));
            }
            Self::AppendCharRange => {
                locals.extend(append_char_range(layout, string, linker, &mut code))
            }
            Self::AppendCodePoint => {
                locals.extend(append_code_point(layout, class, linker, &mut code)?)
            }
            Self::DeleteCharAt => {
                locals.extend(mutations::delete_char(layout, string, linker, &mut code));
            }
            Self::DeleteRange => {
                locals.extend(mutations::delete_range(layout, string, linker, &mut code));
            }
            Self::InsertString | Self::Replace => {
                locals.extend(mutations::splice_string(
                    layout, string, matches!(self, Self::Replace), linker, &mut code,
                )?);
            }
            Self::InsertChar => {
                locals.extend(mutations::insert_char(layout, string, linker, &mut code));
            }
            Self::AppendBridge(part) => {
                let owner = linker.classes.builtin(class).expect("builder class");
                let (arguments, count) = match part {
                    Bridge::Char => ("C", 2),
                    Bridge::Sequence => ("Ljava/lang/CharSequence;", 2),
                    Bridge::Range => ("Ljava/lang/CharSequence;II", 4),
                };
                let descriptor = format!("({arguments})L{};", owner.name());
                let append = super::documents::virtual_call(owner, "append", &descriptor, linker)?;
                code.extend((0..count).map(W::LocalGet));
                code.push(W::Call(append));
            }
            Self::AppendSequence(range) | Self::InsertSequence(range) => {
                let insert = matches!(self, Self::InsertSequence(_));
                locals = sequence::write(layout, string, range, insert, linker, &mut code)?;
            }
            Self::CodePointAt { before } => {
                locals = reads::point(layout, string, before, linker, &mut code)?;
            }
            Self::OffsetByCodePoints | Self::CodePointCount | Self::GetChars => {
                locals = reads::range(self, layout, string, linker, &mut code)?;
            }
            Self::Length => {
                layout.receiver(&mut code);
                code.push(layout.get(LENGTH));
            }
            Self::SetLength => locals.extend(set_length(layout, string, linker, &mut code)),
            Self::CharAt | Self::SetCharAt => {
                let setting = matches!(self, Self::SetCharAt);
                let length = if setting { 3 } else { 2 };
                mutations::require_index(layout, string, 1, length, linker, &mut code);
                locals.push(ValType::I32);
                layout.receiver(&mut code);
                code.extend([
                    layout.get(VALUE),
                    layout.cast_chars(),
                    W::LocalGet(1),
                ]);
                if setting {
                    code.extend([
                        W::LocalGet(2),
                        W::ArraySet(chars),
                        W::LocalGet(2),
                        W::I32Const(255),
                        W::I32GtU,
                        W::If(BlockType::Empty),
                    ]);
                    sequence::set_utf16(layout, &mut code);
                    code.push(W::End);
                } else {
                    code.push(W::ArrayGetU(chars));
                }
            }
            Self::Capacity => {
                layout.receiver(&mut code);
                code.extend([layout.get(VALUE), layout.cast_chars(), W::ArrayLen]);
            }
            Self::Search { backwards, offset: false }
                if linker.classes.builtin(class) == Some(Builtin::StringBuffer) =>
            {
                let name = if backwards { "lastIndexOf" } else { "indexOf" };
                let search = super::documents::virtual_call(
                    Builtin::StringBuffer, name, "(Ljava/lang/String;I)I", linker,
                )?;
                code.extend([W::LocalGet(0), W::LocalGet(1)]);
                if backwards {
                    layout.receiver(&mut code);
                    code.push(layout.get(LENGTH));
                } else {
                    code.push(W::I32Const(0));
                }
                code.push(W::Call(search));
            }
            Self::Search { backwards, offset } => {
                use standard::string_search::Search;
                locals.extend(Search::substring(backwards, offset).emit_on(
                    [string, chars], linker, &mut code, |haystack, length, code| {
                        layout.receiver(code);
                        code.extend([layout.get(VALUE), W::LocalSet(haystack)]);
                        layout.receiver(code);
                        code.extend([layout.get(LENGTH), W::LocalSet(length)]);
                    },
                ));
            }
            Self::Substring { end } => {
                let (length, stop, count, result) = if end { (3, 2, 4, 5) } else { (2, 2, 3, 4) };
                layout.receiver(&mut code);
                code.extend([
                    layout.get(LENGTH),
                    W::LocalSet(length),
                    W::LocalGet(1),
                    W::LocalGet(stop),
                    W::I32GtU,
                    W::LocalGet(stop),
                    W::LocalGet(length),
                    W::I32GtU,
                    W::I32Or,
                    W::If(BlockType::Empty),
                ]);
                reads::slice_error([string, chars], stop, length, count, linker, &mut code);
                code.extend([
                    W::End,
                    W::LocalGet(stop),
                    W::LocalGet(1),
                    W::I32Sub,
                    W::LocalSet(count),
                ]);
                // OpenJDK 8 and 11 construct a distinct String even for an empty slice.
                if linker.classes.target_release() >= 17 {
                    code.extend([
                        W::LocalGet(count),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::Call(linker.string_literal(&[]).1),
                        W::Return,
                        W::End,
                    ]);
                }
                code.extend([
                    W::LocalGet(count),
                    W::ArrayNewDefault(chars),
                    W::LocalTee(result),
                    layout.cast_chars(),
                    W::I32Const(0),
                ]);
                layout.receiver(&mut code);
                code.extend([
                    layout.get(VALUE),
                    layout.cast_chars(),
                    W::LocalGet(1),
                    W::LocalGet(count),
                    W::ArrayCopy {
                        array_type_index_dst: chars,
                        array_type_index_src: chars,
                    },
                    W::LocalGet(result),
                    W::StructNew(string),
                ]);
                locals.extend([ValType::I32, ValType::I32, PAYLOAD]);
            }
            Self::ToString => {
                let (length, source, dest) = (1, 2, 3);
                layout.receiver(&mut code);
                code.extend([layout.get(LENGTH), W::LocalSet(length)]);
                if matches!(linker.classes.target_release(), 17 | 25) {
                    code.extend([
                        W::LocalGet(length),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::Call(linker.string_literal(&[]).1),
                        W::Return,
                        W::End,
                    ]);
                }
                layout.receiver(&mut code);
                code.extend([
                    layout.get(VALUE),
                    W::LocalSet(source),
                    W::LocalGet(length),
                    W::ArrayNewDefault(chars),
                    W::LocalSet(dest),
                ]);
                layout.copy(dest, W::I32Const(0), source, length, &mut code);
                code.extend([W::LocalGet(dest), W::StructNew(string)]);
                locals.extend([ValType::I32, PAYLOAD, PAYLOAD]);
            }
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

#[derive(Clone, Copy)]
struct Layout {
    class: u32,
    chars: u32,
}

impl Layout {
    fn receiver(&self, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalGet(0),
            W::RefCastNonNull(HeapType::Concrete(self.class)),
        ]);
    }

    fn get(&self, field: u32) -> W<'static> {
        W::StructGet {
            struct_type_index: self.class,
            field_index: field,
        }
    }

    fn set(&self, field: u32) -> W<'static> {
        W::StructSet {
            struct_type_index: self.class,
            field_index: field,
        }
    }

    fn cast_chars(&self) -> W<'static> {
        W::RefCastNonNull(HeapType::Concrete(self.chars))
    }

    fn store(&self, field: u32, local: u32, code: &mut Vec<W<'static>>) {
        self.receiver(code);
        code.extend([W::LocalGet(local), self.set(field)]);
    }

    fn copy(
        &self,
        dest: u32,
        offset: W<'static>,
        source: u32,
        length: u32,
        code: &mut Vec<W<'static>>,
    ) {
        self.copy_range(dest, offset, source, W::I32Const(0), length, code);
    }

    fn copy_range(
        &self,
        dest: u32,
        offset: W<'static>,
        source: u32,
        start: W<'static>,
        length: u32,
        code: &mut Vec<W<'static>>,
    ) {
        code.extend([
            W::LocalGet(dest),
            self.cast_chars(),
            offset,
            W::LocalGet(source),
            self.cast_chars(),
            start,
            W::LocalGet(length),
            W::ArrayCopy {
                array_type_index_dst: self.chars,
                array_type_index_src: self.chars,
            },
        ]);
    }
}

fn set_length<R: Read + Seek>(
    layout: Layout,
    string: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> [ValType; 4] {
    let (length, old_length, buffer, capacity, grown) = (1, 2, 3, 4, 5);
    code.extend([
        W::LocalGet(length),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    standard::string_ranges::throw_indices(
        [string, layout.chars],
        &[("String index out of range: ", length)],
        linker,
        code,
    );
    code.push(W::End);
    layout.receiver(code);
    code.extend([
        layout.get(LENGTH),
        W::LocalTee(old_length),
        W::LocalGet(length),
        W::I32LtU,
        W::If(BlockType::Empty),
    ]);
    prepare_append(layout, [buffer, old_length, length, capacity, grown], code);
    code.extend([
        W::LocalGet(buffer),
        layout.cast_chars(),
        W::LocalGet(old_length),
        W::I32Const(0),
        W::LocalGet(length),
        W::LocalGet(old_length),
        W::I32Sub,
        W::ArrayFill(layout.chars),
    ]);
    layout.store(VALUE, buffer, code);
    code.push(W::End);
    layout.store(LENGTH, length, code);
    [ValType::I32, PAYLOAD, ValType::I32, PAYLOAD]
}

fn concrete_ref(type_index: u32) -> ValType {
    ValType::Ref(RefType {
        nullable: true,
        heap_type: HeapType::Concrete(type_index),
    })
}

fn prepare_append_typed(layout: Layout, locals: [u32; 6], code: &mut Vec<W<'static>>) {
    prepare_typed_growth(layout, locals, None, code);
}

enum Inflation {
    Character(u32),
    Text { source: u32, length: u32 },
}

fn prepare_typed_growth(
    layout: Layout,
    [receiver, buffer, length, total, capacity, grown]: [u32; 6],
    inflation: Option<Inflation>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(receiver),
        layout.get(VALUE),
        layout.cast_chars(),
        W::LocalTee(buffer),
        W::ArrayLen,
        W::LocalTee(capacity),
        W::LocalGet(total),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(capacity),
        W::I32Const(2),
    ]);
    if let Some(input) = inflation {
        // JDK 25 computes preferred growth in bytes using the new coder.
        // When growth coincides with inflation, the preferred character
        // capacity is old + 2 instead of twice old + 2. The old capacity
        // stays on the stack, freeing its local for the scan cursor.
        sequence::track_encoding(layout, buffer, W::I32Const(0), length, capacity, code);
        code.extend([W::LocalGet(receiver), layout.get(UTF16), W::I32Eqz]);
        match input {
            Inflation::Character(unit) => code.extend([
                W::LocalGet(unit), W::I32Const(255), W::I32GtU,
            ]),
            Inflation::Text { source, length } => {
                sequence::track_encoding(layout, source, W::I32Const(0), length, capacity, code);
                code.extend([W::LocalGet(receiver), layout.get(UTF16)]);
            }
        }
        code.extend([W::I32And, W::I32Sub]);
    }
    code.extend([
        W::I32Mul,
        W::I32Const(2),
        W::I32Add,
        W::LocalTee(capacity),
        W::LocalGet(total),
        W::LocalGet(capacity),
        W::LocalGet(total),
        W::I32GtS,
        W::Select,
        W::ArrayNewDefault(layout.chars),
        W::LocalTee(grown),
        W::I32Const(0),
        W::LocalGet(buffer),
        W::I32Const(0),
        W::LocalGet(length),
        W::ArrayCopy {
            array_type_index_dst: layout.chars,
            array_type_index_src: layout.chars,
        },
        W::LocalGet(receiver),
        W::LocalGet(grown),
        layout.set(VALUE),
        W::LocalGet(grown),
        W::LocalSet(buffer),
        W::End,
    ]);
}

fn append_char(
    layout: Layout,
    oom: u32,
    release: u16,
    code: &mut Vec<W<'static>>,
) -> [ValType; 6] {
    let (receiver, buffer, grown, length, total, capacity) = (2, 3, 4, 5, 6, 7);
    code.extend([
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(layout.class)),
        W::LocalTee(receiver),
        layout.get(LENGTH),
        W::LocalTee(length),
        W::I32Const(1),
    ]);
    checked_add(total, oom, code);
    prepare_typed_growth(
        layout,
        [receiver, buffer, length, total, capacity, grown],
        (release >= 25).then_some(Inflation::Character(1)),
        code,
    );
    code.extend([
        W::LocalGet(buffer),
        W::LocalGet(length),
        W::LocalGet(1),
        W::ArraySet(layout.chars),
        W::LocalGet(receiver),
        W::LocalGet(total),
        layout.set(LENGTH),
    ]);
    if tracks_encoding(release) {
        code.extend([
            W::LocalGet(1),
            W::I32Const(255),
            W::I32GtU,
            W::If(BlockType::Empty),
            W::LocalGet(receiver),
            W::I32Const(1),
            layout.set(UTF16),
            W::End,
        ]);
    }
    code.push(W::LocalGet(0));
    [
        concrete_ref(layout.class),
        concrete_ref(layout.chars),
        concrete_ref(layout.chars),
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ]
}

fn append_int(layout: Layout, oom: u32, code: &mut Vec<W<'static>>) -> [ValType; 9] {
    let (receiver, buffer, grown, digits, magnitude, length, total, capacity, index) =
        (2, 3, 4, 5, 6, 7, 8, 9, 10);
    concat::integer::magnitude(1, code);
    code.push(W::LocalSet(magnitude));
    concat::integer::digits(magnitude, code);
    code.extend([
        W::LocalGet(1),
        W::I32Const(0),
        W::I32LtS,
        W::I32Add,
        W::LocalSet(digits),
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(layout.class)),
        W::LocalTee(receiver),
        layout.get(LENGTH),
        W::LocalTee(length),
        W::LocalGet(digits),
    ]);
    checked_add(total, oom, code);
    prepare_append_typed(
        layout,
        [receiver, buffer, length, total, capacity, grown],
        code,
    );
    code.extend([
        W::LocalGet(1),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(buffer),
        W::LocalGet(length),
        W::I32Const(45),
        W::ArraySet(layout.chars),
        W::End,
        W::LocalGet(total),
        W::LocalSet(index),
        W::Loop(BlockType::Empty),
        W::LocalGet(buffer),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(index),
        W::LocalGet(magnitude),
        W::I32Const(10),
        W::I32RemU,
        W::I32Const(48),
        W::I32Add,
        W::ArraySet(layout.chars),
        W::LocalGet(magnitude),
        W::I32Const(10),
        W::I32DivU,
        W::LocalTee(magnitude),
        W::BrIf(0),
        W::End,
        W::LocalGet(receiver),
        W::LocalGet(total),
        layout.set(LENGTH),
        W::LocalGet(0),
    ]);
    [
        concrete_ref(layout.class),
        concrete_ref(layout.chars),
        concrete_ref(layout.chars),
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ]
}

fn append_long(layout: Layout, oom: u32, code: &mut Vec<W<'static>>) -> [ValType; 10] {
    let (receiver, buffer, grown, digits, magnitude, counting, length, total, capacity, index) =
        (2, 3, 4, 5, 6, 7, 8, 9, 10, 11);
    code.extend([
        W::LocalGet(1),
        W::I64Const(0),
        W::I64LtS,
        W::LocalTee(digits),
        W::If(BlockType::Result(ValType::I64)),
        W::I64Const(0),
        W::LocalGet(1),
        W::I64Sub,
        W::Else,
        W::LocalGet(1),
        W::End,
        W::LocalTee(magnitude),
        W::LocalSet(counting),
        W::Loop(BlockType::Empty),
        W::LocalGet(digits),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(digits),
        W::LocalGet(counting),
        W::I64Const(10),
        W::I64DivU,
        W::LocalTee(counting),
        W::I64Const(0),
        W::I64Ne,
        W::BrIf(0),
        W::End,
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(layout.class)),
        W::LocalTee(receiver),
        layout.get(LENGTH),
        W::LocalTee(length),
        W::LocalGet(digits),
    ]);
    checked_add(total, oom, code);
    prepare_append_typed(
        layout,
        [receiver, buffer, length, total, capacity, grown],
        code,
    );
    code.extend([
        W::LocalGet(1),
        W::I64Const(0),
        W::I64LtS,
        W::If(BlockType::Empty),
        W::LocalGet(buffer),
        W::LocalGet(length),
        W::I32Const(45),
        W::ArraySet(layout.chars),
        W::End,
        W::LocalGet(total),
        W::LocalSet(index),
        W::Loop(BlockType::Empty),
        W::LocalGet(buffer),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(index),
        W::LocalGet(magnitude),
        W::I64Const(10),
        W::I64RemU,
        W::I32WrapI64,
        W::I32Const(48),
        W::I32Add,
        W::ArraySet(layout.chars),
        W::LocalGet(magnitude),
        W::I64Const(10),
        W::I64DivU,
        W::LocalTee(magnitude),
        W::I64Const(0),
        W::I64Ne,
        W::BrIf(0),
        W::End,
        W::LocalGet(receiver),
        W::LocalGet(total),
        layout.set(LENGTH),
        W::LocalGet(0),
    ]);
    [
        concrete_ref(layout.class),
        concrete_ref(layout.chars),
        concrete_ref(layout.chars),
        ValType::I32,
        ValType::I64,
        ValType::I64,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ]
}

fn append_floating<R: Read + Seek>(
    layout: Layout,
    is_double: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Vec<ValType> {
    let (receiver, buffer, grown, length, written, total, capacity) = (2, 3, 4, 5, 6, 7, 8);
    let oom = linker.exception(Builtin::OutOfMemoryError);
    let is_legacy = i32::from(linker.classes.target_release() <= 17);
    let write_fn = linker.import(crate::wasm::archive_runtime::Import::WriteFloatingToChars);
    let push_bits = |code: &mut Vec<W<'static>>| {
        code.push(W::LocalGet(1));
        if is_double {
            code.push(W::I64ReinterpretF64);
        } else {
            code.extend([W::I32ReinterpretF32, W::I64ExtendI32U]);
        }
    };
    code.extend([
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(layout.class)),
        W::LocalTee(receiver),
        layout.get(LENGTH),
        W::LocalSet(length),
    ]);
    if linker.classes.target_release() >= 25 {
        // Java 25 reserves the formatter's maximum width before writing.
        // This is observable through capacity(), even for zeros and NaNs.
        code.extend([W::LocalGet(length), W::I32Const(if is_double { 24 } else { 15 })]);
        checked_add(total, oom, code);
        prepare_append_typed(layout, [receiver, buffer, length, total, capacity, grown], code);
    } else {
        code.extend([
            W::LocalGet(receiver),
            layout.get(VALUE),
            layout.cast_chars(),
            W::LocalSet(buffer),
        ]);
    }
    let decimal_locals = decimal::append(layout, is_double, [buffer, length, receiver], code);
    code.extend([
        W::LocalGet(buffer),
        W::RefAsNonNull,
        W::LocalGet(length),
    ]);
    push_bits(code);
    code.extend([
        W::I32Const(i32::from(is_double)),
        W::I32Const(is_legacy),
        W::Call(write_fn),
        W::LocalTee(written),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(length),
        W::I32Const(0),
        W::LocalGet(written),
        W::I32Sub,
    ]);
    checked_add(total, oom, code);
    prepare_append_typed(
        layout,
        [receiver, buffer, length, total, capacity, grown],
        code,
    );
    code.extend([W::LocalGet(buffer), W::RefAsNonNull, W::LocalGet(length)]);
    push_bits(code);
    code.extend([
        W::I32Const(i32::from(is_double)),
        W::I32Const(is_legacy),
        W::Call(write_fn),
        W::Drop,
        W::Else,
        W::LocalGet(length),
        W::LocalGet(written),
        W::I32Add,
        W::LocalSet(total),
        W::End,
        W::LocalGet(receiver),
        W::LocalGet(total),
        layout.set(LENGTH),
        W::LocalGet(0),
    ]);
    let mut locals = vec![
        concrete_ref(layout.class),
        concrete_ref(layout.chars),
        concrete_ref(layout.chars),
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ];
    locals.extend(decimal_locals);
    locals
}

pub(super) fn tracks_encoding(release: u16) -> bool {
    release >= 25 || sequence::reads_after_inflating(release)
}

// Suffix and builder storage are distinct. Both the standalone method and
// the inlined path can combine the Latin-1 check with the short copy.
pub(super) fn copy_short(
    [class, chars]: [u32; 2],
    [receiver, buffer, length, suffix, added]: [u32; 5],
    [cursor, bits, unit]: [u32; 3],
    track_encoding: bool,
    code: &mut Vec<W<'static>>,
) {
    if track_encoding {
        code.extend([W::I32Const(0), W::LocalSet(bits)]);
    }
    code.extend([
        W::I32Const(0),
        W::LocalSet(cursor),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(cursor),
        W::LocalGet(added),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(buffer),
        W::LocalGet(length),
        W::LocalGet(cursor),
        W::I32Add,
        W::LocalGet(suffix),
        W::LocalGet(cursor),
        W::ArrayGetU(chars),
    ]);
    if track_encoding {
        code.extend([W::LocalTee(unit), W::LocalGet(bits), W::I32Or, W::LocalSet(bits), W::LocalGet(unit)]);
    }
    code.extend([
        W::ArraySet(chars),
        W::LocalGet(cursor),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(cursor),
        W::Br(0),
        W::End,
        W::End,
    ]);
    if track_encoding {
        code.extend([W::LocalGet(bits), W::I32Const(255), W::I32GtU, W::If(BlockType::Empty)]);
        code.extend([
            W::LocalGet(receiver),
            W::I32Const(1),
            W::StructSet { struct_type_index: class, field_index: UTF16 },
        ]);
        code.push(W::End);
    }
}

fn append(
    layout: Layout,
    oom: u32,
    track_encoding: bool,
    combined_growth: bool,
    code: &mut Vec<W<'static>>,
) -> [ValType; 9] {
    let (suffix, receiver, buffer, grown, added, length, total, capacity) =
        (2, 3, 4, 5, 6, 7, 8, 9);
    code.extend([
        layout.cast_chars(),
        W::LocalTee(suffix),
        W::ArrayLen,
        W::LocalSet(added),
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(layout.class)),
        W::LocalTee(receiver),
        layout.get(LENGTH),
        W::LocalTee(length),
        W::LocalGet(added),
    ]);
    checked_add(total, oom, code);
    prepare_typed_growth(
        layout,
        [receiver, buffer, length, total, capacity, grown],
        combined_growth.then_some(Inflation::Text { source: suffix, length: added }),
        code,
    );
    // The short copy can reuse the growth temporaries.
    let (cursor, bits) = (capacity, 10);
    code.extend([
        W::LocalGet(added),
        W::I32Const(32),
        W::I32LeU,
        W::If(BlockType::Empty),
    ]);
    copy_short(
        [layout.class, layout.chars], [receiver, buffer, length, suffix, added],
        [cursor, bits, total], track_encoding, code,
    );
    code.extend([
        W::Else,
        W::LocalGet(buffer),
        W::LocalGet(length),
        W::LocalGet(suffix),
        W::I32Const(0),
        W::LocalGet(added),
        W::ArrayCopy {
            array_type_index_dst: layout.chars,
            array_type_index_src: layout.chars,
        },
    ]);
    if track_encoding {
        sequence::track_encoding(layout, suffix, W::I32Const(0), added, capacity, code);
    }
    code.extend([
        W::End,
        W::LocalGet(receiver),
        W::LocalGet(length),
        W::LocalGet(added),
        W::I32Add,
        layout.set(LENGTH),
    ]);
    code.push(W::LocalGet(0));
    [
        concrete_ref(layout.chars),
        concrete_ref(layout.class),
        concrete_ref(layout.chars),
        concrete_ref(layout.chars),
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ]
}

fn append_char_range<R: Read + Seek>(
    layout: Layout,
    string: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> [ValType; 7] {
    let (length, total, buffer, capacity, grown, source_length, end) = (4, 5, 6, 7, 8, 9, 10);
    let release = linker.classes.target_release();
    let oom = linker.exception(Builtin::OutOfMemoryError);
    let grow = |code: &mut Vec<W<'static>>| {
        layout.receiver(code);
        code.extend([layout.get(LENGTH), W::LocalTee(length), W::LocalGet(3)]);
        if release == 8 {
            // A negative count will fail in arraycopy without contributing to capacity.
            code.extend([
                W::I32Const(0),
                W::LocalGet(3),
                W::I32Const(0),
                W::I32GeS,
                W::Select,
            ]);
        }
        checked_add(total, oom, code);
        prepare_append(layout, [buffer, length, total, capacity, grown], code);
        layout.store(VALUE, buffer, code);
    };
    if release == 8 {
        grow(code);
    }
    code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    let null = linker.exception(Builtin::NullPointerException);
    if release >= 17 {
        let parameter = if release == 17 { "<parameter1>" } else { "str" };
        let message = concat::word(
            &format!("Cannot read the array length because \"{parameter}\" is null"),
            linker,
        );
        exceptions::throw_new_with_message(null, W::Call(message), code);
    } else {
        code.extend(exceptions::throw_new(null));
    }
    code.extend([
        W::End,
        W::LocalGet(2),
        W::LocalGet(3),
        W::I32Add,
        W::LocalSet(end),
        W::LocalGet(1),
        layout.cast_chars(),
        W::ArrayLen,
        W::LocalSet(source_length),
        W::LocalGet(2),
        W::LocalGet(source_length),
        W::I32GtU,
        W::LocalGet(3),
        W::LocalGet(source_length),
        W::LocalGet(2),
        W::I32Sub,
        W::I32GtU,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    if release == 8 {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::ArrayIndexOutOfBoundsException),
        ));
    } else {
        let parts = if release >= 21 {
            [
                ("Range [", 2),
                (", ", end),
                (") out of bounds for length ", source_length),
            ]
        } else {
            [("start ", 2), (", end ", end), (", length ", source_length)]
        };
        standard::string_ranges::throw_index_message(
            Builtin::IndexOutOfBoundsException,
            [string, layout.chars],
            &parts,
            linker,
            code,
        );
    }
    code.push(W::End);
    if release != 8 {
        grow(code);
    }
    layout.copy_range(buffer, W::LocalGet(length), 1, W::LocalGet(2), 3, code);
    layout.store(LENGTH, total, code);
    if tracks_encoding(release) {
        sequence::track_encoding(layout, 1, W::LocalGet(2), end, capacity, code);
    }
    code.push(W::LocalGet(0));
    [
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
    ]
}

fn append_code_point<R: Read + Seek>(
    layout: Layout,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<[ValType; 6]> {
    let (length, total, buffer, capacity, grown, supplementary) = (2, 3, 4, 5, 6, 7);
    let release = linker.classes.target_release();
    character::validate_code_point(class, 1, linker, code)?;
    layout.receiver(code);
    code.extend([
        layout.get(LENGTH),
        W::LocalTee(length),
        W::LocalGet(1),
        W::I32Const(0x10000),
        W::I32GeU,
        W::LocalTee(supplementary),
        W::I32Const(1),
        W::I32Add,
    ]);
    checked_add(total, linker.exception(Builtin::OutOfMemoryError), code);
    prepare_append(layout, [buffer, length, total, capacity, grown], code);
    code.extend([
        W::LocalGet(buffer),
        layout.cast_chars(),
        W::LocalGet(length),
        W::LocalGet(supplementary),
        W::If(BlockType::Result(ValType::I32)),
    ]);
    character::surrogate(1, true, code);
    code.extend([
        W::Else,
        W::LocalGet(1),
        W::End,
        W::ArraySet(layout.chars),
        W::LocalGet(supplementary),
        W::If(BlockType::Empty),
        W::LocalGet(buffer),
        layout.cast_chars(),
        W::LocalGet(length),
        W::I32Const(1),
        W::I32Add,
    ]);
    character::surrogate(1, false, code);
    code.extend([W::ArraySet(layout.chars), W::End]);
    layout.store(VALUE, buffer, code);
    layout.store(LENGTH, total, code);
    if tracks_encoding(release) {
        code.extend([
            W::LocalGet(1),
            W::I32Const(255),
            W::I32GtU,
            W::If(BlockType::Empty),
        ]);
        sequence::set_utf16(layout, code);
        code.push(W::End);
    }
    code.push(W::LocalGet(0));
    Ok([
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
    ])
}

fn prepare_append(
    layout: Layout,
    locals: [u32; 5],
    code: &mut Vec<W<'static>>,
) {
    prepare_growth(layout, locals, None, code);
}

fn prepare_growth(
    layout: Layout,
    [buffer, length, total, capacity, grown]: [u32; 5],
    character: Option<u32>,
    code: &mut Vec<W<'static>>,
) {
    layout.receiver(code);
    code.extend([
        layout.get(VALUE),
        W::LocalTee(buffer),
        layout.cast_chars(),
        W::ArrayLen,
        W::LocalTee(capacity),
        W::LocalGet(total),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    // Preserve the old buffer until its contents have reached the new allocation.
    code.push(W::LocalGet(capacity));
    if let Some(character) = character {
        layout.receiver(code);
        code.extend([
            layout.get(UTF16),
            W::I32Eqz,
            W::LocalGet(character),
            W::I32Const(255),
            W::I32GtU,
            W::I32And,
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(1),
            W::Else,
            W::I32Const(2),
            W::End,
        ]);
    } else {
        code.push(W::I32Const(2));
    }
    code.extend([
        W::I32Mul,
        W::I32Const(2),
        W::I32Add,
        W::LocalTee(capacity),
        W::LocalGet(total),
        W::LocalGet(capacity),
        W::LocalGet(total),
        W::I32GtS,
        W::Select,
        W::ArrayNewDefault(layout.chars),
        W::LocalSet(grown),
    ]);
    layout.copy(grown, W::I32Const(0), buffer, length, code);
    code.extend([W::LocalGet(grown), W::LocalSet(buffer), W::End]);
}

fn checked_add(local: u32, oom: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Add,
        W::LocalTee(local),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(oom));
    code.push(W::End);
}
