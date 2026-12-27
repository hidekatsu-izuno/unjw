//! JSON-P object views. Materialize only for Java Map iteration. Ordinary
//! lookups continue to read the native document directly.
use super::*;
use crate::wasm::bytecode::collections::{self, Class as Coll};

pub(super) fn view<R: Read + Seek>(
    class: u32,
    method: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (map, init) =
        collections::constructor(class, Builtin::Collections(Coll::LinkedHashMap), "()V", l)?;
    let api = Builtin::Collections(Coll::Map);
    let array = Builtin::Document(Class::Array);
    let values = instance(Class::ArrayImpl, l);
    const MAP: u32 = 1;
    const PAIRS: u32 = 2;
    const INDEX: u32 = 3;
    const LIMIT: u32 = 4;
    c.extend([W::StructNewDefault(map), W::LocalTee(MAP), W::Call(init)]);
    field(class, 0, 0, c);
    c.extend([
        W::RefAsNonNull,
        W::I32Const(doc::OBJECT_ENTRIES),
        W::RefNull(wasm_encoder::HeapType::Abstract {
            shared: false,
            ty: wasm_encoder::AbstractHeapType::Array,
        }),
        W::I32Const(0),
        W::Call(l.import(Import::DocumentNode)),
    ]);
    // Use the source's retained cells for application-supplied JsonValues.
    field(class, 1, 0, c);
    c.extend([
        W::StructNew(values),
        W::LocalSet(PAIRS),
        W::Drop,
        W::LocalGet(PAIRS),
        W::Call(virtual_call(array, "size", "()I", l)?),
        W::LocalSet(LIMIT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(LIMIT),
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(MAP),
        W::LocalGet(PAIRS),
        W::LocalGet(INDEX),
        W::Call(virtual_call(
            array,
            "getString",
            "(I)Ljava/lang/String;",
            l,
        )?),
        W::LocalGet(PAIRS),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::Call(virtual_call(array, "get", "(I)Ljava/lang/Object;", l)?),
        W::Call(virtual_call(
            api,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::Drop,
        W::LocalGet(INDEX),
        W::I32Const(2),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(MAP),
        W::Call(json_factory::static_call(
            class,
            "unmodifiableMap",
            "(Ljava/util/Map;)Ljava/util/Map;",
            l,
        )?),
        W::Call(virtual_call(
            api,
            method,
            if method == "values" {
                "()Ljava/util/Collection;"
            } else {
                "()Ljava/util/Set;"
            },
            l,
        )?),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, ValType::I32])
}
