//! Restore HashSet's private backing map from its custom object stream slot.

use super::*;

pub(in crate::wasm::bytecode) const WIRE_MAP: u32 = MAP_FIELD;
const MAX_CAPACITY: f32 = (1u32 << 30) as f32;

pub(in crate::wasm::bytecode) fn initialize<R: Read + Seek>(
    owner: u32,
    size: u32,
    factor: u32,
    capacity: u32,
    backing: u32,
    check: Vec<W<'static>>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    // The encoded capacity is a compatibility field. Recompute the capacity
    // from the restored count and bounded factor before constructing the map.
    code.extend([
        W::LocalGet(size),
        W::F32ConvertI32S,
        W::F32Const(1.0.into()),
        W::LocalGet(factor),
        W::F32Div,
        W::F32Const(4.0.into()),
        W::F32Min,
        W::F32Mul,
        W::F32Const(MAX_CAPACITY.into()),
        W::F32Min,
        W::I32TruncSatF32S,
        W::LocalSet(capacity),
    ]);
    code.extend(check);
    let class = linker
        .classes
        .load_builtin(Builtin::Collections(Class::HashSet));
    let linked = linker
        .classes
        .load_builtin(Builtin::Collections(Class::LinkedHashSet));
    code.extend([
        W::LocalGet(owner),
        W::RefTestNonNull(HeapType::Concrete(linked)),
        W::If(BlockType::Empty),
    ]);
    for map in [Class::LinkedHashMap, Class::HashMap] {
        if map == Class::HashMap {
            code.push(W::Else);
        }
        let map_type = linker.builtin_instance(Builtin::Collections(map));
        let constructor = MethodRef {
            class: map.name().into(),
            name: "<init>".into(),
            descriptor: "(IF)V".into(),
        };
        code.extend([
            W::StructNewDefault(map_type),
            W::LocalTee(backing),
            W::LocalGet(capacity),
            W::LocalGet(factor),
            W::Call(
                linker
                    .construct(class, &constructor, map_type, map_type)?
                    .context("serialized set backing map constructor")?,
            ),
        ]);
    }
    code.extend([
        W::End,
        W::LocalGet(owner),
        W::RefCastNonNull(HeapType::Concrete(class)),
        W::LocalGet(backing),
        set_map(class),
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode) fn present<R: Read + Seek>(linker: &mut Linker<R>) -> [W<'static>; 2] {
    [W::I32Const(1), W::Call(linker.wrapper_factory(Primitive::Boolean))]
}
