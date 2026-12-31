//! ISO week-based-year and quarter-year units.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::{BlockType, Instruction as W, ValType};

use crate::{
    java::classfile::{PUBLIC, STATIC},
    wasm::{
        archive_runtime::{
            Import,
            chrono::{Field as ChronoField, Unit, week as abi},
        },
        bytecode::{
            Body,
            concat::word,
            documents::{field, nonnull, virtual_call},
            enums,
            exceptions::{Builtin, PAYLOAD},
            instant::static_call,
            link::Linker,
            temporal,
        },
    },
};

use super::week_field::{chrono_field, chrono_unit};
use Builtin::IsoDateUnit;
type Class = Builtin;
const ACCESSOR: Builtin = Builtin::Temporal(temporal::Class::Accessor);
const TEMPORAL: Builtin = Builtin::Temporal(temporal::Class::Temporal);
const DURATION: Builtin = Builtin::Http(super::super::http::Class::Duration);
const GET: &str = "(Ljava/time/temporal/TemporalField;)J";
const PLUS: &str = "(JLjava/time/temporal/TemporalUnit;)Ljava/time/temporal/Temporal;";
const UNTIL: &str = "(Ljava/time/temporal/Temporal;Ljava/time/temporal/TemporalUnit;)J";
const WITH: &str = "(Ljava/time/temporal/TemporalField;J)Ljava/time/temporal/Temporal;";

pub(in crate::wasm::bytecode) const CONSTANTS: &[&str] = &["WEEK_BASED_YEARS", "QUARTER_YEARS"];
pub(in crate::wasm::bytecode) const FIELDS: &[ValType] = &[PAYLOAD; 2];

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Values,
    ValueOf,
    Slot(u32),
    Boolean(bool),
    Supported,
    Add,
    Between,
}

impl Method {
    runtime_methods! {
        [pub(in crate::wasm::bytecode) fn] class, name, descriptor => Self;
        (IsoDateUnit, "values", "()[Ljava/time/temporal/IsoFields$Unit;") => Self::Values,
        (IsoDateUnit, "valueOf", "(Ljava/lang/String;)Ljava/time/temporal/IsoFields$Unit;") => Self::ValueOf,
        (IsoDateUnit, "toString", "()Ljava/lang/String;") => Self::Slot(2),
        (IsoDateUnit, "getDuration", "()Ljava/time/Duration;") => Self::Slot(3),
        (IsoDateUnit, "isDurationEstimated" | "isDateBased", "()Z") => Self::Boolean(true),
        (IsoDateUnit, "isTimeBased", "()Z") => Self::Boolean(false),
        (IsoDateUnit, "isSupportedBy", "(Ljava/time/temporal/Temporal;)Z") => Self::Supported,
        (IsoDateUnit, "addTo", "(Ljava/time/temporal/Temporal;J)Ljava/time/temporal/Temporal;") => Self::Add,
        (IsoDateUnit, "between", "(Ljava/time/temporal/Temporal;Ljava/time/temporal/Temporal;)J") => Self::Between,
    }

    pub fn access(self) -> u16 {
        PUBLIC
            | if matches!(self, Self::Values | Self::ValueOf) {
                STATIC
            } else {
                0
            }
    }

    pub fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
    }

    pub fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let locals = match self {
            Self::Values => {
                enums::values(IsoDateUnit, linker, &mut code)?;
                vec![]
            }
            Self::ValueOf => {
                enums::value_of(IsoDateUnit, linker, &mut code);
                vec![]
            }
            Self::Slot(slot) => {
                field(class, slot, 0, &mut code);
                vec![]
            }
            Self::Boolean(value) => {
                code.push(W::I32Const(i32::from(value)));
                vec![]
            }
            Self::Supported => {
                nonnull(1, linker, &mut code);
                code.push(W::LocalGet(1));
                chrono_field(ChronoField::EpochDay, linker, &mut code);
                let supported = virtual_call(
                    ACCESSOR,
                    "isSupported",
                    "(Ljava/time/temporal/TemporalField;)Z",
                    linker,
                )?;
                code.extend([W::Call(supported), W::If(BlockType::Result(ValType::I32))]);
                super::iso_field::is_iso(class, 1, linker, &mut code)?;
                code.extend([W::Else, W::I32Const(0), W::End]);
                vec![]
            }
            Self::Add => {
                add(class, linker, &mut code)?;
                vec![ValType::I64, ValType::I64]
            }
            Self::Between => {
                between(class, linker, &mut code)?;
                vec![ValType::I64]
            }
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}

pub(in crate::wasm::bytecode) fn constant<R: Read + Seek>(
    class: u32,
    ordinal: usize,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let (label, seconds) = if ordinal == 0 {
        ("WeekBasedYears", 31_556_952)
    } else {
        ("QuarterYears", 7_889_238)
    };
    code.extend([
        W::Call(word(CONSTANTS[ordinal], linker)),
        W::I32Const(ordinal as i32),
        W::Call(word(label, linker)),
        W::I64Const(seconds),
        W::I32Const(0),
        W::StructNew(linker.builtin_instance(DURATION)),
        W::StructNew(class),
    ]);
}

pub(in crate::wasm::bytecode) fn unit<R: Read + Seek>(
    quarter: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let slot = linker.object_constant(IsoDateUnit, CONSTANTS[usize::from(quarter)]);
    code.extend([
        W::Call(linker.initialize(slot.owner)),
        W::GlobalGet(slot.index),
    ]);
}

fn add<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, linker, code);
    field(class, 1, 0, code);
    code.push(W::If(BlockType::Empty));
    let plus = virtual_call(TEMPORAL, "plus", PLUS, linker)?;
    code.extend([W::LocalGet(1), W::LocalGet(2), W::I64Const(4), W::I64DivS]);
    chrono_unit(Unit::Years, linker, code);
    code.extend([
        W::Call(plus),
        W::LocalGet(2),
        W::I64Const(4),
        W::I64RemS,
        W::I64Const(3),
        W::I64Mul,
    ]);
    chrono_unit(Unit::Months, linker, code);
    code.extend([W::Call(plus), W::Return, W::End]);

    epoch_day(1, linker, code)?;
    code.push(W::LocalSet(3));
    week_year(W::LocalGet(3), linker, code);
    code.push(W::LocalGet(2));
    let math = Builtin::Language(super::super::language::Class::Math);
    code.push(W::Call(static_call(
        class, math, "addExact", "(JJ)J", linker,
    )?));
    code.push(W::LocalSet(4));
    chrono_field(ChronoField::Year, linker, code);
    code.extend([
        W::LocalGet(4),
        W::Call(virtual_call(
            Builtin::ChronoField,
            "checkValidValue",
            "(J)J",
            linker,
        )?),
        W::LocalSet(4),
        W::LocalGet(1),
    ]);
    chrono_field(ChronoField::EpochDay, linker, code);
    code.extend([
        W::I32Const(abi::MOVE_TO_YEAR),
        W::I32Const(abi::Field::WeekBasedYear as i32),
        W::LocalGet(3),
        W::I32Const(1),
        W::I32Const(4),
        W::LocalGet(4),
        W::Call(linker.import(Import::WeekFieldOp)),
        W::Drop,
        W::Call(virtual_call(TEMPORAL, "with", WITH, linker)?),
    ]);
    Ok(())
}

fn between<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    nonnull(1, linker, code);
    nonnull(2, linker, code);
    field(class, 1, 0, code);
    code.extend([W::If(BlockType::Empty), W::LocalGet(1), W::LocalGet(2)]);
    chrono_unit(Unit::Months, linker, code);
    code.extend([
        W::Call(virtual_call(TEMPORAL, "until", UNTIL, linker)?),
        W::I64Const(3),
        W::I64DivS,
        W::Return,
        W::End,
    ]);
    epoch_day(2, linker, code)?;
    code.push(W::LocalSet(3));
    week_year(W::LocalGet(3), linker, code);
    epoch_day(1, linker, code)?;
    code.push(W::LocalSet(3));
    week_year(W::LocalGet(3), linker, code);
    code.push(W::I64Sub);
    Ok(())
}

fn epoch_day<R: Read + Seek>(
    receiver: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::LocalGet(receiver));
    chrono_field(ChronoField::EpochDay, linker, code);
    code.push(W::Call(virtual_call(ACCESSOR, "getLong", GET, linker)?));
    Ok(())
}

fn week_year<R: Read + Seek>(day: W<'static>, linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::I32Const(abi::VALUE),
        W::I32Const(abi::Field::WeekBasedYear as i32),
        day,
        W::I32Const(1),
        W::I32Const(4),
        W::I64Const(0),
        W::Call(linker.import(Import::WeekFieldOp)),
        W::Drop,
    ]);
}
