//! Write Java field layouts for supported platform objects.
mod jmx;

mod array_deques;
mod big_numbers;
mod bit_sets;
mod enum_maps;
mod hash_maps;
mod hash_sets;
mod hashtables;
mod identity_maps;
mod linked_queues;
mod lists;
mod priority_queues;
mod trees;
mod vectors;

use super::*;
use crate::wasm::bytecode::{
    desktop::{color_space, font, metrics, numeric},
    collections::Class as Collection, exceptions, language::management::rmi::wire::Projection,
    resource::serialization::platform, stack_trace,
};

const TRACE_ARRAY: &str = "[Ljava/lang/StackTraceElement;";
const OBJECTS: &str = "[Ljava/lang/Object;";

pub(super) fn fields<R: Read + Seek>(
    stream: u32,
    target: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let builtin = linker
        .classes
        .builtin(target)
        .expect("platform stream class");
    // TransformAttribute.writeObject materializes its null identity snapshot
    // on the original object before writing the default field data.
    if builtin == platform::TRANSFORM_ATTRIBUTE {
        field(target, 0, 1, code);
        code.extend([
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            cast(target),
            W::LocalGet(1),
            W::Call(virtual_call(builtin, "getTransform", "()Ljava/awt/geom/AffineTransform;", linker)?),
            W::StructSet { struct_type_index: target, field_index: 0 },
            W::End,
        ]);
    }
    if builtin == color_space::ICC {
        color_space::prepare_stream(target, 1, linker, code)?;
    }
    if builtin == numeric::CLASS {
        numeric::prepare_stream(target, 1, code);
    }
    let blocking = builtin == Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::LinkedBlockingDeque);
    if blocking {
        // Hold the same lock across defaultWriteObject and the element sequence.
        use crate::wasm::bytecode::concurrent::linked_blocking_deque::MUTEX;
        field(target, MUTEX, 1, code);
        code.extend([
            W::LocalTee(3),
            W::Call(virtual_call(platform::REENTRANT_LOCK, "lock", "()V", linker)?),
        ]);
        exceptions::open_catch(code);
    }
    use crate::wasm::bytecode::concurrent::Class::{ReentrantReadWriteLock, ReadLock, ThreadLocalRandom, WriteLock};
    match builtin {
        Builtin::Concurrent(ThreadLocalRandom) => {
            // Capture the calling thread's state without advancing the generator.
            let thread = linker.classes.load_builtin(Builtin::Thread);
            primitive(stream, b'Z', [W::I32Const(1)], linker, code)?;
            let seed = [
                W::Call(linker.current_thread()),
                cast(thread),
                W::StructGet {
                    struct_type_index: thread,
                    field_index: crate::wasm::bytecode::threads::RANDOM_SEED,
                },
            ];
            primitive(stream, b'J', seed, linker, code)?;
            tag(stream, TC_ENDBLOCKDATA, linker, code)?;
            Ok(vec![])
        }
        Builtin::Concurrent(ReentrantReadWriteLock | ReadLock | WriteLock) => {
            linked_queues::read_write_lock(builtin, target, linker, code)
        }
        Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::LinkedBlockingQueue) => {
            linked_queues::blocking_queue(stream, target, linker, code)
        }
        Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::PriorityBlockingQueue) => {
            priority_queues::write_blocking(stream, target, linker, code)
        }
        Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::SynchronousQueue) => {
            linked_queues::synchronous(stream, target, linker, code)
        }
        Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::ArrayBlockingQueue) => {
            array_deques::write_blocking(stream, target, linker, code)
        }
        platform::BIG_INTEGER => big_numbers::write_integer(stream, target, linker, code),
        platform::REENTRANT_LOCK | Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::LockCondition) => {
            linked_queues::synchronizer(builtin, target, linker, code)
        }
        platform::ICC_PROFILE => {
            use crate::wasm::bytecode::{concat,link::NULL_REF};
            // ICC_Profile.writeObject writes the version and two objects.
            // Singletons use a symbolic name, ordinary profiles carry bytes.
            primitive(stream,b'I',[W::I32Const(1)],linker,code)?;
            code.push(W::Block(BlockType::Empty));
            for (name,key,_) in platform::ICC_NAMES {
                let global=linker.object_constant(builtin,key).index;
                code.extend([W::LocalGet(1),W::GlobalGet(global),W::RefEq,W::If(BlockType::Empty)]);
                write_member([W::Call(concat::word(name,linker))],linker,code);
                write_member([W::RefNull(NULL_REF)],linker,code);
                code.extend([W::Br(1),W::End]);
            }
            write_member([W::RefNull(NULL_REF)],linker,code);
            let data=virtual_call(builtin,"getData","()[B",linker)?;
            write_member([W::LocalGet(1),W::Call(data)],linker,code);
            code.push(W::End);
            tag(stream, TC_ENDBLOCKDATA, linker, code)?;
            Ok(vec![])
        }
        platform::OBJECT_NAME => {
            // ObjectName writes its original property order, even for a subclass
            // overriding toString(). Invoke the platform implementation directly.
            let method = MethodRef {
                class: builtin.name().into(),
                name: "toString".into(),
                descriptor: "()Ljava/lang/String;".into(),
            };
            let (text, _) = linker.special_call(target, &method, false)?;
            write_member(vec![W::LocalGet(1), W::Call(text)], linker, code);
            tag(stream, TC_ENDBLOCKDATA, linker, code)?;
            Ok(vec![])
        }
        Builtin::Throwable => throwable(stream, target, linker, code),
        Builtin::Collections(Collection::ArrayList) => lists::array(stream, target, linker, code),
        Builtin::Collections(Collection::CopyOnWriteArrayList) => lists::copy_on_write(stream, target, linker, code),
        Builtin::Collections(Collection::LinkedList) => lists::linked(stream, target, linker, code),
        Builtin::Collections(Collection::ConcurrentSkipListMap) => trees::skip_list(stream, target, linker, code),
        Builtin::Collections(Collection::SkipListSubMap) => trees::range(stream, target, true, linker, code),
        Builtin::Collections(Collection::ConcurrentSkipListSet) => trees::skip_set(target, linker, code),
        Builtin::Collections(Collection::TreeMapRange) => trees::range(stream, target, false, linker, code),
        Builtin::Collections(Collection::TreeMap) => trees::write(stream, target, true, linker, code),
        Builtin::Collections(Collection::TreeSet) => trees::write(stream, target, false, linker, code),
        Builtin::Collections(Collection::HashMap | Collection::ConcurrentHashMap) => {
            hash_maps::write(stream, target, linker, code)
        }
        Builtin::Collections(Collection::Hashtable) => hashtables::write(stream, target, linker, code),
        Builtin::Collections(Collection::IdentityHashMap) => {
            identity_maps::write(stream, target, linker, code)
        }
        Builtin::Collections(Collection::EnumMap) => enum_maps::write(stream, target, linker, code),
        Builtin::Collections(Collection::BitSet) => bit_sets::write(stream, target, linker, code),
        Builtin::Collections(Collection::PriorityQueue) => priority_queues::write(stream, target, linker, code),
        Builtin::Collections(Collection::ArrayDeque) => array_deques::write(stream, linker, code),
        Builtin::Collections(Collection::HashSet) => hash_sets::write(stream, target, linker, code),
        Builtin::Collections(Collection::Vector) => vectors::write(stream, target, linker, code),
        Builtin::Collections(Collection::CollSer) => lists::coll_ser(stream, target, linker, code),
        Builtin::Collections(Collection::SingletonList) => lists::singleton(target, linker, code),
        _ => {
            let descriptor = platform::linked(target, linker).expect("platform wire descriptor");
            for &(name, signature) in descriptor.fields {
                let kind = signature.as_bytes()[0];
                let value = if builtin == platform::FONT && name == "fontSerializedDataVersion" {
                    vec![W::I32Const(1)]
                } else if builtin == platform::FONT && name == "fRequestedAttributes" {
                    font::stream::attributes(target, linker, code)?;
                    vec![W::LocalGet(2)]
                } else if matches!((builtin, name),
                    (platform::component::BUTTON, "buttonSerializedDataVersion")
                    | (platform::component::BAR, "scrollbarSerializedDataVersion")
                    | (platform::component::CHECKBOX, "checkboxSerializedDataVersion")
                    | (platform::component::CONTAINER, "containerSerializedDataVersion")) {
                    vec![W::I32Const(1)]
                } else if builtin == platform::component::CONTAINER && name == "component" {
                    platform::component::children(target, linker)?
                } else if builtin == platform::component::ORDER_POLICY && name != "implicitDownCycleTraversal" {
                    // These are final instance fields in OpenJDK, not static constants.
                    vec![W::I32Const(i32::from(name == "BACKWARD_TRAVERSAL"))]
                } else if builtin == platform::component::ORDER_POLICY {
                    let mut value = Vec::new();
                    field(target, 0, 1, &mut value);
                    value.push(W::I32Eqz);
                    value
                } else if builtin == platform::component::BASE_CLASS {
                    platform::component::value(target, name, linker)?
                } else if builtin == platform::layout::FLOW
                    && matches!(name, "align" | "newAlign" | "serialVersionOnStream")
                {
                    platform::layout::flow_value(target, name)
                } else if builtin == platform::DESIGN_METRICS {
                    metrics::stream_value(target, name, linker)?
                } else if builtin == numeric::CLASS && name == "key" {
                    numeric::stream_key(target, 1)
                } else if builtin == color_space::ICC && name == "thisProfile" {
                    // Preserve the lazy profile reference used by fast_id.
                    let profile = virtual_call(builtin, "getProfile", "()Ljava/awt/color/ICC_Profile;", linker)?;
                    vec![W::LocalGet(1), W::Call(profile)]
                } else if builtin == platform::BIG_DECIMAL && name == "intVal" {
                    let mut value = Vec::new();
                    field(target, 0, 1, &mut value);
                    value.push(W::StructNew(linker.builtin_instance(platform::BIG_INTEGER)));
                    value
                } else if let Some(slot) = platform::slot(builtin, name) {
                    let mut value = Vec::new();
                    field(target, slot, 1, &mut value);
                    value
                } else if let Some(projection) = Projection::find(builtin, name) {
                    projection.encode(target, 1, linker)?
                } else if kind == b'B' {
                    vec![W::I32Const(0)]
                } else {
                    vec![W::RefNull(crate::wasm::bytecode::link::NULL_REF)]
                };
                if matches!(kind, b'L' | b'[') {
                    write_member(value, linker, code);
                } else {
                    primitive(stream, kind, value, linker, code)?;
                }
            }
            if let Some(locals) = jmx::descriptor(builtin, stream, target, linker, code)? {
                return Ok(locals);
            }
            if !platform::component::groups(builtin).is_empty() {
                write_component(target, builtin, linker, code)?;
                tag(stream, TC_ENDBLOCKDATA, linker, code)?;
                return Ok(vec![PAYLOAD]);
            }
            use crate::wasm::bytecode::concurrent::Class as Concurrent;
            if matches!(builtin, Builtin::Concurrent(Concurrent::LinkedBlockingDeque | Concurrent::ConcurrentLinkedDeque | Concurrent::LinkedTransferQueue)
                | Builtin::Collections(Collection::ConcurrentLinkedQueue)) {
                let mut locals = linked_queues::entries(stream, builtin, target, linker, code)?;
                if blocking {
                    let release = virtual_call(platform::REENTRANT_LOCK, "unlock", "()V", linker)?;
                    locals.push(PAYLOAD);
                    code.extend([W::LocalGet(3), W::Call(release), W::Return]);
                    exceptions::close_catch(code);
                    code.extend([W::LocalGet(3), W::Call(release), W::Throw(exceptions::TAG)]);
                }
                return Ok(locals);
            }
            // A writeObject that only calls defaultWriteObject still
            // terminates its custom data, even when the block is empty.
            if descriptor.custom {
                tag(stream, TC_ENDBLOCKDATA, linker, code)?;
            }
            if builtin == platform::FONT {
                return Ok(font::stream::LOCALS.to_vec());
            }
            Ok(vec![])
        }
    }
}

fn throwable<R: Read + Seek>(
    stream: u32,
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let flags = 2;
    let trace = 3;
    let suppressed = 4;
    let (length, copy) = (5, 6);
    let mut cause = Vec::new();
    field(class, exceptions::FLAGS_FIELD, 1, code);
    code.push(W::LocalSet(flags));
    cause.extend([
        W::LocalGet(flags),
        W::I32Const(exceptions::CAUSE_LOCKED),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(class, exceptions::CAUSE_FIELD, 1, &mut cause);
    cause.extend([W::Else, W::LocalGet(1), W::End]);
    write_member(cause, linker, code);
    let mut message = Vec::new();
    field(class, exceptions::DETAIL_FIELD, 1, &mut message);
    write_member(message, linker, code);

    let trace_array = linker.classes.load(TRACE_ARRAY)?;
    let array_storage = linker.classes.reference_array().expect("array storage");
    let mut value = vec![
        W::LocalGet(flags),
        W::I32Const(exceptions::TRACE_DISABLED),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ];
    let element = linker.builtin_instance(Builtin::StackTraceElement);
    let empty = concat::word("", linker);
    let null = W::RefNull(crate::wasm::bytecode::link::NULL_REF);
    value.extend([
        W::Call(empty),
        W::Call(empty),
        null.clone(),
        W::I32Const(i32::MIN),
        null.clone(),
        null.clone(),
        null.clone(),
        W::I32Const(0),
        W::StructNew(element),
        W::ArrayNewFixed {
            array_type_index: trace_array,
            array_size: 1,
        },
        W::Else,
        W::LocalGet(1),
        W::Call(linker.stack_capture(stack_trace::Capture::Ensure)),
        W::Drop,
    ]);
    field(class, exceptions::TRACE_FIELD, 1, &mut value);
    value.extend([
        W::LocalTee(trace),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::ArrayNewFixed {
            array_type_index: trace_array,
            array_size: 0,
        },
        W::Else,
        W::LocalGet(trace),
        cast(array_storage),
        W::ArrayLen,
        W::LocalTee(length),
        W::ArrayNewDefault(trace_array),
        W::LocalTee(copy),
        cast(trace_array),
        W::I32Const(0),
        W::LocalGet(trace),
        cast(array_storage),
        W::I32Const(0),
        W::LocalGet(length),
        W::ArrayCopy {
            array_type_index_dst: trace_array,
            array_type_index_src: array_storage,
        },
        W::LocalGet(copy),
        W::End,
        W::End,
    ]);
    write_member(value, linker, code);

    let mut value = vec![
        W::LocalGet(flags),
        W::I32Const(exceptions::SUPPRESSION_DISABLED),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
        null,
        W::Else,
    ];
    field(class, exceptions::SUPPRESSED_FIELD, 1, &mut value);
    value.push(W::LocalSet(suppressed));
    let empty_list = if linker.classes.target_release() < 9 {
        linker.object_output_graph(Helper::EmptySuppressed)
    } else {
        let collections = Builtin::Collections(Collection::Collections);
        linker.call(
            class,
            &MethodRef {
                class: collections.name().into(),
                name: "emptyList".into(),
                descriptor: "()Ljava/util/List;".into(),
            },
            false,
        )?
    };
    value.extend([
        W::LocalGet(suppressed),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(empty_list),
        W::Else,
    ]);
    list_value(suppressed, linker, &mut value)?;
    value.extend([W::End, W::End]);
    write_member(value, linker, code);
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    Ok(vec![ValType::I32, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD])
}

pub(super) fn empty_suppressed<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let wrapper = linker.builtin_instance(Builtin::Collections(Collection::UnmodifiableList));
    let result = Value::Ref(wrapper);
    let cache = linker.global(result);
    let mut code = vec![W::GlobalGet(cache), W::RefIsNull, W::If(BlockType::Empty)];
    list_value(0, linker, &mut code)?;
    code.extend([
        W::StructNew(wrapper),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![],
            result: Some(result),
        },
        Body::new([PAYLOAD], code),
    ))
}

fn list_value<R: Read + Seek>(
    data: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let list = linker.builtin_instance(Builtin::Collections(Collection::ArrayList));
    let storage = linker.classes.load(OBJECTS)?;
    let array_storage = linker.classes.reference_array().expect("array storage");
    code.extend([
        W::I32Const(0),
        W::LocalGet(data),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::ArrayNewFixed {
            array_type_index: storage,
            array_size: 0,
        },
        W::LocalTee(data),
        W::Else,
        W::LocalGet(data),
        W::End,
        W::LocalGet(data),
        cast(array_storage),
        W::ArrayLen,
        W::StructNew(list),
    ]);
    Ok(())
}

fn write_member<R: Read + Seek>(
    value: impl IntoIterator<Item = W<'static>>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.push(W::LocalGet(0));
    code.extend(value);
    code.extend([
        W::I32Const(0),
        W::Call(linker.object_output_graph(Helper::Value)),
    ]);
}

fn write_component<R: Read + Seek>(
    class: u32,
    owner: Builtin,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use platform::component;
    use W::*;
    let link = linker.classes.load_builtin(component::LINK_CLASS);
    let serializable = linker.classes.load_builtin(Builtin::Serializable);
    let groups = component::groups(owner);
    for (index, group) in groups.iter().enumerate() {
        for &(key, slot, _) in *group {
            field(class, slot, 1, code);
            code.extend([LocalSet(2), Block(BlockType::Empty), Loop(BlockType::Empty),
                LocalGet(2), RefIsNull, BrIf(1)]);
            field(link, 0, 2, code);
            linker.type_test(serializable, code);
            code.push(If(BlockType::Empty));
            write_member([Call(crate::wasm::bytecode::concat::word(key, linker))], linker, code);
            let mut listener = Vec::new();
            field(link, 0, 2, &mut listener);
            write_member(listener, linker, code);
            code.push(End);
            field(link, 1, 2, code);
            code.extend([LocalSet(2), Br(0), End, End]);
        }
        write_member([crate::wasm::bytecode::NIL], linker, code);
        if owner == component::CONTAINER {
            let mut policy = Vec::new();
            field(class, component::POLICY_SLOT, 1, &mut policy);
            linker.type_test(serializable, &mut policy);
            policy.push(If(BlockType::Result(PAYLOAD)));
            field(class, component::POLICY_SLOT, 1, &mut policy);
            policy.extend([Else, crate::wasm::bytecode::NIL, End]);
            write_member(policy, linker, code);
        } else if owner == component::BASE_CLASS && index == 0 {
            let mut direction = Vec::new();
            field(class, component::DIRECTION_SLOT, 1, &mut direction);
            let ty = linker.classes.load_builtin(component::DIRECTION);
            direction.extend([RefIsNull, If(BlockType::Result(PAYLOAD)),
                Call(linker.initialize(ty)), GlobalGet(linker.object_constant(component::DIRECTION,"UNKNOWN").index), Else]);
            field(class, component::DIRECTION_SLOT, 1, &mut direction);
            direction.push(End);
            write_member(direction, linker, code);
        }
    }
    Ok(())
}
