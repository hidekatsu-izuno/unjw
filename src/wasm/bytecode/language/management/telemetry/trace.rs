//! Non-recording spans still propagate their parent across scopes and carriers.
use super::*;
use crate::wasm::{
    archive_runtime::trace_state as state,
    bytecode::{arrays::ARRAY_HEAP, documents::cast},
};
const BUILDER: &str = "()Lio/opentelemetry/api/trace/TraceStateBuilder;";
const STATE_GET: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const STATE_PUT: &str =
    "(Ljava/lang/String;Ljava/lang/String;)Lio/opentelemetry/api/trace/TraceStateBuilder;";
const STATE_REMOVE: &str = "(Ljava/lang/String;)Lio/opentelemetry/api/trace/TraceStateBuilder;";
use crate::java::classfile::MethodRef;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{concat::word, standard},
};
const PROPAGATORS: &str = "()Lio/opentelemetry/context/propagation/ContextPropagators;";
const PROPAGATOR: &str = "()Lio/opentelemetry/context/propagation/TextMapPropagator;";
pub(super) const STR: &str = "()Ljava/lang/String;";
const SC: &str = "()Lio/opentelemetry/api/trace/SpanContext;";
const SPAN: &str = "()Lio/opentelemetry/api/trace/Span;";
const FLAGS: &str = "()Lio/opentelemetry/api/trace/TraceFlags;";
const STATE: &str = "()Lio/opentelemetry/api/trace/TraceState;";
const CREATE: &str = "(Ljava/lang/String;Ljava/lang/String;Lio/opentelemetry/api/trace/TraceFlags;Lio/opentelemetry/api/trace/TraceState;)Lio/opentelemetry/api/trace/SpanContext;";
pub(super) const STORE: &str =
    "(Lio/opentelemetry/context/Context;)Lio/opentelemetry/context/Context;";
const FROM: &str = "(Lio/opentelemetry/context/Context;)Lio/opentelemetry/api/trace/Span;";
pub(super) const INJECT: &str = "(Lio/opentelemetry/context/Context;Ljava/lang/Object;Lio/opentelemetry/context/propagation/TextMapSetter;)V";
pub(super) const EXTRACT: &str = "(Lio/opentelemetry/context/Context;Ljava/lang/Object;Lio/opentelemetry/context/propagation/TextMapGetter;)Lio/opentelemetry/context/Context;";
pub(super) const PUT: &str = "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/String;)V";
pub(super) const READ: &str = "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;";
const TRACE_ZERO: &str = "00000000000000000000000000000000";
const SPAN_ZERO: &str = "0000000000000000";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Abstract,
    Constant(i32),
    ZeroId(bool),
    Validate(i32),
    Singleton(Class),
    Invalid(bool),
    Create(bool),
    Wrap,
    From(bool, bool),
    Store,
    Bind,
    Activate,
    Flags(Option<i32>),
    Hex,
    Combine(bool),
    Forward(bool),
    Fields,
    Configure(Class),
    OrDefault(Class),
    GlobalPropagators,
    EmptyFields,
    Unchanged,
    Bit(i32),
    Sampled,
    Field(u32),
    False,
    Empty,
    Builder(bool),
    Build,
    Access(i32),
    End,
    Inject,
    Extract,
}

impl Op {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (TraceId | SpanId | Flags, "getLength", "()I") => Self::Constant(match class { TraceId=>32,SpanId=>16,_=>2 }),
        (TraceId | SpanId, "getInvalid", STR) => Self::ZeroId(class==TraceId),
        (TraceId | SpanId, "isValid", "(Ljava/lang/CharSequence;)Z") => Self::Validate(if class==TraceId {32} else {16}),
        (Flags, "getDefault" | "getSampled", FLAGS) => Self::Flags(Some(i32::from(name=="getSampled"))),
        (Flags, "fromByte", "(B)Lio/opentelemetry/api/trace/TraceFlags;") => Self::Flags(None),
        (Flags, "asHex", STR) => Self::Abstract,
        (Flags, "asByte", "()B") => Self::Abstract,
        (Flags, "isSampled", "()Z") => Self::Abstract,
        (FlagsImpl, "asByte", "()B") => Self::Field(0),
        (FlagsImpl, "asHex", STR) => Self::Hex,
        (FlagsImpl, "isSampled", "()Z") => Self::Bit(1),
        (Flags | FlagsImpl, "isTraceIdRandom", "()Z") => Self::Bit(2),
        (State, "getDefault", STATE) => Self::Singleton(StateImpl),
        (State, "isEmpty", "()Z") => Self::Abstract,
        (State, "size", "()I") => Self::Abstract,
        (StateImpl, "isEmpty", "()Z") => Self::Empty,
        (StateImpl, "size", "()I") => Self::Field(1),
        (State, "get", STATE_GET) => Self::Abstract,
        (StateImpl, "get", STATE_GET) => Self::Access(state::GET),
        (State, "builder", BUILDER) => Self::Builder(false),
        (State, "toBuilder", BUILDER) => Self::Abstract,
        (StateImpl, "toBuilder", BUILDER) => Self::Builder(true),
        (StateBuilder, "put", STATE_PUT) => Self::Abstract,
        (StateBuilder, "remove", STATE_REMOVE) => Self::Abstract,
        (StateBuilder, "build", STATE) => Self::Abstract,
        (StateBuilderImpl, "put", STATE_PUT) => Self::Access(state::PUT),
        (StateBuilderImpl, "remove", STATE_REMOVE) => Self::Access(state::REMOVE),
        (StateBuilderImpl, "build", STATE) => Self::Build,
        (SpanContext, "getInvalid", SC) => Self::Invalid(false),
        (SpanContext, "create" | "createFromRemoteParent", CREATE) => Self::Create(name=="createFromRemoteParent"),
        (SpanContext, "getTraceId" | "getSpanId", STR) => Self::Abstract,
        (SpanContext, "getTraceFlags", FLAGS) => Self::Abstract,
        (SpanContext, "getTraceState", STATE) => Self::Abstract,
        (SpanContext, "isRemote", "()Z") => Self::Abstract,
        (SpanContextImpl, "getTraceId" | "getSpanId", STR) => Self::Field(if name=="getTraceId" {0} else {1}),
        (SpanContextImpl, "getTraceFlags", FLAGS) => Self::Field(2),
        (SpanContextImpl, "getTraceState", STATE) => Self::Field(3),
        (SpanContextImpl, "isRemote", "()Z") => Self::Field(4),
        (SpanContextImpl, "isValid", "()Z") => Self::Field(5),
        (SpanContext, "isValid", "()Z") => Self::Validate(0),
        (SpanContext, "isSampled", "()Z") => Self::Sampled,
        (Span, "getInvalid", SPAN) => Self::Invalid(true),
        (Span, "wrap", "(Lio/opentelemetry/api/trace/SpanContext;)Lio/opentelemetry/api/trace/Span;") => Self::Wrap,
        (Span, "current", SPAN) => Self::From(true,false),
        (Span, "fromContext" | "fromContextOrNull", FROM) => Self::From(false,name=="fromContextOrNull"),
        (Span, "getSpanContext", SC) => Self::Abstract,
        (SpanImpl, "getSpanContext", SC) => Self::Field(0),
        (Span, "isRecording", "()Z") => Self::Abstract,
        (SpanImpl, "isRecording", "()Z") => Self::False,
        (Span, "end", "()V") => Self::Abstract,
        (SpanImpl, "end", "()V") => Self::End,
        (Implicit, "storeInContext", STORE) => Self::Abstract,
        (Implicit, "makeCurrent", SCOPE) => Self::Activate,
        (Span, "storeInContext", STORE) => Self::Store,
        (Context, "with", "(Lio/opentelemetry/context/ImplicitContextKeyed;)Lio/opentelemetry/context/Context;") => Self::Bind,
        (Api, "propagating", "(Lio/opentelemetry/context/propagation/ContextPropagators;)Lio/opentelemetry/api/OpenTelemetry;") => Self::Configure(Noop),
        (Api, "getPropagators", PROPAGATORS) => Self::Abstract,
        (Noop, "getPropagators", PROPAGATORS) => Self::OrDefault(PropagatorsImpl),
        (Global, "getPropagators", PROPAGATORS) => Self::GlobalPropagators,
        (Propagators, "create", "(Lio/opentelemetry/context/propagation/TextMapPropagator;)Lio/opentelemetry/context/propagation/ContextPropagators;") => Self::Configure(PropagatorsImpl),
        (Propagators, "noop", PROPAGATORS) => Self::Singleton(PropagatorsImpl),
        (Propagators, "getTextMapPropagator", PROPAGATOR) => Self::Abstract,
        (PropagatorsImpl, "getTextMapPropagator", PROPAGATOR) => Self::OrDefault(NoopPropagator),
        (Propagator, "noop", PROPAGATOR) => Self::Singleton(NoopPropagator),
        (NoopPropagator, "inject", INJECT) => Self::End,
        (NoopPropagator, "extract", EXTRACT) => Self::Unchanged,
        (NoopPropagator, "fields", "()Ljava/util/Collection;") => Self::EmptyFields,
        (W3c, "getInstance", "()Lio/opentelemetry/api/trace/propagation/W3CTraceContextPropagator;") => Self::Singleton(W3c),
        (Setter, "set", PUT) => Self::Abstract,
        (Getter, "get", READ) => Self::Abstract,
        (Getter, "keys", "(Ljava/lang/Object;)Ljava/lang/Iterable;") => Self::Abstract,
        (Propagator, "composite", "([Lio/opentelemetry/context/propagation/TextMapPropagator;)Lio/opentelemetry/context/propagation/TextMapPropagator;" | "(Ljava/lang/Iterable;)Lio/opentelemetry/context/propagation/TextMapPropagator;") => Self::Combine(descriptor.starts_with("([")),
        (Composite, "fields", "()Ljava/util/Collection;") => Self::Field(1),
        (Composite, "inject", INJECT) => Self::Forward(false),
        (Composite, "extract", EXTRACT) => Self::Forward(true),
        (Propagator, "fields", "()Ljava/util/Collection;") => Self::Abstract,
        (W3c, "fields", "()Ljava/util/Collection;") => Self::Fields,
        (Propagator, "inject", INJECT) => Self::Abstract,
        (Propagator, "extract", EXTRACT) => Self::Abstract,
        (W3c, "inject", INJECT) => Self::Inject,
        (W3c, "extract", EXTRACT) => Self::Extract,
    }
    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Abstract => ABSTRACT,
            Self::Combine(_)
            | Self::GlobalPropagators
            | Self::Configure(_)
            | Self::Builder(false)
            | Self::Constant(_)
            | Self::ZeroId(_)
            | Self::Validate(16 | 32)
            | Self::Singleton(_)
            | Self::Invalid(_)
            | Self::Create(_)
            | Self::Flags(_)
            | Self::Wrap
            | Self::From(..) => STATIC,
            _ => 0,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let mut locals = vec![];
        match self {
            Self::Abstract => c.push(W::Unreachable),
            Self::Constant(i) => c.push(W::I32Const(i)),
            Self::ZeroId(trace) => {
                c.push(W::Call(word(if trace { TRACE_ZERO } else { SPAN_ZERO }, l)))
            }
            Self::Singleton(k) => singleton(k, l, c),
            Self::Field(i) => field(class, i, 0, c),
            Self::False => c.push(W::I32Const(0)),
            Self::Empty => {
                field(class, 1, 0, c);
                c.push(W::I32Eqz);
            }
            Self::Builder(copy) => {
                if copy {
                    c.push(W::LocalGet(0));
                } else {
                    singleton(StateImpl, l, c);
                }
                c.push(W::StructNew(l.builtin_instance(builtin(StateBuilderImpl))));
            }
            Self::Build => field(class, 0, 0, c),
            Self::Access(op) => return access(class, op, l, c),
            Self::End => {}
            Self::Invalid(span) => invalid(span, l, c),
            Self::Validate(width) => {
                if width == 0 {
                    for (name, n) in [("getTraceId", 32), ("getSpanId", 16)] {
                        c.extend([W::LocalGet(0), call(SpanContext, name, STR, l)?]);
                        parse(n, l, c)?;
                    }
                    c.push(W::I32And);
                } else {
                    c.extend([
                        W::LocalGet(0),
                        W::RefIsNull,
                        W::If(BlockType::Result(ValType::I32)),
                        W::I32Const(0),
                        W::Else,
                        W::LocalGet(0),
                        W::Call(virtual_call(Builtin::Object, "toString", STR, l)?),
                    ]);
                    parse(width, l, c)?;
                    c.push(W::End);
                }
            }
            Self::Create(remote) => {
                for i in 0..4 {
                    c.extend([W::LocalGet(i), W::RefIsNull, W::If(BlockType::Empty)]);
                    invalid(false, l, c);
                    c.extend([W::Return, W::End]);
                }
                for (i, n) in [(0, 32), (1, 16)] {
                    c.push(W::LocalGet(i));
                    parse(n, l, c)?;
                }
                locals.push(ValType::I32);
                c.extend([
                    W::I32And,
                    W::LocalTee(4),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::Call(word(TRACE_ZERO, l)),
                    W::LocalSet(0),
                    W::Call(word(SPAN_ZERO, l)),
                    W::LocalSet(1),
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::I32Const(remote as i32),
                    W::LocalGet(4),
                    W::StructNew(l.builtin_instance(builtin(SpanContextImpl))),
                ]);
            }
            Self::Configure(k) => {
                nonnull(0, l, c);
                c.extend([W::LocalGet(0), W::StructNew(l.builtin_instance(builtin(k)))]);
            }
            Self::GlobalPropagators => {
                c.extend([
                    W::Call(l.call(
                        class,
                        &MethodRef {
                            class: Global.name().into(),
                            name: "get".into(),
                            descriptor: API.into(),
                        },
                        false,
                    )?),
                    call(Api, "getPropagators", PROPAGATORS, l)?,
                ]);
            }
            Self::OrDefault(k) => {
                field(class, 0, 0, c);
                c.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
                singleton(k, l, c);
                c.push(W::Else);
                field(class, 0, 0, c);
                c.push(W::End);
            }
            Self::Unchanged => c.push(W::LocalGet(1)),
            Self::EmptyFields => c.push(W::Call(l.call(
                class,
                &MethodRef {
                    class: "java/util/Collections".into(),
                    name: "emptyList".into(),
                    descriptor: "()Ljava/util/List;".into(),
                },
                false,
            )?)),
            Self::Combine(array) => return composite::create(class, array, l, c),
            Self::Forward(extract) => return composite::forward(class, extract, l, c),
            Self::Fields => {
                let slot = l.object_constant(builtin(W3c), "fields").index;
                c.extend([
                    W::GlobalGet(slot),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Call(word("traceparent", l)),
                    W::Call(word("tracestate", l)),
                    W::ArrayNewFixed {
                        array_type_index: l.classes.load("[Ljava/lang/Object;")?,
                        array_size: 2,
                    },
                ]);
                for (owner, method, descriptor) in [
                    (
                        "java/util/Arrays",
                        "asList",
                        "([Ljava/lang/Object;)Ljava/util/List;",
                    ),
                    (
                        "java/util/Collections",
                        "unmodifiableList",
                        "(Ljava/util/List;)Ljava/util/List;",
                    ),
                ] {
                    c.push(W::Call(l.call(
                        class,
                        &MethodRef {
                            class: owner.into(),
                            name: method.into(),
                            descriptor: descriptor.into(),
                        },
                        false,
                    )?));
                }
                c.extend([W::GlobalSet(slot), W::End, W::GlobalGet(slot)]);
            }
            Self::Flags(Some(0)) => singleton(FlagsImpl, l, c),
            Self::Flags(Some(v)) => c.extend([W::I32Const(v), from_byte(class, l)?]),
            Self::Flags(None) => {
                // The Java API interns the 256 flag values. Only allocate
                // non-default instances as they are encountered.
                c.extend([W::LocalGet(0), W::I32Eqz, W::If(BlockType::Empty)]);
                singleton(FlagsImpl, l, c);
                c.extend([W::Return, W::End]);
                let slot = l.object_constant(builtin(Flags), "values").index;
                let array = l.classes.load("[Ljava/lang/Object;")?;
                c.extend([
                    W::GlobalGet(slot),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::I32Const(256),
                    W::ArrayNewDefault(array),
                    W::GlobalSet(slot),
                    W::End,
                    W::LocalGet(0),
                    W::I32Const(255),
                    W::I32And,
                    W::LocalSet(0),
                    W::GlobalGet(slot),
                    cast(array),
                    W::LocalGet(0),
                    W::ArrayGet(array),
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::GlobalGet(slot),
                    cast(array),
                    W::LocalGet(0),
                    W::LocalGet(0),
                    W::I32Extend8S,
                    W::StructNew(l.builtin_instance(builtin(FlagsImpl))),
                    W::LocalTee(1),
                    W::ArraySet(array),
                    W::End,
                    W::LocalGet(1),
                ]);
                locals.push(PAYLOAD);
            }
            Self::Bit(bit) => c.extend([
                W::LocalGet(0),
                call(Flags, "asByte", "()B", l)?,
                W::I32Const(bit),
                W::I32And,
                W::I32Eqz,
                W::I32Eqz,
            ]),
            Self::Sampled => c.extend([
                W::LocalGet(0),
                call(SpanContext, "getTraceFlags", FLAGS, l)?,
                call(Flags, "isSampled", "()Z", l)?,
            ]),
            Self::Hex => {
                locals.push(ValType::I32);
                for shift in [4, 0] {
                    c.push(W::Call(word("0123456789abcdef", l)));
                    field(class, 0, 0, c);
                    c.extend([
                        W::I32Const(shift),
                        W::I32ShrU,
                        W::I32Const(15),
                        W::I32And,
                        W::LocalTee(1),
                        W::LocalGet(1),
                        W::I32Const(1),
                        W::I32Add,
                        substring(l)?,
                    ]);
                }
                c.push(W::Call(l.concatenate_strings(2)));
            }
            Self::Wrap => {
                c.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
                invalid(true, l, c);
                c.extend([
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::StructNew(l.builtin_instance(builtin(SpanImpl))),
                ]);
            }
            Self::From(current, nullable) => {
                if current {
                    c.push(current_context(class, l)?);
                } else {
                    c.extend([W::LocalGet(0), W::RefIsNull, W::If(BlockType::Empty)]);
                    if nullable {
                        c.push(W::RefNull(NULL_REF));
                    } else {
                        invalid(true, l, c);
                    }
                    c.extend([W::Return, W::End, W::LocalGet(0)]);
                }
                singleton(KeyImpl, l, c);
                c.push(call(Context, "get", GET, l)?);
                if !nullable {
                    locals.push(PAYLOAD);
                    let tmp = u32::from(!current);
                    c.extend([
                        W::LocalTee(tmp),
                        W::RefIsNull,
                        W::If(BlockType::Result(PAYLOAD)),
                    ]);
                    invalid(true, l, c);
                    c.extend([W::Else, W::LocalGet(tmp), W::End]);
                }
            }
            Self::Store => {
                c.push(W::LocalGet(1));
                singleton(KeyImpl, l, c);
                c.extend([W::LocalGet(0), call(Context, "with", WITH, l)?]);
            }
            Self::Bind => c.extend([
                W::LocalGet(1),
                W::LocalGet(0),
                call(Implicit, "storeInContext", STORE, l)?,
            ]),
            Self::Activate => c.extend([
                W::LocalGet(0),
                current_context(class, l)?,
                call(Implicit, "storeInContext", STORE, l)?,
                call(Context, "makeCurrent", SCOPE, l)?,
            ]),
            Self::Inject => return inject(l, c),
            Self::Extract => return extract(class, l, c),
        }
        Ok(locals)
    }
}

pub(super) fn call<R: Read + Seek>(
    k: Class,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<W<'static>> {
    Ok(W::Call(virtual_call(builtin(k), name, desc, l)?))
}
pub(super) fn current_context<R: Read + Seek>(class: u32, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(W::Call(l.call(
        class,
        &MethodRef {
            class: Context.name().into(),
            name: "current".into(),
            descriptor: CTX.into(),
        },
        true,
    )?))
}
fn substring<R: Read + Seek>(l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(W::Call(virtual_call(
        Builtin::String,
        "substring",
        "(II)Ljava/lang/String;",
        l,
    )?))
}
fn parse<R: Read + Seek>(width: i32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend(standard::backing(l.runtime_string(), l.classes.load("[C")?));
    c.extend([W::I32Const(width), W::Call(l.import(Import::TraceHeader))]);
    Ok(())
}
fn invalid<R: Read + Seek>(span: bool, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    let key = if span { Span } else { SpanContext };
    let slot = l.object_constant(builtin(key), "INVALID").index;
    c.extend([W::GlobalGet(slot), W::RefIsNull, W::If(BlockType::Empty)]);
    if span {
        invalid(false, l, c);
        c.push(W::StructNew(l.builtin_instance(builtin(SpanImpl))));
    } else {
        c.extend([W::Call(word(TRACE_ZERO, l)), W::Call(word(SPAN_ZERO, l))]);
        singleton(FlagsImpl, l, c);
        singleton(StateImpl, l, c);
        c.extend([
            W::I32Const(0),
            W::I32Const(0),
            W::StructNew(l.builtin_instance(builtin(SpanContextImpl))),
        ]);
    }
    c.extend([W::GlobalSet(slot), W::End, W::GlobalGet(slot)]);
}
// The context is selected at emit time. Read through the public interfaces
// so application-provided Span and SpanContext implementations also work.
pub(super) fn log_context<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, 11, 0, c);
    c.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        current_context(class, l)?,
        W::Else,
        W::LocalGet(1),
        W::End,
    ]);
    singleton(KeyImpl, l, c);
    c.extend([
        call(Context, "get", GET, l)?,
        W::LocalTee(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        call(Span, "getSpanContext", SC, l)?,
        W::LocalTee(1),
        call(SpanContext, "isValid", "()Z", l)?,
        W::If(BlockType::Empty),
    ]);
    for (i, getter) in ["getTraceId", "getSpanId", "getTraceFlags"]
        .into_iter()
        .enumerate()
    {
        c.extend([W::LocalGet(0), cast(class), W::LocalGet(1)]);
        if i == 2 {
            c.extend([
                call(SpanContext, getter, FLAGS, l)?,
                call(Flags, "asHex", STR, l)?,
            ]);
        } else {
            c.push(call(SpanContext, getter, STR, l)?);
        }
    }
    // Keep each receiver/value pair on the operand stack until all
    // application getters succeed. A thrown exception leaves no partial IDs.
    for field_index in (12..15).rev() {
        c.push(W::StructSet {
            struct_type_index: class,
            field_index,
        });
    }
    c.extend([W::End, W::End]);
    Ok(())
}

fn inject<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<Vec<ValType>> {
    for i in [1, 3] {
        c.extend([
            W::LocalGet(i),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::Return,
            W::End,
        ]);
    }
    c.push(W::LocalGet(1));
    singleton(KeyImpl, l, c);
    c.extend([
        call(Context, "get", GET, l)?,
        W::LocalTee(4),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
        W::LocalGet(4),
        call(Span, "getSpanContext", SC, l)?,
        W::LocalTee(4),
        call(SpanContext, "isValid", "()Z", l)?,
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::LocalGet(2),
        W::Call(word("traceparent", l)),
        W::Call(word("00-", l)),
        W::LocalGet(4),
        call(SpanContext, "getTraceId", STR, l)?,
        W::Call(word("-", l)),
        W::LocalGet(4),
        call(SpanContext, "getSpanId", STR, l)?,
        W::Call(word("-", l)),
        W::LocalGet(4),
        call(SpanContext, "getTraceFlags", FLAGS, l)?,
        call(Flags, "asHex", STR, l)?,
        W::Call(l.concatenate_strings(6)),
        call(Setter, "set", PUT, l)?,
        W::LocalGet(4),
        call(SpanContext, "getTraceState", STATE, l)?,
        W::LocalTee(4),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(
            l.classes.load_builtin(builtin(StateImpl)),
        )),
        W::If(BlockType::Empty),
    ]);
    field(l.classes.load_builtin(builtin(StateImpl)), 0, 4, c);
    c.extend([
        W::LocalTee(4),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(3),
        W::LocalGet(2),
        W::Call(word("tracestate", l)),
        W::LocalGet(4),
        cast(l.classes.load("[C")?),
        W::StructNew(l.runtime_string()),
        call(Setter, "set", PUT, l)?,
        W::End,
        W::End,
        W::End,
    ]);
    Ok(vec![PAYLOAD])
}
fn extract<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    c.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    singleton(ContextImpl, l, c);
    c.extend([
        W::Return,
        W::End,
        W::LocalGet(3),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Return,
        W::End,
        W::LocalGet(3),
        W::LocalGet(2),
        W::Call(word("traceparent", l)),
        call(Getter, "get", READ, l)?,
        W::LocalTee(4),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Return,
        W::End,
        W::LocalGet(4),
    ]);
    parse(0, l, c)?;
    c.extend([
        W::LocalTee(5),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Return,
        W::End,
        W::LocalGet(1),
    ]);
    singleton(KeyImpl, l, c);
    for (start, end) in [(3, 35), (36, 52)] {
        c.extend([
            W::LocalGet(4),
            W::I32Const(start),
            W::I32Const(end),
            substring(l)?,
        ]);
    }
    c.extend([W::LocalGet(5), W::I32Extend8S, from_byte(class, l)?]);
    c.extend([
        W::LocalGet(3),
        W::LocalGet(2),
        W::Call(word("tracestate", l)),
        call(Getter, "get", READ, l)?,
        W::LocalTee(4),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    singleton(StateImpl, l, c);
    c.push(W::Else);
    c.extend(standard::text(4, l.runtime_string(), l.classes.load("[C")?));
    c.extend([
        W::RefNull(ARRAY_HEAP),
        W::RefNull(ARRAY_HEAP),
        W::I32Const(state::PARSE),
        W::Call(l.import(Import::TraceState)),
        W::StructNew(l.builtin_instance(builtin(StateImpl))),
        W::End,
        W::I32Const(1),
        W::I32Const(1),
        W::StructNew(l.builtin_instance(builtin(SpanContextImpl))),
        W::StructNew(l.builtin_instance(builtin(SpanImpl))),
        call(Context, "with", WITH, l)?,
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}

// State snapshots share their encoded character array. Only a builder's
// pointer to the latest snapshot changes on mutation.
fn access<R: Read + Seek>(
    class: u32,
    op: i32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let get = op == state::GET;
    let chars = l.classes.load("[C")?;
    let string = l.runtime_string();
    c.extend([W::LocalGet(1), W::RefIsNull]);
    if op == state::PUT {
        c.extend([W::LocalGet(2), W::RefIsNull, W::I32Or]);
    }
    c.extend([
        W::If(BlockType::Empty),
        if get {
            W::RefNull(NULL_REF)
        } else {
            W::LocalGet(0)
        },
        W::Return,
        W::End,
    ]);
    if get {
        field(class, 0, 0, c);
    } else {
        c.extend([W::LocalGet(0), cast(class)]);
        field(class, 0, 0, c);
        c.extend([
            cast(l.classes.load_builtin(builtin(StateImpl))),
            W::StructGet {
                struct_type_index: l.classes.load_builtin(builtin(StateImpl)),
                field_index: 0,
            },
        ]);
    }
    c.push(W::RefCastNullable(ARRAY_HEAP));
    c.extend(standard::text(1, string, chars));
    if op == state::PUT {
        c.extend(standard::text(2, string, chars));
    } else {
        c.push(W::RefNull(ARRAY_HEAP));
    }
    c.extend([W::I32Const(op), W::Call(l.import(Import::TraceState))]);
    if get {
        c.extend([
            W::Drop,
            W::LocalTee(2),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::RefNull(NULL_REF),
            W::Else,
            W::LocalGet(2),
            cast(chars),
            W::StructNew(string),
            W::End,
        ]);
        Ok(vec![PAYLOAD])
    } else {
        c.extend([
            W::StructNew(l.builtin_instance(builtin(StateImpl))),
            W::StructSet {
                struct_type_index: class,
                field_index: 0,
            },
            W::LocalGet(0),
        ]);
        Ok(vec![])
    }
}

fn from_byte<R: Read + Seek>(class: u32, l: &mut Linker<R>) -> Result<W<'static>> {
    Ok(W::Call(l.call(
        class,
        &MethodRef {
            class: Flags.name().into(),
            name: "fromByte".into(),
            descriptor: "(B)Lio/opentelemetry/api/trace/TraceFlags;".into(),
        },
        true,
    )?))
}
