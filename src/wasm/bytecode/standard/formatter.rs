use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};

use crate::wasm::archive_runtime::{Import, formatter as abi};

use super::super::{
    boxing::Primitive,
    crypto,
    documents::{nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, TAG, THROWABLE_FIELDS},
    formatter as java,
    link::{Linker, NULL_REF},
};

pub(in crate::wasm::bytecode) const ERROR_NUMBER: u32 = THROWABLE_FIELDS.len() as u32;
pub(in crate::wasm::bytecode) const ERROR_DETAIL: u32 = ERROR_NUMBER + 1;

pub(in crate::wasm::bytecode) fn error_fields(
    error: abi::Error,
) -> &'static [(&'static str, &'static str, u32)] {
    use abi::Error::*;
    const FLAGS: (&str, &str, u32) = ("getFlags", "()Ljava/lang/String;", ERROR_DETAIL);
    const CONVERSION: (&str, &str, u32) = ("getConversion", "()C", ERROR_NUMBER);
    match error {
        MissingArgument | MissingWidth => {
            &[("getFormatSpecifier", "()Ljava/lang/String;", ERROR_DETAIL)]
        }
        UnknownConversion => &[("getConversion", "()Ljava/lang/String;", ERROR_DETAIL)],
        DuplicateFlags | IllegalFlags | UnknownFlags => &[FLAGS],
        FlagMismatch => &[FLAGS, CONVERSION],
        IllegalConversion => &[
            CONVERSION,
            ("getArgumentClass", "()Ljava/lang/Class;", ERROR_DETAIL),
        ],
        IllegalWidth => &[("getWidth", "()I", ERROR_NUMBER)],
        IllegalPrecision => &[("getPrecision", "()I", ERROR_NUMBER)],
        IllegalCodePoint => &[("getCodePoint", "()I", ERROR_NUMBER)],
        ArgumentIndex => &[("getIndex", "()I", ERROR_NUMBER)],
        Format => &[],
    }
}

pub(in crate::wasm::bytecode) fn error_field(
    error: abi::Error,
    name: &str,
    descriptor: &str,
) -> Option<u32> {
    error_fields(error).iter().find_map(|&(n, d, field)| {
        (n == name && d == descriptor).then_some(field)
    })
}

pub(super) fn format<R: Read + Seek>(
    explicit_locale: bool,
    string: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let class = linker.builtin_instance(java::Class::Formatter.builtin());
    let args = u32::from(explicit_locale) + 1;
    java::new_builder(string, args + 1, linker, code)?;
    if explicit_locale {
        code.push(W::LocalGet(0));
    } else {
        code.push(W::Call(linker.format_locale()));
    }
    java::make(class, code);
    let format = virtual_call(
        java::Class::Formatter.builtin(),
        "format",
        java::FORMAT,
        linker,
    )?;
    let description = virtual_call(
        java::Class::Formatter.builtin(),
        "toString",
        "()Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        W::LocalGet(args - 1),
        W::LocalGet(args),
        W::Call(format),
        W::Call(description),
    ]);
    Ok(vec![PAYLOAD])
}

pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
    class: u32,
    explicit_locale: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let string = linker.runtime_string();
    let chars = linker.classes.load("[C")?;
    let format = 1 + u32::from(explicit_locale);
    let args = format + 1;
    let [
        template,
        handle,
        message,
        detail,
        number,
        status,
        count,
        index,
        mode,
        arg,
        kind,
        bits,
        text,
        locale,
        flags,
        width,
        precision,
        io_error,
    ] = std::array::from_fn(|offset| args + 1 + offset as u32);
    if explicit_locale {
        code.push(W::LocalGet(1));
    } else {
        java::get(class, java::LOCALE, 0, code);
    }
    code.push(W::LocalSet(locale));

    let result = Errors {
        message,
        detail,
        number,
        status,
        arg,
        string,
        chars,
    };
    nonnull(format, linker, code);
    code.extend(super::text(format, string, chars));
    code.extend([
        W::LocalTee(template),
        W::RefCastNonNull(HeapType::Concrete(chars)),
    ]);
    code.push(W::LocalGet(locale));
    code.extend([
        W::RefCastNullable(HeapType::Abstract {
            shared: false,
            ty: wasm_encoder::AbstractHeapType::Struct,
        }),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::I32Const(1),
        W::Call(linker.import(Import::FormatterStart)),
    ]);
    result.store(code);
    code.push(W::LocalSet(handle));
    result.check(linker, code)?;
    linker.classes.load("[Ljava/lang/Object;")?;
    let array = linker.classes.reference_array().unwrap();
    code.extend([
        W::LocalGet(args),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(-1),
        W::Else,
        W::LocalGet(args),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::ArrayLen,
        W::End,
        W::LocalSet(count),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::LocalGet(count),
        W::Call(linker.import(Import::FormatterNext)),
        W::LocalSet(mode),
        W::LocalSet(index),
    ]);
    let output = Output {
        class,
        handle,
        template,
        chars,
        string,
        drain: linker.import(Import::FormatterFinish),
        append: virtual_call(java::APPENDABLE, "append", java::APPEND, linker)?,
        io_error,
    };
    output.append(Some(text), linker, code);
    code.extend([
        W::LocalGet(index),
        W::I32Const(abi::END),
        W::I32Eq,
        W::BrIf(1),
        W::LocalGet(index),
        W::I32Const(0),
        W::I32GeS,
        W::LocalGet(count),
        W::I32Const(0),
        W::I32GeS,
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(args),
        W::RefCastNonNull(HeapType::Concrete(array)),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::Else,
        W::RefNull(NULL_REF),
        W::End,
        W::LocalSet(arg),
    ]);
    Callback {
        class,
        handle,
        arg,
        locale,
        flags,
        width,
        precision,
        io_error,
    }
    .emit(linker, code)?;
    argument(
        Argument {
            arg,
            kind,
            bits,
            text,
            mode,
            string,
            chars,
        },
        linker,
        code,
    )?;
    fallback_case_locale(class, handle, locale, linker, code)?;
    code.extend([
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::LocalGet(template),
        W::RefCastNonNull(HeapType::Concrete(chars)),
        W::LocalGet(index),
        W::LocalGet(kind),
        W::LocalGet(bits),
        W::LocalGet(text),
        W::RefCastNullable(HeapType::Concrete(chars)),
        W::Call(linker.import(Import::FormatterWrite)),
    ]);
    result.store(code);
    result.check(linker, code)?;
    output.append(None, linker, code);
    code.extend([W::Br(0), W::End, W::End, W::LocalGet(0)]);
    Ok(vec![
        PAYLOAD,
        ValType::Ref(RefType::EXTERNREF),
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        ValType::I64,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
    ])
}

fn fallback_case_locale<R: Read + Seek>(
    class: u32,
    handle: u32,
    locale: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let legacy = linker.classes.target_release() == 8;
    let default = if legacy {
        let method = crate::java::classfile::MethodRef {
            class: "java/util/Locale".into(),
            name: "getDefault".into(),
            descriptor: "()Ljava/util/Locale;".into(),
        };
        linker.call(class, &method, false)?
    } else {
        code.extend([W::LocalGet(locale), W::RefIsNull, W::If(BlockType::Empty)]);
        linker.format_locale()
    };
    code.extend([
        W::LocalGet(handle),
        W::RefAsNonNull,
        W::Call(default),
        W::RefCastNonNull(HeapType::Abstract {
            shared: false,
            ty: wasm_encoder::AbstractHeapType::Struct,
        }),
        W::Call(linker.import(Import::FormatterCaseLocale)),
    ]);
    if !legacy {
        code.push(W::End);
    }
    Ok(())
}

struct Output {
    class: u32,
    handle: u32,
    template: u32,
    chars: u32,
    string: u32,
    drain: u32,
    append: u32,
    io_error: u32,
}

impl Output {
    fn drain(&self, code: &mut Vec<W<'static>>) {
        let array = HeapType::Concrete(self.chars);
        code.extend([
            W::LocalGet(self.handle),
            W::RefAsNonNull,
            W::LocalGet(self.template),
            W::RefCastNonNull(array),
            W::Call(self.drain),
            W::RefCastNonNull(array),
        ]);
    }

    fn append<R: Read + Seek>(
        &self,
        nonempty: Option<u32>,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        if let Some(chunk) = nonempty {
            self.drain(code);
            code.extend([
                W::LocalTee(chunk),
                W::RefCastNonNull(HeapType::Concrete(self.chars)),
                W::ArrayLen,
                W::If(BlockType::Empty),
            ]);
        }
        java::begin_io(code);
        java::get(self.class, java::OUT, 0, code);
        if let Some(chunk) = nonempty {
            code.push(W::LocalGet(chunk));
        } else {
            self.drain(code);
        }
        code.extend([W::StructNew(self.string), W::Call(self.append), W::Drop]);
        java::finish_io(self.class, self.io_error, false, linker, code);
        code.extend(nonempty.map(|_| W::End));
    }
}

struct Callback {
    class: u32,
    handle: u32,
    arg: u32,
    locale: u32,
    flags: u32,
    width: u32,
    precision: u32,
    io_error: u32,
}

impl Callback {
    fn emit<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        let builtin = java::Class::Formattable.builtin();
        let class = linker.classes.load_builtin(builtin);
        let callback = virtual_call(builtin, "formatTo", "(Ljava/util/Formatter;III)V", linker)?;
        code.push(W::LocalGet(self.arg));
        linker.type_test(class, code);
        code.extend([
            W::If(BlockType::Empty),
            W::LocalGet(self.handle),
            W::RefAsNonNull,
            W::Call(linker.import(Import::FormatterCallback)),
            W::LocalSet(self.precision),
            W::LocalSet(self.width),
            W::LocalTee(self.flags),
            W::I32Const(0),
            W::I32GeS,
            W::If(BlockType::Empty),
        ]);
        java::ensure_open(self.class, linker, code);
        java::begin_io(code);
        code.push(W::LocalGet(self.arg));
        java::get(self.class, java::LOCALE, 0, code);
        code.extend([
            W::LocalGet(self.locale),
            W::RefEq,
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(0),
            W::Else,
        ]);
        java::get(self.class, java::OUT, 0, code);
        code.push(W::LocalGet(self.locale));
        java::make(self.class, code);
        code.extend([
            W::End,
            W::LocalTee(self.io_error),
            W::LocalGet(self.flags),
            W::LocalGet(self.width),
            W::LocalGet(self.precision),
            W::Call(callback),
        ]);
        java::copy_io_error(self.class, self.io_error, code);
        java::finish_io(self.class, self.io_error, false, linker, code);
        code.extend([W::Br(2), W::End, W::End]);
        Ok(())
    }
}

struct Argument {
    arg: u32,
    kind: u32,
    bits: u32,
    text: u32,
    mode: u32,
    string: u32,
    chars: u32,
}

fn argument<R: Read + Seek>(
    format: Argument,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let Argument {
        arg,
        kind,
        bits,
        text,
        mode,
        string,
        chars,
    } = format;
    code.extend([
        W::I32Const(abi::NULL),
        W::LocalSet(kind),
        W::I64Const(0),
        W::LocalSet(bits),
        W::RefNull(NULL_REF),
        W::LocalSet(text),
        W::Block(BlockType::Empty),
        W::LocalGet(arg),
        W::RefIsNull,
        W::BrIf(0),
        W::I32Const(abi::OBJECT),
        W::LocalSet(kind),
        W::LocalGet(mode),
        W::I32Const(abi::TEXT),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(arg),
        W::Call(linker.object_to_string()?),
        W::LocalTee(text),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(super::text(text, string, chars));
    code.extend([W::LocalSet(text), W::End, W::Br(1), W::End]);
    let hash = virtual_call(Builtin::Object, "hashCode", "()I", linker)?;
    code.extend([
        W::LocalGet(mode),
        W::I32Const(abi::HASH),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(arg),
        W::Call(hash),
        W::I64ExtendI32U,
        W::LocalSet(bits),
        W::Br(1),
        W::End,
    ]);
    for (primitive, tag) in Primitive::VALUES.into_iter().zip([
        abi::BOOLEAN,
        abi::BYTE,
        abi::SHORT,
        abi::CHAR,
        abi::INT,
        abi::LONG,
        abi::FLOAT,
        abi::DOUBLE,
    ]) {
        let wrapper = linker.classes.load_builtin(Builtin::Wrapper(primitive));
        code.extend([
            W::LocalGet(arg),
            W::RefTestNonNull(HeapType::Concrete(wrapper)),
            W::If(BlockType::Empty),
            W::I32Const(tag),
            W::LocalSet(kind),
            W::LocalGet(arg),
            W::RefCastNonNull(HeapType::Concrete(wrapper)),
            W::StructGet {
                struct_type_index: wrapper,
                field_index: 0,
            },
        ]);
        match primitive {
            Primitive::Float => code.extend([W::F64PromoteF32, W::I64ReinterpretF64]),
            Primitive::Double => code.push(W::I64ReinterpretF64),
            Primitive::Long => {}
            _ => code.push(W::I64ExtendI32S),
        }
        code.extend([W::LocalSet(bits), W::Br(1), W::End]);
    }
    // Date.getTime is overridable. Only date/time directives should call it.
    for (owner, method, tag) in [
        (Builtin::Date, "getTime", abi::LONG),
        (Builtin::LocalTime, "toNanoOfDay", abi::LOCAL_TIME),
    ] {
        let class = linker.classes.load_builtin(owner);
        code.extend([
            W::LocalGet(mode),
            W::I32Const(abi::DATE_TIME),
            W::I32Eq,
            W::LocalGet(arg),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::I32And,
            W::If(BlockType::Empty),
            W::I32Const(tag),
            W::LocalSet(kind),
            W::LocalGet(arg),
            W::Call(virtual_call(owner, method, "()J", linker)?),
            W::LocalSet(bits),
            W::Br(1),
            W::End,
        ]);
    }
    let bigint = Builtin::Crypto(crypto::Class::BigInteger);
    let class = linker.classes.load_builtin(bigint);
    let decimal = virtual_call(bigint, "toString", "(I)Ljava/lang/String;", linker)?;
    code.extend([
        W::LocalGet(mode),
        W::I32Const(abi::INTEGER),
        W::I32Eq,
        W::LocalGet(arg),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::I32And,
        W::If(BlockType::Empty),
        W::I32Const(abi::BIG_INTEGER),
        W::LocalSet(kind),
        W::LocalGet(arg),
        W::I32Const(10),
        W::Call(decimal),
    ]);
    code.extend(super::backing(string, chars));
    code.extend([W::LocalSet(text), W::End, W::End]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn check_template<R: Read + Seek>(
    format: u32,
    ty: u32,
    [message, detail, number, status]: [u32; 4],
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let result = Errors {
        message,
        detail,
        number,
        status,
        // The parser never reports an argument-type conversion error.
        arg: format,
        string: linker.runtime_string(),
        chars: linker.classes.load("[C")?,
    };
    code.extend(super::text(format, result.string, result.chars));
    code.extend([
        W::LocalGet(ty),
        W::Call(virtual_call(
            crate::wasm::bytecode::language::method_type::BUILTIN,
            "parameterCount",
            "()I",
            linker,
        )?),
        W::LocalTee(number),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IndexOutOfBoundsException),
        W::Call(crate::wasm::bytecode::concat::word("start=0 end=1", linker)),
        code,
    );
    code.extend([
        W::End,
        W::LocalGet(number),
        W::I32Const(1),
        W::I32Sub,
        W::Call(linker.import(Import::TemplateFormatCheck)),
    ]);
    result.store(code);
    result.check(linker, code)?;
    // A successful parse returns the number of unused parameter types.
    code.extend([W::LocalGet(number), W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(crate::wasm::bytecode::concat::word(
            "fragments size not equal ptypes size plus one",
            linker,
        )),
        code,
    );
    code.push(W::End);
    Ok(())
}

struct Errors {
    message: u32,
    detail: u32,
    number: u32,
    status: u32,
    arg: u32,
    string: u32,
    chars: u32,
}

impl Errors {
    fn store(&self, code: &mut Vec<W<'static>>) {
        code.extend([
            W::LocalSet(self.status),
            W::LocalSet(self.number),
            W::LocalSet(self.detail),
            W::LocalSet(self.message),
        ]);
    }

    fn check<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        code.extend([W::LocalGet(self.status), W::If(BlockType::Empty)]);
        for (status, error) in [
            (abi::Error::NULL_POINTER, Builtin::NullPointerException),
            (abi::Error::OUT_OF_MEMORY, Builtin::OutOfMemoryError),
            (
                abi::Error::UNSUPPORTED,
                Builtin::UnsupportedOperationException,
            ),
        ] {
            code.extend([
                W::LocalGet(self.status),
                W::I32Const(status),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(linker.exception(error)));
            code.push(W::End);
        }
        for local in [self.message, self.detail] {
            code.extend([
                W::LocalGet(local),
                W::RefIsNull,
                W::I32Eqz,
                W::If(BlockType::Empty),
                W::LocalGet(local),
                W::RefCastNonNull(HeapType::Concrete(self.chars)),
                W::StructNew(self.string),
                W::LocalSet(local),
                W::End,
            ]);
        }
        code.extend([
            W::LocalGet(self.status),
            W::I32Const(abi::Error::IllegalConversion as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        let get_class = virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?;
        let name = virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", linker)?;
        code.extend([
            W::LocalGet(self.message),
            W::LocalGet(self.arg),
            W::Call(get_class),
            W::LocalTee(self.detail),
            W::Call(name),
            W::Call(linker.concatenate_strings(2)),
            W::LocalSet(self.message),
            W::End,
        ]);
        for error in abi::Error::ALL {
            if error == abi::Error::ArgumentIndex && linker.classes.target_release() < 16 {
                continue;
            }
            code.extend([
                W::LocalGet(self.status),
                W::I32Const(error as i32),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            let class = linker.exception(Builtin::FormatError(error));
            let fields = exceptions::new_throwable(
                class,
                W::RefNull(NULL_REF),
                W::LocalGet(self.message),
                false,
            );
            code.extend(fields.into_iter().take(ERROR_NUMBER as usize));
            code.extend([
                W::LocalGet(self.number),
                W::LocalGet(self.detail),
                W::StructNew(class),
                W::Throw(TAG),
                W::End,
            ]);
        }
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::IllegalArgumentException),
        ));
        code.push(W::End);
        Ok(())
    }
}
