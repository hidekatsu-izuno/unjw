//! OpenTelemetry Context uses persistent bindings and the guest Java thread.
//! Installing an API instance does not start a collector or an exporter.
use super::{
    Builtin, Class as Management, LanguageClass, Linker, NULL_REF, PAYLOAD, collections, field,
    virtual_call,
};
use crate::{
    java::classfile::{ABSTRACT, FINAL, INTERFACE, PUBLIC, STATIC},
    wasm::bytecode::{documents::nonnull, exceptions, sam, threads},
};
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::wasm::bytecode) enum Class {
    Signal(signals::Kind),
    Disabled(signals::Kind),
    LogAttribute,
    LogVisitor,
    Value,
    ValueType,
    Empty,
    KeyValue,
    Pair,
    Datum(values::Kind),
    Severity,
    Attributes,
    AttributesBuilder,
    AttributeKey,
    AttributeType,
    AttrsImpl,
    AttrsBuilderImpl,
    AttrKeyImpl,
    KeyOrder,

    Bag,
    BagBuilder,
    BagEntry,
    BagMeta,
    BagImpl,
    BagBuilderImpl,
    BagEntryImpl,
    BagMetaImpl,
    Composite,
    W3cBag,
    BagWriter,
    Span,
    SpanContext,
    Flags,
    State,
    Implicit,
    Setter,
    Getter,
    Propagators,
    PropagatorsImpl,
    NoopPropagator,
    Propagator,
    W3c,
    TraceId,
    SpanId,
    SpanImpl,
    SpanContextImpl,
    FlagsImpl,
    TracerProvider,
    Tracer,
    TracerBuilder,
    SpanBuilder,
    TracerProviderImpl,
    TracerImpl,
    TracerBuilderImpl,
    SpanBuilderImpl,
    StateBuilder,
    StateBuilderImpl,
    StateImpl,
    Context,
    ContextImpl,
    Key,
    KeyImpl,
    Scope,
    ScopeImpl,
    FixedService,
    CurrentService,
    FixedScheduled,
    CurrentScheduled,
    WrappedExecutor,
    WrappedRunnable,
    WrappedCallable,
    WrappedSupplier,
    WrappedFunction,
    WrappedBiFunction,
    WrappedConsumer,
    WrappedBiConsumer,
    Global,
    Api,
    Noop,
}
pub(in crate::wasm::bytecode) mod attributes;
mod baggage;
mod composite;
mod executor;
pub(in crate::wasm::bytecode) mod signals;
mod trace;
mod tracer;
pub(in crate::wasm::bytecode) mod values;
use Class::*;
const fn builtin(k: Class) -> Builtin {
    Builtin::Language(LanguageClass::Management(Management::Telemetry(k)))
}
const LOCAL: Builtin = Builtin::ThreadLocal(threads::local::Class::ThreadLocal);
const API: &str = "()Lio/opentelemetry/api/OpenTelemetry;";
const CTX: &str = "()Lio/opentelemetry/context/Context;";
const SCOPE: &str = "()Lio/opentelemetry/context/Scope;";
const GET: &str = "(Lio/opentelemetry/context/ContextKey;)Ljava/lang/Object;";
const WITH: &str =
    "(Lio/opentelemetry/context/ContextKey;Ljava/lang/Object;)Lio/opentelemetry/context/Context;";
impl Class {
    pub(super) fn name(self) -> &'static str {
        match self {
            Signal(k) => k.name(),
            Disabled(k) => k.implementation(),
            LogAttribute => "unjw/internal/LogAttribute",
            LogVisitor => "unjw/internal/LogVisitor",
            Value => "io/opentelemetry/api/common/Value",
            ValueType => "io/opentelemetry/api/common/ValueType",
            Empty => "io/opentelemetry/api/common/Empty",
            KeyValue => "io/opentelemetry/api/common/KeyValue",
            Pair => "io/opentelemetry/api/common/KeyValueImpl",
            Datum(k) => k.name(),
            Attributes => "io/opentelemetry/api/common/Attributes",
            AttributesBuilder => "io/opentelemetry/api/common/AttributesBuilder",
            AttributeKey => "io/opentelemetry/api/common/AttributeKey",
            AttributeType => "io/opentelemetry/api/common/AttributeType",
            AttrsImpl => "unjw/internal/TelemetryAttrsImpl",
            AttrsBuilderImpl => "unjw/internal/TelemetryAttrsBuilderImpl",
            AttrKeyImpl => "unjw/internal/TelemetryAttrKeyImpl",
            KeyOrder => "unjw/internal/TelemetryKeyOrder",
            Severity => "io/opentelemetry/api/logs/Severity",
            Bag => "io/opentelemetry/api/baggage/Baggage",
            BagBuilder => "io/opentelemetry/api/baggage/BaggageBuilder",
            BagEntry => "io/opentelemetry/api/baggage/BaggageEntry",
            BagMeta => "io/opentelemetry/api/baggage/BaggageEntryMetadata",
            BagImpl => "unjw/internal/TelemetryBagImpl",
            BagBuilderImpl => "unjw/internal/TelemetryBagBuilderImpl",
            BagEntryImpl => "unjw/internal/TelemetryBagEntryImpl",
            BagMetaImpl => "unjw/internal/TelemetryBagMetaImpl",
            BagWriter => "unjw/internal/TelemetryBagWriter",
            Composite => "unjw/internal/TelemetryCompositePropagator",
            W3cBag => "io/opentelemetry/api/baggage/propagation/W3CBaggagePropagator",
            Span => "io/opentelemetry/api/trace/Span",
            SpanContext => "io/opentelemetry/api/trace/SpanContext",
            Flags => "io/opentelemetry/api/trace/TraceFlags",
            State => "io/opentelemetry/api/trace/TraceState",
            Implicit => "io/opentelemetry/context/ImplicitContextKeyed",
            Setter => "io/opentelemetry/context/propagation/TextMapSetter",
            Getter => "io/opentelemetry/context/propagation/TextMapGetter",
            Propagators => "io/opentelemetry/context/propagation/ContextPropagators",
            PropagatorsImpl => "unjw/internal/TelemetryPropagators",
            NoopPropagator => "unjw/internal/NoopTextMapPropagator",
            Propagator => "io/opentelemetry/context/propagation/TextMapPropagator",
            W3c => "io/opentelemetry/api/trace/propagation/W3CTraceContextPropagator",
            TraceId => "io/opentelemetry/api/trace/TraceId",
            SpanId => "io/opentelemetry/api/trace/SpanId",
            SpanImpl => "unjw/internal/TelemetrySpanImpl",
            SpanContextImpl => "unjw/internal/TelemetrySpanContextImpl",
            FlagsImpl => "unjw/internal/TelemetryFlagsImpl",
            TracerProvider => "io/opentelemetry/api/trace/TracerProvider",
            Tracer => "io/opentelemetry/api/trace/Tracer",
            TracerBuilder => "io/opentelemetry/api/trace/TracerBuilder",
            SpanBuilder => "io/opentelemetry/api/trace/SpanBuilder",
            TracerProviderImpl => "unjw/internal/TelemetryTracerProvider",
            TracerImpl => "unjw/internal/TelemetryTracer",
            TracerBuilderImpl => "unjw/internal/TelemetryTracerBuilder",
            SpanBuilderImpl => "unjw/internal/TelemetrySpanBuilder",
            StateBuilder => "io/opentelemetry/api/trace/TraceStateBuilder",
            StateBuilderImpl => "unjw/internal/TelemetryStateBuilder",
            StateImpl => "unjw/internal/TelemetryStateImpl",
            Context => "io/opentelemetry/context/Context",
            ContextImpl => "unjw/internal/TelemetryContext",
            Key => "io/opentelemetry/context/ContextKey",
            KeyImpl => "unjw/internal/TelemetryKey",
            Scope => "io/opentelemetry/context/Scope",
            ScopeImpl => "unjw/internal/TelemetryScope",
            FixedService => "io/opentelemetry/context/ContextExecutorService",
            CurrentService => "io/opentelemetry/context/CurrentContextExecutorService",
            FixedScheduled => "io/opentelemetry/context/ContextScheduledExecutorService",
            CurrentScheduled => "io/opentelemetry/context/CurrentContextScheduledExecutorService",
            WrappedExecutor => "unjw/internal/TelemetryExecutor",
            WrappedRunnable => "unjw/internal/TelemetryRunnable",
            WrappedCallable => "unjw/internal/TelemetryCallable",
            WrappedSupplier => "unjw/internal/TelemetrySupplier",
            WrappedFunction => "unjw/internal/TelemetryFunction",
            WrappedBiFunction => "unjw/internal/TelemetryBiFunction",
            WrappedConsumer => "unjw/internal/TelemetryConsumer",
            WrappedBiConsumer => "unjw/internal/TelemetryBiConsumer",
            Api => "io/opentelemetry/api/OpenTelemetry",
            Global => "io/opentelemetry/api/GlobalOpenTelemetry",
            Noop => "unjw/internal/NoopOpenTelemetry",
        }
    }
    pub(super) fn flags(self) -> u16 {
        match self {
            Value | KeyValue | Attributes | AttributesBuilder | AttributeKey | Signal(_) => {
                PUBLIC | INTERFACE | ABSTRACT
            }
            ValueType | Severity | AttributeType => PUBLIC | FINAL | crate::java::classfile::ENUM,
            Bag | BagBuilder | BagEntry | BagMeta | Span | SpanContext | Flags | State
            | Implicit | Setter | Getter | Propagators | Propagator | TracerProvider | Tracer
            | TracerBuilder | SpanBuilder | StateBuilder | Context | Key | Scope | Api => {
                PUBLIC | INTERFACE | ABSTRACT
            }
            FixedService | CurrentService => 0,
            Empty | TraceId | SpanId | W3c | W3cBag | Global => PUBLIC | FINAL,
            _ => FINAL,
        }
    }
    pub(super) fn parent(self) -> Builtin {
        if self == FixedScheduled {
            return builtin(FixedService);
        }
        if self == CurrentScheduled {
            return builtin(CurrentService);
        }
        if matches!(self, ValueType | Severity | AttributeType) {
            Builtin::Enum
        } else {
            Builtin::Object
        }
    }
    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            Datum(_) => const { &[builtin(Value)] },
            Pair => const { &[builtin(KeyValue)] },
            AttrsImpl => const { &[builtin(Attributes)] },
            AttrsBuilderImpl => {
                const { &[builtin(AttributesBuilder), Builtin::Sam(sam::BI_CONSUMER)] }
            }
            AttrKeyImpl => const { &[builtin(AttributeKey)] },
            KeyOrder => &[Builtin::Sam(sam::COMPARATOR)],
            Disabled(k) => k.contract(),
            Signal(k) => k.parents(),
            BagImpl => const { &[builtin(Bag)] },
            BagBuilderImpl => const { &[builtin(BagBuilder)] },
            BagEntryImpl => const { &[builtin(BagEntry)] },
            BagMetaImpl => const { &[builtin(BagMeta)] },
            BagWriter | LogVisitor => &[Builtin::Sam(sam::BI_CONSUMER)],
            SpanImpl => const { &[builtin(Span)] },
            SpanContextImpl => const { &[builtin(SpanContext)] },
            FlagsImpl => const { &[builtin(Flags)] },
            TracerProviderImpl => const { &[builtin(TracerProvider)] },
            TracerImpl => const { &[builtin(Tracer)] },
            TracerBuilderImpl => const { &[builtin(TracerBuilder)] },
            SpanBuilderImpl => const { &[builtin(SpanBuilder)] },
            StateBuilderImpl => const { &[builtin(StateBuilder)] },
            StateImpl => const { &[builtin(State)] },
            Bag | Span => const { &[builtin(Implicit)] },
            PropagatorsImpl => const { &[builtin(Propagators)] },
            Composite | NoopPropagator | W3cBag | W3c => const { &[builtin(Propagator)] },
            ContextImpl => const { &[builtin(Context)] },
            KeyImpl => const { &[builtin(Key)] },
            ScopeImpl => const { &[builtin(Scope)] },
            Scope => &[Builtin::AutoCloseable],
            FixedService | CurrentService => &[executor::SERVICE],
            FixedScheduled | CurrentScheduled => &[executor::SCHEDULED],
            WrappedExecutor => &[Builtin::Sam(sam::EXECUTOR)],
            WrappedRunnable => &[Builtin::Sam(sam::RUNNABLE)],
            WrappedCallable => &[Builtin::Sam(sam::CALLABLE)],
            WrappedSupplier => &[Builtin::Sam(sam::SUPPLIER)],
            WrappedFunction => &[Builtin::Sam(sam::FUNCTION)],
            WrappedBiFunction => &[Builtin::Sam(sam::BI_FUNCTION)],
            WrappedConsumer => &[Builtin::Sam(sam::CONSUMER)],
            WrappedBiConsumer => &[Builtin::Sam(sam::BI_CONSUMER)],
            Noop => const { &[builtin(Api)] },
            _ => &[],
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            Disabled(signals::Kind::LoggerProvider) => &[ValType::I32],
            Disabled(signals::Kind::LoggerBuilder | signals::Kind::Logger) => &[PAYLOAD; 3],
            Disabled(signals::Kind::LogRecordBuilder) => &[PAYLOAD; 11],
            LogAttribute => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32],
            LogVisitor => &[PAYLOAD],
            ContextImpl => &[PAYLOAD; 3],
            BagWriter => &[PAYLOAD, ValType::I32],
            Pair | AttrKeyImpl | Composite | BagEntryImpl | ScopeImpl | WrappedExecutor
            | FixedService | CurrentService | WrappedRunnable | WrappedCallable
            | WrappedSupplier | WrappedFunction | WrappedBiFunction | WrappedConsumer
            | WrappedBiConsumer => &[PAYLOAD; 2],
            Datum(_) | AttrsImpl | AttrsBuilderImpl | BagMetaImpl | BagImpl | BagBuilderImpl
            | KeyImpl | SpanImpl => &[PAYLOAD],
            SpanContextImpl => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
            ],
            FlagsImpl => &[ValType::I32],
            StateImpl => &[PAYLOAD, ValType::I32],
            Noop | PropagatorsImpl | SpanBuilderImpl | StateBuilderImpl => &[PAYLOAD],
            _ => &[],
        }
    }
}
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Signal(signals::Op),
    Structured(values::Op),
    Attribute(attributes::Op),
    Baggage(baggage::Op),
    Trace(trace::Op),
    Tracer(tracer::Op),
    Named,
    Name,
    Root,
    Current,
    Get,
    With,
    MakeCurrent,
    Close,
    TaskWrapping(Class),
    Forward(Class, &'static str, &'static str, u32),
    Wrap(Class, &'static str),
    Run(sam::Sam, u32, bool),
    Abstract,
    NoScope,
    Noop,
    GlobalGet(bool),
    IsSet,
    Set,
    Reset,
}

impl Method {
    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(
                executor::methods(class)
                    .iter()
                    .map(|&(name, desc, _)| (name, desc)),
            )
            .chain(signals::signatures(class))
            .chain(values::Op::operation_signatures(class))
            .chain(attributes::Op::operation_signatures(class))
            .chain(baggage::Op::operation_signatures(class))
            .chain(trace::Op::operation_signatures(class))
            .chain(tracer::Op::operation_signatures(class))
    }
    pub(super) fn lookup(class: Class, name: &str, desc: &str) -> Option<Self> {
        Self::operation(class, name, desc)
            .or_else(|| {
                executor::methods(class).iter().find_map(|&(n, d, count)| {
                    (n == name && d == desc).then_some(Self::Forward(class, n, d, count))
                })
            })
            .or_else(|| trace::Op::operation(class, name, desc).map(Self::Trace))
            .or_else(|| values::Op::operation(class, name, desc).map(Self::Structured))
            .or_else(|| attributes::Op::operation(class, name, desc).map(Self::Attribute))
            .or_else(|| signals::lookup(class, name, desc).map(Self::Signal))
            .or_else(|| baggage::Op::operation(class, name, desc).map(Self::Baggage))
            .or_else(|| tracer::Op::operation(class, name, desc).map(Self::Tracer))
    }
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Key, "named", "(Ljava/lang/String;)Lio/opentelemetry/context/ContextKey;") => Self::Named,
        (KeyImpl, "toString", "()Ljava/lang/String;") => Self::Name,
        (Context, "root", CTX) => Self::Root,
        (Context, "current", CTX) => Self::Current,
        (Context, "get", GET) => Self::Abstract,
        (Context, "with", WITH) => Self::Abstract,
        (ContextImpl, "get", GET) => Self::Get,
        (ContextImpl, "with", WITH) => Self::With,
        (Context, "makeCurrent", SCOPE) => Self::MakeCurrent,
        (Context, "wrap", "(Ljava/util/concurrent/Executor;)Ljava/util/concurrent/Executor;") => Self::Wrap(WrappedExecutor, "executor"),
        (Context, "taskWrapping", "(Ljava/util/concurrent/Executor;)Ljava/util/concurrent/Executor;") => Self::TaskWrapping(WrappedExecutor),
        (Context, "wrap", "(Ljava/util/concurrent/ExecutorService;)Ljava/util/concurrent/ExecutorService;") => Self::Wrap(FixedService, "executor"),
        (Context, "taskWrapping", "(Ljava/util/concurrent/ExecutorService;)Ljava/util/concurrent/ExecutorService;") => Self::TaskWrapping(CurrentService),
        (Context, "wrap", "(Ljava/util/concurrent/ScheduledExecutorService;)Ljava/util/concurrent/ScheduledExecutorService;") => Self::Wrap(FixedScheduled, "executor"),
        (Context, "taskWrapping", "(Ljava/util/concurrent/ScheduledExecutorService;)Ljava/util/concurrent/ScheduledExecutorService;") => Self::TaskWrapping(CurrentScheduled),
        (Context, "wrap", "(Ljava/lang/Runnable;)Ljava/lang/Runnable;") => Self::Wrap(WrappedRunnable, "runnable"),
        (WrappedRunnable, "run", "()V") => Self::Run(sam::RUNNABLE, 0, false),
        (Context, "wrap", "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Callable;") => Self::Wrap(WrappedCallable, "callable"),
        (WrappedCallable, "call", "()Ljava/lang/Object;") => Self::Run(sam::CALLABLE, 0, true),
        (Context, "wrapSupplier", "(Ljava/util/function/Supplier;)Ljava/util/function/Supplier;") => Self::Wrap(WrappedSupplier, "supplier"),
        (WrappedSupplier, "get", "()Ljava/lang/Object;") => Self::Run(sam::SUPPLIER, 0, true),
        (Context, "wrapFunction", "(Ljava/util/function/Function;)Ljava/util/function/Function;") => Self::Wrap(WrappedFunction, "function"),
        (WrappedFunction, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;") => Self::Run(sam::FUNCTION, 1, true),
        (Context, "wrapFunction", "(Ljava/util/function/BiFunction;)Ljava/util/function/BiFunction;") => Self::Wrap(WrappedBiFunction, "function"),
        (WrappedBiFunction, "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => Self::Run(sam::BI_FUNCTION, 2, true),
        (Context, "wrapConsumer", "(Ljava/util/function/Consumer;)Ljava/util/function/Consumer;") => Self::Wrap(WrappedConsumer, "consumer"),
        (WrappedConsumer, "accept", "(Ljava/lang/Object;)V") => Self::Run(sam::CONSUMER, 1, false),
        (Context, "wrapConsumer", "(Ljava/util/function/BiConsumer;)Ljava/util/function/BiConsumer;") => Self::Wrap(WrappedBiConsumer, "consumer"),
        (WrappedBiConsumer, "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V") => Self::Run(sam::BI_CONSUMER, 2, false),
        (Scope, "noop", SCOPE) => Self::NoScope,
        (Scope, "close", "()V") => Self::Abstract,
        (ScopeImpl, "close", "()V") => Self::Close,
        (Api, "noop", API) => Self::Noop,
        (Global, "get" | "getOrNoop", API) => Self::GlobalGet(name == "get"),
        (Global, "set", "(Lio/opentelemetry/api/OpenTelemetry;)V") => Self::Set,
        (Global, "resetForTest", "()V") => Self::Reset,
        (Global, "isSet", "()Z") => Self::IsSet,
    }
    pub(super) fn flags(self) -> u16 {
        PUBLIC
            | match self {
                Self::Baggage(op) => op.flags(),
                Self::Signal(op) => op.flags(),
                Self::Structured(op) => op.flags(),
                Self::Attribute(op) => op.flags(),
                Self::Trace(op) => op.flags(),
                Self::Tracer(op) => op.flags(),
                Self::Abstract => ABSTRACT,
                Self::Name
                | Self::Get
                | Self::With
                | Self::MakeCurrent
                | Self::Close
                | Self::Forward(..)
                | Self::Wrap(..)
                | Self::Run(..) => 0,
                _ => STATIC,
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
            Self::Baggage(op) => return op.emit(class, l, c),
            Self::Signal(op) => return op.emit(class, l, c),
            Self::Structured(op) => return op.emit(class, l, c),
            Self::Attribute(op) => return op.emit(class, l, c),
            Self::Trace(op) => return op.emit(class, l, c),
            Self::Tracer(op) => return op.emit(class, l, c),
            Self::Abstract => c.push(W::Unreachable),
            Self::Named => {
                nonnull(0, l, c);
                c.extend([
                    W::LocalGet(0),
                    W::StructNew(l.builtin_instance(builtin(KeyImpl))),
                ]);
            }
            Self::Name => field(class, 0, 0, c),
            Self::Root => singleton(ContextImpl, l, c),
            Self::Current => {
                let key = storage(class, 0, l, c)?;
                locals.push(PAYLOAD);
                c.extend([
                    W::GlobalGet(key),
                    W::Call(virtual_call(LOCAL, "get", "()Ljava/lang/Object;", l)?),
                    W::LocalTee(0),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                ]);
                singleton(ContextImpl, l, c);
                c.push(W::Else);
                field(l.classes.load_builtin(builtin(ScopeImpl)), 0, 0, c);
                c.push(W::End);
            }
            Self::Get => {
                nonnull(1, l, c);
                c.push(W::Loop(BlockType::Empty));
                field(class, 1, 0, c);
                c.extend([W::LocalGet(1), W::RefEq, W::If(BlockType::Empty)]);
                field(class, 2, 0, c);
                c.extend([W::Return, W::End]);
                field(class, 0, 0, c);
                c.extend([
                    W::LocalTee(0),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::BrIf(0),
                    W::End,
                    W::RefNull(NULL_REF),
                ]);
            }
            Self::With => {
                nonnull(1, l, c);
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::StructNew(l.builtin_instance(builtin(ContextImpl))),
                ]);
            }
            Self::MakeCurrent => {
                let key = storage(class, 1, l, c)?;
                locals.push(PAYLOAD);
                c.extend([
                    W::GlobalGet(key),
                    W::LocalGet(0),
                    W::GlobalGet(key),
                    W::Call(virtual_call(LOCAL, "get", "()Ljava/lang/Object;", l)?),
                    W::StructNew(l.builtin_instance(builtin(ScopeImpl))),
                    W::LocalTee(1),
                    W::Call(virtual_call(LOCAL, "set", "(Ljava/lang/Object;)V", l)?),
                    W::LocalGet(1),
                ]);
            }
            Self::NoScope => singleton(ScopeImpl, l, c),
            Self::Close => {
                let key = storage(class, 1, l, c)?;
                locals.push(PAYLOAD);
                c.extend([
                    W::GlobalGet(key),
                    W::Call(virtual_call(LOCAL, "get", "()Ljava/lang/Object;", l)?),
                    W::LocalGet(0),
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::GlobalGet(key),
                ]);
                field(class, 1, 0, c);
                c.extend([
                    W::Call(virtual_call(LOCAL, "set", "(Ljava/lang/Object;)V", l)?),
                    W::End,
                ]);
            }
            Self::Forward(kind, name, desc, count) => {
                return executor::forward(class, kind, name, desc, count, l, c);
            }
            Self::TaskWrapping(wrapper) => {
                let arg = if wrapper == WrappedExecutor {
                    "executor"
                } else {
                    "executorService"
                };
                values::require(0, arg, l, c);
                executor::reuse(wrapper, 0, l, c);
                c.extend([
                    W::RefNull(NULL_REF),
                    W::LocalGet(0),
                    W::StructNew(l.builtin_instance(builtin(wrapper))),
                ]);
            }
            Self::Wrap(wrapper, argument) => {
                values::require(1, argument, l, c);
                executor::reuse(wrapper, 1, l, c);
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::StructNew(l.builtin_instance(builtin(wrapper))),
                ]);
            }
            Self::Run(task, arity, returns_value) => {
                let scope = arity + 1;
                let result = scope + 1;
                locals.push(PAYLOAD);
                field(class, 0, 0, c);
                let close = virtual_call(builtin(Scope), "close", "()V", l)?;
                c.extend([
                    W::Call(virtual_call(builtin(Context), "makeCurrent", SCOPE, l)?),
                    W::LocalSet(scope),
                    W::Block(BlockType::Empty),
                ]);
                exceptions::open_catch(c);
                field(class, 1, 0, c);
                c.extend((1..=arity).map(W::LocalGet));
                c.push(W::Call(virtual_call(
                    Builtin::Sam(task),
                    task.method,
                    task.descriptor,
                    l,
                )?));
                if returns_value {
                    locals.push(PAYLOAD);
                    c.push(W::LocalSet(result));
                }
                c.push(W::Br(2));
                exceptions::close_catch(c);
                c.extend([
                    W::LocalGet(scope),
                    W::Call(close),
                    W::Throw(exceptions::TAG),
                    W::End,
                    W::LocalGet(scope),
                    W::Call(close),
                ]);
                if returns_value {
                    c.push(W::LocalGet(result));
                }
            }
            Self::Noop => singleton(Noop, l, c),
            _ => {
                let slot = l
                    .object_constant(builtin(Global), "globalOpenTelemetry")
                    .index;
                match self {
                    Self::IsSet => c.extend([W::GlobalGet(slot), W::RefIsNull, W::I32Eqz]),
                    Self::Reset => c.extend([W::RefNull(NULL_REF), W::GlobalSet(slot)]),
                    Self::Set => {
                        c.extend([
                            W::GlobalGet(slot),
                            W::RefIsNull,
                            W::I32Eqz,
                            W::If(BlockType::Empty),
                        ]);
                        c.extend(exceptions::throw_new(
                            l.exception(Builtin::IllegalStateException),
                        ));
                        c.push(W::End);
                        nonnull(0, l, c);
                        c.extend([W::LocalGet(0), W::GlobalSet(slot)]);
                    }
                    Self::GlobalGet(init) => {
                        c.extend([W::GlobalGet(slot), W::RefIsNull, W::If(BlockType::Empty)]);
                        signals::default_api(l, c);
                        c.extend([
                            if init { W::GlobalSet(slot) } else { W::Return },
                            W::End,
                            W::GlobalGet(slot),
                        ]);
                    }
                    _ => unreachable!(),
                }
            }
        }
        Ok(locals)
    }
}

fn singleton<R: Read + Seek>(k: Class, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    let slot = l.object_constant(builtin(k), "INSTANCE").index;
    c.extend([
        W::GlobalGet(slot),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(l.builtin_instance(builtin(k))),
        W::GlobalSet(slot),
        W::End,
        W::GlobalGet(slot),
    ]);
}

fn storage<R: Read + Seek>(
    class: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<u32> {
    let slot = l.object_constant(builtin(Context), "storage").index;
    let (ty, ctor) = collections::constructor(class, LOCAL, "()V", l)?;
    c.extend([
        W::GlobalGet(slot),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(ty),
        W::LocalTee(tmp),
        W::Call(ctor),
        W::LocalGet(tmp),
        W::GlobalSet(slot),
        W::End,
    ]);
    Ok(slot)
}
