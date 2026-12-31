//! Terminal stream operations and Java reduction callbacks.

mod typed_array;

use super::pipeline::current;
use super::*;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Terminal {
    Count,
    Find,
    Match(bool, bool),
    ForEach,
    ToArray,
    TypedArray,
    ToList,
    Extreme(bool),
    Reduce(bool),
    ReduceWithCombiner,
    Collect(bool),
}

impl Terminal {
    pub(super) fn emit<R: Read + Seek>(
        self,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let stream = instance(Pipeline, linker);
        match self {
            Self::Extreme(max) => extreme_operator(max, 1, linker, &mut code)?,
            Self::Match(_, _) | Self::ForEach | Self::Reduce(false) => {
                nonnull(1, linker, &mut code);
            }
            Self::ReduceWithCombiner => {
                nonnull(2, linker, &mut code);
                nonnull(3, linker, &mut code);
            }
            Self::Reduce(true) => nonnull(2, linker, &mut code),
            Self::Collect(true) => prepare_collector(linker, &mut code)?,
            Self::Collect(false) => {
                for local in 1..=3 {
                    nonnull(local, linker, &mut code);
                }
            }
            _ => {}
        }
        code.extend([W::LocalGet(0), W::Call(linker.stream_helper(Helper::Claim))]);
        let body_start = code.len();
        let traversal = Traversal {
            stream,
            take: linker.stream_helper(Helper::Take),
        };
        use long::multi::DirectTerminal;
        let mut locals = match self {
            Self::Count => {
                const COUNT: u32 = 1;
                let locals = string_lines::count(stream, linker, &mut code)?;
                if linker.classes.target_release() >= 9 {
                    code.extend([
                        W::LocalGet(0),
                        W::Call(linker.stream_helper(Helper::ExactSize)),
                        W::LocalTee(COUNT),
                        W::I64Const(0),
                        W::I64GeS,
                        W::If(BlockType::Empty),
                        W::LocalGet(COUNT),
                        W::Return,
                        W::End,
                        W::I64Const(0),
                        W::LocalSet(COUNT),
                    ]);
                }
                traversal.each(&mut code, |code| {
                    code.extend([
                        W::LocalGet(COUNT),
                        W::I64Const(1),
                        W::I64Add,
                        W::LocalSet(COUNT),
                    ]);
                });
                code.push(W::LocalGet(COUNT));
                locals
            }
            Self::Find => {
                let mut direct = DirectTerminal::Find.emit(Stream, linker, &mut code)?;
                let optional = optional(linker);
                code.extend([
                    W::LocalGet(0),
                    W::Call(traversal.take),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::StructNewDefault(optional),
                    W::Return,
                    W::End,
                ]);
                traversal.element(&mut code);
                exceptions::check_nonnull(
                    &mut code,
                    1,
                    linker.exception(Builtin::NullPointerException),
                );
                code.push(W::StructNew(optional));
                direct.resize(direct.len().max(1), PAYLOAD);
                direct
            }
            Self::Match(all, any) => {
                let direct = DirectTerminal::Match(all, any).emit(Stream, linker, &mut code)?;
                let predicate = call(PREDICATE, "test", "(Ljava/lang/Object;)Z", linker)?;
                traversal.each(&mut code, |code| {
                    code.push(W::LocalGet(1));
                    traversal.element(code);
                    code.push(W::Call(predicate));
                    if all {
                        code.push(W::I32Eqz);
                    }
                    code.extend([
                        W::If(BlockType::Empty),
                        W::I32Const(i32::from(any)),
                        W::Return,
                        W::End,
                    ]);
                });
                code.push(W::I32Const(i32::from(!any)));
                direct
            }
            Self::ForEach => {
                let direct = DirectTerminal::ForEach.emit(Stream, linker, &mut code)?;
                let consume = call(CONSUMER, "accept", "(Ljava/lang/Object;)V", linker)?;
                traversal.each(&mut code, |code| {
                    code.push(W::LocalGet(1));
                    traversal.element(code);
                    code.push(W::Call(consume));
                });
                direct
            }
            Self::ToArray | Self::ToList => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(linker.stream_helper(Helper::CollectReference)),
                ]);
                if matches!(self, Self::ToList) {
                    const LIST: u32 = 1;
                    code.push(W::LocalSet(LIST));
                    collections::stream_list(linker, &mut code, LIST)?;
                    vec![PAYLOAD]
                } else {
                    vec![]
                }
            }
            Self::TypedArray => typed_array::emit(&traversal, linker, &mut code)?,
            Self::Extreme(_) | Self::Reduce(_) | Self::ReduceWithCombiner => {
                // Sequential reduction validates the combiner but never calls it.
                let direct = match self {
                    Self::Extreme(_) => DirectTerminal::Reduce(false),
                    Self::Reduce(identity) => DirectTerminal::Reduce(identity),
                    _ => DirectTerminal::ReduceWithCombiner,
                };
                let scratch = direct.emit(Stream, linker, &mut code)?;
                let mut locals = reduce(
                    !matches!(self, Self::Reduce(false) | Self::Extreme(_)),
                    traversal,
                    linker,
                    &mut code,
                )?;
                locals.extend(scratch);
                locals
            }
            Self::Collect(collector) => collect(collector, traversal, linker, &mut code)?,
        };
        if matches!(self, Self::Count) {
            long::multi::Numeric::Count.prepend(
                Stream,
                body_start,
                &mut locals,
                linker,
                &mut code,
            )?;
        }
        self.finish(body_start, &mut locals, linker, &mut code);
        code.push(W::End);
        Ok(Body::new(locals, code))
    }

    fn finish<R: Read + Seek>(
        self,
        start: usize,
        locals: &mut Vec<ValType>,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) {
        let params = match self {
            Self::Count | Self::Find | Self::ToArray | Self::ToList => 1,
            Self::Collect(false) | Self::ReduceWithCombiner => 4,
            Self::Reduce(true) => 3,
            _ => 2,
        };
        let result_type = match self {
            Self::Count => Some(ValType::I64),
            Self::Match(_, _) => Some(ValType::I32),
            Self::ForEach => None,
            _ => Some(PAYLOAD),
        };
        finish_traversal(start, params, result_type, locals, linker, code);
    }
}

pub(super) fn finish_traversal<R: Read + Seek>(
    start: usize,
    params: u32,
    result_type: Option<ValType>,
    locals: &mut Vec<ValType>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let failure = params + locals.len() as u32;
    let result = failure + 1;
    locals.push(PAYLOAD);
    locals.extend(result_type);
    let body = code.split_off(start);
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    // Redirect early returns through nested-stream cleanup, including short-circuit
    // operations that leave an inner stream only partly consumed.
    code.push(W::Block(
        result_type.map_or(BlockType::Empty, BlockType::Result),
    ));
    let body_start = code.len();
    code.extend(body);
    exceptions::redirect_returns(&mut code[body_start..]);
    code.push(W::End);
    if result_type.is_some() {
        code.push(W::LocalSet(result));
    }
    code.push(W::Br(2));
    exceptions::close_catch(code);
    code.extend([
        W::LocalSet(failure),
        W::End,
        W::LocalGet(0),
        W::LocalGet(failure),
        W::I32Const(1),
        W::Call(linker.stream_helper(Helper::ReleaseNested)),
    ]);
    if result_type.is_some() {
        code.push(W::LocalGet(result));
    }
}

struct Traversal {
    stream: u32,
    take: u32,
}

impl Traversal {
    fn each(&self, code: &mut Vec<W<'static>>, operation: impl FnOnce(&mut Vec<W<'static>>)) {
        code.extend([
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(0),
            W::Call(self.take),
            W::I32Eqz,
            W::BrIf(1),
        ]);
        operation(code);
        code.extend([W::Br(0), W::End, W::End]);
    }

    fn element(&self, code: &mut Vec<W<'static>>) {
        code.push(W::LocalGet(0));
        code.extend(current(self.stream));
    }
}

// A blocking sort and an array terminal both drain the same upstream
// pipeline. The enclosing terminal owns the claim and nested-stream cleanup.
pub(super) fn collect_array<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(super::super::Signature, Body)> {
    use super::super::{Signature, Value};
    const LIST: u32 = 1;
    let stream = instance(Pipeline, linker);
    let traversal = Traversal {
        stream,
        take: linker.stream_helper(Helper::Take),
    };
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let mut code = Vec::new();
    let direct = collect_list(&traversal, LIST, LIST + 1, linker, &mut code)?;
    let copy = call("java/util/ArrayList", "toArray", ARRAY, linker)?;
    code.extend([W::LocalGet(LIST), W::Call(copy), W::End]);
    let mut locals = vec![PAYLOAD];
    locals.extend(direct);
    Ok((
        Signature {
            params: vec![Value::Ref(stream)],
            result: Some(Value::Ref(array)),
        },
        Body::new(locals, code),
    ))
}

fn collect_list<R: Read + Seek>(
    traversal: &Traversal,
    list: u32,
    first: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    collector::new_collection(collections::Class::ArrayList, list, linker, code)?;
    let add = call(
        "java/util/ArrayList",
        "add",
        "(Ljava/lang/Object;)Z",
        linker,
    )?;
    code.push(W::Block(BlockType::Empty));
    let direct = long::multi::DirectTerminal::List { list, first }.emit(Stream, linker, code)?;
    traversal.each(code, |code| {
        code.push(W::LocalGet(list));
        traversal.element(code);
        code.extend([W::Call(add), W::Drop]);
    });
    code.push(W::End);
    Ok(direct)
}

fn optional<R: Read + Seek>(linker: &mut Linker<R>) -> u32 {
    linker.builtin_instance(Builtin::Http(crate::wasm::bytecode::http::Class::Optional))
}

fn reduce<R: Read + Seek>(
    identity: bool,
    traversal: Traversal,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const RESULT: u32 = 2;
    if !identity {
        let optional = optional(linker);
        code.extend([
            W::LocalGet(0),
            W::Call(traversal.take),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::StructNewDefault(optional),
            W::Return,
            W::End,
        ]);
        traversal.element(code);
        code.push(W::LocalSet(RESULT));
    }
    let apply = call(
        BI_FUNCTION,
        "apply",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        linker,
    )?;
    let (operator, value) = if identity { (2, 1) } else { (1, RESULT) };
    traversal.each(code, |code| {
        code.extend([W::LocalGet(operator), W::LocalGet(value)]);
        traversal.element(code);
        code.extend([W::Call(apply), W::LocalSet(value)]);
    });
    code.push(W::LocalGet(value));
    if identity {
        Ok(Vec::new())
    } else {
        exceptions::check_nonnull(
            code,
            RESULT,
            linker.exception(Builtin::NullPointerException),
        );
        code.push(W::StructNew(optional(linker)));
        Ok(vec![PAYLOAD])
    }
}

fn has_characteristic<R: Read + Seek>(
    name: &'static str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(1),
        W::Call(call(
            Collector.name(),
            "characteristics",
            collector::CHAR_SET,
            linker,
        )?),
    ]);
    super::collector::characteristic(name, linker, code);
    code.push(W::Call(call(
        "java/util/Set",
        "contains",
        "(Ljava/lang/Object;)Z",
        linker,
    )?));
    Ok(())
}

const CONTAINER: u32 = 2;
const SHARED: u32 = 3;
const ACCUMULATOR: u32 = 4;

// ReferencePipeline.collect selects the shared container before claiming
// the stream. In particular, a failed supplier can leave the stream reusable.
fn prepare_collector<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, linker, code);
    pipeline::is_parallel(linker, code);
    code.push(W::If(BlockType::Empty));
    has_characteristic("CONCURRENT", linker, code)?;
    code.push(W::If(BlockType::Empty));
    code.push(W::LocalGet(0));
    spliterator::is_unordered(linker, code);
    code.extend([
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
    ]);
    has_characteristic("UNORDERED", linker, code)?;
    code.extend([W::End, W::LocalSet(SHARED), W::End, W::End]);

    code.extend([
        W::LocalGet(1),
        W::Call(call(
            Collector.name(),
            "supplier",
            collector::SUPPLY,
            linker,
        )?),
        W::LocalSet(CONTAINER),
        W::LocalGet(SHARED),
        W::If(BlockType::Empty),
        W::LocalGet(CONTAINER),
        W::Call(call(SUPPLIER, "get", OBJECT, linker)?),
        W::LocalSet(CONTAINER),
        W::End,
        W::LocalGet(1),
        W::Call(call(
            Collector.name(),
            "accumulator",
            collector::ACCUMULATE,
            linker,
        )?),
        W::LocalSet(ACCUMULATOR),
        W::LocalGet(SHARED),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(call(
            Collector.name(),
            "combiner",
            collector::COMBINE,
            linker,
        )?),
        W::Drop,
        W::End,
    ]);
    Ok(())
}

fn collect<R: Read + Seek>(
    collector: bool,
    traversal: Traversal,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (result, accumulator) = if collector {
        (CONTAINER, ACCUMULATOR)
    } else {
        (4, 2)
    };
    let supplier = call(SUPPLIER, "get", OBJECT, linker)?;
    let accumulate = call(
        BI_CONSUMER,
        "accept",
        "(Ljava/lang/Object;Ljava/lang/Object;)V",
        linker,
    )?;
    if collector {
        code.extend([W::LocalGet(SHARED), W::I32Eqz, W::If(BlockType::Empty)]);
        has_characteristic("UNORDERED", linker, code)?;
        code.extend([W::Drop, W::LocalGet(result)]);
    } else {
        code.push(W::LocalGet(1));
    }
    code.extend([W::Call(supplier), W::LocalSet(result)]);
    if collector {
        code.push(W::End);
    }
    code.push(W::Block(BlockType::Empty));
    let direct = long::multi::DirectTerminal::Collect {
        result,
        accumulator,
    }
    .emit(Stream, linker, code)?;
    traversal.each(code, |code| {
        code.extend([W::LocalGet(accumulator), W::LocalGet(result)]);
        traversal.element(code);
        code.push(W::Call(accumulate));
    });
    code.push(W::End);
    if collector {
        has_characteristic(super::collector::IDENTITY_FINISH, linker, code)?;
        code.extend([
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::Call(call(
                Collector.name(),
                "finisher",
                collector::FINISH,
                linker,
            )?),
            W::LocalGet(result),
            W::Call(call(
                FUNCTION,
                "apply",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                linker,
            )?),
            W::Return,
            W::End,
        ]);
    }
    code.push(W::LocalGet(result));
    let mut locals = if collector {
        vec![PAYLOAD, ValType::I32, PAYLOAD]
    } else {
        vec![PAYLOAD]
    };
    locals.extend(direct);
    Ok(locals)
}
