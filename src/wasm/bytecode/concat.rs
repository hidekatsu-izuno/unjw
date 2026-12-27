//! Ahead-of-time linkage of JVM StringConcatFactory call sites.

use std::io::{Read, Seek};

use anyhow::{Context, Result, bail, ensure};
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::{
    java::classfile::{ClassFile, DynamicCall, Literal, Number},
    wasm::archive_runtime::{Import, floating_text_for_release},
};

use super::{
    Body, Signature, Value,
    boxing::Primitive,
    data::TextData,
    exceptions::{self, Builtin, PAYLOAD},
    link::{Linker, narrow},
    read_value, standard,
};

pub(super) mod pattern;
pub(super) mod integer;

const FACTORY: &str = "java/lang/invoke/StringConcatFactory";
const CONCAT: &str = "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/CallSite;";
const CONCAT_CONSTANTS: &str = "(Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/invoke/CallSite;";

pub(super) fn is_bootstrap(site: &DynamicCall<'_>, release: u16) -> bool {
    let bootstrap = &site.bootstrap;
    site.handle_kind == 6
        && !site.interface
        && bootstrap.class == FACTORY
        && Builtin::Language(super::language::Class::StringConcatFactory).available(release)
        && matches!(
            (bootstrap.name.as_str(), bootstrap.descriptor.as_str()),
            ("makeConcat", CONCAT) | ("makeConcatWithConstants", CONCAT_CONSTANTS)
        )
}

// The classfile can be valid even when the factory will reject its
// arguments. Keep these sites on the per-instruction bootstrap cache path.
pub(super) fn wrong_arity(site: &DynamicCall<'_>) -> bool {
    (site.bootstrap.name == "makeConcat") != site.arguments.is_empty()
}

pub(super) fn type_error<R: Read + Seek>(
    site: &DynamicCall<'_>,
    signature: &Signature,
    linker: &mut Linker<R>,
) -> Option<String> {
    let string = linker.runtime_string();
    let incompatible = match signature.result {
        Some(Value::Ref(class)) if linker.classes.is_assignable(string, class) => None,
        Some(Value::Ref(class)) => {
            let kind = if linker.classes.is_interface(class) {
                "interface"
            } else {
                "class"
            };
            Some(format!("{kind} {}", linker.classes.binary_name(class)))
        }
        _ => {
            let result = site.descriptor.rsplit_once(')').unwrap().1;
            Some(
                Primitive::of(result.as_bytes()[0])
                    .unwrap()
                    .name()
                    .to_owned(),
            )
        }
    };
    if let Some(name) = incompatible {
        return Some(format!(
            "The return type should be compatible with String, but it is {name}"
        ));
    }
    let slots = signature
        .params
        .iter()
        .map(|value| value.slots())
        .sum::<usize>();
    (slots > 200).then(|| format!("Too many concat argument slots: {slots}, can only accept 200"))
}

#[derive(Clone, Copy)]
pub(super) enum Argument {
    String,
    Object,
    Primitive(Primitive),
}

enum Part {
    Argument(u32),
    Literal(TextData),
}

#[derive(Default)]
pub(super) struct Input {
    pub first: u32,
    pub locals: Vec<ValType>,
    pub code: Vec<W<'static>>,
}

// Keep the common javac path entirely static. Class and method constants
// require access checks and dynamic constants can execute application code.
pub(super) fn requires_resolution(
    class: &ClassFile,
    site: &DynamicCall<'_>,
    params: usize,
) -> Result<bool> {
    for &index in site.arguments {
        if !class.is_inline_literal(index)? {
            return Ok(true);
        }
    }
    runtime_pattern(class, site, params)
}

// Malformed recipes must fail at first use, where Java code can catch the
// BootstrapMethodError. Use the same validation as for a computed recipe.
pub(super) fn runtime_pattern(
    class: &ClassFile,
    site: &DynamicCall<'_>,
    params: usize,
) -> Result<bool> {
    let Some((&index, constants)) = site.arguments.split_first() else {
        return Ok(false);
    };
    if !class.is_inline_literal(index)? {
        return Ok(true);
    }
    let Literal::String(pattern) = class.literal(index)? else {
        return Ok(true);
    };
    let mut counts = [0usize; 2];
    for unit in pattern {
        if matches!(unit, 1 | 2) {
            counts[unit as usize - 1] += 1;
        }
    }
    Ok(counts != [params, constants.len()])
}

pub(super) fn compile<R: Read + Seek>(
    class: &ClassFile,
    site: &DynamicCall<'_>,
    resolve: Option<u32>,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    debug_assert!(is_bootstrap(site, linker.classes.target_release()));
    let signature = linker.signature(&site.descriptor)?;
    let string = linker.runtime_string();
    if wrong_arity(site) || type_error(site, &signature, linker).is_some() {
        let resolve = resolve.context("missing failing string concatenation bootstrap")?;
        return Ok((
            signature,
            Body::new([], vec![W::Call(resolve), W::Unreachable, W::End]),
        ));
    }

    let (mut descriptors, _) = site.descriptor[1..].split_once(')').unwrap();
    let mut arguments = signature
        .params
        .iter()
        .map(|&kind| {
            let first = descriptors.as_bytes()[0];
            read_value(&mut descriptors, &mut |_| Ok(string))?;
            Ok(match kind {
                Value::Ref(reference) if reference == string => Argument::String,
                Value::Ref(_) => Argument::Object,
                _ => Argument::Primitive(
                    Primitive::of(first).context("invalid concatenation argument")?,
                ),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    if let Some(resolve) = resolve
        && runtime_pattern(class, site, arguments.len())?
    {
        let body = pattern::compile(arguments, site.arguments.len() - 1, resolve, string, linker)?;
        return Ok((signature, body));
    }
    if resolve.is_none()
        && (1..=4).contains(&arguments.len())
        && arguments.iter().all(|a| matches!(a, Argument::Primitive(Primitive::Int)))
        && let Some(body) = integer::compile(class, site, arguments.len() as u32, string, linker)?
    {
        return Ok((signature, body));
    }
    let (parts, literal_length) = recipe(class, site, arguments.len(), resolve.is_some(), linker)?;
    let mut input = Input::default();
    if let Some(resolve) = resolve {
        let array = linker.classes.load("[Ljava/lang/String;")?;
        let base = arguments.len() as u32;
        let count = site.arguments.len() - 1;
        arguments.extend(std::iter::repeat_n(Argument::String, count));
        input.locals.extend(std::iter::repeat_n(PAYLOAD, count));
        input.code.extend([W::Call(resolve), W::LocalSet(base)]);
        // Unpack backwards so the array local can hold the first string.
        for i in (0..count as u32).rev() {
            input.code.extend([
                W::LocalGet(base),
                W::RefCastNonNull(HeapType::Concrete(array)),
                W::I32Const(i as i32),
                W::ArrayGet(array),
                W::LocalSet(base + i),
            ]);
        }
    }
    let body = emit_parts(arguments, parts, literal_length, string, input, linker)?;
    Ok((signature, body))
}

pub(super) fn strings<R: Read + Seek>(
    count: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let string = linker.runtime_string();
    let signature = Signature {
        params: vec![Value::Ref(string); count as usize],
        result: Some(Value::Ref(string)),
    };
    let arguments = vec![Argument::String; count as usize];
    let parts = (0..count).map(Part::Argument).collect();
    Ok((
        signature,
        emit_parts(arguments, parts, 0, string, Input::default(), linker)?,
    ))
}

pub(super) fn interpolate<R: Read + Seek>(
    arguments: Vec<Argument>,
    literals: Vec<Vec<u16>>,
    input: Input,
    linker: &mut Linker<R>,
) -> Result<Body> {
    ensure!(
        literals.len() == arguments.len() + 1,
        "string interpolation arity"
    );
    let mut parts = Vec::new();
    let mut literal_length = 0;
    for (index, literal) in literals.into_iter().enumerate() {
        if !literal.is_empty() {
            let data = linker.passive_utf16(&literal)?;
            literal_length += i64::from(data.length);
            parts.push(Part::Literal(data));
        }
        if index < arguments.len() {
            parts.push(Part::Argument(index as u32));
        }
    }
    let string = linker.runtime_string();
    emit_parts(arguments, parts, literal_length, string, input, linker)
}

fn emit_parts<R: Read + Seek>(
    arguments: Vec<Argument>,
    parts: Vec<Part>,
    literal_length: i64,
    string: u32,
    Input {
        first,
        mut locals,
        mut code,
    }: Input,
    linker: &mut Linker<R>,
) -> Result<Body> {
    let chars = linker.classes.load("[C")?;
    let heap = HeapType::Concrete(chars);
    let count = arguments.len() as u32;
    let rendered = first + count;
    let length = rendered + count;
    let (result, offset) = (length + 1, length + 2);
    code.extend([W::I64Const(literal_length), W::LocalSet(length)]);

    // Convert each argument once, in recipe order, before allocating the result.
    for (index, argument) in arguments.into_iter().enumerate() {
        argument_chars(
            argument,
            first + index as u32,
            string,
            chars,
            linker,
            &mut code,
        )?;
        code.extend([
            W::LocalTee(rendered + index as u32),
            W::RefCastNonNull(heap),
            W::ArrayLen,
            W::I64ExtendI32U,
            W::LocalGet(length),
            W::I64Add,
            W::LocalSet(length),
        ]);
    }
    code.extend([
        W::LocalGet(length),
        W::I64Const(i64::from(i32::MAX)),
        W::I64GtU,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::OutOfMemoryError),
    ));
    code.extend([
        W::End,
        W::LocalGet(length),
        W::I32WrapI64,
        W::ArrayNewDefault(chars),
        W::LocalSet(result),
    ]);
    for part in parts {
        code.extend([
            W::LocalGet(result),
            W::RefCastNonNull(heap),
            W::LocalGet(offset),
        ]);
        let size = match part {
            Part::Literal(data) => {
                code.extend([
                    W::I32Const(data.offset),
                    W::I32Const(data.length),
                    W::ArrayInitData {
                        array_type_index: chars,
                        array_data_index: data.segment,
                    },
                ]);
                vec![W::I32Const(data.length)]
            }
            Part::Argument(index) => {
                let local = rendered + index;
                let size = [W::LocalGet(local), W::RefCastNonNull(heap), W::ArrayLen];
                code.extend([W::LocalGet(local), W::RefCastNonNull(heap), W::I32Const(0)]);
                code.extend(size.clone());
                code.push(W::ArrayCopy {
                    array_type_index_dst: chars,
                    array_type_index_src: chars,
                });
                Vec::from(size)
            }
        };
        code.extend(size);
        code.extend([W::LocalGet(offset), W::I32Add, W::LocalSet(offset)]);
    }
    code.extend([W::LocalGet(result), W::StructNew(string), W::End]);
    locals.extend(
        (0..count)
            .map(|_| PAYLOAD)
            .chain([ValType::I64, PAYLOAD, ValType::I32]),
    );
    Ok(Body::new(locals, code))
}

fn recipe<R: Read + Seek>(
    class: &ClassFile,
    site: &DynamicCall<'_>,
    params: usize,
    runtime: bool,
    linker: &mut Linker<R>,
) -> Result<(Vec<Part>, i64)> {
    if site.bootstrap.name == "makeConcat" {
        ensure!(
            site.arguments.is_empty(),
            "makeConcat does not accept static arguments"
        );
        return Ok(((0..params as u32).map(Part::Argument).collect(), 0));
    }
    let (&pattern, constants) = site
        .arguments
        .split_first()
        .context("missing concatenation recipe")?;
    let Literal::String(pattern) = class.literal(pattern)? else {
        bail!("concatenation recipe must be a string");
    };
    let mut constants = constants.iter().enumerate();
    let mut parts = Vec::new();
    let mut literal = Vec::new();
    let mut literal_length = 0;
    let mut argument = 0;
    let release = linker.classes.target_release();
    let mut flush = |literal: &mut Vec<u16>, parts: &mut Vec<Part>| -> Result<()> {
        if !literal.is_empty() {
            let data = linker.passive_utf16(literal)?;
            literal.clear();
            literal_length += i64::from(data.length);
            parts.push(Part::Literal(data));
        }
        Ok(())
    };
    for unit in pattern {
        match unit {
            1 => {
                flush(&mut literal, &mut parts)?;
                parts.push(Part::Argument(argument));
                argument += 1;
            }
            2 => {
                let (index, &constant) =
                    constants.next().context("missing concatenation constant")?;
                if runtime {
                    flush(&mut literal, &mut parts)?;
                    parts.push(Part::Argument((params + index) as u32));
                } else {
                    insert_constant(class.literal(constant)?, release, &mut literal)?;
                }
            }
            unit => literal.push(unit),
        }
    }
    flush(&mut literal, &mut parts)?;
    ensure!(
        argument as usize == params && constants.next().is_none(),
        "concatenation recipe arity mismatch"
    );
    Ok((parts, literal_length))
}

fn insert_constant(constant: Literal, release: u16, literal: &mut Vec<u16>) -> Result<()> {
    let text = match constant {
        Literal::String(units) => {
            literal.extend(units);
            return Ok(());
        }
        Literal::Number(Number::Int(value)) => value.to_string(),
        Literal::Number(Number::Long(value)) => value.to_string(),
        Literal::Number(Number::Float(bits)) => {
            floating_text_for_release(i64::from(bits), false, release)
        }
        Literal::Number(Number::Double(bits)) => {
            floating_text_for_release(bits as i64, true, release)
        }
        Literal::Class(_) => {
            unreachable!("class literals are resolved at linkage")
        }
    };
    literal.extend(text.encode_utf16());
    Ok(())
}

pub(super) fn object_string<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let null = word("null", linker);
    code.extend([
        W::LocalGet(local),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(null),
        W::Else,
        W::LocalGet(local),
        W::Call(linker.object_to_string()?),
        W::End,
    ]);
    Ok(())
}

pub(super) fn word<R: Read + Seek>(text: &str, linker: &mut Linker<R>) -> u32 {
    linker
        .string_literal(&text.encode_utf16().collect::<Vec<_>>())
        .1
}

pub(super) fn boolean_string<R: Read + Seek>(
    local: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::LocalGet(local),
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(word("true", linker)),
        W::Else,
        W::Call(word("false", linker)),
        W::End,
    ]);
}

pub(super) fn argument_chars<R: Read + Seek>(
    argument: Argument,
    local: u32,
    string: u32,
    chars: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let heap = HeapType::Concrete(chars);
    match argument {
        Argument::String | Argument::Object => {
            if matches!(argument, Argument::Object) {
                object_string(local, linker, code)?;
            } else {
                code.push(W::LocalGet(local));
            }
            let null = word("null", linker);
            code.extend([
                W::LocalTee(local),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::Call(null),
                W::Else,
                W::LocalGet(local),
                W::End,
            ]);
            code.extend(standard::backing(string, chars));
        }
        Argument::Primitive(Primitive::Boolean) => {
            boolean_string(local, linker, code);
            code.extend(standard::backing(string, chars));
        }
        Argument::Primitive(Primitive::Char) => {
            code.extend([
                W::LocalGet(local),
                W::ArrayNewFixed {
                    array_type_index: chars,
                    array_size: 1,
                },
            ]);
        }
        Argument::Primitive(primitive @ (Primitive::Float | Primitive::Double)) => {
            let empty = linker.string_literal(&[]).1;
            code.push(W::Call(empty));
            code.extend(standard::backing(string, chars));
            code.push(W::LocalGet(local));
            if primitive == Primitive::Float {
                code.extend([W::I32ReinterpretF32, W::I64ExtendI32U]);
            } else {
                code.push(W::I64ReinterpretF64);
            }
            code.extend([
                W::I32Const(i32::from(primitive == Primitive::Double)),
                W::Call(linker.import(if linker.classes.target_release() <= 17 {
                    Import::FormatLegacyFloating
                } else {
                    Import::FormatFloating
                })),
            ]);
        }
        Argument::Primitive(primitive) => {
            code.push(W::LocalGet(local));
            if primitive != Primitive::Long {
                code.extend(narrow(primitive.descriptor()));
                code.push(W::I64ExtendI32S);
            }
            code.extend([W::Call(linker.integral_chars()), W::RefCastNonNull(heap)]);
        }
    }
    Ok(())
}

pub(super) fn integral_chars(chars: u32) -> Body {
    const INPUT: u32 = 0;
    const DIGITS: u32 = 1;
    const MAGNITUDE: u32 = 2;
    const COUNTING: u32 = 3;
    const INDEX: u32 = 4;
    const ARRAY: u32 = 5;
    let heap = HeapType::Concrete(chars);
    Body::new(
        [
            ValType::I32,
            ValType::I64,
            ValType::I64,
            ValType::I32,
            PAYLOAD,
        ],
        vec![
            W::LocalGet(INPUT),
            W::I64Const(0),
            W::I64LtS,
            W::LocalTee(DIGITS),
            W::If(BlockType::Result(ValType::I64)),
            W::I64Const(0),
            W::LocalGet(INPUT),
            W::I64Sub,
            W::Else,
            W::LocalGet(INPUT),
            W::End,
            W::LocalTee(MAGNITUDE),
            W::LocalSet(COUNTING),
            W::Loop(BlockType::Empty),
            W::LocalGet(DIGITS),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(DIGITS),
            W::LocalGet(COUNTING),
            W::I64Const(10),
            W::I64DivU,
            W::LocalTee(COUNTING),
            W::I64Eqz,
            W::I32Eqz,
            W::BrIf(0),
            W::End,
            W::LocalGet(DIGITS),
            W::LocalTee(INDEX),
            W::ArrayNewDefault(chars),
            W::LocalSet(ARRAY),
            W::LocalGet(INPUT),
            W::I64Const(0),
            W::I64LtS,
            W::If(BlockType::Empty),
            W::LocalGet(ARRAY),
            W::RefCastNonNull(heap),
            W::I32Const(0),
            W::I32Const(45),
            W::ArraySet(chars),
            W::End,
            W::Loop(BlockType::Empty),
            W::LocalGet(ARRAY),
            W::RefCastNonNull(heap),
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Sub,
            W::LocalTee(INDEX),
            W::LocalGet(MAGNITUDE),
            W::I64Const(10),
            W::I64RemU,
            W::I32WrapI64,
            W::I32Const(48),
            W::I32Add,
            W::ArraySet(chars),
            W::LocalGet(MAGNITUDE),
            W::I64Const(10),
            W::I64DivU,
            W::LocalTee(MAGNITUDE),
            W::I64Eqz,
            W::I32Eqz,
            W::BrIf(0),
            W::End,
            W::LocalGet(ARRAY),
            W::End,
        ],
    )
}
