//! Clock implementations for system time, fixed instants, and instant sources.

mod tick;

use super::*;
use crate::{
    java::classfile::PROTECTED,
    wasm::bytecode::{Value, documents::nonnull},
};

const CLOCK: Builtin = Clock.builtin();
const SOURCE: Builtin = InstantSource.builtin();
const SYSTEM: Builtin = SystemClock.builtin();
const DURATION: Builtin = Builtin::Http(super::super::http::Class::Duration);
const CLOCK_DURATION: &str = "(Ljava/time/Clock;Ljava/time/Duration;)Ljava/time/Clock;";
const FIXED: Builtin = FixedClock.builtin();
const SYSTEM_SOURCE: Builtin = SystemInstantSource.builtin();
const SOURCE_CLOCK: Builtin = SourceClock.builtin();

const GET_CLOCK: &str = "()Ljava/time/Clock;";
const WITH_ZONE: &str = "(Ljava/time/ZoneId;)Ljava/time/Clock;";
const FIXED_CLOCK: &str = "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/Clock;";
const EQUALS: &str = "(Ljava/lang/Object;)Z";
const HASH: &str = "()I";
// OffsetClock stores its adjustment in the first slot and delegates zone
// lookups to the base clock, which may be an application subclass.
const ADJUSTMENT: u32 = 0;
const ZONE: u32 = 0;
const BASE: u32 = 1;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Init,
    Abstract,
    SystemUtc,
    SystemDefault,
    System,
    Fixed,
    Offset,
    SourceDuration(bool),
    Tick,
    TickSystem(i64),
    SystemSource,
    FixedSource,
    SourceZone,
    GetZone,
    WithZone,
    Instant,
    Millis,
    Equals,
    Hash,
    Text,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] kind, name, descriptor => Self;
        (Clock, "<init>", "()V") => Self::Init,
        (Clock, "systemUTC", GET_CLOCK) => Self::SystemUtc,
        (Clock, "systemDefaultZone", GET_CLOCK) => Self::SystemDefault,
        (Clock, "system", WITH_ZONE) => Self::System,
        (Clock, "fixed", FIXED_CLOCK) => Self::Fixed,
        (Clock, "offset", CLOCK_DURATION) => Self::Offset,
        (Clock, "tick", CLOCK_DURATION) => Self::Tick,
        (Clock, "tickMillis", WITH_ZONE) => Self::TickSystem(1_000_000),
        (Clock, "tickSeconds", WITH_ZONE) => Self::TickSystem(1_000_000_000),
        (Clock, "tickMinutes", WITH_ZONE) => Self::TickSystem(60_000_000_000),
        (InstantSource, "offset" | "tick", "(Ljava/time/InstantSource;Ljava/time/Duration;)Ljava/time/InstantSource;") => Self::SourceDuration(name == "tick"),
        (Clock, "getZone", GET_ZONE) => Self::Abstract,
        (Clock, "withZone", WITH_ZONE) => Self::Abstract,
        (Clock | InstantSource, "instant", TO_INSTANT) => Self::Abstract,
        (Clock | InstantSource | SystemClock | FixedClock | OffsetClock | TickClock | SourceClock | SystemInstantSource, "millis", "()J") => Self::Millis,
        (SystemClock | FixedClock | OffsetClock | TickClock | SourceClock, "getZone", GET_ZONE) => Self::GetZone,
        (SystemClock | FixedClock | OffsetClock | TickClock | SourceClock | SystemInstantSource, "withZone", WITH_ZONE) => Self::WithZone,
        (SystemClock | FixedClock | OffsetClock | TickClock | SourceClock | SystemInstantSource, "instant", TO_INSTANT) => Self::Instant,
        (Clock | SystemClock | FixedClock | OffsetClock | TickClock | SourceClock, "equals", EQUALS) => Self::Equals,
        (Clock | SystemClock | FixedClock | OffsetClock | TickClock | SourceClock, "hashCode", HASH) => Self::Hash,
        (SystemClock | FixedClock | OffsetClock | TickClock | SourceClock | SystemInstantSource, "toString", GET_ID) => Self::Text,
        (InstantSource, "system", "()Ljava/time/InstantSource;") => Self::SystemSource,
        (InstantSource, "fixed", "(Ljava/time/Instant;)Ljava/time/InstantSource;") => Self::FixedSource,
        (InstantSource, "withZone", WITH_ZONE) => Self::SourceZone,
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Init => PROTECTED,
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::SystemUtc
            | Self::SystemDefault
            | Self::System
            | Self::Fixed
            | Self::Offset
            | Self::SourceDuration(_)
            | Self::Tick
            | Self::TickSystem(_)
            | Self::SystemSource
            | Self::FixedSource => PUBLIC | STATIC,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        kind: Class,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Init => {}
            Self::Abstract => code.push(W::Unreachable),
            Self::SystemUtc => {
                let class = linker.builtin_instance(SYSTEM);
                let cache = linker.builtin_global("java/time/Clock/systemUTC", Value::Ref(class));
                start_singleton(cache, code);
                utc(linker, code)?;
                code.push(W::StructNew(class));
                end_singleton(cache, code);
            }
            Self::SystemDefault => {
                let zone =
                    instant::static_call(0, ZoneId.builtin(), "systemDefault", GET_ZONE, linker)?;
                code.extend([W::Call(zone), W::StructNew(linker.builtin_instance(SYSTEM))]);
            }
            Self::System => {
                require_nonnull(0, "zone", linker, code);
                code.push(W::LocalGet(0));
                utc(linker, code)?;
                let utc_clock = instant::static_call(0, CLOCK, "systemUTC", GET_CLOCK, linker)?;
                code.extend([
                    W::RefEq,
                    W::If(BlockType::Empty),
                    W::Call(utc_clock),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::StructNew(linker.builtin_instance(SYSTEM)),
                ]);
            }
            Self::Fixed => {
                require_nonnull(0, "fixedInstant", linker, code);
                require_nonnull(1, "zone", linker, code);
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::StructNew(linker.builtin_instance(FIXED)),
                ]);
            }
            Self::Offset => {
                require_nonnull(0, "baseClock", linker, code);
                require_nonnull(1, "offsetDuration", linker, code);
                code.extend([
                    W::LocalGet(1),
                    W::Call(virtual_call(DURATION, "isZero", "()Z", linker)?),
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::StructNew(linker.builtin_instance(OffsetClock.builtin())),
                ]);
            }
            Self::Tick => return tick::create(linker, code),
            Self::TickSystem(step) => {
                code.extend([
                    W::I64Const(step),
                    W::LocalGet(0),
                    W::Call(instant::static_call(
                        class, CLOCK, "system", WITH_ZONE, linker,
                    )?),
                    W::StructNew(linker.builtin_instance(TickClock.builtin())),
                ]);
            }
            Self::SourceDuration(tick) => {
                require_nonnull(0, "baseSource", linker, code);
                code.push(W::LocalGet(0));
                utc(linker, code)?;
                code.extend([
                    W::Call(virtual_call(SOURCE, "withZone", WITH_ZONE, linker)?),
                    W::LocalGet(1),
                    W::Call(instant::static_call(
                        class,
                        CLOCK,
                        if tick { "tick" } else { "offset" },
                        CLOCK_DURATION,
                        linker,
                    )?),
                ]);
            }
            Self::SystemSource => {
                let class = linker.builtin_instance(SYSTEM_SOURCE);
                let cache = linker.builtin_global("java/time/InstantSource/system", Value::Ref(class));
                start_singleton(cache, code);
                code.push(W::StructNewDefault(class));
                end_singleton(cache, code);
            }
            Self::FixedSource => {
                code.push(W::LocalGet(0));
                utc(linker, code)?;
                let fixed = instant::static_call(0, CLOCK, "fixed", FIXED_CLOCK, linker)?;
                code.push(W::Call(fixed));
            }
            Self::SourceZone => {
                require_nonnull(1, "zone", linker, code);
                code.extend([
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::StructNew(linker.builtin_instance(SOURCE_CLOCK)),
                ]);
            }
            Self::GetZone if matches!(kind, OffsetClock | TickClock) => {
                base_zone(class, linker, code)?;
            }
            Self::GetZone => field(class, ZONE, 0, code),
            Self::WithZone if kind == SystemInstantSource => {
                let system = instant::static_call(0, CLOCK, "system", WITH_ZONE, linker)?;
                code.extend([W::LocalGet(1), W::Call(system)]);
            }
            Self::WithZone => {
                // Validate the new zone and keep the same clock when its zone matches.
                nonnull(1, linker, code);
                code.push(W::LocalGet(1));
                if matches!(kind, OffsetClock | TickClock) {
                    base_zone(class, linker, code)?;
                } else {
                    field(class, ZONE, 0, code);
                }
                let equals = virtual_call(ZoneId.builtin(), "equals", EQUALS, linker)?;
                code.extend([
                    W::Call(equals),
                    W::If(BlockType::Empty),
                    W::LocalGet(0),
                    W::Return,
                    W::End,
                ]);
                if matches!(kind, OffsetClock | TickClock) {
                    field(class, ADJUSTMENT, 0, code);
                    field(class, BASE, 0, code);
                    code.extend([
                        W::LocalGet(1),
                        W::Call(virtual_call(CLOCK, "withZone", WITH_ZONE, linker)?),
                    ]);
                } else {
                    code.push(W::LocalGet(1));
                    if kind != SystemClock {
                        field(class, BASE, 0, code);
                    }
                }
                code.push(W::StructNew(class));
            }
            Self::Instant => match kind {
                TickClock => return tick::instant_at(class, linker, code),
                OffsetClock => {
                    field(class, BASE, 0, code);
                    code.push(W::Call(virtual_call(CLOCK, "instant", TO_INSTANT, linker)?));
                    field(class, ADJUSTMENT, 0, code);
                    code.push(W::Call(virtual_call(
                        Builtin::Instant,
                        "plus",
                        "(Ljava/time/temporal/TemporalAmount;)Ljava/time/Instant;",
                        linker,
                    )?));
                }
                FixedClock => field(class, BASE, 0, code),
                SourceClock => {
                    field(class, BASE, 0, code);
                    code.push(W::Call(virtual_call(
                        SOURCE, "instant", TO_INSTANT, linker,
                    )?));
                }
                _ => {
                    let now = instant::static_call(0, Builtin::Instant, "now", TO_INSTANT, linker)?;
                    code.push(W::Call(now));
                }
            },
            Self::Millis => match kind {
                TickClock => return tick::millis(class, linker, code),
                OffsetClock => {
                    // The two values are converted separately, even if fractional
                    // milliseconds would carry into the result of instant().
                    let math = Builtin::Language(super::super::language::Class::Math);
                    field(class, BASE, 0, code);
                    code.push(W::Call(virtual_call(CLOCK, "millis", "()J", linker)?));
                    field(class, ADJUSTMENT, 0, code);
                    code.extend([
                        W::Call(virtual_call(DURATION, "toMillis", "()J", linker)?),
                        W::Call(instant::static_call(
                            class, math, "addExact", "(JJ)J", linker,
                        )?),
                    ]);
                }
                SystemClock | SystemInstantSource => {
                    let current = instant::static_call(
                        0,
                        Builtin::System,
                        "currentTimeMillis",
                        "()J",
                        linker,
                    )?;
                    code.push(W::Call(current));
                }
                SourceClock => {
                    field(class, BASE, 0, code);
                    code.push(W::Call(virtual_call(SOURCE, "millis", "()J", linker)?));
                }
                _ => {
                    if kind == FixedClock {
                        field(class, BASE, 0, code);
                    } else {
                        code.extend([
                            W::LocalGet(0),
                            W::Call(virtual_call(kind.builtin(), "instant", TO_INSTANT, linker)?),
                        ]);
                    }
                    code.push(W::Call(virtual_call(
                        Builtin::Instant,
                        "toEpochMilli",
                        "()J",
                        linker,
                    )?));
                }
            },
            Self::Equals if kind == Clock => {
                code.extend([W::LocalGet(0), W::LocalGet(1), W::RefEq]);
            }
            Self::Hash if kind == Clock => {
                code.extend([
                    W::LocalGet(0),
                    W::Call(instant::static_call(
                        class,
                        Builtin::System,
                        "identityHashCode",
                        "(Ljava/lang/Object;)I",
                        linker,
                    )?),
                ]);
            }
            Self::Equals => {
                code.extend([
                    W::LocalGet(1),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::I32Const(0),
                    W::Return,
                    W::End,
                ]);
                if kind == TickClock {
                    field(class, ADJUSTMENT, 0, code);
                    field(class, ADJUSTMENT, 1, code);
                    code.extend([
                        W::I64Ne,
                        W::If(BlockType::Empty),
                        W::I32Const(0),
                        W::Return,
                        W::End,
                    ]);
                    field(class, BASE, 0, code);
                    field(class, BASE, 1, code);
                    code.push(W::Call(virtual_call(CLOCK, "equals", EQUALS, linker)?));
                    return Ok(Vec::new());
                }
                if kind != SystemClock {
                    field(class, BASE, 0, code);
                    field(class, BASE, 1, code);
                    let equals = virtual_call(Builtin::Object, "equals", EQUALS, linker)?;
                    code.extend([
                        W::Call(equals),
                        W::I32Eqz,
                        W::If(BlockType::Empty),
                        W::I32Const(0),
                        W::Return,
                        W::End,
                    ]);
                }
                let (slot, owner) = clock_value(kind);
                field(class, slot, 0, code);
                field(class, slot, 1, code);
                code.push(W::Call(virtual_call(owner, "equals", EQUALS, linker)?));
            }
            Self::Hash if kind == TickClock => {
                field(class, BASE, 0, code);
                code.push(W::Call(virtual_call(CLOCK, "hashCode", HASH, linker)?));
                field(class, ADJUSTMENT, 0, code);
                field(class, ADJUSTMENT, 0, code);
                code.extend([
                    W::I64Const(32),
                    W::I64ShrU,
                    W::I64Xor,
                    W::I32WrapI64,
                    W::I32Xor,
                ]);
            }
            Self::Hash => {
                let (slot, owner) = clock_value(kind);
                field(class, slot, 0, code);
                code.push(W::Call(virtual_call(owner, "hashCode", HASH, linker)?));
                if kind == SystemClock {
                    code.extend([W::I32Const(1), W::I32Add]);
                } else {
                    field(class, BASE, 0, code);
                    code.extend([
                        W::Call(virtual_call(Builtin::Object, "hashCode", HASH, linker)?),
                        W::I32Xor,
                    ]);
                }
            }
            Self::Text => text(kind, class, linker, code)?,
        }
        Ok(Vec::new())
    }
}

fn base_zone<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, BASE, 0, code);
    code.push(W::Call(virtual_call(CLOCK, "getZone", GET_ZONE, linker)?));
    Ok(())
}

fn clock_value(kind: Class) -> (u32, Builtin) {
    if matches!(kind, OffsetClock | TickClock) {
        (ADJUSTMENT, DURATION)
    } else {
        (ZONE, ZoneId.builtin())
    }
}

fn start_singleton(cache: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::GlobalGet(cache), W::RefIsNull, W::If(BlockType::Empty)]);
}

fn end_singleton(cache: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::GlobalSet(cache), W::End, W::GlobalGet(cache)]);
}

fn utc<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) -> Result<()> {
    let get = instant::static_call(
        0,
        ZoneOffset.builtin(),
        "ofTotalSeconds",
        "(I)Ljava/time/ZoneOffset;",
        linker,
    )?;
    code.extend([W::I32Const(0), W::Call(get)]);
    Ok(())
}

fn text<R: Read + Seek>(
    kind: Class,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let prefix = match kind {
        SystemClock => "SystemClock[",
        FixedClock => "FixedClock[",
        OffsetClock => "OffsetClock[",
        TickClock => "TickClock[",
        SourceClock => "SourceClock[",
        SystemInstantSource => {
            code.push(W::Call(concat::word("SystemInstantSource", linker)));
            return Ok(());
        }
        _ => unreachable!("clock text receiver"),
    };
    code.push(W::Call(concat::word(prefix, linker)));
    let count = if kind == SystemClock {
        3
    } else {
        field(class, BASE, 0, code);
        code.extend([
            W::Call(virtual_call(Builtin::Object, "toString", GET_ID, linker)?),
            W::Call(concat::word(",", linker)),
        ]);
        5
    };
    let (slot, owner) = clock_value(kind);
    field(class, slot, 0, code);
    if kind == TickClock {
        code.push(W::Call(instant::static_call(
            class,
            DURATION,
            "ofNanos",
            "(J)Ljava/time/Duration;",
            linker,
        )?));
    }
    code.extend([
        W::Call(virtual_call(owner, "toString", GET_ID, linker)?),
        W::Call(concat::word("]", linker)),
        W::Call(linker.concatenate_strings(count)),
    ]);
    Ok(())
}
