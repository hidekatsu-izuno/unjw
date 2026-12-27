//! Materialize a group of representations on add(), or the last group on build().
use super::*;

pub(in crate::wasm::bytecode::rest) const IMPL: &str = "jakarta/ws/rs/core/Variant$UnjwListBuilder";
const LIST: &str = "java/util/ArrayList";
const ADD: &str = "(Ljava/lang/Object;)Z";

fn list<R: Read + Seek>(
    id: u32,
    temp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (list, init) = constructor(id, builtin(LIST), "()V", l)?;
    c.extend([
        StructNewDefault(list),
        LocalTee(temp),
        Call(init),
        LocalGet(temp),
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode::rest) fn create<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    for _ in 0..4 {
        list(id, 1, l, c)?;
    }
    c.push(StructNew(l.builtin_instance(builtin(IMPL))));
    Ok(())
}

pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let add = virtual_call(builtin(LIST), "add", ADD, l)?;
    if let Some(slot) = ["mediaTypes", "languages", "encodings"]
        .iter()
        .position(|&s| s == name)
    {
        // MediaType[], Locale[] and String[] share the reference storage
        // type, but none has the concrete Wasm type of an Object[].
        let array = l.classes.reference_array().expect("REST varargs storage");
        super::super::super::documents::nonnull_with(1, Builtin::IllegalArgumentException, l, c);
        get(id, slot as u32, 0, c);
        c.extend([
            LocalSet(2),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(3),
            LocalGet(1),
            RefCastNonNull(HeapType::Concrete(array)),
            ArrayLen,
            I32GeU,
            BrIf(1),
            LocalGet(2),
            LocalGet(1),
            RefCastNonNull(HeapType::Concrete(array)),
            LocalGet(3),
            ArrayGet(array),
            Call(add),
            Drop,
            LocalGet(3),
            I32Const(1),
            I32Add,
            LocalSet(3),
            Br(0),
            End,
            End,
            LocalGet(0),
        ]);
        return Ok(vec![PAYLOAD, ValType::I32]);
    }
    let size = virtual_call(builtin(LIST), "size", "()I", l)?;
    let at = virtual_call(builtin(LIST), "get", "(I)Ljava/lang/Object;", l)?;
    let clear = virtual_call(builtin(LIST), "clear", "()V", l)?;
    let (variant, init) = constructor(
        id,
        builtin(VARIANT),
        "(Ljakarta/ws/rs/core/MediaType;Ljava/util/Locale;Ljava/lang/String;)V",
        l,
    )?;
    // Locals 1..3 are the three axes, 4 holds the completed groups.
    // Empty axes supply one null, except when no axis has any values.
    get(id, 3, 0, c);
    c.push(LocalSet(4));
    for axis in 0..3 {
        get(id, axis, 0, c);
        c.extend([LocalTee(1 + axis), Call(size), LocalTee(8 + axis)]);
        if axis > 0 {
            c.push(I32Or);
        }
    }
    c.push(If(EMPTY));
    for axis in 0..3 {
        c.extend([I32Const(0), LocalSet(5 + axis), Loop(EMPTY)]);
    }
    c.extend([StructNewDefault(variant), LocalTee(11)]);
    for axis in 0..3 {
        c.extend([
            LocalGet(8 + axis),
            If(REF),
            LocalGet(1 + axis),
            LocalGet(5 + axis),
            Call(at),
            Else,
            NULL,
            End,
        ]);
    }
    c.extend([Call(init), LocalGet(4), LocalGet(11), Call(add), Drop]);
    for axis in (0..3).rev() {
        c.extend([
            LocalGet(5 + axis),
            I32Const(1),
            I32Add,
            LocalTee(5 + axis),
            LocalGet(8 + axis),
            I32LtU,
            BrIf(0),
            End,
        ]);
    }
    for axis in 0..3 {
        c.extend([LocalGet(1 + axis), Call(clear)]);
    }
    c.push(End);
    if name == "build" {
        c.extend([LocalGet(0), RefCastNonNull(HeapType::Concrete(id))]);
        list(id, 11, l, c)?;
        c.extend([
            StructSet {
                struct_type_index: id,
                field_index: 3,
            },
            LocalGet(4),
        ]);
    } else {
        c.push(LocalGet(0));
    }
    let mut locals = vec![PAYLOAD; 4];
    locals.extend([ValType::I32; 6]);
    locals.push(PAYLOAD);
    Ok(locals)
}
