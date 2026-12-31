//! The global bridge is separate from explicit noop and propagating instances.
//! Null scope denotes a shared inactive handle: setters must never mutate it.
use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{concat::word, concurrent, documents::cast},
};

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Action {
    Provider,
    New(Kind),
    Copy(Kind),
    Enabled,
    Set(u32),
    Timestamp(u32, bool),
    Attribute(usize),
    Typed,
    All,
    Visit,
    Read,
    Emit,
}

pub(super) fn lookup(class: Class, name: &str, desc: &str) -> Option<Action> {
    use Action::*;
    Some(match (class, name) {
        (Api, "getLogsBridge") => Provider,
        (Disabled(LoggerProvider), "get") => New(Logger),
        (Disabled(LoggerProvider), "loggerBuilder") => New(LoggerBuilder),
        (Disabled(LoggerBuilder), "build") => Copy(Logger),
        (Disabled(LoggerBuilder), "setInstrumentationVersion") => Set(1),
        (Disabled(LoggerBuilder), "setSchemaUrl") => Set(2),
        (Disabled(Logger), "isEnabled") => Enabled,
        (Disabled(Logger), "logRecordBuilder") => Copy(LogRecordBuilder),
        (Disabled(LogRecordBuilder), "setBody") if desc.starts_with("(Ljava/lang/String;") => {
            Set(3)
        }
        (Disabled(LogRecordBuilder), "setBody") => Set(10),
        (Disabled(LogRecordBuilder), "setContext") => Set(11),
        (Disabled(LogRecordBuilder), "setSeverityText") => Set(4),
        (Disabled(LogRecordBuilder), "setEventName") => Set(5),
        (Disabled(LogRecordBuilder), "setSeverity") => Set(6),
        (Disabled(LogRecordBuilder), "setTimestamp") => Timestamp(8, desc.starts_with("(J")),
        (Disabled(LogRecordBuilder), "setObservedTimestamp") => {
            Timestamp(9, desc.starts_with("(J"))
        }
        (Disabled(LogRecordBuilder), "setAllAttributes") => All,
        (Disabled(LogRecordBuilder), "setAttribute")
            if desc.starts_with("(Lio/opentelemetry/api/common/AttributeKey;") =>
        {
            Typed
        }
        (Disabled(LogRecordBuilder), "setAttribute") => Attribute(
            match desc
                .strip_prefix("(Ljava/lang/String;")?
                .as_bytes()
                .first()?
            {
                b'Z' => 1,
                b'J' => 2,
                b'D' => 3,
                b'I' => 4,
                _ if desc.contains(";Ljava/lang/String;") => 0,
                _ if desc.contains(";Lio/opentelemetry/api/common/Value;") => 8,
                _ => return None,
            },
        ),
        (Disabled(LogRecordBuilder), "emit") => Emit,
        _ => return None,
    })
}

fn slot<R: Read + Seek>(l: &mut Linker<R>) -> u32 {
    l.object_constant(builtin(Noop), "exporting").index
}

pub(in crate::wasm::bytecode::language::management::telemetry) fn default_api<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    let active = slot(l);
    c.extend([
        W::Call(l.import(Import::TelemetryEnabled)),
        W::If(BlockType::Result(PAYLOAD)),
        W::GlobalGet(active),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(l.builtin_instance(builtin(Noop))),
        W::GlobalSet(active),
        W::End,
        W::GlobalGet(active),
        W::Else,
    ]);
    singleton(Noop, l, c);
    c.push(W::End);
}

pub(super) const READ: &str = "(Ljava/lang/Object;Z)Ljava/lang/Object;";

// Expose one node at a time. The host controls traversal depth, and a List
// backing a Value remains live up to emit(), as in the Java API.
fn read_value<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<Vec<ValType>> {
    use values::Kind as K;
    c.extend([
        W::RefNull(NULL_REF),
        W::LocalGet(1),
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(0),
        trace::call(KeyValue, "getKey", trace::STR, l)?,
        W::LocalGet(0),
        trace::call(
            KeyValue,
            "getValue",
            "()Lio/opentelemetry/api/common/Value;",
            l,
        )?,
        W::LocalSet(0),
        W::Else,
        W::RefNull(NULL_REF),
        W::End,
        W::LocalGet(0),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
        W::LocalGet(0),
        trace::call(
            Value,
            "getType",
            "()Lio/opentelemetry/api/common/ValueType;",
            l,
        )?,
        W::Call(virtual_call(Builtin::Enum, "ordinal", "()I", l)?),
        W::LocalTee(2),
        W::I32Const(K::Bytes as i32),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(0),
        trace::call(Value, "asString", trace::STR, l)?,
        W::Else,
        W::LocalGet(0),
        trace::call(Value, "getValue", "()Ljava/lang/Object;", l)?,
        W::LocalSet(0),
        W::LocalGet(2),
        W::I32Const(K::Array as i32),
        W::I32Sub,
        W::I32Const(2),
        W::I32LtU,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(0),
        W::Call(virtual_call(
            Builtin::Collections(collections::Class::List),
            "toArray",
            "()[Ljava/lang/Object;",
            l,
        )?),
        W::Else,
        W::LocalGet(0),
        W::End,
        W::End,
        W::LocalGet(2),
        W::StructNew(l.builtin_instance(builtin(LogAttribute))),
    ]);
    Ok(vec![ValType::I32])
}

impl Action {
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        use Action::*;
        if matches!(self, Read) {
            return read_value(l, c);
        }
        if matches!(self, Visit) {
            field(class, 0, 0, c);
            c.extend([W::LocalGet(1), W::LocalGet(2), trace::call(Signal(LogRecordBuilder), "setAttribute",
                "(Lio/opentelemetry/api/common/AttributeKey;Ljava/lang/Object;)Lio/opentelemetry/api/logs/LogRecordBuilder;",l)?,W::Drop]);
            return Ok(vec![]);
        }
        if matches!(self, Provider) {
            c.extend([
                W::LocalGet(0),
                W::GlobalGet(slot(l)),
                W::RefEq,
                W::If(BlockType::Result(PAYLOAD)),
                W::I32Const(1),
                W::StructNew(l.builtin_instance(builtin(Disabled(LoggerProvider)))),
                W::Else,
            ]);
            singleton(Disabled(LoggerProvider), l, c);
            c.push(W::End);
            return Ok(vec![]);
        }
        field(class, 0, 0, c);
        if !matches!(self, New(_)) {
            c.extend([W::RefIsNull, W::I32Eqz]);
        }
        if matches!(self, Enabled) {
            c.extend([W::LocalGet(1), W::RefIsNull, W::I32Eqz, W::I32And]);
            return Ok(vec![]);
        }
        c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
        match self {
            New(k) | Copy(k) => singleton(Disabled(k), l, c),
            Emit => {}
            _ => c.push(W::LocalGet(0)),
        }
        c.extend([W::Return, W::End]);
        match self {
            New(k) => c.extend([
                W::LocalGet(1),
                W::RefIsNull,
                W::If(BlockType::Result(PAYLOAD)),
                W::Call(word("", l)),
                W::Else,
                W::LocalGet(1),
                W::End,
                W::RefNull(NULL_REF),
                W::RefNull(NULL_REF),
                W::StructNew(l.builtin_instance(builtin(Disabled(k)))),
            ]),
            Copy(k) => {
                for i in 0..3 {
                    field(class, i, 0, c);
                }
                if k == LogRecordBuilder {
                    for _ in 3..15 {
                        c.push(W::RefNull(NULL_REF));
                    }
                }
                c.push(W::StructNew(l.builtin_instance(builtin(Disabled(k)))));
            }
            All => {
                c.extend([
                    W::LocalGet(1),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::StructNew(l.builtin_instance(builtin(LogVisitor))),
                    trace::call(
                        Attributes,
                        "forEach",
                        "(Ljava/util/function/BiConsumer;)V",
                        l,
                    )?,
                    W::End,
                    W::LocalGet(0),
                ]);
            }
            Emit => {
                trace::log_context(class, l, c)?;
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::RefFunc(l.call(
                        class,
                        &MethodRef {
                            class: LogAttribute.name().into(),
                            name: "readValue".into(),
                            descriptor: READ.into(),
                        },
                        false,
                    )?),
                    W::Call(l.import(Import::TelemetryLog)),
                ]);
                // The builder may be emitted again under a different scope.
                for field_index in 12..15 {
                    c.extend([
                        W::LocalGet(0),
                        cast(class),
                        W::RefNull(NULL_REF),
                        W::StructSet {
                            struct_type_index: class,
                            field_index,
                        },
                    ]);
                }
                c.extend([W::If(BlockType::Empty)]);
                c.extend(exceptions::throw_new(
                    l.exception(Builtin::StackOverflowError),
                ));
                c.push(W::End);
            }
            _ => {
                c.extend([W::LocalGet(0), cast(class)]);
                let index = match self {
                    Set(slot) => {
                        if matches!(slot, 3 | 10) {
                            c.extend([
                                W::RefNull(NULL_REF),
                                W::StructSet {
                                    struct_type_index: class,
                                    field_index: if slot == 3 { 10 } else { 3 },
                                },
                                W::LocalGet(0),
                                cast(class),
                            ]);
                        }
                        c.push(W::LocalGet(1));
                        slot
                    }
                    Typed => {
                        c.extend([
                            W::LocalGet(1),
                            W::RefIsNull,
                            W::LocalGet(2),
                            W::RefIsNull,
                            W::I32Or,
                            W::If(BlockType::Empty),
                            W::LocalGet(0),
                            W::Return,
                            W::End,
                        ]);
                        field(class, 7, 0, c);
                        c.extend([
                            W::LocalGet(1),
                            trace::call(AttributeKey, "getKey", "()Ljava/lang/String;", l)?,
                            W::LocalGet(1),
                            trace::call(
                                AttributeKey,
                                "getType",
                                "()Lio/opentelemetry/api/common/AttributeType;",
                                l,
                            )?,
                            cast(l.classes.load_builtin(attributes::TYPE)),
                            W::StructGet {
                                struct_type_index: l.classes.load_builtin(attributes::TYPE),
                                field_index: 1,
                            },
                            // Array attribute ordinals 4..=7 correspond to scalars 0..=3.
                            W::LocalTee(3),
                            W::I32Const(4),
                            W::I32Sub,
                            W::I32Const(4),
                            W::I32LtU,
                            W::If(BlockType::Result(PAYLOAD)),
                            W::LocalGet(2),
                            W::Call(virtual_call(
                                Builtin::Collections(collections::Class::List),
                                "toArray",
                                "()[Ljava/lang/Object;",
                                l,
                            )?),
                            W::Else,
                            W::LocalGet(2),
                            W::End,
                            W::LocalGet(3),
                            W::StructNew(l.builtin_instance(builtin(LogAttribute))),
                        ]);
                        7
                    }
                    Attribute(kind) => {
                        field(class, 7, 0, c);
                        c.extend([W::LocalGet(1), W::LocalGet(2)]);
                        let kind = if kind == 4 {
                            c.push(W::I64ExtendI32S);
                            2
                        } else {
                            kind
                        };
                        attributes::box_value(class, kind, l, c)?;
                        c.extend([
                            W::I32Const(kind as i32),
                            W::StructNew(l.builtin_instance(builtin(LogAttribute))),
                        ]);
                        7
                    }
                    Timestamp(slot, unit) => {
                        if unit {
                            let time = Builtin::Concurrent(concurrent::Class::TimeUnit);
                            c.extend([
                                W::LocalGet(2),
                                W::LocalGet(1),
                                W::Call(virtual_call(time, "toNanos", "(J)J", l)?),
                            ]);
                        } else {
                            for (name, desc) in [("getEpochSecond", "()J"), ("getNano", "()I")] {
                                c.extend([
                                    W::LocalGet(1),
                                    W::Call(virtual_call(Builtin::Instant, name, desc, l)?),
                                ]);
                                if name == "getEpochSecond" {
                                    c.extend([W::I64Const(1_000_000_000), W::I64Mul]);
                                }
                            }
                            c.extend([W::I64ExtendI32U, W::I64Add]);
                        }
                        attributes::box_value(class, 2, l, c)?;
                        slot
                    }
                    _ => unreachable!(),
                };
                c.extend([
                    W::StructSet {
                        struct_type_index: class,
                        field_index: index,
                    },
                    W::LocalGet(0),
                ]);
            }
        }
        Ok(if matches!(self, Emit) {
            vec![PAYLOAD]
        } else if matches!(self, Typed) {
            vec![ValType::I32]
        } else {
            vec![]
        })
    }
}
