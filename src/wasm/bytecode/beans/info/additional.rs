//! Merge additional BeanInfo providers into the cached descriptors.
mod indexed;
use super::*;
use crate::wasm::bytecode::streams;

pub(super) const UNMERGED: i32 = -2;
const DEFAULT_PROPERTY: u32 = 6;
const DEFAULT_EVENT: u32 = 7;
const BEAN_INFO: Builtin = Builtin::Beans(BeanInfo);
const FEATURE: Builtin = Builtin::Beans(FeatureDescriptor);
const COLLECTION: Builtin = Builtin::Collections(collections::Class::Collection);

// Scratch slots left by discovery. INFO, THREAD_GROUP and CACHE stay live.
const EXTRA: u32 = INTERFACES;
const PROVIDER: u32 = CLASS_CURSOR;
const DEFAULT_NAME: u32 = READ_TYPE;

pub(super) fn default_index(class: u32, event: bool, code: &mut Vec<W<'static>>) {
    let slot = if event {
        DEFAULT_EVENT
    } else {
        DEFAULT_PROPERTY
    };
    code.extend(get(class, slot, 0));
    code.extend([W::I32Const(UNMERGED), W::I32Ne, W::If(BlockType::Empty)]);
    code.extend(get(class, slot, 0));
    code.extend([W::Return, W::End]);
}

pub(super) fn merge<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let infos = l.classes.load("[Ljava/beans/BeanInfo;")?;
    c.extend([
        W::Block(BlockType::Empty),
        W::I32Const(0),
        W::LocalSet(COUNT),
    ]);
    c.extend(get(class, explicit::FIELD, INFO));
    c.extend([
        W::LocalTee(PROVIDER),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(PROVIDER),
        W::Call(virtual_call(
            BEAN_INFO,
            "getAdditionalBeanInfo",
            "()[Ljava/beans/BeanInfo;",
            l,
        )?),
        W::LocalTee(EXTRA),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(EXTRA),
        cast(infos),
        W::ArrayLen,
        W::LocalSet(COUNT),
        W::End,
        W::End,
        W::LocalGet(COUNT),
        W::I32Eqz,
        W::LocalGet(INHERITED),
        W::RefIsNull,
        W::I32And,
        W::BrIf(0),
    ]);
    let name = virtual_call(FEATURE, "getName", GET_STRING, l)?;
    for (field, getter, signature, default) in [
        (
            METHOD_CACHE,
            "getMethodDescriptors",
            explicit::METHOD_DESCS,
            None,
        ),
        (
            3,
            "getEventSetDescriptors",
            "()[Ljava/beans/EventSetDescriptor;",
            Some((DEFAULT_EVENT, "getDefaultEventIndex")),
        ),
        (
            0,
            "getPropertyDescriptors",
            DESCRIPTORS,
            Some((DEFAULT_PROPERTY, "getDefaultPropertyIndex")),
        ),
    ] {
        let array = l.classes.load(&signature[2..])?;
        let read = virtual_call(BEAN_INFO, getter, signature, l)?;
        // An explicit array (even an empty one) suppresses the parent
        // for this category only. A null answer retains inherited entries.
        if field == 0 {
            c.push(W::LocalGet(EXPLICIT_PROPERTIES));
        } else {
            c.extend(get(class, field, INFO));
        }
        c.extend([
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(INHERITED),
            W::Else,
            W::RefNull(NULL_REF),
            W::End,
            W::LocalSet(BASE),
        ]);
        construct(TREE_MAP, GROUPS, l, c)?;
        c.extend([
            // -1 is the parent, 0..COUNT are additional providers, COUNT is local.
            W::LocalGet(BASE),
            W::RefIsNull,
            W::I32Const(1),
            W::I32Sub,
            W::LocalSet(POSITION),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(POSITION),
            W::LocalGet(COUNT),
            W::I32GtS,
            W::BrIf(1),
            W::LocalGet(POSITION),
            W::I32Const(0),
            W::I32LtS,
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(BASE),
            W::Else,
            // The primary descriptor wins over earlier providers. Calling the
            // cached getter also discovers methods/events for a null answer.
            W::LocalGet(POSITION),
            W::LocalGet(COUNT),
            W::I32Eq,
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(INFO),
            W::Else,
            W::LocalGet(EXTRA),
            cast(infos),
            W::LocalGet(POSITION),
            W::ArrayGet(infos),
            W::End,
            W::End,
            W::Call(read),
            W::LocalSet(CANDIDATES),
            W::LocalGet(POSITION),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(POSITION),
            W::LocalGet(CANDIDATES),
            W::RefIsNull,
            W::BrIf(0),
            W::I32Const(0),
            W::LocalSet(INDEX),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            W::LocalGet(INDEX),
            W::LocalGet(CANDIDATES),
            cast(array),
            W::ArrayLen,
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(GROUPS),
            W::LocalGet(CANDIDATES),
            cast(array),
            W::LocalGet(INDEX),
            W::ArrayGet(array),
            W::LocalTee(DESCRIPTOR),
            W::Call(name),
        ]);
        if field == METHOD_CACHE {
            // Include parameter types to keep overloads distinct.
            c.extend([
                W::LocalGet(DESCRIPTOR),
                W::Call(virtual_call(
                    Builtin::Beans(MethodDescriptor),
                    "getMethod",
                    GET_METHOD,
                    l,
                )?),
                W::Call(virtual_call(
                    Builtin::Method,
                    "getParameterTypes",
                    PARAMETERS,
                    l,
                )?),
                W::Call(call(
                    class,
                    Builtin::Streams(streams::Class::Arrays),
                    "toString",
                    "([Ljava/lang/Object;)Ljava/lang/String;",
                    l,
                )?),
                W::Call(l.concatenate_strings(2)),
            ]);
        }
        c.extend([
            W::LocalTee(KEY),
            W::Call(virtual_call(TREE_MAP, "get", MAP_GET, l)?),
            W::LocalTee(PREVIOUS),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        combine(field, l, c)?;
        c.extend([
            W::End,
            W::LocalGet(GROUPS),
            W::LocalGet(KEY),
            W::LocalGet(DESCRIPTOR),
            W::Call(virtual_call(TREE_MAP, "put", MAP_PUT, l)?),
            W::Drop,
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(INDEX),
            W::Br(0),
            W::End,
            W::End,
            W::Br(0),
            W::End,
            W::End,
            W::LocalGet(INFO),
            cast(class),
            W::LocalGet(GROUPS),
            W::Call(virtual_call(
                TREE_MAP,
                "values",
                "()Ljava/util/Collection;",
                l,
            )?),
            W::I32Const(0),
            W::ArrayNewDefault(array),
            W::Call(virtual_call(
                COLLECTION,
                "toArray",
                "([Ljava/lang/Object;)[Ljava/lang/Object;",
                l,
            )?),
            W::LocalTee(RESULT),
            W::StructSet {
                struct_type_index: class,
                field_index: field,
            },
        ]);
        if let Some((slot, index_getter)) = default {
            // The default index belongs to its source array before sorting.
            c.extend([
                W::LocalGet(BASE),
                W::RefIsNull,
                W::If(BlockType::Empty),
                W::LocalGet(PROVIDER),
                W::LocalSet(DEFAULT_SOURCE),
                W::LocalGet(CANDIDATES),
                W::LocalSet(DEFAULT_ITEMS),
                W::Else,
                W::LocalGet(BASE),
                W::LocalSet(DEFAULT_SOURCE),
                W::LocalGet(BASE),
                W::Call(read),
                W::LocalSet(DEFAULT_ITEMS),
                W::End,
                W::LocalGet(INFO),
                cast(class),
                W::Block(BlockType::Result(ValType::I32)),
                W::LocalGet(DEFAULT_SOURCE),
                W::Call(virtual_call(BEAN_INFO, index_getter, "()I", l)?),
                W::LocalTee(INDEX),
                W::LocalGet(DEFAULT_ITEMS),
                cast(array),
                W::ArrayLen,
                W::I32LtU,
                W::If(BlockType::Empty),
                W::LocalGet(DEFAULT_ITEMS),
                cast(array),
                W::LocalGet(INDEX),
                W::ArrayGet(array),
                W::Call(name),
                W::LocalSet(DEFAULT_NAME),
                W::I32Const(0),
                W::LocalSet(INDEX),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(INDEX),
                W::LocalGet(RESULT),
                cast(array),
                W::ArrayLen,
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(DEFAULT_NAME),
                W::LocalGet(RESULT),
                cast(array),
                W::LocalGet(INDEX),
                W::ArrayGet(array),
                W::Call(name),
                W::Call(virtual_call(Builtin::String, "equals", EQUALS, l)?),
                W::If(BlockType::Empty),
                W::LocalGet(INDEX),
                W::Br(4),
                W::End,
                W::LocalGet(INDEX),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(INDEX),
                W::Br(0),
                W::End,
                W::End,
                W::End,
                W::I32Const(-1),
                W::End,
                W::StructSet {
                    struct_type_index: class,
                    field_index: slot,
                },
            ]);
        }
    }
    c.push(W::End);
    Ok(())
}

// Temporary references during a single collision. Neither provider's
// descriptor or attribute table may be changed by introspection.
const PREVIOUS: u32 = READER;
const TABLE: u32 = WRITER;

fn preferred(class: u32, slot: u32, code: &mut Vec<W<'static>>) {
    code.extend(get(class, slot, DESCRIPTOR));
    code.extend([
        W::LocalTee(SCRATCH),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    code.extend(get(class, slot, PREVIOUS));
    code.extend([W::Else, W::LocalGet(SCRATCH), W::End]);
}

fn flags(class: u32, slot: u32, op: W<'static>, code: &mut Vec<W<'static>>) {
    code.extend(get(class, slot, PREVIOUS));
    code.extend(get(class, slot, DESCRIPTOR));
    code.push(op);
}

fn combine<R: Read + Seek>(
    field: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let kind = match field {
        METHOD_CACHE => MethodDescriptor,
        3 => EventSetDescriptor,
        _ => PropertyDescriptor,
    };
    let class = linker.builtin_instance(Builtin::Beans(kind));
    if field == 0 {
        code.push(W::Block(BlockType::Empty));
        indexed::select(class, linker, code)?;
        accessors(class, linker, code)?;
    }
    code.extend(get(class, feature::NAME, DESCRIPTOR));
    preferred(class, feature::DISPLAY, code);
    preferred(class, feature::DESCRIPTION, code);
    let put_all = virtual_call(feature::HASHTABLE, "putAll", "(Ljava/util/Map;)V", linker)?;
    code.extend([W::RefNull(NULL_REF), W::LocalSet(TABLE)]);
    for source in [PREVIOUS, DESCRIPTOR] {
        code.extend(get(class, feature::TABLE, source));
        code.extend([
            W::LocalTee(SCRATCH),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(TABLE),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        construct(feature::HASHTABLE, TABLE, linker, code)?;
        code.extend([
            W::End,
            W::LocalGet(TABLE),
            W::LocalGet(SCRATCH),
            W::Call(put_all),
            W::End,
        ]);
    }
    code.push(W::LocalGet(TABLE));
    // An overriding @BeanProperty can clear inherited BeanInfo flags.
    // Unannotated descriptors retain the usual additive merge (JDK-8132669).
    if field == 0 && linker.classes.target_release() >= 9 {
        code.extend(get(class, feature::FLAGS, DESCRIPTOR));
        code.extend(get(class, feature::FLAGS, DESCRIPTOR));
        code.extend([W::I32Const(feature::ANNOTATED_PROPERTY), W::I32And]);
        code.push(W::If(BlockType::Result(ValType::I32)));
        code.extend([W::I32Const(0), W::Else]);
        code.extend(get(class, feature::FLAGS, PREVIOUS));
        code.extend([W::End, W::I32Or]);
    } else {
        flags(class, feature::FLAGS, W::I32Or, code);
    }
    match kind {
        MethodDescriptor => {
            preferred(class, METHOD_REF, code);
            preferred(class, PARAMETER_DESCRIPTORS, code);
        }
        EventSetDescriptor => {
            for slot in [
                event_sets::LISTENER,
                event_sets::ADD,
                event_sets::REMOVE,
                event_sets::GET,
            ] {
                preferred(class, slot, code);
            }
            code.extend(get(class, event_sets::UNICAST, DESCRIPTOR));
            flags(class, event_sets::DEFAULT, W::I32And, code);
            preferred(class, event_sets::EXPLICIT_METHODS, code);
            preferred(class, event_sets::EXPLICIT_DESCS, code);
            flags(class, event_sets::CONSTRUCTED, W::I32Or, code);
        }
        PropertyDescriptor => {
            code.extend([
                W::LocalGet(METHOD),
                W::LocalGet(WRITE_METHOD),
                W::LocalGet(TYPE),
            ]);
            preferred(class, property::EDITOR, code);
            flags(class, property::BOUND, W::I32Or, code);
            flags(class, property::CONSTRAINED, W::I32Or, code);
        }
        _ => unreachable!(),
    }
    code.push(W::StructNew(class));
    if field == 0 {
        let indexed = linker.builtin_instance(Builtin::Beans(IndexedPropertyDescriptor));
        code.extend([
            W::LocalSet(TYPE),
            W::LocalGet(indexed::KEEP),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        for slot in 0..=property::CONSTRAINED {
            code.extend(get(class, slot, TYPE));
        }
        code.extend([
            W::LocalGet(indexed::READ),
            W::LocalGet(indexed::WRITE),
            W::LocalGet(indexed::ELEMENT),
            W::StructNew(indexed),
            W::Else,
            W::LocalGet(TYPE),
            W::End,
        ]);
    }
    code.push(W::LocalSet(DESCRIPTOR));
    if field == 0 {
        code.push(W::End);
    }
    Ok(())
}

const WRITE_METHOD: u32 = WRITE_TYPE;

// Keep the chosen getter, setter and property type separate from metadata
// precedence. A branch to the caller's block retains one complete descriptor.
fn accessors<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let name = virtual_call(Builtin::Method, "getName", GET_STRING, linker)?;
    let indexed = linker.builtin_instance(Builtin::Beans(IndexedPropertyDescriptor));
    preferred(class, property::READ, code);
    code.push(W::LocalSet(METHOD));
    preferred(class, property::WRITE, code);
    code.push(W::LocalSet(WRITE_METHOD));
    preferred(class, property::TYPE, code);
    code.push(W::LocalSet(TYPE));

    code.push(W::Block(BlockType::Empty));
    for source in [PREVIOUS, DESCRIPTOR] {
        code.extend([
            W::LocalGet(source),
            W::RefTestNonNull(HeapType::Concrete(indexed)),
            W::BrIf(0),
        ]);
    }

    // An existing isX reader takes priority over a differently named reader.
    code.push(W::Block(BlockType::Empty));
    code.extend(get(class, property::READ, PREVIOUS));
    code.extend([W::LocalTee(SCRATCH), W::RefIsNull, W::BrIf(0)]);
    code.extend(get(class, property::READ, DESCRIPTOR));
    code.extend([
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(SCRATCH),
        W::Call(name),
        W::LocalTee(NAME),
        W::Call(word("is", linker)),
        W::Call(virtual_call(Builtin::String, "startsWith", STARTS, linker)?),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(NAME),
        W::LocalGet(METHOD),
        W::Call(name),
        W::Call(virtual_call(Builtin::String, "equals", EQUALS, linker)?),
        W::BrIf(0),
        W::LocalGet(SCRATCH),
        W::LocalSet(METHOD),
    ]);
    code.extend(get(class, property::TYPE, PREVIOUS));
    code.push(W::LocalSet(TYPE));
    code.extend(get(class, property::WRITE, DESCRIPTOR));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(PREVIOUS),
        W::LocalSet(DESCRIPTOR),
        W::Br(3),
        W::End,
        W::End,
    ]);

    // With no reader or no writer there is no type constraint to reconcile.
    code.extend([
        W::LocalGet(METHOD),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(WRITE_METHOD),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(METHOD),
        W::Call(virtual_call(
            Builtin::Method,
            "getReturnType",
            GET_CLASS,
            linker,
        )?),
        W::LocalSet(TYPE),
        W::LocalGet(WRITE_METHOD),
        W::Call(virtual_call(
            Builtin::Method,
            "getParameterTypes",
            PARAMETERS,
            linker,
        )?),
    ]);
    let types = linker.classes.load("[Ljava/lang/Class;")?;
    let assignable = virtual_call(Builtin::Class, "isAssignableFrom", ASSIGNABLE, linker)?;
    code.extend([
        cast(types),
        W::I32Const(0),
        W::ArrayGet(types),
        W::LocalSet(SCRATCH),
        W::LocalGet(TYPE),
        W::LocalGet(SCRATCH),
        W::Call(assignable),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    // A standalone setter rejected by the getter contributes no metadata.
    for (source, other) in [(PREVIOUS, DESCRIPTOR), (DESCRIPTOR, PREVIOUS)] {
        code.extend(get(class, property::READ, source));
        code.extend([
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(other),
            W::LocalSet(DESCRIPTOR),
            W::Br(3),
            W::End,
        ]);
    }
    code.push(W::End);
    if linker.classes.target_release() >= 11 {
        // Java 8 records the writer before validation. Later releases only
        // install it when it can accept the reader's return type.
        code.extend([
            W::LocalGet(SCRATCH),
            W::LocalGet(TYPE),
            W::Call(assignable),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::RefNull(NULL_REF),
            W::LocalSet(WRITE_METHOD),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(TYPE),
        W::LocalGet(SCRATCH),
        W::Call(assignable),
        W::I32Eqz,
        W::BrIf(0),
    ]);
    // Merge the writer last even when supplied by the earlier provider.
    code.extend(get(class, property::WRITE, DESCRIPTOR));
    code.extend([
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(PREVIOUS),
        W::LocalGet(DESCRIPTOR),
        W::LocalSet(PREVIOUS),
        W::LocalSet(DESCRIPTOR),
        W::End,
        W::End,
    ]);
    Ok(())
}
