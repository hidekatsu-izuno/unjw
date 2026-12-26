//! Primitive optionals returned by stream terminals and library APIs.

use super::*;
use crate::wasm::bytecode::{Value, concat, exceptions::TAG};

const PRESENT: u32 = 0;
const VALUE: u32 = 1;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Method {
    class: Class,
    operation: Operation,
}

#[derive(Clone, Copy)]
enum Operation {
    Factory(bool),
    Present(bool),
    Require(bool),
    Else(bool),
    ThrowFromSupplier,
    Consume(bool),
    ToStream(Class),
    Equals,
    Hash,
    Text,
}

use Operation::*;

impl Method {
    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        Self::operation(class, name, descriptor).map(|operation| Self { class, operation })
    }

    runtime_methods! {
        class, name, descriptor => Operation;
        (OptionalInt, "empty", "()Ljava/util/OptionalInt;") => Factory(false),
        (OptionalLong, "empty", "()Ljava/util/OptionalLong;") => Factory(false),
        (OptionalDouble, "empty", "()Ljava/util/OptionalDouble;") => Factory(false),
        (OptionalInt, "of", "(I)Ljava/util/OptionalInt;") => Factory(true),
        (OptionalLong, "of", "(J)Ljava/util/OptionalLong;") => Factory(true),
        (OptionalDouble, "of", "(D)Ljava/util/OptionalDouble;") => Factory(true),
        (OptionalInt | OptionalLong | OptionalDouble, "isPresent", "()Z") => Present(false),
        (OptionalInt | OptionalLong | OptionalDouble, "isEmpty", "()Z") => Present(true),
        (OptionalInt, "getAsInt", "()I") => Require(false),
        (OptionalLong, "getAsLong", "()J") => Require(false),
        (OptionalDouble, "getAsDouble", "()D") => Require(false),
        (OptionalInt, "orElseThrow", "()I") => Require(true),
        (OptionalLong, "orElseThrow", "()J") => Require(true),
        (OptionalDouble, "orElseThrow", "()D") => Require(true),
        (OptionalInt, "orElse", "(I)I") => Else(false),
        (OptionalLong, "orElse", "(J)J") => Else(false),
        (OptionalDouble, "orElse", "(D)D") => Else(false),
        (OptionalInt, "orElseGet", "(Ljava/util/function/IntSupplier;)I") => Else(true),
        (OptionalLong, "orElseGet", "(Ljava/util/function/LongSupplier;)J") => Else(true),
        (OptionalDouble, "orElseGet", "(Ljava/util/function/DoubleSupplier;)D") => Else(true),
        (OptionalInt, "orElseThrow", "(Ljava/util/function/Supplier;)I") => ThrowFromSupplier,
        (OptionalLong, "orElseThrow", "(Ljava/util/function/Supplier;)J") => ThrowFromSupplier,
        (OptionalDouble, "orElseThrow", "(Ljava/util/function/Supplier;)D") => ThrowFromSupplier,
        (OptionalInt, "ifPresent", "(Ljava/util/function/IntConsumer;)V") => Consume(false),
        (OptionalLong, "ifPresent", "(Ljava/util/function/LongConsumer;)V") => Consume(false),
        (OptionalDouble, "ifPresent", "(Ljava/util/function/DoubleConsumer;)V") => Consume(false),
        (OptionalInt, "ifPresentOrElse", "(Ljava/util/function/IntConsumer;Ljava/lang/Runnable;)V") => Consume(true),
        (OptionalLong, "ifPresentOrElse", "(Ljava/util/function/LongConsumer;Ljava/lang/Runnable;)V") => Consume(true),
        (OptionalDouble, "ifPresentOrElse", "(Ljava/util/function/DoubleConsumer;Ljava/lang/Runnable;)V") => Consume(true),
        (OptionalInt, "stream", "()Ljava/util/stream/IntStream;") => ToStream(IntStream),
        (OptionalLong, "stream", "()Ljava/util/stream/LongStream;") => ToStream(LongStream),
        (OptionalDouble, "stream", "()Ljava/util/stream/DoubleStream;") => ToStream(DoubleStream),
        (OptionalInt | OptionalLong | OptionalDouble, "equals", "(Ljava/lang/Object;)Z") => Equals,
        (OptionalInt | OptionalLong | OptionalDouble, "hashCode", "()I") => Hash,
        (OptionalInt | OptionalLong | OptionalDouble, "toString", "()Ljava/lang/String;") => Text,
    }

    pub(super) fn flags(self) -> u16 {
        if matches!(self.operation, Factory(_)) {
            STATIC
        } else {
            0
        }
    }

    pub(super) fn since(self) -> u16 {
        match self.operation {
            Present(true) => 11,
            Require(true) => 10,
            Consume(true) | ToStream(_) => 9,
            _ => 8,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let class = linker.classes.load_builtin(Builtin::Streams(self.class));
        let (primitive, supplier, getter, consumer, name) = match self.class {
            OptionalInt => (
                Primitive::Int,
                "IntSupplier",
                "getAsInt",
                "IntConsumer",
                "OptionalInt",
            ),
            OptionalLong => (
                Primitive::Long,
                "LongSupplier",
                "getAsLong",
                "LongConsumer",
                "OptionalLong",
            ),
            OptionalDouble => (
                Primitive::Double,
                "DoubleSupplier",
                "getAsDouble",
                "DoubleConsumer",
                "OptionalDouble",
            ),
            _ => unreachable!("primitive Optional class"),
        };
        let descriptor = primitive.descriptor();
        match self.operation {
            Factory(present) => {
                let instance = instance(self.class, linker);
                if present {
                    code.extend([W::I32Const(1), W::LocalGet(0), W::StructNew(instance)]);
                } else {
                    let empty = linker
                        .builtin_global(&format!("{}/EMPTY", self.class.name()), Value::Ref(class));
                    crate::wasm::bytecode::resource::load_or_init_default(
                        instance, empty, &mut code,
                    );
                }
            }
            Present(invert) => {
                code.extend(field(class, 0, PRESENT));
                if invert {
                    code.push(W::I32Eqz);
                }
            }
            Require(_) | Else(_) | ThrowFromSupplier => {
                code.extend(field(class, 0, PRESENT));
                code.push(W::If(BlockType::Empty));
                code.extend(field(class, 0, VALUE));
                code.extend([W::Return, W::End]);
                match self.operation {
                    Require(_) => exceptions::throw_new_with_message(
                        linker.exception(Builtin::NoSuchElementException),
                        W::Call(concat::word("No value present", linker)),
                        &mut code,
                    ),
                    Else(false) => code.push(W::LocalGet(1)),
                    Else(true) => {
                        nonnull(1, linker, &mut code);
                        let supplier = call(
                            &format!("java/util/function/{supplier}"),
                            getter,
                            &format!("(){descriptor}"),
                            linker,
                        )?;
                        code.extend([W::LocalGet(1), W::Call(supplier)]);
                    }
                    ThrowFromSupplier => {
                        nonnull(1, linker, &mut code);
                        let supplier = call(SUPPLIER, "get", OBJECT, linker)?;
                        code.extend([W::LocalGet(1), W::Call(supplier)]);
                        let throwable = linker.classes.load_builtin(Builtin::Throwable);
                        linker.checked_cast(throwable, 1, &mut code);
                        code.push(W::LocalSet(1));
                        nonnull(1, linker, &mut code);
                        code.extend([W::LocalGet(1), W::Throw(TAG)]);
                    }
                    _ => unreachable!("optional value access"),
                }
            }
            Consume(otherwise) => {
                code.extend(field(class, 0, PRESENT));
                code.push(W::If(BlockType::Empty));
                nonnull(1, linker, &mut code);
                let accept = call(
                    &format!("java/util/function/{consumer}"),
                    "accept",
                    &format!("({descriptor})V"),
                    linker,
                )?;
                code.push(W::LocalGet(1));
                code.extend(field(class, 0, VALUE));
                code.push(W::Call(accept));
                if otherwise {
                    code.push(W::Else);
                    nonnull(2, linker, &mut code);
                    let run = call("java/lang/Runnable", "run", "()V", linker)?;
                    code.extend([W::LocalGet(2), W::Call(run)]);
                }
                code.push(W::End);
            }
            ToStream(stream) => {
                let method = |name: &str, args: &str| MethodRef {
                    class: stream.name().into(),
                    name: name.into(),
                    descriptor: format!("({args})L{};", stream.name()),
                };
                code.extend(field(class, 0, PRESENT));
                code.push(W::If(BlockType::Result(PAYLOAD)));
                code.extend(field(class, 0, VALUE));
                code.extend([
                    W::Call(linker.call(class, &method("of", descriptor), true)?),
                    W::Else,
                    W::Call(linker.call(class, &method("empty", ""), true)?),
                    W::End,
                ]);
            }
            Equals => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                code.extend(field(class, 0, PRESENT));
                code.extend(field(class, 1, PRESENT));
                code.extend([
                    W::I32Ne,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                code.extend(field(class, 0, PRESENT));
                code.extend([
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(1),
                    W::Return,
                    W::End,
                ]);
                code.extend(field(class, 0, VALUE));
                code.extend(field(class, 1, VALUE));
                match primitive {
                    Primitive::Int => code.push(W::I32Eq),
                    Primitive::Long => code.push(W::I64Eq),
                    Primitive::Double => {
                        let compare =
                            primitive_method(class, primitive, "compare", "(DD)I", linker)?;
                        code.extend([W::Call(compare), W::I32Eqz]);
                    }
                    _ => unreachable!("primitive Optional value"),
                }
            }
            Hash => {
                code.extend(field(class, 0, PRESENT));
                code.push(W::If(BlockType::Result(ValType::I32)));
                code.extend(field(class, 0, VALUE));
                if primitive != Primitive::Int {
                    let hash = primitive_method(
                        class,
                        primitive,
                        "hashCode",
                        &format!("({descriptor})I"),
                        linker,
                    )?;
                    code.push(W::Call(hash));
                }
                code.extend([W::Else, W::I32Const(0), W::End]);
            }
            Text => {
                let number = primitive_method(
                    class,
                    primitive,
                    "toString",
                    &format!("({descriptor})Ljava/lang/String;"),
                    linker,
                )?;
                code.extend(field(class, 0, PRESENT));
                code.extend([
                    W::If(BlockType::Result(PAYLOAD)),
                    W::Call(concat::word(&format!("{name}["), linker)),
                ]);
                code.extend(field(class, 0, VALUE));
                code.extend([
                    W::Call(number),
                    W::Call(concat::word("]", linker)),
                    W::Call(linker.concatenate_strings(3)),
                    W::Else,
                    W::Call(concat::word(&format!("{name}.empty"), linker)),
                    W::End,
                ]);
            }
        }
        code.push(W::End);
        Ok(Body::new([], code))
    }
}

fn primitive_method<R: Read + Seek>(
    class: u32,
    primitive: Primitive,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        class,
        &MethodRef {
            class: primitive.wrapper().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}
