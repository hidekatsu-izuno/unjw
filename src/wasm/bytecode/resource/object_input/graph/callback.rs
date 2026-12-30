//! Per-class readObject callbacks and the custom data boundary.
mod jmx;

use super::*;
use crate::wasm::bytecode::reflection::CLASS_ID;

const NOT_ACTIVE: Builtin = Builtin::IoException(io::Class::NotActive);
const QUERY: i32 = 0;
const INVOKE: i32 = 1;

pub(in crate::wasm::bytecode) struct Dispatch {
    stream: u32,
    wire: u32,
    mirror: u32,
}

impl Dispatch {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        Self {
            stream: linker.classes.load_builtin(STREAM),
            wire: linker.builtin_instance(WIRE_CLASS),
            mirror: linker.builtin_instance(Builtin::Class),
        }
    }

    pub fn emit(self, targets: &[(u32, u32)]) -> (Signature, Body) {
        let mut code = Vec::new();
        let (mirror, id) = (4, 5);
        if !targets.is_empty() {
            field(self.wire, wire_values::MIRROR, 1, &mut code);
            code.extend([W::LocalTee(mirror), W::RefIsNull, W::If(BlockType::Empty)]);
            code.extend([W::I32Const(0), W::Return, W::End]);
            field(self.mirror, CLASS_ID, mirror, &mut code);
            code.push(W::LocalSet(id));
            for &(class, callback) in targets {
                code.extend([
                    W::LocalGet(id),
                    W::I32Const(class as i32),
                    W::I32Eq,
                    W::LocalGet(2),
                    W::RefTestNonNull(HeapType::Concrete(class)),
                    W::I32And,
                    W::If(BlockType::Empty),
                    W::LocalGet(3),
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::LocalGet(0),
                    W::Call(callback),
                    W::End,
                    W::I32Const(1),
                    W::Return,
                    W::End,
                ]);
            }
        }
        code.extend([W::I32Const(0), W::End]);
        (
            Signature {
                params: vec![
                    Value::Ref(self.stream),
                    Value::Ref(self.wire),
                    Value::Ref(OBJECT_TYPE),
                    Value::Int,
                ],
                result: Some(Value::Int),
            },
            Body::new([PAYLOAD, ValType::I32], code),
        )
    }
}

pub(super) fn has_callbacks<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> (Signature, Body) {
    let mut code = vec![W::Loop(BlockType::Empty)];
    field(wire, fields::SUPER, 1, &mut code);
    code.extend([
        W::LocalTee(3),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::I32Const(QUERY),
        W::Call(linker.object_graph(Helper::ReadCallback)),
        W::If(BlockType::Empty),
        W::I32Const(1),
        W::Return,
        W::End,
        W::LocalGet(3),
        W::LocalSet(1),
        W::Br(0),
        W::End,
        W::Unreachable,
        W::End,
    ]);
    (
        Signature {
            params: vec![
                Value::Ref(stream),
                Value::Ref(wire),
                Value::Ref(OBJECT_TYPE),
            ],
            result: Some(Value::Int),
        },
        Body::new([PAYLOAD], code),
    )
}

pub(super) fn slots<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let (parent, slot_value, flags) = (4, 5, 6);
    let slot = linker.builtin_instance(fields::SLOT);
    let mut code = vec![
        W::LocalGet(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        null(),
        W::Return,
        W::End,
        W::LocalGet(0),
    ];
    field(wire, fields::SUPER, 1, &mut code);
    code.extend([
        W::LocalGet(2),
        W::LocalGet(3),
        W::Call(linker.object_graph(Helper::ReadValues)),
        W::LocalSet(parent),
    ]);
    use crate::wasm::bytecode::collections::Class as Collection;
    use serialization::platform::{BIG_DECIMAL, BIG_INTEGER};
    let collections = [
        (Collection::ArrayList, Helper::ReadList(false)),
        (Collection::CopyOnWriteArrayList, Helper::ReadList(true)),
        (Collection::LinkedList, Helper::ReadLinkedList),
        (Collection::ConcurrentSkipListMap, Helper::ReadSkipList(false)),
        (Collection::SkipListSubMap, Helper::ReadSkipList(true)),
        (Collection::TreeMap, Helper::ReadTree(true)),
        (Collection::TreeMapRange, Helper::ReadTreeRange),
        (Collection::TreeSet, Helper::ReadTree(false)),
        (Collection::HashMap, Helper::ReadHashMap),
        (Collection::ConcurrentHashMap, Helper::ReadConcurrentHashMap),
        (Collection::Hashtable, Helper::ReadHashtable),
        (Collection::IdentityHashMap, Helper::ReadIdentityHashMap),
        (Collection::EnumMap, Helper::ReadEnumMap),
        (Collection::BitSet, Helper::ReadBitSet),
        (Collection::PriorityQueue, Helper::ReadPriorityQueue),
        (Collection::CollSer, Helper::ReadCollSer),
        (Collection::ArrayDeque, Helper::ReadArrayDeque),
        (Collection::HashSet, Helper::ReadHashSet),
        (Collection::Vector, Helper::ReadVector),
    ]
    .into_iter()
    .map(|(class, read)| (Builtin::Collections(class), read));
    let other_builtins = [
        (Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::ArrayBlockingQueue), Helper::ReadArrayBlockingQueue),
        (BIG_INTEGER, Helper::ReadBigNumber(false)),
        (BIG_DECIMAL, Helper::ReadBigNumber(true)),
    ];
    use super::platform::linked_queues::Kind;
    let queues = [Kind::Deque, Kind::BlockingDeque, Kind::Queue, Kind::Transfer, Kind::BlockingQueue]
        .into_iter()
        .map(|kind| (kind.builtin(), Helper::ReadLinkedQueue(kind)));
    for (class, read) in collections.chain(other_builtins).chain(queues) {
        if class == Builtin::Collections(Collection::CollSer) && linker.classes.target_release() < 9 {
            continue;
        }
        let class = linker.classes.load_builtin(class);
        field(wire, wire_values::MIRROR, 1, &mut code);
        code.extend([
            W::Call(linker.class_mirror(class).1),
            W::RefEq,
            W::LocalGet(2),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(0),
        ]);
        if matches!(
            read,
            Helper::ReadHashMap
                | Helper::ReadConcurrentHashMap
                | Helper::ReadHashtable
                | Helper::ReadIdentityHashMap
                | Helper::ReadBigNumber(_)
                | Helper::ReadBitSet
                | Helper::ReadPriorityQueue
                | Helper::ReadCollSer
                | Helper::ReadLinkedQueue(_)
                | Helper::ReadArrayDeque
                | Helper::ReadHashSet
                | Helper::ReadVector
        ) {
            code.push(W::LocalGet(1));
        }
        code.extend([
            W::LocalGet(2),
            W::Call(linker.object_graph(read)),
        ]);
        if matches!(read, Helper::ReadArrayBlockingQueue) {
            field(wire, wire_values::FLAGS, 1, &mut code);
            code.extend([
                W::I32Const(wire_values::WRITE_METHOD),
                W::I32And,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(linker.object_graph(Helper::SkipCustom)),
                W::End,
            ]);
        }
        code.extend([
            W::LocalGet(parent),
            W::Return,
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::I32Const(QUERY),
        W::Call(linker.object_graph(Helper::ReadCallback)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(linker.object_graph(Helper::InvokeReadCallback)),
        W::LocalGet(parent),
        W::LocalSet(slot_value),
        W::Else,
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(parent),
        W::Call(linker.object_graph(Helper::ReadSlot)),
        W::LocalSet(slot_value),
        W::LocalGet(3),
        W::If(BlockType::Empty),
    ]);
    if linker.classes.target_release() > 8 {
        commit(slot_value, 2, linker, &mut code);
    }
    code.extend([null(), W::LocalSet(slot_value), W::End, W::End]);
    // ObjectName has no persistent fields. Its custom data is a single String.
    let mut locals = vec![PAYLOAD, PAYLOAD, ValType::I32];
    if let Some(class) = linker
        .classes
        .loaded(serialization::platform::OBJECT_NAME.name())
    {
        use crate::wasm::{
            archive_runtime::Import,
            bytecode::{arrays::ARRAY_HEAP, standard},
        };
        let handle = 7;
        locals.push(ValType::Ref(wasm_encoder::RefType::EXTERNREF));
        let string = linker.runtime_string();
        field(wire, wire_values::MIRROR, 1, &mut code);
        code.extend([
            W::Call(linker.class_mirror(class).1),
            W::RefEq,
            W::LocalGet(2),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::I32And,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::I32Const(0),
            W::Call(linker.object_graph(Helper::Read)),
            W::LocalTee(slot_value),
            W::RefTestNonNull(HeapType::Concrete(string)),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        fail(
            INVALID_OBJECT,
            "Expected ObjectName string",
            linker,
            &mut code,
        );
        code.extend([W::End, W::LocalGet(slot_value)]);
        code.extend(standard::backing(string, linker.classes.load("[C")?));
        code.extend([
            W::RefNull(ARRAY_HEAP),
            W::Call(linker.import(Import::JmxNameParse)),
            W::LocalTee(handle),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        fail(INVALID_OBJECT, "Invalid ObjectName", linker, &mut code);
        code.extend([
            W::End,
            W::LocalGet(2),
            cast(class),
            W::LocalGet(handle),
            W::StructSet {
                struct_type_index: class,
                field_index: 0,
            },
            W::LocalGet(parent),
            W::LocalSet(slot_value),
            W::End,
        ]);
    }
    if let Some(class) = linker
        .classes
        .loaded(serialization::platform::ICC_PROFILE.name())
    {
        use crate::wasm::bytecode::{instant::static_call, resource::serialization::platform};
        let name = 4 + locals.len() as u32;
        let data = name + 1;
        locals.extend([PAYLOAD, PAYLOAD]);
        let string = linker.runtime_string();
        let bytes = linker.classes.load("[B")?;
        field(wire, wire_values::MIRROR, 1, &mut code);
        code.extend([
            W::Call(linker.class_mirror(class).1),
            W::RefEq,
            W::LocalGet(2),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        for (slot, ty) in [(name, string), (data, bytes)] {
            code.extend([
                W::LocalGet(0),
                W::I32Const(0),
                W::Call(linker.object_graph(Helper::Read)),
                W::LocalTee(slot),
                W::RefTestNullable(HeapType::Concrete(ty)),
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            fail(
                INVALID_OBJECT,
                "Invalid ICC Profile Data",
                linker,
                &mut code,
            );
            code.push(W::End);
        }
        let lookup = static_call(
            class,
            platform::ICC_PROFILE,
            "getInstance",
            "(I)Ljava/awt/color/ICC_Profile;",
            linker,
        )?;
        let load = static_call(
            class,
            platform::ICC_PROFILE,
            "getInstance",
            "([B)Ljava/awt/color/ICC_Profile;",
            linker,
        )?;
        code.extend([
            W::LocalGet(2),
            cast(class),
            W::Block(BlockType::Result(PAYLOAD)),
            W::LocalGet(name),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        for (label, _, id) in platform::ICC_NAMES {
            code.extend([
                W::LocalGet(name),
                W::Call(concat::word(label, linker)),
                W::Call(linker.string_equals()),
                W::If(BlockType::Empty),
                W::I32Const(id),
                W::Call(lookup),
                W::Br(2),
                W::End,
            ]);
        }
        code.extend([
            W::End,
            W::LocalGet(data),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        fail(
            INVALID_OBJECT,
            "Invalid ICC Profile Data",
            linker,
            &mut code,
        );
        code.extend([
            W::End,
            W::LocalGet(data),
            W::Call(load),
            W::End,
            W::StructSet {
                struct_type_index: class,
                field_index: platform::ICC_RESOLVED,
            },
            W::End,
        ]);
    }
    use crate::wasm::bytecode::language::management::jmx::{
        metadata::{PRINCIPAL, REMOTE_NOTIFICATIONS, SERVICE_URL},
        openmbean::wire as open_wire, relation::notification,
    };
    let scratch = 4 + locals.len() as u32;
    for kind in open_wire::RESTORE
        .into_iter()
        .chain(REMOTE_NOTIFICATIONS)
        .chain([
            Builtin::ValueRange,
            PRINCIPAL,
            SERVICE_URL,
            serialization::platform::RELATION_NOTIFICATION,
        ])
    {
        let Some(class) = linker.classes.loaded(kind.name()) else {
            continue;
        };
        // Apply pending superclass fields before restoring transient state.
        field(wire, wire_values::MIRROR, 1, &mut code);
        code.extend([
            W::Call(linker.class_mirror(class).1),
            W::RefEq,
            W::LocalGet(2),
            W::RefTestNonNull(HeapType::Concrete(class)),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        if linker.classes.target_release() > 8 {
            code.extend([W::LocalGet(3), W::I32Eqz, W::If(BlockType::Empty)]);
            commit(slot_value, 2, linker, &mut code);
            code.extend([null(), W::LocalSet(slot_value), W::End]);
        }
        if kind == Builtin::ValueRange {
            // ValueRange.readObject checks the three original invariants,
            // including on releases where the factory applies stricter checks.
            for (left, right, message) in [
                (
                    0,
                    1,
                    "Smallest minimum value must be less than largest minimum value",
                ),
                (
                    2,
                    3,
                    "Smallest maximum value must be less than largest maximum value",
                ),
                (1, 3, "Minimum value must be less than maximum value"),
            ] {
                field(class, left, 2, &mut code);
                field(class, right, 2, &mut code);
                code.extend([W::I64GtS, W::If(BlockType::Empty)]);
                fail(INVALID_OBJECT, message, linker, &mut code);
                code.push(W::End);
            }
        } else if kind == PRINCIPAL {
            field(class, 0, 2, &mut code);
            code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
            fail(INVALID_OBJECT, "illegal null input", linker, &mut code);
            code.push(W::End);
        } else if kind == SERVICE_URL {
            locals.resize(scratch as usize - 4 + 1, PAYLOAD);
            jmx::restore_service_url(class, 2, scratch, linker, &mut code)?;
        } else if REMOTE_NOTIFICATIONS.contains(&kind) {
            jmx::restore_notification(kind, class, 2, linker, &mut code)?;
        } else if kind == serialization::platform::RELATION_NOTIFICATION {
            locals.resize(scratch as usize - 4 + 3, PAYLOAD);
            notification::restore(class, 2, scratch, linker, &mut code)?;
        } else {
            locals.resize(scratch as usize - 4 + 1, PAYLOAD);
            open_wire::restore(kind, class, 2, scratch, linker, &mut code)?;
        }
        code.push(W::End);
    }
    use serialization::platform::component;
    for owner in [component::BASE_CLASS, component::CONTAINER, component::LABEL,
                  component::BUTTON, component::CHECKBOX, component::BAR] {
        let Some(class) = linker.classes.loaded(owner.name()) else { continue };
        field(wire, wire_values::MIRROR, 1, &mut code);
        code.extend([
            W::Call(linker.class_mirror(class).1), W::RefEq,
            W::LocalGet(2), W::RefTestNonNull(HeapType::Concrete(class)), W::I32And,
            W::If(BlockType::Empty),
        ]);
        if linker.classes.target_release() > 8 {
            code.extend([W::LocalGet(3), W::I32Eqz, W::If(BlockType::Empty)]);
            commit(slot_value, 2, linker, &mut code);
            code.extend([null(), W::LocalSet(slot_value), W::End]);
        }
        if matches!(owner, component::LABEL | component::BUTTON | component::CHECKBOX | component::BAR) {
            component::check_display(class, linker, &mut code)?;
        }
        if !component::groups(owner).is_empty() {
            let key = 4 + locals.len() as u32;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            component_data(class, owner, key, linker, &mut code)?;
        }
        code.push(W::End);
    }
    jmx::descriptors(stream, wire, linker, &mut locals, &mut code)?;
    field(wire, wire_values::FLAGS, 1, &mut code);
    code.extend([
        W::I32Const(wire_values::WRITE_METHOD),
        W::I32And,
        W::LocalTee(flags),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
        W::LocalGet(slot_value),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![
                Value::Ref(stream),
                Value::Ref(wire),
                Value::Ref(OBJECT_TYPE),
                Value::Int,
            ],
            result: Some(Value::Ref(slot)),
        },
        Body::new(locals, code),
    ))
}

pub(super) fn invoke<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> (Signature, Body) {
    let (input, old_desc, old_object, failure) = (3, 4, 5, 6);
    let block = linker.classes.load_builtin(BLOCK);
    let mut code = Vec::new();
    field(stream, FRAMING, 0, &mut code);
    code.push(W::LocalSet(input));
    field(stream, ACTIVE_DESC, 0, &mut code);
    code.push(W::LocalSet(old_desc));
    field(stream, ACTIVE_OBJECT, 0, &mut code);
    code.push(W::LocalSet(old_object));
    put(stream, ACTIVE_DESC, 0, [W::LocalGet(1)], &mut code);
    put(stream, ACTIVE_OBJECT, 0, [W::LocalGet(2)], &mut code);
    block::resume(block, input, &mut code);
    exceptions::open_catch(&mut code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::I32Const(INVOKE),
        W::Call(linker.object_graph(Helper::ReadCallback)),
        W::Drop,
    ]);
    restore(stream, block, input, old_desc, old_object, &mut code);
    field(wire, wire_values::FLAGS, 1, &mut code);
    code.extend([
        W::I32Const(wire_values::WRITE_METHOD),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    put(block, block::MODE, input, [W::I32Const(0)], &mut code);
    code.extend([W::End, W::Return]);
    exceptions::close_catch(&mut code);
    code.push(W::LocalSet(failure));
    restore(stream, block, input, old_desc, old_object, &mut code);
    code.extend([W::LocalGet(failure), W::Throw(exceptions::TAG), W::End]);
    (
        Signature {
            params: vec![
                Value::Ref(stream),
                Value::Ref(wire),
                Value::Ref(OBJECT_TYPE),
            ],
            result: None,
        },
        Body::new([PAYLOAD; 4], code),
    )
}

fn restore(
    stream: u32,
    block: u32,
    input: u32,
    old_desc: u32,
    old_object: u32,
    code: &mut Vec<W<'static>>,
) {
    put(stream, ACTIVE_DESC, 0, [W::LocalGet(old_desc)], code);
    put(stream, ACTIVE_OBJECT, 0, [W::LocalGet(old_object)], code);
    put(
        block,
        block::DEFAULT_DATA_END,
        input,
        [W::I32Const(0)],
        code,
    );
}

pub(super) fn skip<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let (input, token) = (1, 2);
    let block = linker.classes.load_builtin(BLOCK);
    let mut code = Vec::new();
    field(stream, FRAMING, 0, &mut code);
    code.extend([W::LocalSet(input), W::Loop(BlockType::Empty)]);
    field(block, block::MODE, input, &mut code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(input),
        W::I64Const(i64::MAX),
        W::Call(block_call(stream, "skip", "(J)J", linker)?),
        W::Drop,
    ]);
    put(block, block::MODE, input, [W::I32Const(0)], &mut code);
    code.extend([
        W::End,
        W::LocalGet(input),
        W::Call(block_call(stream, "peekRaw", SINGLE, linker)?),
        W::LocalSet(token),
    ]);
    matches_token(token, TC_ENDBLOCKDATA, &mut code);
    block::consume_peek(block, input, &mut code);
    code.extend([W::Return, W::End]);
    code.extend([
        W::LocalGet(token),
        W::I32Const(0x77),
        W::I32Eq,
        W::LocalGet(token),
        W::I32Const(0x7a),
        W::I32Eq,
        W::I32Or,
        W::If(BlockType::Empty),
    ]);
    block::resume(block, input, &mut code);
    code.extend([
        W::Else,
        W::LocalGet(0),
        W::I32Const(0),
        W::Call(linker.object_graph(Helper::Read)),
        W::Drop,
        W::End,
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream)],
            result: None,
        },
        Body::new([PAYLOAD, ValType::I32], code),
    ))
}

pub(in crate::wasm::bytecode) fn read_fields<R: Read + Seek>(
    stream: u32,
    named: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (descriptor, object, input, value) = (1, 2, 3, 4);
    let wire = linker.builtin_instance(WIRE_CLASS);
    let block = linker.classes.load_builtin(BLOCK);
    field(stream, ACTIVE_DESC, 0, code);
    code.extend([
        W::LocalTee(descriptor),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    fail(NOT_ACTIVE, "not in call to readObject", linker, code);
    code.push(W::End);
    field(stream, ACTIVE_OBJECT, 0, code);
    code.extend([W::LocalTee(object), W::RefIsNull, W::If(BlockType::Empty)]);
    fail(
        NOT_ACTIVE,
        "not in readObject invocation or fields already read",
        linker,
        code,
    );
    code.push(W::End);
    put(stream, ACTIVE_OBJECT, 0, [null()], code);
    field(stream, FRAMING, 0, code);
    code.push(W::LocalSet(input));
    block::buffered(block, input, code);
    code.extend([W::I32Const(0), W::I32GtS, W::If(BlockType::Empty)]);
    fail(
        Builtin::IllegalStateException,
        "unread block data",
        linker,
        code,
    );
    code.push(W::End);
    put(block, block::MODE, input, [W::I32Const(0)], code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(descriptor),
        if named { null() } else { W::LocalGet(object) },
        null(),
        W::Call(linker.object_graph(Helper::ReadSlot)),
        W::LocalSet(value),
    ]);
    if !named && linker.classes.target_release() > 8 {
        commit(value, object, linker, code);
    }
    block::resume(block, input, code);
    field(wire, wire_values::FLAGS, descriptor, code);
    code.extend([W::I32Const(wire_values::WRITE_METHOD), W::I32And, W::I32Eqz]);
    code.push(W::LocalSet(value + 1));
    put(
        block,
        block::DEFAULT_DATA_END,
        input,
        [W::LocalGet(value + 1)],
        code,
    );
    if named {
        code.push(W::LocalGet(value));
    }
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

pub(super) fn commit<R: Read + Seek>(
    slot: u32,
    object: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let visit = linker.object_graph(Helper::VisitValues);
    for mode in [fields::apply::CHECK, fields::apply::STORE] {
        code.extend([
            W::LocalGet(slot),
            W::LocalGet(object),
            W::I32Const(mode),
            W::Call(visit),
        ]);
    }
}

pub(super) fn read_external<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let (input, previous, failure) = (3, 4, 5);
    let block = linker.classes.load_builtin(BLOCK);
    let read = virtual_call(
        serialization::EXTERNALIZABLE,
        "readExternal",
        "(Ljava/io/ObjectInput;)V",
        linker,
    )?;
    let mut code = Vec::new();
    field(stream, FRAMING, 0, &mut code);
    code.extend([W::LocalSet(input), W::LocalGet(2), W::If(BlockType::Empty)]);
    block::resume(block, input, &mut code);
    code.push(W::End);
    field(stream, ACTIVE_DESC, 0, &mut code);
    code.push(W::LocalSet(previous));
    put(stream, ACTIVE_DESC, 0, [null()], &mut code);
    exceptions::open_catch(&mut code);
    code.extend([W::LocalGet(1), W::LocalGet(0), W::Call(read)]);
    put(stream, ACTIVE_DESC, 0, [W::LocalGet(previous)], &mut code);
    // Only protocol 2 delimits custom data. Protocol 1 must consume it exactly.
    code.extend([
        W::LocalGet(2),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
        W::Return,
    ]);
    exceptions::close_catch(&mut code);
    code.push(W::LocalSet(failure));
    put(stream, ACTIVE_DESC, 0, [W::LocalGet(previous)], &mut code);
    code.extend([W::LocalGet(failure), W::Throw(exceptions::TAG), W::End]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(OBJECT_TYPE), Value::Int],
            result: None,
        },
        Body::new([PAYLOAD; 3], code),
    ))
}

// Component.writeObject appends keyed listeners in three null-terminated
// groups. Reading through add...Listener also restores browser subscriptions.
fn component_data<R: Read + Seek>(
    class: u32, owner: Builtin, key: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>,
) -> Result<()> {
    use serialization::platform::component;
    use W::*;
    let listener = key + 1;
    let tmp = key + 2;
    let read = linker.object_graph(Helper::Read);
    let equals = linker.string_equals();
    let string = linker.runtime_string();
    let groups = component::groups(owner);
    for (index, group) in groups.iter().enumerate() {
        code.extend([Block(BlockType::Empty), Loop(BlockType::Empty), LocalGet(0), I32Const(0),
            Call(read), LocalTee(key), RefIsNull, BrIf(1), LocalGet(key)]);
        linker.checked_cast(string, tmp, code);
        code.extend([LocalSet(key), LocalGet(0), I32Const(0), Call(read), LocalSet(listener)]);
        for &(label, _, stem) in *group {
            let listener_name = format!("java/awt/event/{stem}Listener");
            let ty = linker.classes.load(&listener_name)?;
            let add = virtual_call(owner, &format!("add{stem}Listener"), &format!("(L{listener_name};)V"), linker)?;
            code.extend([LocalGet(key), Call(concat::word(label, linker)), Call(equals),
                If(BlockType::Empty), LocalGet(2), LocalGet(listener)]);
            linker.checked_cast(ty, tmp, code);
            code.extend([Call(add), Br(1), End]);
        }
        code.extend([Br(0), End, End]);
        if owner == component::CONTAINER {
            let ty = linker.classes.load_builtin(component::POLICY_CLASS);
            code.extend([LocalGet(0), I32Const(0), Call(read), LocalTee(tmp),
                RefTestNonNull(HeapType::Concrete(ty)), If(BlockType::Empty)]);
            put(class, component::POLICY_SLOT, 2, [LocalGet(tmp)], code);
            code.push(End);
        } else if owner == component::BASE_CLASS && index == 0 {
            let ty = linker.classes.load_builtin(component::DIRECTION);
            code.extend([LocalGet(0), I32Const(0), Call(read)]);
            linker.checked_cast(ty, tmp, code);
            code.push(LocalSet(tmp));
            put(class, component::DIRECTION_SLOT, 2, [LocalGet(tmp)], code);
        }
    }
    Ok(())
}
