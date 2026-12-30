//! Object output tags, identity handles, and default serializable class data.

mod array;
pub(in crate::wasm::bytecode) mod callback;
pub(in crate::wasm::bytecode) mod class_values;
pub(in crate::wasm::bytecode) mod named_fields;
pub(in crate::wasm::bytecode) mod persistent_fields;
mod platform;
mod proxy;
mod text;

use super::*;
use crate::java::classfile::FieldRef;
use crate::wasm::bytecode::{
    Signature, Value, arrays::Helper as ArrayHelper, boxing::Primitive,
    classes::OBJECT as OBJECT_TYPE, resource::serialization::{self, SC_SERIALIZABLE},
};

const TC_NULL: i32 = 0x70;
const TC_REFERENCE: i32 = 0x71;
const TC_CLASSDESC: i32 = 0x72;
const TC_OBJECT: i32 = 0x73;
const TC_ENDBLOCKDATA: i32 = 0x78;
const TC_PROXYCLASSDESC: i32 = 0x7d;
const BASE_HANDLE: i32 = 0x7e0000;
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PAIR: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const SC_WRITE_METHOD: i32 = 0x01;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::wasm::bytecode) enum Helper {
    Value,
    TypeString,
    Object,
    Text,
    FindHandle,
    AssignHandle,
    Descriptor,
    RuntimeProxy,
    RuntimeProxyDescriptor,
    Class,
    Enum,
    DefaultFields,
    WriteExternal,
    Fatal,
    EmptySuppressed,
}

impl Helper {
    pub fn emit<R: Read + Seek>(self, linker: &mut Linker<R>) -> Result<(Signature, Body)> {
        let stream = linker.classes.load_builtin(STREAM);
        match self {
            Self::TypeString => {
                // Field signatures share ordinary string handles but never pass
                // through writeReplace or replaceObject.
                let mut code = Vec::new();
                try_reference(stream, 1, 3, linker, &mut code)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::I32Const(0),
                    W::Call(linker.object_output_graph(Helper::AssignHandle)),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(linker.object_output_graph(Helper::Text)),
                    W::End,
                ]);
                Ok((value_signature(stream), Body::new([ValType::I32], code)))
            }
            Self::Value => Ok((value_signature(stream), value(stream, linker)?)),
            Self::WriteExternal => callback::write_external(stream, linker),
            Self::Text => text::emit(stream, linker),
            Self::FindHandle => Ok((handle_signature(stream, false), find(stream, linker)?)),
            Self::AssignHandle => Ok((handle_signature(stream, true), assign(stream, linker)?)),
            Self::RuntimeProxy => proxy::object(stream, linker),
            Self::RuntimeProxyDescriptor => proxy::descriptor(stream, linker),
            Self::Class => class_values::write_class(stream, linker),
            Self::Enum => class_values::write_enum(stream, linker),
            Self::Fatal => super::fatal::write(stream, linker),
            Self::EmptySuppressed => platform::empty_suppressed(linker),
            Self::Object | Self::Descriptor | Self::DefaultFields => {
                unreachable!("object output dispatch is deferred")
            }
        }
    }
}

pub(in crate::wasm::bytecode) struct Dispatch {
    stream: u32,
    mirror: u32,
    archive_index: Option<u32>,
    class: u32,
    get_name: u32,
    serializable: u32,
    runtime_proxy: Option<u32>,
    missing: u32,
    unsupported: u32,
    message: u32,
}

impl Dispatch {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        let serializable = linker.classes.load_builtin(Builtin::Serializable);
        Ok(Self {
            stream: linker.classes.load_builtin(STREAM),
            mirror: linker.builtin_instance(Builtin::Class),
            archive_index: linker.serialization_class_index(),
            class: linker.object_class_function(),
            get_name: virtual_call(Builtin::Class, "getName", "()Ljava/lang/String;", linker)?,
            runtime_proxy: linker
                .classes
                .shared_builtin_state()
                .then(|| linker.object_output_graph(Helper::RuntimeProxy)),
            serializable: linker.array_helper(ArrayHelper::Test(serializable)),
            missing: linker.exception(Builtin::IoException(exceptions::io::Class::NotSerializable)),
            unsupported: linker.exception(Builtin::UnsupportedOperationException),
            message: concat::word("Serialization of this object type is not supported", linker),
        })
    }

    pub fn emit(self, targets: &[(i32, u32)]) -> (Signature, Body) {
        let mut code = vec![W::LocalGet(1), W::Call(self.class), W::LocalSet(3)];
        serialization::dispatch_id(self.mirror, self.archive_index, 3, &mut code);
        code.push(W::LocalSet(4));
        for &(class, factory) in targets {
            code.extend([
                W::LocalGet(4),
                W::I32Const(class),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::LocalGet(1),
                W::LocalGet(2),
                W::Call(factory),
                W::Return,
                W::End,
            ]);
        }
        if let Some(write) = self.runtime_proxy {
            proxy::test(self.mirror, 3, &mut code);
            code.extend([
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::LocalGet(1),
                W::LocalGet(2),
                W::LocalGet(3),
                W::Call(write),
                W::Return,
                W::End,
            ]);
        }
        code.extend([
            W::LocalGet(1),
            W::Call(self.serializable),
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(self.unsupported, W::Call(self.message), &mut code);
        code.extend([
            W::End,
            W::LocalGet(3),
            W::Call(self.get_name),
            W::LocalSet(3),
        ]);
        exceptions::throw_new_with_message(self.missing, W::LocalGet(3), &mut code);
        code.push(W::End);
        (
            value_signature(self.stream),
            Body::new([PAYLOAD, ValType::I32], code),
        )
    }
}

fn value_signature(stream: u32) -> Signature {
    Signature {
        params: vec![Value::Ref(stream), Value::Ref(OBJECT_TYPE), Value::Int],
        result: None,
    }
}

fn handle_signature(stream: u32, assign: bool) -> Signature {
    let mut params = vec![Value::Ref(stream), Value::Ref(OBJECT_TYPE)];
    if assign {
        params.push(Value::Int);
    }
    Signature {
        params,
        result: (!assign).then_some(Value::Int),
    }
}

fn value<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Result<Body> {
    let (original, replacements, class, previous) = (4, 5, 6, 7);
    let mut code = Vec::new();
    field(stream, SUBSTITUTIONS, 0, &mut code);
    code.extend([
        W::LocalTee(replacements),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(replacements),
        W::LocalGet(1),
        W::Call(virtual_call(
            MAP,
            "containsKey",
            "(Ljava/lang/Object;)Z",
            linker,
        )?),
        W::If(BlockType::Empty),
        W::LocalGet(replacements),
        W::LocalGet(1),
        W::Call(virtual_call(MAP, "get", GET, linker)?),
        W::LocalSet(1),
        W::End,
        W::End,
    ]);
    preflight(stream, linker, &mut code)?;
    let get_class = linker.object_class_function();
    code.extend([
        W::LocalGet(1),
        W::LocalSet(original),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(1),
        W::LocalTee(previous),
        W::Call(linker.serialization_hook(serialization::hooks::Kind::WriteReplace)),
        W::LocalTee(1),
        W::LocalGet(previous),
        W::RefEq,
        W::BrIf(1),
        W::LocalGet(1),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(previous),
        W::Call(get_class),
        W::LocalSet(class),
        W::LocalGet(1),
        W::Call(get_class),
        W::LocalGet(class),
        W::RefEq,
        W::BrIf(1),
        W::Br(0),
        W::End,
        W::End,
    ]);
    // Stream substitution runs after the class-specific writeReplace chain
    // and before committing the replacement in the identity table.
    field(stream, SUBSTITUTION_ENABLED, 0, &mut code);
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(protected(stream, "replaceObject", SUBSTITUTE, linker)?),
        W::LocalSet(1),
        W::End,
        W::LocalGet(1),
        W::LocalGet(original),
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(replacements),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    let map = linker.builtin_instance(MAP);
    code.extend([
        W::StructNewDefault(map),
        W::LocalTee(replacements),
        W::Call(constructor(stream, MAP, map, VOID, linker)?),
    ]);
    put(
        stream,
        SUBSTITUTIONS,
        0,
        [W::LocalGet(replacements)],
        &mut code,
    );
    code.extend([
        W::End,
        W::LocalGet(replacements),
        W::LocalGet(original),
        W::LocalGet(1),
        W::Call(virtual_call(MAP, "put", PAIR, linker)?),
        W::Drop,
    ]);
    preflight(stream, linker, &mut code)?;
    code.extend([
        W::End,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(linker.runtime_string())),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(linker.object_output_graph(Helper::AssignHandle)),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(linker.object_output_graph(Helper::Text)),
        W::Return,
        W::End,
    ]);
    let enum_class = linker.classes.load_builtin(Builtin::Enum);
    code.extend([
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(enum_class)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(linker.object_output_graph(Helper::Enum)),
        W::Return,
        W::End,
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(linker.object_output_graph(Helper::Object)),
        W::End,
    ]);
    Ok(Body::new(
        [ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
        code,
    ))
}

fn preflight<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([W::LocalGet(1), W::RefIsNull, W::If(BlockType::Empty)]);
    tag(stream, TC_NULL, linker, code)?;
    code.extend([
        W::Return,
        W::End,
        W::LocalGet(2),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    try_reference(stream, 1, 3, linker, code)?;
    let class = linker.classes.load_builtin(Builtin::Class);
    code.extend([
        W::End,
        W::LocalGet(1),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::If(BlockType::Empty),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(linker.object_output_graph(Helper::Class)),
        W::Return,
        W::End,
    ]);
    Ok(())
}

fn find<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Result<Body> {
    let mut code = Vec::new();
    field(stream, HANDLES, 0, &mut code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(MAP, "get", GET, linker)?),
        W::LocalTee(2),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(-1),
        W::Else,
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::Wrapper(Primitive::Int),
            "intValue",
            "()I",
            linker,
        )?),
        W::End,
        W::End,
    ]);
    Ok(Body::new([PAYLOAD], code))
}

fn assign<R: Read + Seek>(stream: u32, linker: &mut Linker<R>) -> Result<Body> {
    let box_int = linker.call(
        stream,
        &MethodRef {
            class: Primitive::Int.wrapper().into(),
            name: "valueOf".into(),
            descriptor: "(I)Ljava/lang/Integer;".into(),
        },
        false,
    )?;
    let mut code = Vec::new();
    field(stream, NEXT_HANDLE, 0, &mut code);
    code.push(W::LocalSet(3));
    put(
        stream,
        NEXT_HANDLE,
        0,
        [W::LocalGet(3), W::I32Const(1), W::I32Add],
        &mut code,
    );
    code.extend([W::LocalGet(2), W::I32Eqz, W::If(BlockType::Empty)]);
    field(stream, HANDLES, 0, &mut code);
    code.extend([
        W::LocalGet(1),
        W::LocalGet(3),
        W::Call(box_int),
        W::Call(virtual_call(MAP, "put", PAIR, linker)?),
        W::Drop,
        W::End,
        W::End,
    ]);
    Ok(Body::new([ValType::I32], code))
}

pub(super) fn clear<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(stream, HANDLES, 0, code);
    code.push(W::Call(virtual_call(MAP, "clear", VOID, linker)?));
    put(stream, NEXT_HANDLE, 0, [W::I32Const(0)], code);
    put(
        stream,
        SUBSTITUTIONS,
        0,
        [W::RefNull(crate::wasm::bytecode::link::NULL_REF)],
        code,
    );
    Ok(())
}

fn try_reference<R: Read + Seek>(
    stream: u32,
    object: u32,
    handle: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(0),
        W::LocalGet(object),
        W::Call(linker.object_output_graph(Helper::FindHandle)),
        W::LocalTee(handle),
        W::I32Const(0),
        W::I32GeS,
        W::If(BlockType::Empty),
    ]);
    tag(stream, TC_REFERENCE, linker, code)?;
    data(
        stream,
        0,
        "writeInt",
        INT,
        [W::LocalGet(handle), W::I32Const(BASE_HANDLE), W::I32Add],
        linker,
        code,
    )?;
    code.extend([W::Return, W::End]);
    Ok(())
}

fn tag<R: Read + Seek>(
    stream: u32,
    value: i32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    data(
        stream,
        0,
        "writeByte",
        INT,
        [W::I32Const(value)],
        linker,
        code,
    )
}

pub(in crate::wasm::bytecode) fn factory<R: Read + Seek>(
    target: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let stream = linker.classes.load_builtin(STREAM);
    let mut code = Vec::new();
    // On OpenJDK 21 and 25 the superclass writes its seed before the
    // wrapper's own writeObject can reject serialization. The wrapper
    // has no seed, since all draws are delegated.
    if linker.classes.builtin(target)
        == Some(Builtin::Collections(
            crate::wasm::bytecode::collections::Class::RandomWrapper,
        ))
    {
        exceptions::throw_new_with_message(
            linker.exception(Builtin::NullPointerException),
            W::Call(concat::word(
                r#"Cannot invoke "java.util.concurrent.atomic.AtomicLong.get()" because "this.seed" is null"#,
                linker,
            )),
            &mut code,
        );
        code.push(W::End);
        return Ok((value_signature(stream), Body::new([], code)));
    }
    let locals = if let Some(component) = linker.classes.component(target) {
        array::emit(stream, target, component, linker, &mut code)?
    } else if supported(target, linker) {
        let external = externalizable(target, linker);
        let custom = !external
            && linker
                .classes
                .file(target)
                .is_some_and(|file| serialization::persistent::declaration(&file).is_some());
        let locals = if custom {
            let descriptor = linker.builtin_instance(serialization::DESCRIPTOR);
            code.extend([
                W::Call(linker.class_mirror(target).1),
                W::Call(linker.serialization_factory(serialization::Target::Linked(target))),
                W::LocalSet(3),
            ]);
            serialization::persistent::check(descriptor, 3, 4, linker, &mut code);
            vec![PAYLOAD, PAYLOAD]
        } else {
            vec![]
        };
        tag(stream, TC_OBJECT, linker, &mut code)?;
        code.extend([
            W::LocalGet(0),
            W::Call(linker.object_output_descriptor(serialization::Target::Linked(target))),
            W::LocalGet(0),
            W::LocalGet(1),
            W::LocalGet(2),
            W::Call(linker.object_output_graph(Helper::AssignHandle)),
            W::LocalGet(0),
            W::LocalGet(1),
            W::Call(if external {
                linker.object_output_graph(Helper::WriteExternal)
            } else {
                linker.object_output_fields(target)
            }),
        ]);
        locals
    } else {
        fail(
            Builtin::UnsupportedOperationException,
            "Custom object serialization is not supported",
            linker,
            &mut code,
        );
        vec![]
    };
    code.push(W::End);
    Ok((value_signature(stream), Body::new(locals, code)))
}

fn externalizable<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> bool {
    let external = linker.classes.load_builtin(serialization::EXTERNALIZABLE);
    !linker.classes.is_linked_proxy(class)
        && linker.classes.is_assignable(class, external)
        && !linker
            .classes
            .file(class)
            .is_some_and(|file| file.record_components().is_some())
}

fn supported<R: Read + Seek>(target: u32, linker: &mut Linker<R>) -> bool {
    let serializable = linker.classes.load_builtin(Builtin::Serializable);
    let enum_class = linker.classes.load_builtin(Builtin::Enum);
    if linker.classes.is_subclass(target, enum_class) {
        return false;
    }
    linker
        .classes
        .ancestors(target)
        .take_while(|&class| linker.classes.is_assignable(class, serializable))
        .all(|class| {
            linker.classes.file(class).is_some()
                || serialization::platform::linked(class, linker).is_some()
        })
}

fn serial_parent<R: Read + Seek>(target: u32, linker: &mut Linker<R>) -> Option<u32> {
    let serializable = linker.classes.load_builtin(Builtin::Serializable);
    linker
        .classes
        .parent(target)
        .filter(|&parent| linker.classes.is_assignable(parent, serializable))
}

pub(in crate::wasm::bytecode) fn descriptor<R: Read + Seek>(
    target: serialization::Target,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let stream = linker.classes.load_builtin(STREAM);
    let (mirror, parent, proxy) = match target {
        serialization::Target::Primitive(primitive) => {
            (linker.primitive_mirror(primitive).1, None, None)
        }
        serialization::Target::Linked(class) => (
            linker.class_mirror(class).1,
            serial_parent(class, linker),
            linker.classes.is_linked_proxy(class).then_some(class),
        ),
    };
    let metadata = linker.serialization_factory(target);
    let mut code = vec![W::Call(mirror), W::Call(metadata), W::LocalSet(1)];
    try_reference(stream, 1, 2, linker, &mut code)?;
    tag(
        stream,
        if proxy.is_some() {
            TC_PROXYCLASSDESC
        } else {
            TC_CLASSDESC
        },
        linker,
        &mut code,
    )?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::I32Const(0),
        W::Call(linker.object_output_graph(Helper::AssignHandle)),
    ]);
    let mut locals = vec![PAYLOAD, ValType::I32];
    let hook = if let Some(class) = proxy {
        // Proxy descriptors contain only the ordered direct interface names.
        // The superclass descriptor carries the invocation handler field.
        let interfaces = linker.classes.interfaces(class).to_vec();
        data(
            stream,
            0,
            "writeInt",
            INT,
            [W::I32Const(interfaces.len() as i32)],
            linker,
            &mut code,
        )?;
        for interface in interfaces {
            let name = concat::word(&linker.classes.binary_name(interface), linker);
            data(
                stream,
                0,
                "writeUTF",
                TEXT,
                [W::Call(name)],
                linker,
                &mut code,
            )?;
        }
        "annotateProxyClass"
    } else {
        // Protocol 1 always uses the built-in layout. Keep the specialized
        // writer for exact ObjectOutputStream instances as well.
        field(stream, LEGACY_PROTOCOL, 0, &mut code);
        code.extend([
            W::LocalGet(0),
            W::Call(linker.object_class_function()),
            W::Call(linker.class_mirror(stream).1),
            W::RefEq,
            W::I32Or,
            W::If(BlockType::Empty),
        ]);
        locals.extend(ordinary_descriptor(stream, target, linker, &mut code)?);
        code.extend([
            W::Else,
            W::LocalGet(0),
            W::LocalGet(1),
            W::Call(protected(
                stream,
                "writeClassDescriptor",
                WRITE_DESCRIPTOR,
                linker,
            )?),
            W::End,
        ]);
        "annotateClass"
    };
    let frame = 1 + locals.len() as u32;
    locals.push(PAYLOAD);
    finish_descriptor(
        stream,
        W::Call(mirror),
        frame,
        hook,
        parent,
        linker,
        &mut code,
    )?;
    code.push(W::End);
    Ok((
        Signature {
            params: vec![Value::Ref(stream)],
            result: None,
        },
        Body::new(locals, code),
    ))
}

fn finish_descriptor<R: Read + Seek>(
    stream: u32,
    mirror: W<'static>,
    frame: u32,
    hook: &str,
    parent: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    // Class annotations are block data, with object handles shared by the
    // entire stream. The descriptor handle is already visible to the hook.
    let block = linker.classes.load_builtin(BLOCK);
    field(stream, FRAME, 0, code);
    code.push(W::LocalSet(frame));
    put(block, block::MODE, frame, [W::I32Const(1)], code);
    code.extend([
        W::LocalGet(0),
        mirror,
        W::Call(protected(stream, hook, CLASS_ARG, linker)?),
    ]);
    drain(stream, frame, linker, code)?;
    put(block, block::MODE, frame, [W::I32Const(0)], code);
    tag(stream, TC_ENDBLOCKDATA, linker, code)?;
    if let Some(parent) = parent {
        code.extend([
            W::LocalGet(0),
            W::Call(linker.object_output_descriptor(serialization::Target::Linked(parent))),
        ]);
    } else {
        tag(stream, TC_NULL, linker, code)?;
    }
    Ok(())
}

pub(in crate::wasm::bytecode::resource) fn wire_flags<R: Read + Seek>(
    target: serialization::Target,
    linker: &mut Linker<R>,
) -> i32 {
    let serialization::Target::Linked(class) = target else {
        return 0;
    };
    let enum_class = linker.classes.load_builtin(Builtin::Enum);
    let serializable = linker.classes.load_builtin(Builtin::Serializable);
    let external = linker.classes.load_builtin(serialization::EXTERNALIZABLE);
    let is_enum = linker.classes.is_subclass(class, enum_class);
    if linker.classes.is_assignable(class, external) {
        // ObjectStreamClass.lookup returns a block-data descriptor. Protocol
        // 1 clears that bit only when the descriptor is put on the wire.
        return serialization::SC_EXTERNALIZABLE
            | serialization::SC_BLOCK_DATA
            | if is_enum { 0x10 } else { 0 };
    }
    if is_enum {
        return 0x12;
    }
    if !linker.classes.is_assignable(class, serializable) {
        return 0;
    }
    if serialization::hooks::Callback::Write
        .method(class, linker)
        .is_some()
        || serialization::platform::linked(class, linker).is_some_and(|schema| schema.custom)
    {
        SC_SERIALIZABLE | SC_WRITE_METHOD
    } else {
        SC_SERIALIZABLE
    }
}

// The protected method writes only the descriptor body. It may receive a
// different ObjectStreamClass from the one assigned a handle by the caller.
pub(super) fn write_descriptor<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    nonnull(1, linker, code);
    let metadata = linker.builtin_instance(serialization::DESCRIPTOR);
    for (method, result, writer, param) in [
        ("getName", "()Ljava/lang/String;", "writeUTF", TEXT),
        ("getSerialVersionUID", "()J", "writeLong", "(J)V"),
    ] {
        let read = virtual_call(serialization::DESCRIPTOR, method, result, linker)?;
        data(
            stream,
            0,
            writer,
            param,
            [W::LocalGet(1), W::Call(read)],
            linker,
            code,
        )?;
    }
    field(metadata, serialization::WIRE_FLAGS, 1, code);
    code.extend([
        W::I32Const(!serialization::SC_BLOCK_DATA),
        W::I32And,
        W::LocalTee(2),
        W::I32Const(serialization::SC_EXTERNALIZABLE),
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    field(stream, LEGACY_PROTOCOL, 0, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::I32Const(serialization::SC_BLOCK_DATA),
        W::I32Or,
        W::LocalSet(2),
        W::End,
        W::End,
    ]);
    data(stream, 0, "writeByte", INT, [W::LocalGet(2)], linker, code)?;
    let mut locals = vec![ValType::I32];
    locals.extend(persistent_fields::descriptor(stream, linker, code)?);
    Ok(locals)
}

fn ordinary_descriptor<R: Read + Seek>(
    stream: u32,
    target: serialization::Target,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let file = match target {
        serialization::Target::Linked(class) => linker.classes.file(class),
        serialization::Target::Primitive(_) => None,
    };
    let platform_schema = match target {
        serialization::Target::Linked(class) => serialization::platform::linked(class, linker),
        serialization::Target::Primitive(_) => None,
    };
    let name = match target {
        serialization::Target::Primitive(primitive) => primitive.name().to_owned(),
        serialization::Target::Linked(class) => linker.classes.binary_name(class),
    };
    let flags = wire_flags(target, linker);
    let platform = serialization::platform_descriptor(&name);
    let dynamic = flags & SC_SERIALIZABLE != 0
        && flags != 0x12
        && file
            .as_ref()
            .is_some_and(|file| serialization::persistent::declaration(file).is_some());
    let record = file
        .as_ref()
        .is_some_and(|file| file.record_components().is_some());
    let fields: Vec<_> = if !record && (flags & SC_SERIALIZABLE == 0 || flags == 0x12) {
        vec![]
    } else if let Some(file) = &file {
        serialization::ordinary_fields(&file.fields)
            .into_iter()
            .map(|field| (field.name.as_str(), field.descriptor.as_str()))
            .collect()
    } else if let Some(&(_, _, fields)) = platform {
        fields.to_vec()
    } else if let Some(schema) = &platform_schema {
        schema.fields.to_vec()
    } else {
        vec![]
    };
    let name = concat::word(&name, linker);
    let value = if let Some(&(_, number, _)) = platform {
        vec![W::I64Const(number)]
    } else {
        let uid = virtual_call(
            Builtin::Serialization(serialization::Class::Descriptor),
            "getSerialVersionUID",
            "()J",
            linker,
        )?;
        vec![W::LocalGet(1), W::Call(uid)]
    };
    data(stream, 0, "writeUTF", TEXT, [W::Call(name)], linker, code)?;
    data(stream, 0, "writeLong", "(J)V", value, linker, code)?;
    if flags & serialization::SC_EXTERNALIZABLE != 0 {
        let mut wire_flags = Vec::new();
        field(stream, LEGACY_PROTOCOL, 0, &mut wire_flags);
        wire_flags.extend([
            W::If(BlockType::Result(ValType::I32)),
            W::I32Const(flags & !serialization::SC_BLOCK_DATA),
            W::Else,
            W::I32Const(flags),
            W::End,
        ]);
        data(stream, 0, "writeByte", INT, wire_flags, linker, code)?;
    } else {
        tag(stream, flags, linker, code)?;
    }

    if dynamic {
        return persistent_fields::descriptor(stream, linker, code);
    }
    data(
        stream,
        0,
        "writeShort",
        INT,
        [W::I32Const(fields.len() as i32)],
        linker,
        code,
    )?;
    for (field_name, descriptor) in fields {
        let kind = descriptor.as_bytes()[0];
        tag(stream, i32::from(kind), linker, code)?;
        let name = concat::word(field_name, linker);
        data(stream, 0, "writeUTF", TEXT, [W::Call(name)], linker, code)?;
        if matches!(kind, b'L' | b'[') {
            let signature = concat::word(descriptor, linker);
            code.extend([
                W::LocalGet(0),
                W::Call(signature),
                W::I32Const(0),
                W::Call(linker.object_output_graph(Helper::TypeString)),
            ]);
        }
    }
    Ok(vec![])
}

pub(in crate::wasm::bytecode) fn supports_descriptor<R: Read + Seek>(
    target: u32,
    linker: &mut Linker<R>,
) -> bool {
    let serializable = linker.classes.load_builtin(Builtin::Serializable);
    let enum_class = linker.classes.load_builtin(Builtin::Enum);
    linker.classes.component(target).is_some()
        || linker.classes.is_subclass(target, enum_class)
        || !linker.classes.is_assignable(target, serializable)
        || serialization::platform_descriptor(&linker.classes.binary_name(target)).is_some()
        || supported(target, linker)
}

pub(in crate::wasm::bytecode) fn fields<R: Read + Seek>(
    target: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let stream = linker.classes.load_builtin(STREAM);
    let mut code = Vec::new();
    if let Some(parent) = serial_parent(target, linker) {
        code.extend([
            W::LocalGet(0),
            W::LocalGet(1),
            W::Call(linker.object_output_fields(parent)),
        ]);
    }
    if linker.classes.is_linked_proxy(target) {
        // Generated proxies have no declared instance fields or callbacks.
        code.push(W::End);
        return Ok((field_signature(stream), Body::new([], code)));
    }
    let default = linker.object_output_default_fields(target);
    let locals = if let Some(callback) =
        linker.serialization_callback(serialization::hooks::Callback::Write, target)
    {
        callback::invoke(stream, target, callback, linker, &mut code)?
    } else {
        code.extend([W::LocalGet(0), W::LocalGet(1), W::Call(default)]);
        vec![]
    };
    code.push(W::End);
    Ok((field_signature(stream), Body::new(locals, code)))
}

pub(in crate::wasm::bytecode) fn default_fields<R: Read + Seek>(
    target: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let stream = linker.classes.load_builtin(STREAM);
    if serialization::platform::linked(target, linker).is_some() {
        let mut code = Vec::new();
        let locals = platform::fields(stream, target, linker, &mut code)?;
        code.push(W::End);
        return Ok((field_signature(stream), Body::new(locals, code)));
    }
    let file = linker
        .classes
        .file(target)
        .expect("linked output descriptor");
    let mut code = Vec::new();
    if serialization::persistent::declaration(&file).is_some() {
        let locals = persistent_fields::defaults(stream, target, &file, linker, &mut code)?;
        code.push(W::End);
        return Ok((field_signature(stream), Body::new(locals, code)));
    }
    for member in serialization::ordinary_fields(&file.fields) {
        let slot = linker.constant_field(
            target,
            &FieldRef {
                class: file.name.clone(),
                name: member.name.clone(),
                descriptor: member.descriptor.clone(),
            },
            false,
        )?;
        let value = [
            W::LocalGet(1),
            cast(target),
            W::StructGet {
                struct_type_index: target,
                field_index: slot.index,
            },
        ];
        let tag = member.descriptor.as_bytes()[0];
        if matches!(tag, b'L' | b'[') {
            code.push(W::LocalGet(0));
            code.extend(value);
            code.extend([
                W::I32Const(0),
                W::Call(linker.object_output_graph(Helper::Value)),
            ]);
        } else {
            primitive(stream, tag, value, linker, &mut code)?;
        }
    }
    code.push(W::End);
    Ok((field_signature(stream), Body::new([], code)))
}

fn field_signature(stream: u32) -> Signature {
    Signature {
        params: vec![Value::Ref(stream), Value::Ref(OBJECT_TYPE)],
        result: None,
    }
}

fn primitive<R: Read + Seek>(
    stream: u32,
    tag: u8,
    value: impl IntoIterator<Item = W<'static>>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (method, signature) = match tag {
        b'Z' => ("writeBoolean", "(Z)V"),
        b'B' => ("writeByte", INT),
        b'C' => ("writeChar", INT),
        b'S' => ("writeShort", INT),
        b'I' => ("writeInt", INT),
        b'J' => ("writeLong", "(J)V"),
        b'F' => ("writeFloat", "(F)V"),
        b'D' => ("writeDouble", "(D)V"),
        _ => unreachable!("invalid primitive stream data type"),
    };
    data(stream, 0, method, signature, value, linker, code)
}
