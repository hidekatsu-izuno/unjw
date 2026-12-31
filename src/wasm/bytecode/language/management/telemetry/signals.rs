//! OpenTelemetry Java 1.68.0 metrics and logs. No-op handles are shared
//! by type and never retain measurement values, callbacks or log records.
use super::*;
mod logs;
pub(super) use logs::default_api;
use crate::{java::classfile::MethodRef, wasm::bytecode::enums};

pub(in crate::wasm::bytecode) const SEVERITY: Builtin = builtin(Severity);
pub(in crate::wasm::bytecode) const LEVELS: &[&str] = &[
    "UNDEFINED_SEVERITY_NUMBER",
    "TRACE",
    "TRACE2",
    "TRACE3",
    "TRACE4",
    "DEBUG",
    "DEBUG2",
    "DEBUG3",
    "DEBUG4",
    "INFO",
    "INFO2",
    "INFO3",
    "INFO4",
    "WARN",
    "WARN2",
    "WARN3",
    "WARN4",
    "ERROR",
    "ERROR2",
    "ERROR3",
    "ERROR4",
    "FATAL",
    "FATAL2",
    "FATAL3",
    "FATAL4",
];

macro_rules! signal_types {
    ($($package:ident { $($k:ident),+ $(,)? }),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq)]
        pub(in crate::wasm::bytecode) enum Kind { $($($k,)+)+ }
        impl Kind {
            pub(super) fn name(self) -> &'static str {
                match self { $($(Self::$k=>concat!("io/opentelemetry/api/",stringify!($package),"/",stringify!($k)),)+)+ }
            }
            pub(super) fn implementation(self) -> &'static str {
                match self { $($(Self::$k=>concat!("unjw/internal/Noop",stringify!($k)),)+)+ }
            }
            pub(super) fn contract(self)->&'static [Builtin] {
                match self { $($(Self::$k=>const { &[builtin(Signal(Kind::$k))] },)+)+ }
            }
        }
        pub(in crate::wasm::bytecode) fn classes()->impl Iterator<Item=Class> {
            [Severity, LogAttribute, LogVisitor].into_iter().chain([$($(Kind::$k,)+)+].into_iter().flat_map(|k|[Signal(k),Disabled(k)]))
        }
    };
}
signal_types! {
    metrics {
        BatchCallback,
        DoubleCounter,
        DoubleCounterBuilder,
        DoubleGauge,
        DoubleGaugeBuilder,
        DoubleHistogram,
        DoubleHistogramBuilder,
        DoubleUpDownCounter,
        DoubleUpDownCounterBuilder,
        LongCounter,
        LongCounterBuilder,
        LongGauge,
        LongGaugeBuilder,
        LongHistogram,
        LongHistogramBuilder,
        LongUpDownCounter,
        LongUpDownCounterBuilder,
        Meter,
        MeterBuilder,
        MeterProvider,
        ObservableDoubleCounter,
        ObservableDoubleGauge,
        ObservableDoubleMeasurement,
        ObservableDoubleUpDownCounter,
        ObservableLongCounter,
        ObservableLongGauge,
        ObservableLongMeasurement,
        ObservableLongUpDownCounter,
        ObservableMeasurement,
    },
    logs {
        LogRecordBuilder,
        Logger,
        LoggerBuilder,
        LoggerProvider,
    },
}
use Kind::*;
impl Kind {
    pub(super) fn parents(self) -> &'static [Builtin] {
        match self {
            ObservableDoubleMeasurement | ObservableLongMeasurement => {
                const { &[builtin(Signal(ObservableMeasurement))] }
            }
            BatchCallback
            | ObservableDoubleCounter
            | ObservableDoubleGauge
            | ObservableDoubleUpDownCounter
            | ObservableLongCounter
            | ObservableLongGauge
            | ObservableLongUpDownCounter => &[Builtin::AutoCloseable],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Abstract,
    Log(logs::Action),
    Handle(Kind),
    Provider(Kind),
    Chain,
    Nothing,
    Enabled(bool),
    LogEnabled,
    Get(Kind),
    GlobalMeterProvider,
    MeterLookup(bool, bool),
    Values,
    ValueOf,
    Number,
}

// The method table describes the public interface and the corresponding
// no-op implementation together. Abstract methods must stay abstract on
// the interface for dispatch to application-provided implementations.
#[derive(Clone, Copy)]
enum Mode {
    Required,
    Default,
    Static,
}
use Mode::*;

type MethodSpec = (&'static str, &'static str, Mode, Op);
#[rustfmt::skip]
fn methods(kind:Kind)->&'static [MethodSpec] {
    match kind {
        LogRecordBuilder => &[
            ("setTimestamp", "(JLjava/util/concurrent/TimeUnit;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Chain),
            ("setTimestamp", "(Ljava/time/Instant;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Chain),
            ("setObservedTimestamp", "(JLjava/util/concurrent/TimeUnit;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Chain),
            ("setObservedTimestamp", "(Ljava/time/Instant;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Chain),
            ("setContext", "(Lio/opentelemetry/context/Context;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Chain),
            ("setSeverity", "(Lio/opentelemetry/api/logs/Severity;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Chain),
            ("setSeverityText", "(Ljava/lang/String;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Chain),
            ("setBody", "(Ljava/lang/String;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Chain),
            ("setBody", "(Lio/opentelemetry/api/common/Value;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("setAllAttributes", "(Lio/opentelemetry/api/common/Attributes;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("setAttribute", "(Lio/opentelemetry/api/common/AttributeKey;Ljava/lang/Object;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Chain),
            ("setAttribute", "(Ljava/lang/String;Ljava/lang/String;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("setAttribute", "(Ljava/lang/String;J)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("setAttribute", "(Ljava/lang/String;D)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("setAttribute", "(Ljava/lang/String;Z)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("setAttribute", "(Ljava/lang/String;I)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("setAttribute", "(Ljava/lang/String;Lio/opentelemetry/api/common/Value;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("setEventName", "(Ljava/lang/String;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("setException", "(Ljava/lang/Throwable;)Lio/opentelemetry/api/logs/LogRecordBuilder;", Default, Op::Chain),
            ("emit", "()V", Required, Op::Nothing),
        ],
        Logger => &[
            ("isEnabled", "(Lio/opentelemetry/api/logs/Severity;Lio/opentelemetry/context/Context;)Z", Default, Op::Enabled(false)),
            ("isEnabled", "(Lio/opentelemetry/api/logs/Severity;)Z", Default, Op::Enabled(false)),
            ("logRecordBuilder", "()Lio/opentelemetry/api/logs/LogRecordBuilder;", Required, Op::Handle(LogRecordBuilder)),
        ],
        LoggerBuilder => &[
            ("setSchemaUrl", "(Ljava/lang/String;)Lio/opentelemetry/api/logs/LoggerBuilder;", Required, Op::Chain),
            ("setInstrumentationVersion", "(Ljava/lang/String;)Lio/opentelemetry/api/logs/LoggerBuilder;", Required, Op::Chain),
            ("build", "()Lio/opentelemetry/api/logs/Logger;", Required, Op::Handle(Logger)),
        ],
        LoggerProvider => &[
            ("get", "(Ljava/lang/String;)Lio/opentelemetry/api/logs/Logger;", Default, Op::Handle(Logger)),
            ("loggerBuilder", "(Ljava/lang/String;)Lio/opentelemetry/api/logs/LoggerBuilder;", Required, Op::Handle(LoggerBuilder)),
            ("noop", "()Lio/opentelemetry/api/logs/LoggerProvider;", Static, Op::Provider(LoggerProvider)),
        ],
        BatchCallback => &[
            ("close", "()V", Default, Op::Nothing),
        ],
        DoubleCounter => &[
            ("isEnabled", "()Z", Default, Op::Enabled(false)),
            ("add", "(D)V", Required, Op::Nothing),
            ("add", "(DLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
            ("add", "(DLio/opentelemetry/api/common/Attributes;Lio/opentelemetry/context/Context;)V", Required, Op::Nothing),
        ],
        DoubleCounterBuilder => &[
            ("setDescription", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleCounterBuilder;", Required, Op::Chain),
            ("setUnit", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleCounterBuilder;", Required, Op::Chain),
            ("build", "()Lio/opentelemetry/api/metrics/DoubleCounter;", Required, Op::Handle(DoubleCounter)),
            ("buildWithCallback", "(Ljava/util/function/Consumer;)Lio/opentelemetry/api/metrics/ObservableDoubleCounter;", Required, Op::Handle(ObservableDoubleCounter)),
            ("buildObserver", "()Lio/opentelemetry/api/metrics/ObservableDoubleMeasurement;", Default, Op::Handle(ObservableDoubleMeasurement)),
        ],
        DoubleGauge => &[
            ("isEnabled", "()Z", Default, Op::Enabled(false)),
            ("set", "(D)V", Required, Op::Nothing),
            ("set", "(DLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
            ("set", "(DLio/opentelemetry/api/common/Attributes;Lio/opentelemetry/context/Context;)V", Required, Op::Nothing),
        ],
        DoubleGaugeBuilder => &[
            ("setDescription", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleGaugeBuilder;", Required, Op::Chain),
            ("setUnit", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleGaugeBuilder;", Required, Op::Chain),
            ("ofLongs", "()Lio/opentelemetry/api/metrics/LongGaugeBuilder;", Required, Op::Handle(LongGaugeBuilder)),
            ("buildWithCallback", "(Ljava/util/function/Consumer;)Lio/opentelemetry/api/metrics/ObservableDoubleGauge;", Required, Op::Handle(ObservableDoubleGauge)),
            ("buildObserver", "()Lio/opentelemetry/api/metrics/ObservableDoubleMeasurement;", Default, Op::Handle(ObservableDoubleMeasurement)),
            ("build", "()Lio/opentelemetry/api/metrics/DoubleGauge;", Default, Op::Handle(DoubleGauge)),
        ],
        DoubleHistogram => &[
            ("isEnabled", "()Z", Default, Op::Enabled(false)),
            ("record", "(D)V", Required, Op::Nothing),
            ("record", "(DLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
            ("record", "(DLio/opentelemetry/api/common/Attributes;Lio/opentelemetry/context/Context;)V", Required, Op::Nothing),
        ],
        DoubleHistogramBuilder => &[
            ("setDescription", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleHistogramBuilder;", Required, Op::Chain),
            ("setUnit", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleHistogramBuilder;", Required, Op::Chain),
            ("setExplicitBucketBoundariesAdvice", "(Ljava/util/List;)Lio/opentelemetry/api/metrics/DoubleHistogramBuilder;", Default, Op::Chain),
            ("ofLongs", "()Lio/opentelemetry/api/metrics/LongHistogramBuilder;", Required, Op::Handle(LongHistogramBuilder)),
            ("build", "()Lio/opentelemetry/api/metrics/DoubleHistogram;", Required, Op::Handle(DoubleHistogram)),
        ],
        DoubleUpDownCounter => &[
            ("isEnabled", "()Z", Default, Op::Enabled(false)),
            ("add", "(D)V", Required, Op::Nothing),
            ("add", "(DLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
            ("add", "(DLio/opentelemetry/api/common/Attributes;Lio/opentelemetry/context/Context;)V", Required, Op::Nothing),
        ],
        DoubleUpDownCounterBuilder => &[
            ("setDescription", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleUpDownCounterBuilder;", Required, Op::Chain),
            ("setUnit", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleUpDownCounterBuilder;", Required, Op::Chain),
            ("build", "()Lio/opentelemetry/api/metrics/DoubleUpDownCounter;", Required, Op::Handle(DoubleUpDownCounter)),
            ("buildWithCallback", "(Ljava/util/function/Consumer;)Lio/opentelemetry/api/metrics/ObservableDoubleUpDownCounter;", Required, Op::Handle(ObservableDoubleUpDownCounter)),
            ("buildObserver", "()Lio/opentelemetry/api/metrics/ObservableDoubleMeasurement;", Default, Op::Handle(ObservableDoubleMeasurement)),
        ],
        LongCounter => &[
            ("isEnabled", "()Z", Default, Op::Enabled(false)),
            ("add", "(J)V", Required, Op::Nothing),
            ("add", "(JLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
            ("add", "(JLio/opentelemetry/api/common/Attributes;Lio/opentelemetry/context/Context;)V", Required, Op::Nothing),
        ],
        LongCounterBuilder => &[
            ("setDescription", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongCounterBuilder;", Required, Op::Chain),
            ("setUnit", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongCounterBuilder;", Required, Op::Chain),
            ("ofDoubles", "()Lio/opentelemetry/api/metrics/DoubleCounterBuilder;", Required, Op::Handle(DoubleCounterBuilder)),
            ("build", "()Lio/opentelemetry/api/metrics/LongCounter;", Required, Op::Handle(LongCounter)),
            ("buildWithCallback", "(Ljava/util/function/Consumer;)Lio/opentelemetry/api/metrics/ObservableLongCounter;", Required, Op::Handle(ObservableLongCounter)),
            ("buildObserver", "()Lio/opentelemetry/api/metrics/ObservableLongMeasurement;", Default, Op::Handle(ObservableLongMeasurement)),
        ],
        LongGauge => &[
            ("isEnabled", "()Z", Default, Op::Enabled(false)),
            ("set", "(J)V", Required, Op::Nothing),
            ("set", "(JLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
            ("set", "(JLio/opentelemetry/api/common/Attributes;Lio/opentelemetry/context/Context;)V", Required, Op::Nothing),
        ],
        LongGaugeBuilder => &[
            ("setDescription", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongGaugeBuilder;", Required, Op::Chain),
            ("setUnit", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongGaugeBuilder;", Required, Op::Chain),
            ("buildWithCallback", "(Ljava/util/function/Consumer;)Lio/opentelemetry/api/metrics/ObservableLongGauge;", Required, Op::Handle(ObservableLongGauge)),
            ("buildObserver", "()Lio/opentelemetry/api/metrics/ObservableLongMeasurement;", Default, Op::Handle(ObservableLongMeasurement)),
            ("build", "()Lio/opentelemetry/api/metrics/LongGauge;", Default, Op::Handle(LongGauge)),
        ],
        LongHistogram => &[
            ("isEnabled", "()Z", Default, Op::Enabled(false)),
            ("record", "(J)V", Required, Op::Nothing),
            ("record", "(JLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
            ("record", "(JLio/opentelemetry/api/common/Attributes;Lio/opentelemetry/context/Context;)V", Required, Op::Nothing),
        ],
        LongHistogramBuilder => &[
            ("setDescription", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongHistogramBuilder;", Required, Op::Chain),
            ("setUnit", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongHistogramBuilder;", Required, Op::Chain),
            ("setExplicitBucketBoundariesAdvice", "(Ljava/util/List;)Lio/opentelemetry/api/metrics/LongHistogramBuilder;", Default, Op::Chain),
            ("build", "()Lio/opentelemetry/api/metrics/LongHistogram;", Required, Op::Handle(LongHistogram)),
        ],
        LongUpDownCounter => &[
            ("isEnabled", "()Z", Default, Op::Enabled(false)),
            ("add", "(J)V", Required, Op::Nothing),
            ("add", "(JLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
            ("add", "(JLio/opentelemetry/api/common/Attributes;Lio/opentelemetry/context/Context;)V", Required, Op::Nothing),
        ],
        LongUpDownCounterBuilder => &[
            ("setDescription", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongUpDownCounterBuilder;", Required, Op::Chain),
            ("setUnit", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongUpDownCounterBuilder;", Required, Op::Chain),
            ("ofDoubles", "()Lio/opentelemetry/api/metrics/DoubleUpDownCounterBuilder;", Required, Op::Handle(DoubleUpDownCounterBuilder)),
            ("build", "()Lio/opentelemetry/api/metrics/LongUpDownCounter;", Required, Op::Handle(LongUpDownCounter)),
            ("buildWithCallback", "(Ljava/util/function/Consumer;)Lio/opentelemetry/api/metrics/ObservableLongUpDownCounter;", Required, Op::Handle(ObservableLongUpDownCounter)),
            ("buildObserver", "()Lio/opentelemetry/api/metrics/ObservableLongMeasurement;", Default, Op::Handle(ObservableLongMeasurement)),
        ],
        Meter => &[
            ("counterBuilder", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongCounterBuilder;", Required, Op::Handle(LongCounterBuilder)),
            ("upDownCounterBuilder", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/LongUpDownCounterBuilder;", Required, Op::Handle(LongUpDownCounterBuilder)),
            ("histogramBuilder", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleHistogramBuilder;", Required, Op::Handle(DoubleHistogramBuilder)),
            ("gaugeBuilder", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/DoubleGaugeBuilder;", Required, Op::Handle(DoubleGaugeBuilder)),
            ("batchCallback", "(Ljava/lang/Runnable;Lio/opentelemetry/api/metrics/ObservableMeasurement;[Lio/opentelemetry/api/metrics/ObservableMeasurement;)Lio/opentelemetry/api/metrics/BatchCallback;", Default, Op::Handle(BatchCallback)),
        ],
        MeterBuilder => &[
            ("setSchemaUrl", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/MeterBuilder;", Required, Op::Chain),
            ("setInstrumentationVersion", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/MeterBuilder;", Required, Op::Chain),
            ("build", "()Lio/opentelemetry/api/metrics/Meter;", Required, Op::Handle(Meter)),
        ],
        MeterProvider => &[
            ("get", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/Meter;", Default, Op::Handle(Meter)),
            ("meterBuilder", "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/MeterBuilder;", Required, Op::Handle(MeterBuilder)),
            ("noop", "()Lio/opentelemetry/api/metrics/MeterProvider;", Static, Op::Provider(MeterProvider)),
        ],
        ObservableDoubleCounter => &[
            ("close", "()V", Default, Op::Nothing),
        ],
        ObservableDoubleGauge => &[
            ("close", "()V", Default, Op::Nothing),
        ],
        ObservableDoubleMeasurement => &[
            ("record", "(D)V", Required, Op::Nothing),
            ("record", "(DLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
        ],
        ObservableDoubleUpDownCounter => &[
            ("close", "()V", Default, Op::Nothing),
        ],
        ObservableLongCounter => &[
            ("close", "()V", Default, Op::Nothing),
        ],
        ObservableLongGauge => &[
            ("close", "()V", Default, Op::Nothing),
        ],
        ObservableLongMeasurement => &[
            ("record", "(J)V", Required, Op::Nothing),
            ("record", "(JLio/opentelemetry/api/common/Attributes;)V", Required, Op::Nothing),
        ],
        ObservableLongUpDownCounter => &[
            ("close", "()V", Default, Op::Nothing),
        ],
        ObservableMeasurement => &[
        ],
    }
}

const METER_PROVIDER: &str = "()Lio/opentelemetry/api/metrics/MeterProvider;";
const GET_METER: &str = "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/Meter;";
const METER_BUILDER: &str = "(Ljava/lang/String;)Lio/opentelemetry/api/metrics/MeterBuilder;";
const LOGGER_BUILDER: &str = "(Ljava/lang/String;)Lio/opentelemetry/api/logs/LoggerBuilder;";
const LOG_CONTEXT: &str =
    "(Lio/opentelemetry/api/logs/Severity;Lio/opentelemetry/context/Context;)Z";

fn entries(class: Class) -> &'static [MethodSpec] {
    match class {
        Signal(k) | Disabled(k) => methods(k),
        LogAttribute => &[("readValue", logs::READ, Static, Op::Log(logs::Action::Read))],
        LogVisitor => &[(
            "accept",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
            Required,
            Op::Log(logs::Action::Visit),
        )],
        Global => &[
            (
                "getMeterProvider",
                METER_PROVIDER,
                Static,
                Op::GlobalMeterProvider,
            ),
            ("getMeter", GET_METER, Static, Op::MeterLookup(true, false)),
            (
                "meterBuilder",
                METER_BUILDER,
                Static,
                Op::MeterLookup(true, true),
            ),
        ],
        Api => &[
            (
                "getMeterProvider",
                METER_PROVIDER,
                Default,
                Op::Handle(MeterProvider),
            ),
            (
                "getMeter",
                GET_METER,
                Default,
                Op::MeterLookup(false, false),
            ),
            (
                "meterBuilder",
                METER_BUILDER,
                Default,
                Op::MeterLookup(false, true),
            ),
            (
                "getLogsBridge",
                "()Lio/opentelemetry/api/logs/LoggerProvider;",
                Default,
                Op::Handle(LoggerProvider),
            ),
        ],
        Severity => &[
            (
                "values",
                "()[Lio/opentelemetry/api/logs/Severity;",
                Static,
                Op::Values,
            ),
            (
                "valueOf",
                "(Ljava/lang/String;)Lio/opentelemetry/api/logs/Severity;",
                Static,
                Op::ValueOf,
            ),
            ("getSeverityNumber", "()I", Required, Op::Number),
        ],
        _ => &[],
    }
}

fn declared(class: Class) -> impl Iterator<Item = MethodSpec> {
    entries(class)
        .iter()
        .copied()
        .filter(move |(_, _, mode, _)| !matches!((class, mode), (Disabled(_), Static)))
}

pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
    declared(class).map(|(name, desc, _, _)| (name, desc))
}

pub(super) fn lookup(class: Class, name: &str, desc: &str) -> Option<Op> {
    let (_, _, mode, op) = declared(class).find(|(n, d, _, _)| *n == name && *d == desc)?;
    if let Some(action) = logs::lookup(class, name, desc) {
        return Some(Op::Log(action));
    }
    Some(match (class, mode, name) {
        (Signal(_), Required, _) => Op::Abstract,
        (Signal(Logger), Default, "isEnabled") if desc != LOG_CONTEXT => Op::LogEnabled,
        (Signal(_), Default, "isEnabled") => Op::Enabled(true),
        (Signal(k @ (MeterProvider | LoggerProvider)), Default, "get") => Op::Get(k),
        _ => op,
    })
}

impl Op {
    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Abstract => ABSTRACT,
            Self::Log(logs::Action::Read)
            | Self::Provider(_)
            | Self::GlobalMeterProvider
            | Self::MeterLookup(true, _)
            | Self::Values
            | Self::ValueOf => STATIC,
            _ => 0,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Log(action) => return action.emit(class, l, c),
            Self::Abstract => c.push(W::Unreachable),
            Self::Handle(k) | Self::Provider(k) => singleton(Disabled(k), l, c),
            Self::Chain => c.push(W::LocalGet(0)),
            Self::Nothing => {}
            Self::Enabled(b) => c.push(W::I32Const(b as i32)),
            Self::LogEnabled => {
                c.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(1),
                    trace::current_context(class, l)?,
                    trace::call(Signal(Logger), "isEnabled", LOG_CONTEXT, l)?,
                ]);
            }
            Self::Get(k) => {
                let (method, descriptor, builder, build) = if k == MeterProvider {
                    (
                        "meterBuilder",
                        METER_BUILDER,
                        MeterBuilder,
                        "()Lio/opentelemetry/api/metrics/Meter;",
                    )
                } else {
                    (
                        "loggerBuilder",
                        LOGGER_BUILDER,
                        LoggerBuilder,
                        "()Lio/opentelemetry/api/logs/Logger;",
                    )
                };
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    trace::call(Signal(k), method, descriptor, l)?,
                    trace::call(Signal(builder), "build", build, l)?,
                ]);
            }
            Self::GlobalMeterProvider | Self::MeterLookup(..) => {
                let global = matches!(self, Self::GlobalMeterProvider | Self::MeterLookup(true, _));
                if global {
                    c.push(W::Call(l.call(
                        class,
                        &MethodRef {
                            class: Global.name().into(),
                            name: "get".into(),
                            descriptor: API.into(),
                        },
                        false,
                    )?));
                } else {
                    c.push(W::LocalGet(0));
                }
                c.push(trace::call(Api, "getMeterProvider", METER_PROVIDER, l)?);
                if let Self::MeterLookup(_, builder) = self {
                    let (name, desc) = if builder {
                        ("meterBuilder", METER_BUILDER)
                    } else {
                        ("get", GET_METER)
                    };
                    c.extend([
                        W::LocalGet(u32::from(!global)),
                        trace::call(Signal(MeterProvider), name, desc, l)?,
                    ]);
                }
            }
            Self::Values => enums::values(SEVERITY, l, c)?,
            Self::ValueOf => enums::value_of(SEVERITY, l, c),
            Self::Number => field(class, 1, 0, c),
        }
        Ok(vec![])
    }
}
