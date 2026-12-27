//! Resized and sliced copies that preserve the requested Java array class.

use std::io::{Read, Seek};

use super::*;
use crate::{
    java::classfile::MethodRef,
    wasm::bytecode::{concat, documents, exceptions::Builtin, link::Linker},
};

#[derive(Clone, Copy)]
enum Target {
    Primitive(&'static str),
    Original,
    Specified,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Method {
    target: Target,
    range: bool,
}

const OVERLOADS: &[(&str, &str, Target)] = &[
    ("([ZI)[Z", "([ZII)[Z", Target::Primitive("[Z")),
    ("([BI)[B", "([BII)[B", Target::Primitive("[B")),
    ("([CI)[C", "([CII)[C", Target::Primitive("[C")),
    ("([SI)[S", "([SII)[S", Target::Primitive("[S")),
    ("([II)[I", "([III)[I", Target::Primitive("[I")),
    ("([JI)[J", "([JII)[J", Target::Primitive("[J")),
    ("([FI)[F", "([FII)[F", Target::Primitive("[F")),
    ("([DI)[D", "([DII)[D", Target::Primitive("[D")),
    (
        "([Ljava/lang/Object;I)[Ljava/lang/Object;",
        "([Ljava/lang/Object;II)[Ljava/lang/Object;",
        Target::Original,
    ),
    (
        "([Ljava/lang/Object;ILjava/lang/Class;)[Ljava/lang/Object;",
        "([Ljava/lang/Object;IILjava/lang/Class;)[Ljava/lang/Object;",
        Target::Specified,
    ),
];

const SOURCE: u32 = 0;
const START: u32 = 1;
const END: u32 = 2;

impl Method {
    pub(in crate::wasm::bytecode) fn find(name: &str, descriptor: &str) -> Option<Self> {
        let range = match name {
            "copyOf" => false,
            "copyOfRange" => true,
            _ => return None,
        };
        OVERLOADS.iter().find_map(|&(full, slice, target)| {
            (descriptor == if range { slice } else { full }).then_some(Self { target, range })
        })
    }

    pub(in crate::wasm::bytecode) fn signatures()
    -> impl Iterator<Item = (&'static str, &'static str)> {
        OVERLOADS
            .iter()
            .flat_map(|&(full, slice, _)| [("copyOf", full), ("copyOfRange", slice)])
    }

    pub(in crate::wasm::bytecode) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let specified = matches!(self.target, Target::Specified);
        let primitive = match self.target {
            Target::Primitive(descriptor) => Some(linker.classes.load(descriptor)?),
            _ => None,
        };
        let size = 2 + u32::from(self.range) + u32::from(specified);
        let destination = size + 1;
        let available = size + 2;
        let release = linker.classes.target_release();
        if matches!(self.target, Target::Original) {
            original_nonnull(true, linker, code);
        } else if primitive.is_some() && release >= 21 {
            if self.range {
                code.extend([W::LocalGet(START), W::I32Eqz, W::If(BlockType::Empty)]);
            }
            original_nonnull(false, linker, code);
            if self.range {
                code.push(W::End);
            }
        }

        if self.range {
            check_range_order(destination, linker, code)?;
        } else {
            code.extend([W::LocalGet(START), W::LocalSet(size)]);
        }

        let target_class = 2 + u32::from(self.range);
        if specified {
            let component = documents::virtual_call(
                Builtin::Class,
                "getComponentType",
                "()Ljava/lang/Class;",
                linker,
            )?;
            code.extend([W::LocalGet(target_class), W::Call(component)]);
            let null = linker.exception(Builtin::NullPointerException);
            exceptions::check_nonnull(code, destination, null);
            code.push(W::Drop);
        }
        if !self.range {
            if release >= 11 {
                check_size(size, destination, linker, code)?;
            } else {
                check_negative(
                    size,
                    linker.exception(Builtin::NegativeArraySizeException),
                    code,
                );
            }
        }
        if !matches!(self.target, Target::Original) {
            original_nonnull(false, linker, code);
        }
        code.extend([
            W::LocalGet(SOURCE),
            W::RefCastNonNull(ARRAY_HEAP),
            W::ArrayLen,
        ]);
        code.push(W::LocalSet(available));
        if self.range {
            // An unsigned comparison also rejects negative starts. Validate before
            // subtracting or allocating, even when the mathematical length exceeds i32.
            code.extend([
                W::LocalGet(START),
                W::LocalGet(available),
                W::I32GtU,
                W::If(BlockType::Empty),
            ]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::ArrayIndexOutOfBoundsException),
            ));
            code.push(W::End);
            for (end, result) in [(END, size), (available, available)] {
                code.extend([
                    W::LocalGet(end),
                    W::LocalGet(START),
                    W::I32Sub,
                    W::LocalSet(result),
                ]);
            }
        }

        if let Some(array) = primitive {
            code.extend([W::LocalGet(size), W::ArrayNewDefault(array)]);
        } else if specified {
            linker.dynamic_arrays()?;
            code.extend([
                W::LocalGet(target_class),
                W::LocalGet(size),
                W::Call(linker.array_helper(Helper::NewByClass)),
            ]);
            let reference = linker.classes.load("[Ljava/lang/Object;")?;
            linker.checked_cast(reference, destination, code);
        } else {
            code.extend([
                W::LocalGet(SOURCE),
                W::LocalGet(size),
                W::Call(linker.array_helper(Helper::NewLike)),
            ]);
        }
        code.push(W::LocalSet(destination));
        let position = if self.range {
            W::LocalGet(START)
        } else {
            W::I32Const(0)
        };
        if let Some(array) = primitive {
            let heap = HeapType::Concrete(array);
            code.extend([
                W::LocalGet(destination),
                W::RefCastNonNull(heap),
                W::I32Const(0),
                W::LocalGet(SOURCE),
                W::RefCastNonNull(heap),
                position,
            ]);
        } else {
            code.extend([
                W::LocalGet(SOURCE),
                position,
                W::LocalGet(destination),
                W::I32Const(0),
            ]);
        }
        code.extend([
            W::LocalGet(available),
            W::LocalGet(size),
            W::LocalGet(available),
            W::LocalGet(size),
            W::I32LtS,
            W::Select,
        ]);
        if let Some(array) = primitive {
            code.push(W::ArrayCopy {
                array_type_index_dst: array,
                array_type_index_src: array,
            });
        } else {
            let copy = MethodRef {
                class: "java/lang/System".into(),
                name: "arraycopy".into(),
                descriptor: "(Ljava/lang/Object;ILjava/lang/Object;II)V".into(),
            };
            code.push(W::Call(linker.call(OBJECT, &copy, false)?));
        }
        code.push(W::LocalGet(destination));
        Ok(vec![ValType::I32, PAYLOAD, ValType::I32])
    }
}

fn original_nonnull<R: Read + Seek>(
    get_class: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if linker.classes.target_release() < 17 {
        documents::nonnull(SOURCE, linker, code);
        return;
    }
    let message = if get_class {
        "Cannot invoke \"Object.getClass()\" because \"original\" is null"
    } else {
        "Cannot read the array length because \"original\" is null"
    };
    code.extend([W::LocalGet(SOURCE), W::RefIsNull, W::If(BlockType::Empty)]);
    let message = concat::word(message, linker);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NullPointerException),
        W::Call(message),
        code,
    );
    code.push(W::End);
}

pub(super) fn integer_text<R: Read + Seek>(linker: &mut Linker<R>) -> Result<u32> {
    linker.call(
        OBJECT,
        &MethodRef {
            class: "java/lang/String".into(),
            name: "valueOf".into(),
            descriptor: "(I)Ljava/lang/String;".into(),
        },
        false,
    )
}

fn check_range_order<R: Read + Seek>(
    detail: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let format = integer_text(linker)?;
    let separator = concat::word(" > ", linker);
    code.extend([
        W::LocalGet(END),
        W::LocalGet(START),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(START),
        W::Call(format),
        W::Call(separator),
        W::LocalGet(END),
        W::Call(format),
        W::Call(linker.concatenate_strings(3)),
        W::LocalSet(detail),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::LocalGet(detail),
        code,
    );
    code.push(W::End);
    Ok(())
}

fn check_size<R: Read + Seek>(
    size: u32,
    detail: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(size),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(size),
        W::Call(integer_text(linker)?),
        W::LocalSet(detail),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NegativeArraySizeException),
        W::LocalGet(detail),
        code,
    );
    code.push(W::End);
    Ok(())
}
