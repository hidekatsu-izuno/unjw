//! Restore platform state from Java object streams.

mod array_deques;
mod big_numbers;
mod bit_sets;
mod enum_maps;
mod hash_maps;
mod hash_sets;
mod hashtables;
mod identity_maps;
pub(in crate::wasm::bytecode) mod linked_queues;
mod priority_queues;
mod trees;
mod vectors;

pub(super) use array_deques::{read as read_array_deque, read_blocking as read_array_blocking_queue};
pub(super) use big_numbers::read as read_big_number;
pub(super) use bit_sets::read as read_bit_set;
pub(super) use enum_maps::read as read_enum_map;
pub(super) use hash_maps::{read as read_hash_map, read_concurrent_map};
pub(super) use hash_sets::read as read_hash_set;
pub(super) use hashtables::read as read_hashtable;
pub(super) use identity_maps::read as read_identity_hash_map;
pub(super) use priority_queues::read as read_priority_queue;
pub(super) use trees::{read as read_tree, read_skip_list, read_tree_range};
pub(super) use vectors::read as read_vector;

use super::*;
use crate::java::classfile::MethodRef;
use crate::wasm::bytecode::concurrent::Class as Concurrent;
use crate::wasm::bytecode::desktop::{font, numeric};
use crate::wasm::bytecode::language::management::rmi::wire::Projection;
use crate::wasm::bytecode::{collections::Class as Collection, resource::serialization::platform};

// Report the Java backing array before allocation, even when the guest
// represents it using a different element type or physical capacity.
fn check_array<R: Read + Seek>(
    descriptor: &str,
    length: impl IntoIterator<Item = W<'static>>,
    linker: &mut Linker<R>,
) -> Result<Vec<W<'static>>> {
    if linker.classes.target_release() < 9 {
        return Ok(Vec::new());
    }
    let array = linker.classes.load(descriptor)?;
    let mut check = vec![W::LocalGet(0), W::Call(linker.class_mirror(array).1)];
    check.extend(length);
    check.push(W::Call(linker.object_graph(Helper::Check)));
    Ok(check)
}

const OBJECT_ARRAY: &str = "[Ljava/lang/Object;";
const ENTRY_ARRAY: &str = "[Ljava/util/Map$Entry;";

const INSTANCE: u32 = 1;
const KEY: u32 = 2;
const PRIMITIVE: u32 = 4;
const VALUE: u32 = 5;
const MODE: u32 = 6;
const STATE: u32 = 7;
const LIST: Builtin = Builtin::Collections(Collection::ArrayList);
const LINKED_LIST: Builtin = Builtin::Collections(Collection::LinkedList);
const SINGLETON: Builtin = Builtin::Collections(Collection::SingletonList);
const ARRAY_VIEW: Builtin = Builtin::Collections(Collection::ArraysList);

pub(super) fn apply<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> Result<Body> {
    let builtin = linker
        .classes
        .builtin(class)
        .expect("platform stream class");
    let descriptor = platform::linked(class, linker).expect("platform wire descriptor");
    let mut code = vec![
        W::LocalGet(MODE),
        W::I32Eqz,
        W::LocalGet(MODE),
        W::I32Const(fields::apply::CHECK),
        W::I32Eq,
        W::I32Or,
        W::LocalGet(INSTANCE),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::I32Eqz,
        W::I32Or,
        W::If(BlockType::Empty),
        W::Return,
        W::End,
    ];
    // AffineTransform.readObject rebuilds transient state from the matrix.
    // Invalidate the type cache before installing the serialized coefficients.
    if builtin == platform::AFFINE {
        use crate::wasm::bytecode::desktop::AFFINE_TYPE_CACHE;
        put(class, AFFINE_TYPE_CACHE, INSTANCE, [W::I32Const(-1)], &mut code);
    }
    if builtin == platform::DESIGN_METRICS {
        // The stream contains the context settings, never the live strike.
        let frc = linker.builtin_instance(Builtin::Desktop(crate::wasm::bytecode::desktop::Class::FontRenderContext));
        field(class, 1, INSTANCE, &mut code);
        code.extend([W::LocalTee(STATE), W::RefIsNull, W::If(BlockType::Empty)]);
        put(class, 1, INSTANCE, [W::StructNewDefault(frc), W::LocalTee(STATE)], &mut code);
        code.push(W::End);
    }
    let equals = linker.string_equals();
    for &(name, shape) in descriptor.fields {
        code.extend([
            W::LocalGet(KEY),
            W::Call(concat::word(name, linker)),
            W::Call(equals),
            W::If(BlockType::Empty),
        ]);
        if builtin == Builtin::Throwable {
            apply_throwable(class, name, linker, &mut code)?;
        } else if matches!(builtin, Builtin::Concurrent(
            crate::wasm::bytecode::concurrent::Class::ReentrantReadWriteLock
            | crate::wasm::bytecode::concurrent::Class::ReadLock
            | crate::wasm::bytecode::concurrent::Class::WriteLock
        )) {
            linked_queues::restore_read_write_lock(builtin, class, name, linker, &mut code)?;
        } else if builtin == platform::REENTRANT_LOCK {
            // ReentrantLock.Sync.readObject resets ownership and hold count.
            // Only the concrete synchronizer's fairness survives.
            use crate::wasm::bytecode::concurrent::{Class::LockFairSync, locks};
            let fair = linker.classes.load_builtin(Builtin::Concurrent(LockFairSync));
            put(
                class,
                locks::FAIR,
                INSTANCE,
                [W::LocalGet(VALUE), W::RefTestNonNull(HeapType::Concrete(fair))],
                &mut code,
            );
        } else if builtin == Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::PriorityBlockingQueue) {
            if name == "q" {
                // Copy the saved heap and comparator, recreating the private monitor.
                let (_, init) = crate::wasm::bytecode::collections::constructor(
                    class, builtin, "(Ljava/util/Collection;)V", linker,
                )?;
                let heap = linker.classes.load_builtin(Builtin::Collections(Collection::PriorityQueue));
                code.push(W::LocalGet(VALUE));
                linker.checked_cast(heap, STATE, &mut code);
                code.extend([W::LocalSet(VALUE), W::LocalGet(INSTANCE), W::LocalGet(VALUE), W::Call(init)]);
            }
        } else if builtin == Builtin::Concurrent(crate::wasm::bytecode::concurrent::Class::SynchronousQueue) {
            if name == "waitingProducers" {
                // The stream only records the handoff policy. Never restore live waiters.
                use crate::wasm::bytecode::concurrent::Class::SyncFifoWaitQueue;
                let fifo = linker.classes.load_builtin(Builtin::Concurrent(SyncFifoWaitQueue));
                let (_, init) = crate::wasm::bytecode::collections::constructor(class, builtin, "(Z)V", linker)?;
                code.extend([
                    W::LocalGet(INSTANCE),
                    W::LocalGet(VALUE),
                    W::RefTestNonNull(HeapType::Concrete(fifo)),
                    W::Call(init),
                ]);
            }
        } else if builtin == SINGLETON {
            let array = linker.classes.load("[Ljava/lang/Object;")?;
            put(
                class,
                platform::LIST_ELEMENTS,
                INSTANCE,
                [
                    W::LocalGet(VALUE),
                    W::ArrayNewFixed {
                        array_type_index: array,
                        array_size: 1,
                    },
                ],
                &mut code,
            );
        } else if builtin == ARRAY_VIEW {
            let array = linker.classes.load("[Ljava/lang/Object;")?;
            code.push(W::LocalGet(VALUE));
            linker.checked_cast(array, STATE, &mut code);
            code.push(W::LocalSet(STATE));
            put(
                class,
                platform::LIST_ELEMENTS,
                INSTANCE,
                [W::LocalGet(STATE)],
                &mut code,
            );
        } else if builtin == platform::component::CONTAINER && name == "component" {
            platform::component::restore_children(INSTANCE, VALUE, STATE, linker, &mut code)?;
        } else if builtin == platform::component::BASE_CLASS && platform::component::slot(name).is_none() {
            component_field(class, name, linker, &mut code)?;
        } else if builtin == platform::layout::FLOW && name == "serialVersionOnStream" {
            platform::layout::restore_alignment(class, INSTANCE, PRIMITIVE, &mut code);
        } else if builtin == platform::DESIGN_METRICS && name != "font" {
            apply_design_metrics(class, name, linker, &mut code);
        } else if let Some(slot) = platform::slot(builtin, name) {
            if builtin == Builtin::Collections(Collection::Random) && name == "seed" {
                code.extend([
                    W::LocalGet(PRIMITIVE),
                    W::I64Const(0),
                    W::I64LtS,
                    W::If(BlockType::Empty),
                ]);
                fail(CORRUPTED, "Random: invalid seed", linker, &mut code);
                code.push(W::End);
            }
            if builtin == Builtin::Concurrent(Concurrent::AtomicReferenceArray) {
                let array = linker.classes.load(OBJECT_ARRAY)?;
                code.push(W::LocalGet(VALUE));
                linker.type_test(array, &mut code);
                code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
                exceptions::throw_new_with_message(
                    linker.exception(INVALID_OBJECT),
                    W::Call(concat::word("Not array type", linker)),
                    &mut code,
                );
                code.push(W::End);
            }
            if matches!(builtin, Builtin::Concurrent(Concurrent::AtomicIntegerArray | Concurrent::AtomicLongArray)
                | platform::component::LABEL | platform::component::BUTTON
                | platform::component::CHECKBOX | platform::component::GROUP
                | platform::component::BASE_CLASS | platform::component::CONTAINER | platform::layout::CELL | platform::layout::BORDER
                | platform::POLYGON | platform::FONT | platform::FONT_METRICS | platform::DESIGN_METRICS | platform::TRANSFORM_ATTRIBUTE | platform::CHARACTER_ATTRIBUTE | numeric::CLASS
                | crate::wasm::bytecode::desktop::color::CLASS
                | crate::wasm::bytecode::desktop::color_space::ICC)
                && matches!(shape.as_bytes()[0], b'L' | b'[')
            {
                let target = linker.classes.load(if shape.starts_with('[') {
                    shape
                } else {
                    &shape[1..shape.len() - 1]
                })?;
                code.push(W::LocalGet(VALUE));
                linker.checked_cast(target, STATE, &mut code);
                code.push(W::LocalSet(VALUE));
            }
            let value = match shape.as_bytes()[0] {
                b'L' | b'[' => vec![W::LocalGet(VALUE)],
                b'Z' => vec![W::LocalGet(PRIMITIVE), W::I64Eqz, W::I32Eqz],
                b'B' => vec![W::LocalGet(PRIMITIVE), W::I32WrapI64, W::I32Extend8S],
                b'S' => vec![W::LocalGet(PRIMITIVE), W::I32WrapI64, W::I32Extend16S],
                b'J' => vec![W::LocalGet(PRIMITIVE)],
                b'F' => vec![W::LocalGet(PRIMITIVE), W::I32WrapI64, W::F32ReinterpretI32],
                b'D' => vec![W::LocalGet(PRIMITIVE), W::F64ReinterpretI64],
                _ => vec![W::LocalGet(PRIMITIVE), W::I32WrapI64],
            };
            if builtin == platform::component::ORDER_POLICY
                || (builtin == platform::component::BASE_CLASS && platform::component::inverted(name)) {
                put(class, slot, INSTANCE, [W::LocalGet(PRIMITIVE), W::I64Eqz], &mut code);
            } else if builtin == platform::component::CONTAINER && name == "maxSize" {
                // New streams also carry maxSize in Component, which takes precedence.
                field(class, slot, INSTANCE, &mut code);
                code.extend([W::RefIsNull, W::If(BlockType::Empty)]);
                put(class, slot, INSTANCE, value, &mut code);
                code.push(W::End);
            } else {
                put(class, slot, INSTANCE, value, &mut code);
            }
            if builtin == platform::component::BASE_CLASS && name == "eventMask" {
                put(class, platform::component::INPUT_DISABLED, INSTANCE,
                    [W::LocalGet(PRIMITIVE), W::I64Const(4096), W::I64And, W::I64Eqz], &mut code);
            }
            // Reference fields follow primitives. The name is the final Font field.
            if builtin == platform::FONT && name == "name" {
                font::stream::restore(class, INSTANCE, STATE, linker, &mut code)?;
            }
            if builtin == numeric::CLASS && name == "mask" {
                numeric::restore_mask(class, INSTANCE, &mut code);
            }
            if builtin == crate::wasm::bytecode::desktop::color_space::ICC && name == "thisProfile" {
                crate::wasm::bytecode::desktop::color_space::restore_profile(class, INSTANCE, linker, &mut code)?;
            }
            // Notification.readObject also restores the transient EventObject source.
            if builtin == platform::NOTIFICATION && name == "source" {
                use crate::wasm::bytecode::language::management::jmx::notifications::SOURCE;
                put(class, SOURCE, INSTANCE, [W::LocalGet(VALUE)], &mut code);
            }
        } else if let Some(projection) = Projection::find(builtin, name) {
            projection.decode(class, INSTANCE, VALUE, linker, &mut code)?;
        }
        code.extend([W::Return, W::End]);
    }
    code.push(W::End);
    let mut locals = vec![PAYLOAD, ValType::I32, PAYLOAD];
    if builtin == platform::component::CONTAINER {
        locals.extend([ValType::I32, PAYLOAD]);
    }
    Ok(Body::new(locals, code))
}

fn apply_design_metrics<R: Read + Seek>(
    class: u32,
    name: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    use crate::wasm::bytecode::desktop::Class::FontRenderContext;
    use W::*;
    let frc = linker.builtin_instance(Builtin::Desktop(FontRenderContext));
    let flag = [LocalGet(PRIMITIVE), I64Eqz, I32Eqz];
    // Primitive fields arrive in name order. Older versions discard any
    // previously read AA flag and retain the default rendering context.
    match name {
        "isAntiAliased" => put(frc, 0, STATE, flag, code),
        "serVersion" => {
            put(class, 2, INSTANCE, [LocalGet(PRIMITIVE), I32WrapI64], code);
            field(class, 2, INSTANCE, code);
            code.extend([I32Const(1), I32Ne, If(BlockType::Empty)]);
            put(class, 1, INSTANCE, [StructNewDefault(frc)], code);
            code.push(End);
        }
        "usesFractionalMetrics" | "frcTx" => {
            field(class, 2, INSTANCE, code);
            code.extend([I32Const(1), I32Eq, If(BlockType::Empty)]);
            if name == "usesFractionalMetrics" {
                put(frc, 1, STATE, flag, code);
            } else {
                code.extend([LocalGet(VALUE), RefIsNull, I32Eqz, If(BlockType::Empty)]);
                let tx = linker.classes.load_builtin(platform::AFFINE);
                code.push(LocalGet(VALUE));
                linker.checked_cast(tx, STATE, code);
                code.push(LocalSet(VALUE));
                field(class, 1, INSTANCE, code);
                code.push(LocalSet(STATE));
                let mut transform = Vec::new();
                font::copy_transform(VALUE, linker, &mut transform);
                put(frc, 2, STATE, transform, code);
                code.push(End);
            }
            code.push(End);
        }
        _ => {} // Strike metrics and caches are recomputed on demand.
    }
}

fn apply_throwable<R: Read + Seek>(
    class: u32,
    member: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    match member {
        "cause" => {
            code.extend([
                W::LocalGet(VALUE),
                W::LocalGet(INSTANCE),
                W::RefEq,
                W::I32Eqz,
                W::If(BlockType::Empty),
            ]);
            put(
                class,
                exceptions::CAUSE_FIELD,
                INSTANCE,
                [W::LocalGet(VALUE)],
                code,
            );
            set_flag(class, exceptions::CAUSE_LOCKED, code);
            code.push(W::End);
        }
        "detailMessage" => put(
            class,
            exceptions::DETAIL_FIELD,
            INSTANCE,
            [W::LocalGet(VALUE)],
            code,
        ),
        "stackTrace" => {
            let array = linker.classes.load("[Ljava/lang/StackTraceElement;")?;
            let element = linker.builtin_instance(Builtin::StackTraceElement);
            code.extend([W::LocalGet(VALUE), W::RefIsNull, W::If(BlockType::Empty)]);
            set_flag(class, exceptions::TRACE_DISABLED, code);
            code.extend([
                W::Else,
                W::LocalGet(VALUE),
                cast(array),
                W::ArrayLen,
                W::I32Const(1),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::LocalGet(VALUE),
                cast(array),
                W::I32Const(0),
                W::ArrayGet(array),
                W::LocalTee(STATE),
                W::RefTestNonNull(HeapType::Concrete(element)),
                W::If(BlockType::Empty),
            ]);
            let line = platform::slot(Builtin::StackTraceElement, "lineNumber").unwrap();
            field(element, line, STATE, code);
            code.extend([W::I32Const(i32::MIN), W::I32Eq, W::If(BlockType::Empty)]);
            set_flag(class, exceptions::TRACE_DISABLED, code);
            code.extend([W::Return, W::End, W::End, W::End]);
            put(
                class,
                exceptions::TRACE_FIELD,
                INSTANCE,
                [W::LocalGet(VALUE)],
                code,
            );
            set_flag(class, exceptions::TRACE_CAPTURED, code);
            code.push(W::End);
        }
        "suppressedExceptions" => {
            code.extend([W::LocalGet(VALUE), W::RefIsNull, W::If(BlockType::Empty)]);
            set_flag(class, exceptions::SUPPRESSION_DISABLED, code);
            code.extend([
                W::Else,
                W::LocalGet(VALUE),
                W::Call(virtual_call(
                    Builtin::Collections(Collection::Collection),
                    "toArray",
                    "()[Ljava/lang/Object;",
                    linker,
                )?),
                W::LocalSet(STATE),
            ]);
            let array = linker.classes.load("[Ljava/lang/Throwable;")?;
            let storage = linker.classes.reference_array().expect("array storage");
            let (length, suppressed) = (8, 9);
            code.extend([
                W::LocalGet(STATE),
                cast(storage),
                W::ArrayLen,
                W::LocalTee(length),
                W::If(BlockType::Empty),
                W::LocalGet(length),
                W::ArrayNewDefault(array),
                W::LocalTee(suppressed),
                cast(array),
                W::I32Const(0),
                W::LocalGet(STATE),
                cast(storage),
                W::I32Const(0),
                W::LocalGet(length),
                W::ArrayCopy {
                    array_type_index_dst: array,
                    array_type_index_src: storage,
                },
            ]);
            put(
                class,
                exceptions::SUPPRESSED_FIELD,
                INSTANCE,
                [W::LocalGet(suppressed)],
                code,
            );
            code.extend([W::End, W::End]);
        }
        _ => unreachable!("Throwable wire field"),
    }
    Ok(())
}

fn set_flag(class: u32, flag: i32, code: &mut Vec<W<'static>>) {
    let mut value = Vec::new();
    field(class, exceptions::FLAGS_FIELD, INSTANCE, &mut value);
    value.extend([W::I32Const(flag), W::I32Or]);
    put(class, exceptions::FLAGS_FIELD, INSTANCE, value, code);
}

pub(super) fn read_list<R: Read + Seek>(
    stream: u32,
    copy_on_write: bool,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    use crate::wasm::bytecode::collections::copy_on_write as cow;
    let class = linker.builtin_instance(if copy_on_write {
        Builtin::Collections(Collection::CopyOnWriteArrayList)
    } else {
        LIST
    });
    let block = linker.classes.load_builtin(BLOCK);
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let (size, input, data, index) = (2, 3, 4, 5);
    let mut code = Vec::new();
    if copy_on_write {
        let lock = linker.builtin_instance(Builtin::Object);
        put(class, cow::LOCK, 1, [W::StructNewDefault(lock)], &mut code);
        begin_custom(stream, block, input, linker, &mut code)?;
        code.push(W::LocalSet(size));
    } else {
        scalar(stream, 4, linker, &mut code)?;
        code.push(W::LocalSet(size));
        // defaultReadObject makes the size visible to callbacks on nested objects.
        put(class, platform::LIST_SIZE, 1, [W::LocalGet(size)], &mut code);
        // ArrayList has an extra capacity word for compatibility.
        begin_custom(stream, block, input, linker, &mut code)?;
        code.push(W::Drop);
    }
    code.extend([
        W::LocalGet(size),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    fail(INVALID_OBJECT, "negative ArrayList size", linker, &mut code);
    code.push(W::End);
    if linker.classes.target_release() >= 9 {
        if !copy_on_write { code.extend([W::LocalGet(size), W::If(BlockType::Empty)]); }
        code.extend(check_array(OBJECT_ARRAY, [W::LocalGet(size)], linker)?);
        if !copy_on_write { code.push(W::End); }
    }
    code.extend([
        W::LocalGet(size),
        W::ArrayNewDefault(array),
        W::LocalSet(data),
    ]);
    fields::loop_over(index, size, &mut code);
    code.extend([
        W::LocalGet(data),
        cast(array),
        W::LocalGet(index),
        W::LocalGet(0),
        W::Call(virtual_call(
            STREAM,
            "readObject",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::ArraySet(array),
    ]);
    fields::next(index, &mut code);
    put(
        class,
        if copy_on_write { cow::SNAPSHOT } else { platform::LIST_ELEMENTS },
        1,
        [W::LocalGet(data)],
        &mut code,
    );
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(class)],
            result: None,
        },
        Body::new([ValType::I32, PAYLOAD, PAYLOAD, ValType::I32], code),
    ))
}

pub(super) fn read_linked_list<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = linker.builtin_instance(LINKED_LIST);
    let block = linker.classes.load_builtin(BLOCK);
    let (size, input, index) = (2, 3, 4);
    let append = linker
        .special_call(
            class,
            &MethodRef {
                class: LINKED_LIST.name().into(),
                name: "add".into(),
                descriptor: "(Ljava/lang/Object;)Z".into(),
            },
            false,
        )?
        .0;
    let mut code = Vec::new();
    begin_custom(stream, block, input, linker, &mut code)?;
    code.extend([
        W::LocalTee(size),
        W::I32Const(0),
        W::I32GtS,
        W::If(BlockType::Empty),
    ]);
    fields::loop_over(index, size, &mut code);
    code.extend([
        W::LocalGet(1),
        W::LocalGet(0),
        W::Call(virtual_call(
            STREAM,
            "readObject",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::Call(append),
        W::Drop,
    ]);
    fields::next(index, &mut code);
    code.extend([
        W::End,
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(class)],
            result: None,
        },
        Body::new([ValType::I32, PAYLOAD, ValType::I32], code),
    ))
}

fn begin_custom<R: Read + Seek>(
    stream: u32,
    block: u32,
    input: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(stream, FRAMING, 0, code);
    code.push(W::LocalSet(input));
    block::resume(block, input, code);
    code.extend([
        W::LocalGet(0),
        W::Call(virtual_call(STREAM, "readInt", "()I", linker)?),
    ]);
    Ok(())
}

pub(super) fn read_coll_ser<R: Read + Seek>(
    stream: u32,
    wire: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = linker.builtin_instance(Builtin::Collections(Collection::CollSer));
    let block = linker.classes.load_builtin(BLOCK);
    let array = linker.classes.load(OBJECT_ARRAY)?;
    let (input, size, data, index) = (3, 4, 5, 6);
    let mut code = vec![
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        null(),
        W::Call(linker.object_graph(Helper::ReadSlot)),
        W::LocalSet(input),
    ];
    callback::commit(input, 2, linker, &mut code);
    begin_custom(stream, block, input, linker, &mut code)?;
    code.extend([
        W::LocalTee(size),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Empty),
    ]);
    fail(INVALID_OBJECT, "negative length", linker, &mut code);
    code.push(W::End);
    code.extend(check_array(OBJECT_ARRAY, [W::LocalGet(size)], linker)?);
    code.extend([
        W::LocalGet(size),
        W::ArrayNewDefault(array),
        W::LocalSet(data),
    ]);
    fields::loop_over(index, size, &mut code);
    code.extend([
        W::LocalGet(data),
        cast(array),
        W::LocalGet(index),
        W::LocalGet(0),
        W::Call(virtual_call(
            STREAM,
            "readObject",
            "()Ljava/lang/Object;",
            linker,
        )?),
        W::ArraySet(array),
    ]);
    fields::next(index, &mut code);
    put(class, 1, 2, [W::LocalGet(data)], &mut code);
    code.extend([
        W::LocalGet(0),
        W::Call(linker.object_graph(Helper::SkipCustom)),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(stream), Value::Ref(wire), Value::Ref(class)],
            result: None,
        },
        Body::new([PAYLOAD, ValType::I32, PAYLOAD, ValType::I32], code),
    ))
}

fn component_field<R: Read + Seek>(
    class: u32, name: &str, linker: &mut Linker<R>, code: &mut Vec<W<'static>>,
) -> Result<()> {
    use platform::component::FOCUS_MODE;
    use W::*;
    match name {
        "focusable" => put(class, FOCUS_MODE, INSTANCE,
            [I32Const(2), I32Const(0), LocalGet(PRIMITIVE), I64Eqz, Select], code),
        "isFocusTraversableOverridden" => {
            // Distinguish explicit setFocusable(true) from the default.
            field(class, FOCUS_MODE, INSTANCE, code);
            code.extend([I32Eqz, LocalGet(PRIMITIVE), I64Const(2), I64Eq, I32And, If(BlockType::Empty)]);
            put(class, FOCUS_MODE, INSTANCE, [I32Const(1)], code);
            code.push(End);
        }
        "focusTraversalKeys" => {
            let sets = linker.classes.load("[Ljava/util/Set;")?;
            code.extend([LocalGet(VALUE), RefIsNull, I32Eqz, If(BlockType::Empty), LocalGet(VALUE)]);
            linker.checked_cast(sets, STATE, code);
            code.push(LocalSet(VALUE));
            let setter = virtual_call(platform::component::BASE_CLASS, "setFocusTraversalKeys","(ILjava/util/Set;)V", linker)?;
            let container = linker.classes.load_builtin(platform::component::CONTAINER);
            for i in 0..4 {
                if i == 3 {
                    code.extend([LocalGet(INSTANCE), RefTestNonNull(HeapType::Concrete(container)), If(BlockType::Empty)]);
                }
                code.extend([LocalGet(VALUE), cast(sets), ArrayLen, I32Const(i), I32GtU, If(BlockType::Empty),
                    LocalGet(VALUE), cast(sets), I32Const(i), ArrayGet(sets), LocalTee(STATE), RefIsNull, I32Eqz,
                    If(BlockType::Empty), LocalGet(INSTANCE), I32Const(i), LocalGet(STATE), Call(setter), End, End]);
                if i == 3 { code.push(End); }
            }
            code.push(End);
        }
        _ => {}
    }
    Ok(())
}
