mod conversion;

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, HeapType, Instruction as W, ValType};

use crate::java::classfile::{ABSTRACT, ENUM, STATIC};

use super::super::{
    Body, Signature, Value,
    arrays::ARRAY_HEAP,
    boxing::Primitive,
    classes::OBJECT,
    concat::word,
    documents::virtual_call,
    exceptions::{self, Builtin, TAG},
    link::{Linker, NULL_REF},
};
use super::{Call, Kind, Member, Type, field};

pub(in crate::wasm::bytecode) struct Adapter {
    pub signature: Signature,
    pub body: Body,
    pub target: Option<u32>,
    pub initializer: Option<u32>,
}

// Constructor.newInstance rejects these owners before class initialization
// or conversion of the caller's arguments, even with access checks disabled.
pub(super) fn reject_construction<R: Read + Seek>(
    is_enum: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if is_enum {
        exceptions::throw_new_with_message(
            linker.exception(Builtin::IllegalArgumentException),
            W::Call(word("Cannot reflectively create enum objects", linker)),
            code,
        );
    } else {
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::InstantiationException),
        ));
    }
}

impl Adapter {
    pub fn new<R: Read + Seek>(
        member: &Member,
        call: Call,
        caller: Option<u32>,
        linker: &mut Linker<R>,
    ) -> Result<Self> {
        let mut signature = call.signature(false, linker)?;
        // The final parameter selects the member within a Wasm function.
        signature.params.push(Value::Int);
        let first_local = signature.params.len() as u32;
        if call.kind() == Some(Kind::Field) {
            return field::adapter(member, call, signature, linker);
        }
        let constructing = call == Call::Construct;
        let allocation = member.serialization_target.unwrap_or(member.owner);
        let owner_flags = linker.classes.access(allocation);
        if constructing && owner_flags & (ENUM | ABSTRACT) != 0 {
            let mut code = Vec::new();
            reject_construction(owner_flags & ENUM != 0, linker, &mut code);
            code.push(W::End);
            return Ok(Self {
                signature,
                body: Body::new([], code),
                target: None,
                initializer: None,
            });
        }
        let array = linker.classes.reference_array().unwrap();
        let target = match caller {
            Some(caller) => linker.reflect_caller_target(member, caller)?,
            None => linker.reflect_target(member),
        };
        let instance = member.access & STATIC == 0;
        let initializer = linker.initialize(allocation);
        // OpenJDK initializes the declaring class when it creates the accessor.
        let mut code = vec![W::Call(initializer)];
        let mut locals = Vec::new();
        let modern = linker.classes.target_release() >= 21;
        if instance && !constructing {
            code.extend([
                W::LocalGet(0),
                W::Call(linker.reflect_helper(Helper::MethodReceiver(member.owner))),
            ]);
        }
        code.extend([
            W::LocalGet(1),
            W::I32Const(member.params.len() as i32),
            W::Call(linker.reflect_helper(Helper::ExecutableArity(call))),
        ]);
        for (index, &param) in member.params.iter().enumerate() {
            code.extend([
                W::LocalGet(1),
                W::RefCastNonNull(HeapType::Concrete(array)),
                W::I32Const(index as i32),
                W::ArrayGet(array),
            ]);
            if param != Type::Reference(OBJECT) {
                let helper = if constructing {
                    Helper::ConstructorArgument(param)
                } else {
                    Helper::MethodArgument(param)
                };
                code.push(W::Call(linker.reflect_helper(helper)));
            }
            locals.push(
                param
                    .value()
                    .expect("a Java parameter cannot be void")
                    .wasm(),
            );
            code.push(W::LocalSet(first_local + index as u32));
        }
        if constructing {
            linker.reflect_allocate(allocation)?;
            code.extend([linker.new_object(allocation), W::LocalSet(0)]);
        }
        let result = member.result.value().map(|kind| {
            let index = first_local + locals.len() as u32;
            locals.push(kind.wasm());
            index
        });
        code.push(W::Block(BlockType::Empty));
        exceptions::open_catch(&mut code);
        if instance {
            code.push(W::LocalGet(0));
        }
        code.extend((first_local..first_local + member.params.len() as u32).map(W::LocalGet));
        #[cfg(feature = "native-access")]
        let target = if let Some(owner) = caller {
            // Keep IllegalCallerException inside Method.invoke's exception wrapper.
            super::super::native_access::restricted(owner, &member.reference, linker, &mut code)?;
            super::super::native_access::caller_target(owner, &member.reference, linker, &mut code)
                .unwrap_or(target)
        } else {
            target
        };
        code.push(W::Call(target));
        if let Some(result) = result {
            code.push(W::LocalSet(result));
        }
        code.push(W::Br(2));
        exceptions::close_catch(&mut code);
        code.extend([
            W::Call(linker.reflect_helper(if modern {
                Helper::Wrap(call)
            } else {
                Helper::TargetException
            })),
            W::Unreachable,
            W::End,
        ]);
        if let Some(result) = result {
            code.push(W::LocalGet(result));
            if let Type::Primitive(primitive) = member.result {
                code.push(W::Call(linker.wrapper_factory(primitive)));
            }
        } else if constructing {
            code.push(W::LocalGet(0));
        } else {
            code.push(W::RefNull(NULL_REF));
        }
        code.push(W::End);
        Ok(Self {
            signature,
            body: Body::new(locals, code),
            target: Some(target),
            initializer: Some(initializer),
        })
    }
}

/// Operations shared by member adapters with different targets.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Helper {
    Receiver(u32),
    MethodReceiver(u32),
    NullReceiver { accessible: bool },
    InvalidReceiver,
    Arity,
    DefaultArity,
    ExecutableArity(Call),
    Wrap(Call),
    WrapCast(Call),
    WrapNull(Call),
    Argument(Type),
    ConstructorArgument(Type),
    MethodArgument(Type),
    DefaultArgument(Type),
    HandleArgument(Type),
    TargetException,
    UnboxCause(Primitive),
    NumberCastCause,
    CastCause { unboxing: bool },
    ConversionFailure(Call, Option<Primitive>),
}

impl Helper {
    pub fn emit<R: Read + Seek>(self, linker: &mut Linker<R>) -> Result<(Signature, Body)> {
        let mut signature = Signature {
            params: vec![Value::Ref(OBJECT)],
            result: None,
        };
        let mut code = Vec::new();
        let mut locals = Vec::new();
        let release = linker.classes.target_release();
        match self {
            Self::MethodReceiver(owner) => {
                code.extend([
                    W::LocalGet(0),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(linker.reflect_helper(Self::NullReceiver { accessible: true })),
                    W::Unreachable,
                    W::End,
                    W::LocalGet(0),
                ]);
                linker.type_test(owner, &mut code);
                let name = linker.classes.binary_name(owner);
                code.extend([
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Call(word(&name, linker)),
                    W::Call(linker.reflect_helper(Self::InvalidReceiver)),
                    W::Unreachable,
                    W::End,
                ]);
            }
            Self::NullReceiver { accessible } => {
                let null = linker.exception(Builtin::NullPointerException);
                if release >= 21 {
                    let detail = if accessible {
                        r#"Cannot invoke "Object.getClass()" because "o" is null"#
                    } else {
                        r#"Cannot invoke "Object.getClass()" because "obj" is null"#
                    };
                    exceptions::throw_new_with_message(
                        null,
                        W::Call(word(detail, linker)),
                        &mut code,
                    );
                } else {
                    code.extend(exceptions::throw_new(null));
                }
            }
            Self::InvalidReceiver => {
                signature.params.push(Value::Ref(OBJECT));
                let message = if release >= 25 {
                    code.extend([
                        W::Call(word("object of type ", linker)),
                        W::LocalGet(0),
                        W::Call(linker.object_class_function()),
                        W::Call(virtual_call(
                            Builtin::Class,
                            "getName",
                            "()Ljava/lang/String;",
                            linker,
                        )?),
                        W::Call(word(" is not an instance of ", linker)),
                        W::LocalGet(1),
                    ]);
                    linker.concatenate_strings(4)
                } else {
                    word("object is not an instance of declaring class", linker)
                };
                // Finish concatenation before new_throwable pushes the cause.
                code.extend([W::Call(message), W::LocalSet(0)]);
                exceptions::throw_new_with_message(
                    linker.exception(Builtin::IllegalArgumentException),
                    W::LocalGet(0),
                    &mut code,
                );
            }
            Self::Receiver(owner) => {
                let null = linker.exception(Builtin::NullPointerException);
                let illegal = linker.exception(Builtin::IllegalArgumentException);
                code.push(W::LocalGet(0));
                exceptions::check_nonnull(&mut code, 0, null);
                linker.type_test(owner, &mut code);
                require_true(illegal, &mut code);
            }
            Self::Arity | Self::DefaultArity | Self::ExecutableArity(_) => {
                signature.params.push(Value::Int);
                code.extend([
                    W::LocalGet(0),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::I32)),
                    W::I32Const(0),
                    W::Else,
                    W::LocalGet(0),
                    W::RefCastNonNull(ARRAY_HEAP),
                    W::ArrayLen,
                    W::End,
                ]);
                let illegal = linker.exception(Builtin::IllegalArgumentException);
                if self == Self::Arity {
                    code.extend([W::LocalGet(1), W::I32Eq]);
                    require_true(illegal, &mut code);
                } else {
                    locals.push(ValType::I32);
                    code.extend([
                        W::LocalTee(2),
                        W::LocalGet(1),
                        W::I32Ne,
                        W::If(BlockType::Empty),
                    ]);
                    let message = if self == Self::DefaultArity || release >= 21 {
                        let chars = linker.classes.load("[C")?;
                        let decimal = [
                            W::I64ExtendI32U,
                            W::Call(linker.integral_chars()),
                            W::RefCastNonNull(HeapType::Concrete(chars)),
                            W::StructNew(linker.runtime_string()),
                        ];
                        let parts = if self == Self::DefaultArity {
                            code.push(W::Call(word("array is not of length ", linker)));
                            2
                        } else {
                            code.extend([
                                W::Call(word("wrong number of arguments: ", linker)),
                                W::LocalGet(2),
                            ]);
                            code.extend(decimal.clone());
                            code.push(W::Call(word(" expected: ", linker)));
                            4
                        };
                        code.push(W::LocalGet(1));
                        code.extend(decimal);
                        linker.concatenate_strings(parts)
                    } else {
                        word("wrong number of arguments", linker)
                    };
                    code.extend([W::Call(message), W::LocalSet(0)]);
                    exceptions::throw_new_with_message(illegal, W::LocalGet(0), &mut code);
                    code.push(W::End);
                }
            }
            Self::Argument(param)
            | Self::MethodArgument(param)
            | Self::ConstructorArgument(param)
            | Self::DefaultArgument(param)
            | Self::HandleArgument(param) => {
                signature.result = param.value();
                convert_argument(param, self, linker, &mut code);
            }
            Self::UnboxCause(_)
            | Self::NumberCastCause
            | Self::CastCause { .. }
            | Self::ConversionFailure(..) => {
                conversion::emit(self, &mut signature, linker, &mut code);
            }
            Self::Wrap(call) => {
                // OpenJDK has separate catch sites for errors that may also
                // occur during argument conversion.
                for (class, helper) in [
                    (Builtin::NullPointerException, Self::WrapNull(call)),
                    (Builtin::ClassCastException, Self::WrapCast(call)),
                    (Builtin::WrongMethodTypeException, Self::WrapCast(call)),
                ] {
                    let ty = linker.classes.load_builtin(class);
                    code.extend([
                        W::LocalGet(0),
                        W::RefTestNonNull(HeapType::Concrete(ty)),
                        W::If(BlockType::Empty),
                        W::LocalGet(0),
                        W::Call(linker.reflect_helper(helper)),
                        W::Unreachable,
                        W::End,
                    ]);
                }
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.reflect_helper(Self::TargetException)),
                    W::Unreachable,
                ]);
            }
            Self::TargetException | Self::WrapNull(_) | Self::WrapCast(_) => {
                code.extend(exceptions::new_throwable(
                    linker.exception(Builtin::InvocationTargetException),
                    W::LocalGet(0),
                    W::RefNull(NULL_REF),
                    true,
                ));
                code.push(W::Throw(TAG));
            }
        }
        code.push(W::End);
        Ok((signature, Body::new(locals, code)))
    }
}

pub(super) fn argument<R: Read + Seek>(
    param: Type,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if param != Type::Reference(OBJECT) {
        code.push(W::Call(linker.reflect_helper(Helper::Argument(param))));
    }
}

fn convert_argument<R: Read + Seek>(
    param: Type,
    mode: Helper,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let illegal = linker.exception(Builtin::IllegalArgumentException);
    match param {
        Type::Reference(expected) => {
            code.extend([
                W::LocalGet(0),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::Else,
                W::LocalGet(0),
            ]);
            linker.type_test(expected, code);
            code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
            invalid_argument(illegal, mode, false, linker, code);
            code.push(W::End);
            code.extend([W::End, W::LocalGet(0)]);
        }
        Type::Primitive(target) => {
            let result = target.value().unwrap().wasm();
            code.push(W::Block(BlockType::Result(result)));
            for source in Primitive::VALUES
                .into_iter()
                .filter(|source| source.widens_to(target))
            {
                let class = linker.classes.load_builtin(Builtin::Wrapper(source));
                let heap = HeapType::Concrete(class);
                code.extend([
                    W::LocalGet(0),
                    W::RefTestNonNull(heap),
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::RefCastNonNull(heap),
                    W::StructGet {
                        struct_type_index: class,
                        field_index: 0,
                    },
                ]);
                source.convert(target, code);
                code.extend([W::Br(1), W::End]);
            }
            invalid_argument(illegal, mode, true, linker, code);
            code.push(W::End);
        }
    }
}

fn invalid_argument<R: Read + Seek>(
    illegal: u32,
    mode: Helper,
    unboxing: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    if matches!(mode, Helper::HandleArgument(_)) {
        if unboxing {
            code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
            code.extend(exceptions::throw_new(
                linker.exception(Builtin::NullPointerException),
            ));
            code.push(W::End);
        }
        code.extend(exceptions::throw_new(
            linker.exception(Builtin::ClassCastException),
        ));
        return;
    }
    let executable = match mode {
        Helper::ConstructorArgument(param) => Some((Call::Construct, param)),
        Helper::MethodArgument(param) => Some((Call::Invoke, param)),
        _ => None,
    };
    if let Some((call, param)) = executable
        && linker.classes.target_release() >= 21
    {
        conversion::fail(call, param, linker, code);
        return;
    }
    if let Helper::DefaultArgument(param) = mode {
        conversion::fail_default(param, illegal, linker, code);
        return;
    }
    if executable.is_none() {
        code.extend(exceptions::throw_new(illegal));
        return;
    }
    if unboxing {
        code.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
        code.extend(exceptions::throw_new(illegal));
        code.push(W::End);
    }
    let message = W::Call(word("argument type mismatch", linker));
    exceptions::throw_new_with_message(illegal, message, code);
}

fn require_true(illegal: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    code.extend(exceptions::throw_new(illegal));
    code.push(W::End);
}
