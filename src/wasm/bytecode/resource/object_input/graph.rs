//! Object-stream class descriptors and per-stream handles.

pub(in crate::wasm::bytecode) mod allocation;
pub(in crate::wasm::bytecode) mod array_values;
pub(in crate::wasm::bytecode) mod callback;
mod fatal;
pub(in crate::wasm::bytecode) mod fields;
mod filter;
mod handles;
mod pending;
pub(in crate::wasm::bytecode) mod named_fields;
mod platform;
pub(in crate::wasm::bytecode) mod proxy;
pub(in crate::wasm::bytecode) mod record;
mod wire_values;

use super::*;
use crate::wasm::bytecode::{
    Signature, Value, classes::OBJECT as OBJECT_TYPE, resource::serialization,
};

const TC_NULL: i32 = 0x70;
const TC_REFERENCE: i32 = 0x71;
const TC_CLASSDESC: i32 = 0x72;
const TC_OBJECT: i32 = 0x73;
const TC_STRING: i32 = 0x74;
const TC_ARRAY: i32 = 0x75;
const TC_CLASS: i32 = 0x76;
const TC_ENDBLOCKDATA: i32 = 0x78;
const TC_EXCEPTION: i32 = 0x7b;
const TC_LONGSTRING: i32 = 0x7c;
const TC_PROXYCLASSDESC: i32 = 0x7d;
const TC_ENUM: i32 = 0x7e;
const WIRE_CLASS: Builtin = Builtin::Serialization(serialization::Class::Wire);
const INVALID_CLASS: Builtin = Builtin::IoException(io::Class::InvalidClass);
const INVALID_OBJECT: Builtin = Builtin::IoException(io::Class::InvalidObject);
const HANDLES: u32 = 3;
const HANDLE_COUNT: u32 = 4;

const NAME: u32 = 0;
const UID: u32 = 1;
const COMPLETE: u32 = 2;
const SIGNATURES: u32 = 8;
const METADATA: u32 = 9;
const LOCAL_DESCRIPTOR: u32 = 10;
const STREAM_NAME: u32 = 11;
pub(in crate::wasm::bytecode) const WIRE_FIELDS: &[ValType] = &[
    PAYLOAD,
    ValType::I64,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
];

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Helper {
    Read,
    ReadBody,
    Check,
    Parent,
    Descriptor,
    Allocate,
    Schema,
    ValidateSchema,
    ReadValues,
    ReadSlot,
    HasReadCallbacks,
    ReadCallback,
    ReadExternal,
    InvokeReadCallback,
    SkipCustom,
    VisitValues,
    Apply,
    LinkedClass,
    ArrayMirror,
    ReadArray,
    ReadEnum,
    ReadText,
    BindDescriptor,
    ReadRecord,
    ConstructRecord,
    FindRecordField,
    Resolve,
    Substitute,
    ReadList(bool),
    ReadLinkedList,
    ReadTree(bool),
    ReadTreeRange,
    ReadSkipList(bool),
    ReadHashMap,
    ReadConcurrentHashMap,
    ReadHashtable,
    ReadIdentityHashMap,
    ReadEnumMap,
    ReadBigNumber(bool),
    ReadBitSet,
    ReadPriorityQueue,
    ReadCollSer,
    ReadArrayDeque,
    ReadArrayBlockingQueue,
    ReadLinkedQueue(platform::linked_queues::Kind),
    ReadHashSet,
    ReadVector,
    ReadFatal,
    DescriptorObject,
}

impl Helper {
    pub fn emit<R: Read + Seek>(self, linker: &mut Linker<R>) -> Result<(Signature, Body)> {
        let stream = linker.classes.load_builtin(STREAM);
        let wire = linker.builtin_instance(WIRE_CLASS);
        match self {
            Self::Check => filter::check(stream, linker),
            Self::Read | Self::ReadBody => Ok((
                Signature {
                    params: vec![Value::Ref(stream), Value::Int],
                    result: Some(Value::Ref(OBJECT_TYPE)),
                },
                if self == Self::Read {
                    filter::wrapped(stream, false, linker)
                } else {
                    read(stream, wire, linker)?
                },
            )),
            Self::Descriptor | Self::Parent => Ok((
                Signature {
                    params: vec![Value::Ref(stream)],
                    result: Some(Value::Ref(wire)),
                },
                if self == Self::Parent {
                    filter::wrapped(stream, true, linker)
                } else {
                    descriptor(stream, wire, linker)?
                },
            )),
            Self::Schema => fields::schema(stream, wire, linker),
            Self::ValidateSchema => fields::validate_schema(wire, linker),
            Self::ReadValues => callback::slots(stream, wire, linker),
            Self::ReadSlot => fields::read_slot(stream, wire, linker),
            Self::HasReadCallbacks => Ok(callback::has_callbacks(stream, wire, linker)),
            Self::InvokeReadCallback => Ok(callback::invoke(stream, wire, linker)),
            Self::ReadExternal => callback::read_external(stream, linker),
            Self::SkipCustom => callback::skip(stream, linker),
            Self::VisitValues => fields::visit(wire, linker),
            Self::ArrayMirror => array_values::resolve(linker),
            Self::ReadArray => array_values::read(stream, wire, linker),
            Self::ReadEnum => wire_values::read_enum(stream, wire, linker),
            Self::ReadText => wire_values::utf::read(stream, linker),
            Self::BindDescriptor => wire_values::bind(stream, wire, linker),
            Self::ReadRecord => record::read(stream, wire, linker),
            Self::FindRecordField => record::find_field(linker),
            Self::Resolve | Self::Substitute => {
                handles::resolve(stream, self == Self::Substitute, linker)
            }
            Self::ReadList(copy_on_write) => platform::read_list(stream, copy_on_write, linker),
            Self::ReadLinkedList => platform::read_linked_list(stream, linker),
            Self::ReadSkipList(range) => platform::read_skip_list(stream, range, linker),
            Self::ReadTreeRange => platform::read_tree_range(stream, linker),
            Self::ReadTree(map) => platform::read_tree(stream, map, linker),
            Self::ReadHashMap => platform::read_hash_map(stream, wire, linker),
            Self::ReadConcurrentHashMap => platform::read_concurrent_map(stream, wire, linker),
            Self::ReadHashtable => platform::read_hashtable(stream, wire, linker),
            Self::ReadIdentityHashMap => platform::read_identity_hash_map(stream, wire, linker),
            Self::ReadEnumMap => platform::read_enum_map(stream, linker),
            Self::ReadBigNumber(decimal) => platform::read_big_number(decimal, stream, wire, linker),
            Self::ReadBitSet => platform::read_bit_set(stream, wire, linker),
            Self::ReadPriorityQueue => platform::read_priority_queue(stream, wire, linker),
            Self::ReadCollSer => platform::read_coll_ser(stream, wire, linker),
            Self::ReadLinkedQueue(kind) => platform::linked_queues::read(kind, stream, wire, linker),
            Self::ReadArrayBlockingQueue => platform::read_array_blocking_queue(stream, linker),
            Self::ReadArrayDeque => platform::read_array_deque(stream, wire, linker),
            Self::ReadHashSet => platform::read_hash_set(stream, wire, linker),
            Self::ReadVector => platform::read_vector(stream, wire, linker),
            Self::ReadFatal => fatal::read(stream, linker),
            Self::DescriptorObject => named_fields::descriptor_object(wire, linker),
            Self::Allocate
            | Self::Apply
            | Self::LinkedClass
            | Self::ConstructRecord
            | Self::ReadCallback => {
                unreachable!("class dispatch is deferred")
            }
        }
    }
}

pub(super) fn reset(stream: u32, code: &mut Vec<W<'static>>) {
    put(stream, HANDLES, 0, [null()], code);
    put(stream, HANDLE_COUNT, 0, [W::I32Const(0)], code);
}

pub(super) fn start<R: Read + Seek>(
    input: u32,
    block: u32,
    mode: u32,
    result: u32,
    pending: u32,
    shared: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let stream = linker.classes.load_builtin(STREAM);
    field(block, block::MODE, input, code);
    code.push(W::LocalSet(mode));
    put(block, block::MODE, input, [W::I32Const(0)], code);
    let read = linker.object_graph(Helper::Read);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::I32Const(i32::from(!shared)),
        W::Call(read),
        W::LocalSet(result),
    ]);
    validation::finish(stream, pending, linker, code)?;
    restore_mode(input, block, mode, code);
    code.extend([W::LocalGet(result), W::Return]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(result));
    validation::clear_outer(stream, code);
    restore_mode(input, block, mode, code);
    code.extend([W::LocalGet(result), W::Throw(exceptions::TAG)]);
    Ok(())
}

fn restore_mode(input: u32, block: u32, mode: u32, code: &mut Vec<W<'static>>) {
    code.extend([W::LocalGet(mode), W::If(BlockType::Empty)]);
    block::resume(block, input, code);
    code.push(W::End);
}

// Internal field signatures and enum names are strings with normal handles,
// but do not participate in user substitution.
const METADATA_STRING: i32 = 2;

fn read<R: Read + Seek>(stream: u32, wire: u32, linker: &mut Linker<R>) -> Result<Body> {
    let (token, temporary, value, index, store, grown) = (2, 3, 4, 5, 6, 7);
    let mut code = Vec::new();
    let metadata = 8;
    code.extend([
        W::LocalGet(1),
        W::I32Const(METADATA_STRING),
        W::I32Eq,
        W::LocalTee(metadata),
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(1),
        W::End,
    ]);
    let substitute = linker.object_graph(Helper::Substitute);
    scalar(stream, 1, linker, &mut code)?;
    code.push(W::LocalSet(token));

    matches_token(token, TC_NULL, &mut code);
    code.extend([null(), W::Return, W::End]);

    matches_token(token, TC_REFERENCE, &mut code);
    handles::read(stream, index, value, Some(1), linker, &mut code)?;
    filter::reference(linker, &mut code);
    code.extend([
        W::LocalTee(value),
        W::RefTestNonNull(HeapType::Concrete(wire)),
        W::If(BlockType::Empty),
    ]);
    code.extend([
        W::LocalGet(value),
        W::Call(linker.object_graph(Helper::DescriptorObject)),
        W::Return,
        W::End,
        W::LocalGet(value),
        W::Return,
        W::End,
    ]);

    // A proxy descriptor can also occur as a standalone stream object.
    matches_token(token, TC_PROXYCLASSDESC, &mut code);
    field(stream, FRAMING, 0, &mut code);
    code.push(W::LocalSet(temporary));
    let block = linker.classes.load_builtin(BLOCK);
    block::restore_token(block, temporary, token, &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::Descriptor)),
        W::Call(linker.object_graph(Helper::DescriptorObject)),
        W::Return,
        W::End,
    ]);

    matches_token(token, TC_EXCEPTION, &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::ReadFatal)),
        W::Unreachable,
        W::End,
    ]);

    code.extend([
        W::LocalGet(token),
        W::I32Const(TC_STRING),
        W::I32Eq,
        W::LocalGet(token),
        W::I32Const(TC_LONGSTRING),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(token),
        W::I32Const(TC_LONGSTRING),
        W::I32Eq,
        W::Call(linker.object_graph(Helper::ReadText)),
        W::LocalSet(value),
    ]);
    handles::save(
        stream,
        value,
        Some(1),
        index,
        store,
        grown,
        linker,
        &mut code,
    )?;
    code.extend([
        W::LocalGet(metadata),
        W::If(BlockType::Empty),
        W::LocalGet(value),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::LocalGet(value),
        W::LocalGet(1),
        W::LocalGet(index),
        W::Call(substitute),
        W::Return,
        W::End,
    ]);

    matches_token(token, TC_ARRAY, &mut code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::Descriptor)),
    ]);
    // Save the handle index before nested array elements or the enum name.
    field(stream, HANDLE_COUNT, 0, &mut code);
    code.extend([
        W::LocalSet(index),
        W::Call(linker.object_graph(Helper::ReadArray)),
        W::LocalGet(1),
        W::LocalGet(index),
        W::Call(substitute),
        W::Return,
        W::End,
    ]);

    matches_token(token, TC_CLASS, &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::Descriptor)),
        W::LocalSet(temporary),
    ]);
    nonnull(temporary, linker, &mut code);
    field(wire, wire_values::MIRROR, temporary, &mut code);
    code.push(W::LocalSet(value));
    handles::save(
        stream,
        value,
        Some(1),
        index,
        store,
        grown,
        linker,
        &mut code,
    )?;
    code.extend([W::LocalGet(value), W::Return, W::End]);

    matches_token(token, TC_ENUM, &mut code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::Descriptor)),
    ]);
    // Save the handle index before nested array elements or the enum name.
    field(stream, HANDLE_COUNT, 0, &mut code);
    code.extend([
        W::LocalSet(index),
        W::Call(linker.object_graph(Helper::ReadEnum)),
        W::LocalGet(1),
        W::LocalGet(index),
        W::Call(substitute),
        W::Return,
        W::End,
    ]);

    matches_token(token, TC_OBJECT, &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::Descriptor)),
        W::LocalTee(temporary),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    fail(INVALID_CLASS, "null class descriptor", linker, &mut code);
    code.push(W::End);
    wire_values::check_object(wire, temporary, grown, linker, &mut code)?;
    field(stream, HANDLE_COUNT, 0, &mut code);
    code.push(W::LocalSet(index));
    if linker.classes.target_release() >= 16 {
        field(wire, wire_values::MIRROR, temporary, &mut code);
        code.extend([
            W::Call(virtual_call(Builtin::Class, "isRecord", "()Z", linker)?),
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(temporary),
            W::Call(linker.object_graph(Helper::ReadRecord)),
            W::LocalSet(value),
            W::LocalGet(0),
            W::LocalGet(value),
            W::LocalGet(1),
            W::LocalGet(index),
            W::Call(substitute),
            W::Return,
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(temporary),
        W::I32Const(1),
        W::Call(linker.object_graph(Helper::Allocate)),
        W::LocalSet(value),
    ]);
    // Both wrappers defer reading their nested object until a getter runs.
    // The nested stream opened later by get() must run the same checks.
    if linker.classes.target_release() >= 9 {
        use crate::wasm::bytecode::language::management::rmi::marshalled;
        use crate::wasm::bytecode::crypto;
        for (owner, slot) in [
            (marshalled::OWNER, marshalled::FILTER),
            (Builtin::Crypto(crypto::Class::SignedObject), crypto::SIGNED_OBJECT_FILTER),
        ] {
            let wrapper = linker.classes.load_builtin(owner);
            code.extend([
                W::LocalGet(value),
                W::RefTestNonNull(HeapType::Concrete(wrapper)),
                W::If(BlockType::Empty),
                W::LocalGet(value),
                cast(wrapper),
            ]);
            field(stream, FILTER, 0, &mut code);
            code.extend([
                W::StructSet {
                    struct_type_index: wrapper,
                    field_index: slot,
                },
                W::End,
            ]);
        }
    }
    handles::save(
        stream,
        value,
        Some(1),
        index,
        store,
        grown,
        linker,
        &mut code,
    )?;
    let frames = linker.classes.load("[Ljava/lang/Object;")?;
    pending::enter(stream, frames, value, store, &mut code);
    field(wire, wire_values::FLAGS, temporary, &mut code);
    code.extend([
        W::I32Const(serialization::SC_EXTERNALIZABLE),
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(value),
    ]);
    field(wire, wire_values::FLAGS, temporary, &mut code);
    code.extend([
        W::I32Const(serialization::SC_BLOCK_DATA),
        W::I32And,
        W::Call(linker.object_graph(Helper::ReadExternal)),
        W::Else,
    ]);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(temporary),
        W::LocalGet(value),
        W::LocalGet(0),
        W::LocalGet(temporary),
        W::LocalGet(value),
        W::Call(linker.object_graph(Helper::HasReadCallbacks)),
        W::Call(linker.object_graph(Helper::ReadValues)),
        W::LocalSet(temporary),
    ]);
    if linker.classes.target_release() > 8 {
        let visit = linker.object_graph(Helper::VisitValues);
        for mode in [fields::apply::CHECK, fields::apply::STORE] {
            code.extend([
                W::LocalGet(temporary),
                W::LocalGet(value),
                W::I32Const(mode),
                W::Call(visit),
            ]);
        }
    }
    code.push(W::End);
    pending::finish(stream, frames, store, grown, linker, &mut code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(value),
        W::LocalGet(1),
        W::LocalGet(index),
        W::Call(linker.object_graph(Helper::Resolve)),
        W::LocalSet(value),
        W::LocalGet(0),
        W::LocalGet(value),
        W::LocalGet(1),
        W::LocalGet(index),
        W::Call(substitute),
        W::Return,
        W::End,
    ]);

    fail(
        Builtin::UnsupportedOperationException,
        "Object stream token is not supported",
        linker,
        &mut code,
    );
    code.push(W::End);
    Ok(Body::new(
        [
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
        ],
        code,
    ))
}

pub(in crate::wasm::bytecode) fn resolve_class<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(
            serialization::DESCRIPTOR,
            "getName",
            "()Ljava/lang/String;",
            linker,
        )?),
    ]);
    wire_values::resolve_name(2, linker, code)?;
    Ok(vec![PAYLOAD])
}

// ObjectStreamClass permits package moves if the name after the last
// dot is unchanged. Keep STREAM_NAME for GetField.getObjectStreamClass()
// and use the resolved name for allocation and per-class field dispatch.
fn bind_resolved_name<R: Read + Seek>(
    wire: u32,
    descriptor: u32,
    mirror: u32,
    original: u32,
    resolved: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let equals = linker.string_equals();
    let last_dot = virtual_call(Builtin::String, "lastIndexOf", "(I)I", linker)?;
    let suffix = virtual_call(
        Builtin::String,
        "substring",
        "(I)Ljava/lang/String;",
        linker,
    )?;
    field(wire, STREAM_NAME, descriptor, code);
    code.extend([
        W::LocalTee(original),
        W::LocalGet(mirror),
        W::Call(virtual_call(
            Builtin::Class,
            "getName",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::LocalTee(resolved),
        W::Call(equals),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    for name in [original, resolved] {
        code.extend([
            W::LocalGet(name),
            W::LocalGet(name),
            W::I32Const(i32::from(b'.')),
            W::Call(last_dot),
            W::I32Const(1),
            W::I32Add,
            W::Call(suffix),
        ]);
    }
    code.extend([W::Call(equals), W::I32Eqz, W::If(BlockType::Empty)]);
    fail(
        INVALID_CLASS,
        "local class name incompatible with stream class name",
        linker,
        code,
    );
    code.push(W::End);
    put(wire, NAME, descriptor, [W::LocalGet(resolved)], code);
    code.push(W::End);
    Ok(())
}

fn descriptor<R: Read + Seek>(stream: u32, wire: u32, linker: &mut Linker<R>) -> Result<Body> {
    let (token, value, index, store, grown, parent) = (1, 2, 3, 4, 5, 6);
    let mut code = Vec::new();
    scalar(stream, 1, linker, &mut code)?;
    code.push(W::LocalSet(token));

    matches_token(token, TC_NULL, &mut code);
    code.extend([null(), W::Return, W::End]);

    matches_token(token, TC_REFERENCE, &mut code);
    handles::read(stream, index, value, None, linker, &mut code)?;
    filter::reference(linker, &mut code);
    code.extend([
        W::LocalTee(value),
        W::RefTestNonNull(HeapType::Concrete(wire)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    fail(
        CORRUPTED,
        "invalid class descriptor handle",
        linker,
        &mut code,
    );
    code.push(W::End);
    field(wire, COMPLETE, value, &mut code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    fail(
        CORRUPTED,
        "circular class descriptor reference",
        linker,
        &mut code,
    );
    code.extend([W::End, W::LocalGet(value), W::Return, W::End]);

    matches_token(token, TC_PROXYCLASSDESC, &mut code);
    proxy::read(stream, wire, linker, &mut code)?;
    code.push(W::Else);
    code.extend([
        W::LocalGet(token),
        W::I32Const(TC_CLASSDESC),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    fail(
        Builtin::UnsupportedOperationException,
        "Object stream class descriptor kind is not supported",
        linker,
        &mut code,
    );
    code.push(W::End);

    // Reserve the handle before running the override. Field type strings
    // and nested objects created by the hook share this handle sequence.
    code.extend([W::StructNewDefault(wire), W::LocalSet(value)]);
    handles::save(stream, value, None, index, store, grown, linker, &mut code)?;
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_class_function()),
        W::Call(linker.class_mirror(stream).1),
        W::RefEq,
        W::If(BlockType::Empty),
    ]);
    read_body(stream, wire, linker, &mut code)?;
    // The default reader resolves the wire name directly. A subclass
    // sees the returned descriptor before consuming class annotations.
    field(wire, NAME, value, &mut code);
    wire_values::resolve_name(store, linker, &mut code)?;
    code.extend([W::LocalSet(grown), W::Else]);
    read_override(stream, wire, linker, &mut code)?;
    let block = linker.classes.load_builtin(BLOCK);
    field(stream, FRAMING, 0, &mut code);
    code.push(W::LocalSet(store));
    block::resume(block, store, &mut code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(value),
        W::Call(linker.object_graph(Helper::DescriptorObject)),
        W::Call(protected(stream, "resolveClass", RESOLVE_CLASS, linker)?),
        W::LocalTee(grown),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    fail(
        Builtin::ClassNotFoundException,
        "null class",
        linker,
        &mut code,
    );
    code.push(W::End);
    bind_resolved_name(wire, value, grown, store, parent, linker, &mut code)?;
    // A retained resolveClass argument must stay unbound. Subsequent
    // readFields() calls expose the bound descriptor instead.
    put(wire, METADATA, value, [null()], &mut code);
    code.push(W::End);
    put(
        wire,
        wire_values::MIRROR,
        value,
        [W::LocalGet(grown)],
        &mut code,
    );
    code.push(W::End);
    let filtered = linker.classes.target_release() >= 9;
    if filtered {
        field(stream, FILTER, 0, &mut code);
        code.extend([
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::LocalGet(grown),
            W::I32Const(-1),
            W::Call(linker.object_graph(Helper::Check)),
            W::End,
        ]);
    }
    // Discard annotation blocks but deserialize embedded objects. A later
    // field can reference a handle first written by annotateClass.
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::LocalGet(0),
        W::Call(linker.object_graph(if filtered {
            Helper::Parent
        } else {
            Helper::Descriptor
        })),
        W::LocalSet(parent),
    ]);
    put(wire, fields::SUPER, value, [W::LocalGet(parent)], &mut code);
    // A generated proxy class has no wire name, UID or declared fields.
    // The proxy branch has already validated the resolved class and interfaces.
    code.extend([
        W::LocalGet(token),
        W::I32Const(TC_PROXYCLASSDESC),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::LocalGet(value),
        W::Call(linker.object_graph(Helper::BindDescriptor)),
        W::End,
    ]);
    put(wire, COMPLETE, value, [W::I32Const(1)], &mut code);
    code.extend([W::LocalGet(value), W::End]);
    Ok(Body::new(
        [
            ValType::I32,
            PAYLOAD,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            PAYLOAD,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            PAYLOAD,
        ],
        code,
    ))
}

// Slots 1 through 5 have the same types in both descriptor readers.
fn read_body<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (token, value, store, grown) = (1, 2, 4, 5);
    utf(linker, code);
    // Both the filter and the allocation dispatch use this descriptor.
    // Only translate class names, never field names or TC_STRING values.
    if linker.classes.servlet_namespace_remapped() {
        code.push(W::LocalSet(store));
        super::super::lookup::remap_name(store, false, linker, code)?;
        code.push(W::LocalGet(store));
    }
    code.push(W::LocalSet(store));
    for slot in [NAME, STREAM_NAME] {
        put(wire, slot, value, [W::LocalGet(store)], code);
    }
    let mut uid = Vec::new();
    raw(stream, 8, linker, &mut uid)?;
    put(wire, UID, value, uid, code);

    scalar(stream, 1, linker, code)?;
    code.extend([W::LocalTee(token), W::I32Eqz, W::I32Eqz]);
    let external = serialization::SC_EXTERNALIZABLE;
    let blocks = external | serialization::SC_BLOCK_DATA;
    for allowed in [
        wire_values::SERIALIZABLE,
        wire_values::SERIALIZABLE | wire_values::WRITE_METHOD,
        external,
        blocks,
        wire_values::ENUM | wire_values::SERIALIZABLE,
        wire_values::ENUM | external,
        wire_values::ENUM | blocks,
    ] {
        code.extend([
            W::LocalGet(token),
            W::I32Const(allowed),
            W::I32Ne,
            W::I32And,
        ]);
    }
    code.push(W::If(BlockType::Empty));
    fail(
        Builtin::UnsupportedOperationException,
        "Custom object stream data is not supported",
        linker,
        code,
    );
    code.push(W::End);
    put(wire, wire_values::FLAGS, value, [W::LocalGet(token)], code);
    code.extend([
        W::LocalGet(token),
        W::I32Const(wire_values::ENUM),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    field(wire, UID, value, code);
    code.extend([W::I64Eqz, W::I32Eqz, W::If(BlockType::Empty)]);
    wire_values::enum_header_error(stream, wire, value, None, grown, linker, code)?;
    code.extend([W::End, W::End]);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(value),
        W::Call(linker.object_graph(Helper::Schema)),
    ]);
    Ok(())
}

pub(super) fn read_descriptor<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let wire = linker.builtin_instance(WIRE_CLASS);
    code.extend([W::StructNewDefault(wire), W::LocalSet(2)]);
    read_body(stream, wire, linker, code)?;
    code.extend([
        W::LocalGet(2),
        W::Call(linker.object_graph(Helper::DescriptorObject)),
    ]);
    Ok(vec![ValType::I32, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD])
}

// An override may return a local lookup result instead of calling super.
// Copy its schema into this stream's reserved wire handle. Never bind or
// otherwise mutate the ObjectStreamClass supplied by application code.
fn read_override<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (value, desc, members, count, index, item) = (2, 8, 9, 10, 11, 12);
    let metadata = linker.builtin_instance(serialization::DESCRIPTOR);
    let member = linker.builtin_instance(serialization::MEMBER);
    let objects = linker.classes.load("[Ljava/lang/Object;")?;
    let bytes = linker.classes.load("[B")?;
    let array = linker.classes.load(serialization::FIELD_ARRAY)?;
    code.push(W::Block(BlockType::Empty));
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(0),
        W::Call(protected(
            stream,
            "readClassDescriptor",
            READ_DESCRIPTOR,
            linker,
        )?),
        W::LocalSet(desc),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    let missing = linker.classes.load_builtin(Builtin::ClassNotFoundException);
    code.extend([
        W::LocalTee(desc),
        W::RefTestNonNull(HeapType::Concrete(missing)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(desc),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
    exceptions::throw_with_field(
        linker.exception(INVALID_CLASS),
        W::LocalGet(desc),
        W::Call(concat::word("failed to read class descriptor", linker)),
        |c| c.push(null()),
        code,
    );
    code.push(W::End);
    nonnull(desc, linker, code);
    put(wire, METADATA, value, [W::LocalGet(desc)], code);
    let name = virtual_call(
        serialization::DESCRIPTOR,
        "getName",
        "()Ljava/lang/String;",
        linker,
    )?;
    for slot in [NAME, STREAM_NAME] {
        put(wire, slot, value, [W::LocalGet(desc), W::Call(name)], code);
    }
    let uid = virtual_call(
        serialization::DESCRIPTOR,
        "getSerialVersionUID",
        "()J",
        linker,
    )?;
    put(wire, UID, value, [W::LocalGet(desc), W::Call(uid)], code);
    let mut flags = Vec::new();
    field(metadata, serialization::WIRE_FLAGS, desc, &mut flags);
    put(wire, wire_values::FLAGS, value, flags, code);
    field(metadata, serialization::MEMBERS, desc, code);
    code.extend([
        W::LocalTee(members),
        cast(array),
        W::ArrayLen,
        W::LocalSet(count),
    ]);
    for (slot, ty) in [
        (fields::NAMES, objects),
        (fields::KINDS, bytes),
        (SIGNATURES, objects),
    ] {
        put(
            wire,
            slot,
            value,
            [W::LocalGet(count), W::ArrayNewDefault(ty)],
            code,
        );
    }
    fields::loop_over(index, count, code);
    let storage = linker
        .classes
        .reference_array()
        .expect("descriptor array storage");
    fields::array_get(members, storage, index, code);
    code.push(W::LocalSet(item));
    for (slot, ty, method) in [
        (
            fields::NAMES,
            objects,
            virtual_call(
                serialization::MEMBER,
                "getName",
                "()Ljava/lang/String;",
                linker,
            )?,
        ),
        (
            fields::KINDS,
            bytes,
            virtual_call(serialization::MEMBER, "getTypeCode", "()C", linker)?,
        ),
        (
            SIGNATURES,
            objects,
            serialization::persistent::field_signature(member, linker)?,
        ),
    ] {
        field(wire, slot, value, code);
        code.extend([
            cast(ty),
            W::LocalGet(index),
            W::LocalGet(item),
            W::Call(method),
            W::ArraySet(ty),
        ]);
    }
    fields::next(index, code);
    Ok(())
}

fn matches_token(token: u32, value: i32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(token),
        W::I32Const(value),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
}

fn scalar<R: Read + Seek>(
    stream: u32,
    width: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    raw(stream, width, linker, code)?;
    code.push(W::I32WrapI64);
    Ok(())
}

fn raw<R: Read + Seek>(
    stream: u32,
    width: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(stream, FRAMING, 0, code);
    code.extend([
        W::I32Const(width),
        W::Call(block_call(stream, "readRawScalar", "(I)J", linker)?),
    ]);
    Ok(())
}

fn utf<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(linker.object_graph(Helper::ReadText)),
    ]);
}
