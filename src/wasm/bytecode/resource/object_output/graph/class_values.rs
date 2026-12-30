//! Canonical class descriptors, Class values, and enum constants.

use super::*;

pub(in crate::wasm::bytecode) struct Descriptors {
    stream: u32,
    mirror: u32,
    archive_index: Option<u32>,
    runtime_proxy: Option<u32>,
    unsupported: u32,
    message: u32,
}

impl Descriptors {
    pub fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Self {
        Self {
            stream: linker.classes.load_builtin(STREAM),
            mirror: linker.builtin_instance(Builtin::Class),
            archive_index: linker.serialization_class_index(),
            runtime_proxy: linker
                .classes
                .shared_builtin_state()
                .then(|| linker.object_output_graph(Helper::RuntimeProxyDescriptor)),
            unsupported: linker.exception(Builtin::UnsupportedOperationException),
            message: concat::word(
                "Serialization descriptor for this class is unavailable",
                linker,
            ),
        }
    }

    pub fn emit(self, targets: &[(i32, u32)]) -> (Signature, Body) {
        let mut code = Vec::new();
        serialization::dispatch_id(self.mirror, self.archive_index, 1, &mut code);
        code.push(W::LocalSet(2));
        for &(class, descriptor) in targets {
            code.extend([
                W::LocalGet(2),
                W::I32Const(class),
                W::I32Eq,
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::Call(descriptor),
                W::Return,
                W::End,
            ]);
        }
        if let Some(write) = self.runtime_proxy {
            proxy::test(self.mirror, 1, &mut code);
            code.extend([
                W::If(BlockType::Empty),
                W::LocalGet(0),
                W::LocalGet(1),
                W::Call(write),
                W::Return,
                W::End,
            ]);
        }
        exceptions::throw_new_with_message(self.unsupported, W::Call(self.message), &mut code);
        code.push(W::End);
        (
            Signature {
                params: vec![Value::Ref(self.stream), Value::Ref(self.mirror)],
                result: None,
            },
            Body::new([ValType::I32], code),
        )
    }
}

pub(super) fn write_class<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let mut code = Vec::new();
    tag(stream, 0x76, linker, &mut code)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(linker.object_output_graph(Helper::Descriptor)),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(linker.object_output_graph(Helper::AssignHandle)),
        W::End,
    ]);
    Ok((value_signature(stream), Body::new([], code)))
}

pub(super) fn write_enum<R: Read + Seek>(
    stream: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let mut code = Vec::new();
    tag(stream, 0x7e, linker, &mut code)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Enum,
            "getDeclaringClass",
            "()Ljava/lang/Class;",
            linker,
        )?),
        W::Call(linker.object_output_graph(Helper::Descriptor)),
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(linker.object_output_graph(Helper::AssignHandle)),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Enum,
            "name",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::LocalSet(3),
        W::LocalGet(0),
        W::LocalGet(3),
        W::I32Const(0),
        W::Call(linker.object_output_graph(Helper::AssignHandle)),
        W::LocalGet(0),
        W::LocalGet(3),
        W::Call(linker.object_output_graph(Helper::Text)),
        W::End,
    ]);
    Ok((value_signature(stream), Body::new([PAYLOAD], code)))
}
