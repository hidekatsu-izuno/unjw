//! Class tokens, enum constants and their descriptor bindings.

pub(super) mod utf;

use super::*;
use crate::wasm::bytecode::{
    collections::enum_set::wire as enum_set, concurrent::Class as Atomic,
    language::comparator::order, resource::lookup,
};

pub(super) const MIRROR: u32 = 6;
pub(super) const FLAGS: u32 = 7;
pub(super) const SERIALIZABLE: i32 = 0x02;
pub(super) const WRITE_METHOD: i32 = 0x01;
pub(super) const ENUM: i32 = 0x10;

pub(super) fn bind<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    // Streams can contain these private platform classes without their factories
    // being called by the reading application.
    for builtin in [
        order::REVERSE_NATURAL,
        order::WRAPPER,
        order::CASE_INSENSITIVE,
        Builtin::Serialization(serialization::Class::TimeProxy),
        Builtin::Serialization(serialization::Class::ChronoProxy),
        Builtin::Serialization(serialization::Class::ZoneProxy),
        Builtin::ValueRange,
        Builtin::WeekFields,
        enum_set::PROXY,
        Builtin::Concurrent(Atomic::LongAdderProxy),
        Builtin::Concurrent(Atomic::DoubleAdderProxy),
        Builtin::Concurrent(Atomic::LongAccumulatorProxy),
        Builtin::Concurrent(Atomic::DoubleAccumulatorProxy),
    ] {
        linker.classes.load_builtin(builtin);
    }
    let (name, mirror, serial_enum, local_enum, message) = (1, 2, 3, 4, 5);
    let class = linker.builtin_instance(Builtin::Class);
    let mut code = Vec::new();
    field(wire, NAME, 0, &mut code);
    code.push(W::LocalSet(name));
    field(wire, MIRROR, 0, &mut code);
    code.push(W::LocalSet(mirror));

    field(wire, FLAGS, 0, &mut code);
    code.extend([
        W::I32Const(ENUM),
        W::I32And,
        W::I32Eqz,
        W::I32Eqz,
        W::LocalSet(serial_enum),
    ]);
    assignable(Builtin::Enum, mirror, linker, &mut code)?;
    code.extend([
        W::LocalTee(local_enum),
        W::LocalGet(serial_enum),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::LocalGet(serial_enum),
        W::If(BlockType::Empty),
    ]);
    fail(
        INVALID_CLASS,
        "cannot bind enum descriptor to a non-enum class",
        linker,
        &mut code,
    );
    code.push(W::Else);
    fail(
        INVALID_CLASS,
        "cannot bind non-enum descriptor to an enum class",
        linker,
        &mut code,
    );
    code.extend([W::End, W::End]);

    // Records always use their canonical constructor and component fields.
    if linker.classes.target_release() >= 16 {
        code.extend([
            W::LocalGet(mirror),
            W::Call(virtual_call(Builtin::Class, "isRecord", "()Z", linker)?),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
    }
    assignable(serialization::EXTERNALIZABLE, mirror, linker, &mut code)?;
    field(wire, FLAGS, 0, &mut code);
    code.extend([
        W::I32Const(serialization::SC_EXTERNALIZABLE),
        W::I32And,
        W::I32Eqz,
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    class_error(
        wire,
        0,
        "Serializable incompatible with Externalizable",
        linker,
        &mut code,
    );
    code.push(W::End);
    if linker.classes.target_release() >= 16 {
        code.push(W::End);
    }

    // The stream UID is ignored for enum and array class descriptors.
    field(class, lookup::RANK, mirror, &mut code);
    code.extend([
        W::LocalGet(local_enum),
        W::I32Or,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ]);

    field(wire, FLAGS, 0, &mut code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    assignable(Builtin::Serializable, mirror, linker, &mut code)?;
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    compare_uid(stream, wire, 0, message, linker, &mut code)?;
    code.extend([W::End, W::Return, W::End]);

    assignable(Builtin::Serializable, mirror, linker, &mut code)?;
    code.extend([W::I32Eqz, W::If(BlockType::Empty), W::Return, W::End]);
    let equals = linker.string_equals();
    for &(platform, uid, _) in serialization::PLATFORM_DESCRIPTORS {
        code.extend([
            W::LocalGet(name),
            W::Call(concat::word(platform, linker)),
            W::Call(equals),
            W::If(BlockType::Empty),
        ]);
        compare_uid(stream, wire, uid, message, linker, &mut code)?;
        code.extend([W::Return, W::End]);
    }
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(linker.object_graph(Helper::Allocate)),
        W::Drop,
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::ValidateSchema)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(wire)],
            result: None,
        },
        Body::new(
            [PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD],
            code,
        ),
    ))
}

pub(super) fn read_enum<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let (handle, store, grown, value, enum_handle, name, caught, token) = (3, 4, 5, 6, 7, 8, 9, 10);
    let mut code = Vec::new();
    nonnull(2, linker, &mut code);
    field(wire, FLAGS, 2, &mut code);
    code.extend([
        W::I32Const(ENUM),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    enum_class_error(stream, wire, caught, linker, &mut code)?;
    code.push(W::End);

    // The enum's handle comes before its name string's separate handle.
    field(stream, HANDLE_COUNT, 0, &mut code);
    code.push(W::LocalSet(enum_handle));
    handles::save(
        stream,
        value,
        Some(1),
        handle,
        store,
        grown,
        linker,
        &mut code,
    )?;

    field(stream, FRAMING, 0, &mut code);
    code.extend([
        W::Call(block_call(stream, "peekRaw", SINGLE, linker)?),
        W::LocalTee(token),
        W::I32Const(TC_STRING),
        W::I32Ne,
        W::LocalGet(token),
        W::I32Const(TC_LONGSTRING),
        W::I32Ne,
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    scalar(stream, 1, linker, &mut code)?;
    code.push(W::LocalSet(token));
    hex_error(
        "invalid type code: ",
        &[(token, 2)],
        caught,
        linker,
        &mut code,
    )?;
    code.extend([
        W::End,
        W::LocalGet(0),
        W::I32Const(METADATA_STRING),
        // The enum name is read as a string within the current object.
        W::Call(linker.object_graph(Helper::ReadBody)),
        W::LocalSet(name),
        W::Block(BlockType::Empty),
    ]);

    exceptions::open_catch(&mut code);
    field(wire, MIRROR, 2, &mut code);
    let lookup = linker.call(
        stream,
        &MethodRef {
            class: Builtin::Enum.name().into(),
            name: "valueOf".into(),
            descriptor: "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;".into(),
        },
        false,
    )?;
    code.extend([
        W::LocalGet(name),
        W::Call(lookup),
        W::LocalSet(value),
        W::Br(2),
    ]);
    exceptions::close_catch(&mut code);
    code.extend([
        W::LocalTee(caught),
        W::RefTestNonNull(HeapType::Concrete(
            linker.exception(Builtin::IllegalArgumentException),
        )),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(caught),
        W::Throw(exceptions::TAG),
        W::End,
        W::Call(concat::word("enum constant ", linker)),
        W::LocalGet(name),
        W::Call(concat::word(" does not exist in class ", linker)),
    ]);
    field(wire, NAME, 2, &mut code);
    code.extend([W::Call(linker.concatenate_strings(4)), W::LocalSet(grown)]);
    code.extend(exceptions::new_throwable(
        linker.exception(INVALID_OBJECT),
        W::LocalGet(caught),
        W::LocalGet(grown),
        true,
    ));
    code.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(1),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    handles::replace(stream, enum_handle, value, linker, &mut code)?;
    code.extend([W::End, W::LocalGet(value), W::End]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Int, Value::Ref(wire)],
            result: Some(Value::Ref(OBJECT_TYPE)),
        },
        Body::new(
            [
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
            ],
            code,
        ),
    ))
}

fn assignable<R: Read + Seek>(
    base: Builtin,
    mirror: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let base = linker.classes.load_builtin(base);
    code.extend([
        W::Call(linker.class_mirror(base).1),
        W::LocalGet(mirror),
        W::Call(virtual_call(
            Builtin::Class,
            "isAssignableFrom",
            "(Ljava/lang/Class;)Z",
            linker,
        )?),
    ]);
    Ok(())
}

pub(super) fn check_object<R: Read + Seek>(
    wire: u32,
    descriptor: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(wire, FLAGS, descriptor, code);
    code.extend([W::I32Const(ENUM), W::I32And, W::If(BlockType::Empty)]);
    class_error(wire, descriptor, "enum type", linker, code);
    code.push(W::End);
    let class = linker.builtin_instance(Builtin::Class);
    field(wire, MIRROR, descriptor, code);
    code.push(W::LocalSet(scratch));
    field(class, lookup::RANK, scratch, code);
    code.push(W::If(BlockType::Empty));
    class_error(wire, descriptor, "no valid constructor", linker, code);
    code.push(W::End);

    field(wire, FLAGS, descriptor, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    class_error(
        wire,
        descriptor,
        "class invalid for deserialization",
        linker,
        code,
    );
    code.push(W::End);
    assignable(Builtin::Serializable, scratch, linker, code)?;
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    class_error(
        wire,
        descriptor,
        "class invalid for deserialization",
        linker,
        code,
    );
    code.push(W::End);
    Ok(())
}

fn class_error<R: Read + Seek>(
    wire: u32,
    descriptor: u32,
    reason: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    allocation::invalid_class(
        wire,
        descriptor,
        null(),
        W::Call(concat::word(reason, linker)),
        linker,
        code,
    );
}

pub(super) fn enum_header_error<R: Read + Seek>(
    stream: u32,
    wire: u32,
    descriptor: u32,
    count: Option<u32>,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if let Some(count) = count {
        code.extend([
            W::Call(concat::word(
                "enum descriptor has non-zero field count: ",
                linker,
            )),
            W::LocalGet(count),
            W::I32Extend16S,
            W::Call(number(stream, false, linker)?),
        ]);
    } else {
        code.push(W::Call(concat::word(
            "enum descriptor has non-zero serialVersionUID: ",
            linker,
        )));
        field(wire, UID, descriptor, code);
        code.push(W::Call(number(stream, true, linker)?));
    }
    code.extend([W::Call(linker.concatenate_strings(2)), W::LocalSet(scratch)]);
    allocation::invalid_class(wire, descriptor, null(), W::LocalGet(scratch), linker, code);
    Ok(())
}

fn enum_class_error<R: Read + Seek>(
    stream: u32,
    wire: u32,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::Call(concat::word("non-enum class: ", linker)));
    field(wire, NAME, 2, code);
    code.push(W::Call(concat::word(
        ": static final long serialVersionUID = ",
        linker,
    )));
    field(wire, UID, 2, code);
    code.extend([
        W::Call(number(stream, true, linker)?),
        W::Call(concat::word("L;", linker)),
        W::Call(linker.concatenate_strings(5)),
        W::LocalSet(scratch),
    ]);
    exceptions::throw_with_field(
        linker.exception(INVALID_CLASS),
        null(),
        W::LocalGet(scratch),
        |c| c.push(null()),
        code,
    );
    Ok(())
}

fn compare_uid<R: Read + Seek>(
    stream: u32,
    wire: u32,
    local: i64,
    scratch: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(wire, UID, 0, code);
    code.extend([W::I64Const(local), W::I64Ne, W::If(BlockType::Empty)]);
    allocation::incompatible_uid(
        stream,
        wire,
        [
            W::LocalGet(0),
            cast(wire),
            W::StructGet {
                struct_type_index: wire,
                field_index: UID,
            },
        ],
        W::I64Const(local),
        scratch,
        linker,
        code,
    )?;
    code.push(W::End);
    Ok(())
}

fn number<R: Read + Seek>(stream: u32, long: bool, linker: &mut Linker<R>) -> Result<u32> {
    linker.call(
        stream,
        &MethodRef {
            class: Builtin::String.name().into(),
            name: "valueOf".into(),
            descriptor: if long {
                "(J)Ljava/lang/String;"
            } else {
                "(I)Ljava/lang/String;"
            }
            .into(),
        },
        false,
    )
}
pub(super) fn resolve_name<R: Read + Seek>(
    name: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalTee(name),
        W::Call(concat::word("[", linker)),
        W::Call(virtual_call(
            Builtin::String,
            "startsWith",
            "(Ljava/lang/String;)Z",
            linker,
        )?),
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(name),
        W::Call(linker.object_graph(Helper::ArrayMirror)),
        W::Else,
        W::LocalGet(name),
        W::Call(linker.object_graph(Helper::LinkedClass)),
        W::End,
    ]);
    Ok(())
}
