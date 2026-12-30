//! Bound and unbound scalar downcalls. The target retains the original symbol
//! segment (and hence its arena) and the validated scalar method descriptor.
use super::*;
use crate::wasm::{
    archive_runtime::Import,
    bytecode::{
        Code, Value as Slot, collections, http,
        language::{method_handle, method_type},
        native_access,
        reflection::{InvokeHelper, Type},
        standard,
    },
};
use W::*;
use wasm_encoder::HeapType;

const E: BlockType = BlockType::Empty;
const KIND: i32 = -1;
const LOOKUP: Builtin = Builtin::Foreign(EmptyLookup);
const OPT: Builtin = Builtin::Http(http::Class::Optional);
const LIST: Builtin = Builtin::Collections(collections::Class::List);

pub(super) fn lookup<R: Read + Seek>(
    loader: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    c.push(I32Const(if loader {
        unjw_native_access::LOADER
    } else {
        unjw_native_access::DEFAULT
    }));
    pointers::global_scope(l, c)?;
    c.push(StructNew(l.builtin_instance(LOOKUP)));
    Ok(vec![])
}

pub(super) fn library<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    nonnull(0, l, c);
    nonnull(1, l, c);
    c.extend([
        LocalGet(1),
        Call(virtual_call(
            Builtin::Foreign(Arena),
            "scope",
            "()Ljava/lang/foreign/MemorySegment$Scope;",
            l,
        )?),
        LocalTee(2),
        Call(scope_check_function(l)?),
        LocalGet(0),
        Call(virtual_call(
            Builtin::Object,
            "toString",
            "()Ljava/lang/String;",
            l,
        )?),
    ]);
    c.extend(standard::backing(l.runtime_string(), l.classes.load("[C")?));
    c.extend([
        Call(l.import(Import::NativeOpen)),
        LocalTee(3),
        I32Const(0),
        I32LeS,
    ]);
    reject_message(
        Builtin::IllegalArgumentException,
        "Cannot open library",
        l,
        c,
    );
    c.extend([
        LocalGet(3),
        LocalGet(2),
        StructNew(l.builtin_instance(LOOKUP)),
    ]);
    Ok(vec![PAYLOAD, ValType::I32])
}

// An ordinary segment made from an address must not acquire a symbol's
// identity. Only find() uses this private, zero-length backing array.
fn symbol_storage<R: Read + Seek>(l: &mut Linker<R>) -> Result<(u32, u32)> {
    let bytes = l.classes.load("[B")?;
    let storage = if let Some(slot) = l.foreign_symbols {
        slot
    } else {
        let slot = l.builtin_global("java/lang/foreign/SymbolLookup/symbols", Slot::Ref(bytes));
        l.foreign_symbols = Some(slot);
        slot
    };
    Ok((bytes, storage))
}

pub(super) fn find<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    nonnull(1, l, c);
    field(class, 1, 0, c);
    c.push(Call(scope_check_function(l)?));
    field(class, 0, 0, c);
    c.extend(standard::text(1, l.runtime_string(), l.classes.load("[C")?));
    c.extend([
        Call(l.import(Import::NativeFind)),
        LocalTee(2),
        I64Eqz,
        If(E),
        Call(static_call(
            class,
            OPT,
            "empty",
            "()Ljava/util/Optional;",
            l,
        )?),
        Return,
        End,
    ]);
    let (bytes, storage) = symbol_storage(l)?;
    c.extend([
        GlobalGet(storage),
        RefIsNull,
        If(E),
        I32Const(0),
        ArrayNewDefault(bytes),
        GlobalSet(storage),
        End,
        GlobalGet(storage),
        I32Const(0),
        I32Const(0),
        I32Const(0),
    ]);
    field(class, 1, 0, c);
    c.extend([
        LocalGet(2),
        StructNew(l.builtin_instance(Builtin::Foreign(Heap))),
        Call(static_call(
            class,
            OPT,
            "of",
            "(Ljava/lang/Object;)Ljava/util/Optional;",
            l,
        )?),
    ]);
    Ok(vec![ValType::I64])
}

fn validate_symbol<R: Read + Seek>(local: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    nonnull(local, l, c);
    let heap = l.builtin_instance(Builtin::Foreign(Heap));
    let (_, storage) = symbol_storage(l)?;
    field(heap, 0, local, c);
    c.extend([
        GlobalGet(storage),
        RefEq,
        I32Eqz,
        GlobalGet(storage),
        RefIsNull,
        I32Or,
    ]);
    reject_message(
        Builtin::IllegalArgumentException,
        "Not a native symbol",
        l,
        c,
    );
    check_segment(heap, local, l, c)
}

fn validate_layout<R: Read + Seek>(layout: u32, l: &mut Linker<R>, c: &mut Code) {
    c.push(Block(E));
    for p in Primitive::VALUES {
        let ty = l.builtin_instance(Builtin::Foreign(Impl(p)));
        c.extend([
            LocalGet(layout),
            RefTestNonNull(HeapType::Concrete(ty)),
            If(E),
        ]);
        field(ty, 0, layout, c);
        let size = match p {
            Primitive::Byte | Primitive::Boolean => 1,
            Primitive::Char | Primitive::Short => 2,
            Primitive::Float | Primitive::Int => 4,
            _ => 8,
        };
        c.extend([I64Const(size), I64Ne]);
        if size > 1 {
            field(ty, 1, layout, c);
            c.extend([I32Eqz, I32Or]);
        }
        reject_message(
            Builtin::IllegalArgumentException,
            "Invalid scalar layout",
            l,
            c,
        );
        c.extend([Br(1), End]);
    }
    throw(Builtin::UnsupportedOperationException, l, c);
    c.push(End);
}

pub(super) fn bind<R: Read + Seek>(
    bound: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let desc = 1 + u32::from(bound);
    let options = desc + 1;
    let ty = options + 1;
    let sig = ty + 1;
    let layout = sig + 1;
    let list = layout + 1;
    let index = list + 1;
    nonnull(desc, l, c);
    nonnull(options, l, c);
    if bound {
        validate_symbol(1, l, c)?;
    }
    c.extend([
        LocalGet(options),
        cast(l.classes.load("[Ljava/lang/foreign/Linker$Option;")?),
        ArrayLen,
    ]);
    reject(Builtin::UnsupportedOperationException, l, c);
    let descriptor = l.builtin_instance(Builtin::Foreign(DescriptorImpl));
    field(descriptor, 0, desc, c);
    c.extend([LocalTee(layout), RefIsNull, I32Eqz, If(E)]);
    validate_layout(layout, l, c);
    c.push(End);
    field(descriptor, 1, desc, c);
    c.extend([
        LocalSet(list),
        Block(E),
        Loop(E),
        LocalGet(index),
        LocalGet(list),
        Call(virtual_call(LIST, "size", "()I", l)?),
        I32GeU,
        BrIf(1),
        LocalGet(list),
        LocalGet(index),
        Call(virtual_call(LIST, "get", "(I)Ljava/lang/Object;", l)?),
        LocalSet(layout),
    ]);
    validate_layout(layout, l, c);
    c.extend([
        LocalGet(index),
        I32Const(1),
        I32Add,
        LocalSet(index),
        Br(0),
        End,
        End,
    ]);
    c.extend([
        LocalGet(desc),
        Call(virtual_call(
            Builtin::Foreign(Descriptor),
            "toMethodType",
            "()Ljava/lang/invoke/MethodType;",
            l,
        )?),
        LocalTee(ty),
        Call(virtual_call(
            method_type::BUILTIN,
            "toMethodDescriptorString",
            "()Ljava/lang/String;",
            l,
        )?),
        LocalSet(sig),
        LocalGet(ty),
    ]);
    if !bound {
        let segment = l.classes.load_builtin(Builtin::Foreign(Segment));
        c.extend([
            I32Const(0),
            Call(l.class_mirror(segment).1),
            ArrayNewFixed {
                array_type_index: l.classes.load("[Ljava/lang/Class;")?,
                array_size: 1,
            },
            Call(virtual_call(
                method_type::BUILTIN,
                "insertParameterTypes",
                "(I[Ljava/lang/Class;)Ljava/lang/invoke/MethodType;",
                l,
            )?),
        ]);
    }
    l.handle_features.downcall = true;
    c.extend([
        if bound {
            LocalGet(1)
        } else {
            RefNull(NULL_REF)
        },
        LocalGet(sig),
        ArrayNewFixed {
            array_type_index: l.classes.load("[Ljava/lang/Object;")?,
            array_size: 2,
        },
        I32Const(KIND),
        I32Const(0),
        RefNull(NULL_REF),
        StructNew(l.builtin_instance(method_handle::HANDLE)),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

pub(in crate::wasm::bytecode) fn dispatch<R: Read + Seek>(
    class: u32,
    kind: u32,
    target: u32,
    locals: &mut Vec<ValType>,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let symbol = 3 + locals.len() as u32;
    let sig = symbol + 1;
    let args = sig + 1;
    let offset = args + 1;
    let index = offset + 1;
    let tag = index + 1;
    let bits = tag + 1;
    locals.extend([
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I64,
    ]);
    let array = l.classes.load("[Ljava/lang/Object;")?;
    let chars = l.classes.load("[C")?;
    let longs = l.classes.load("[J")?;
    field(class, kind, 0, c);
    c.extend([I32Const(KIND), I32Eq, If(E)]);
    field(class, target, 0, c);
    c.extend([
        cast(array),
        I32Const(0),
        ArrayGet(array),
        LocalTee(symbol),
        RefIsNull,
        If(E),
        LocalGet(1),
        cast(array),
        I32Const(0),
        ArrayGet(array),
        LocalSet(symbol),
        I32Const(1),
        LocalSet(offset),
        End,
    ]);
    validate_symbol(symbol, l, c)?;
    field(class, target, 0, c);
    c.extend([cast(array), I32Const(1), ArrayGet(array)]);
    c.extend(standard::backing(l.runtime_string(), chars));
    c.extend([
        LocalTee(sig),
        cast(chars),
        ArrayLen,
        I32Const(3),
        I32Sub,
        ArrayNewDefault(longs),
        LocalSet(args),
        Block(E),
        Loop(E),
        LocalGet(index),
        LocalGet(args),
        cast(longs),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(sig),
        cast(chars),
        LocalGet(index),
        I32Const(1),
        I32Add,
        ArrayGetU(chars),
        LocalSet(tag),
        Block(E),
    ]);
    for p in Primitive::VALUES {
        c.extend([
            LocalGet(tag),
            I32Const(p.descriptor().as_bytes()[0] as i32),
            I32Eq,
            If(E),
            LocalGet(args),
            cast(longs),
            LocalGet(index),
            LocalGet(1),
            cast(array),
            LocalGet(offset),
            LocalGet(index),
            I32Add,
            ArrayGet(array),
            Call(l.reflect_helper(InvokeHelper::HandleArgument(Type::Primitive(p)))),
        ]);
        native_access::pack(p, c);
        c.extend([ArraySet(longs), Br(1), End]);
    }
    throw(Builtin::WrongMethodTypeException, l, c);
    c.extend([
        End,
        LocalGet(index),
        I32Const(1),
        I32Add,
        LocalSet(index),
        Br(0),
        End,
        End,
    ]);
    let heap = l.builtin_instance(Builtin::Foreign(Heap));
    address(heap, symbol, c);
    c.extend([
        LocalGet(sig),
        cast(chars),
        LocalGet(args),
        cast(longs),
        Call(l.import(Import::NativeDowncall)),
        LocalSet(tag),
        LocalSet(bits),
    ]);
    for p in Primitive::VALUES {
        c.extend([
            LocalGet(tag),
            I32Const(p.descriptor().as_bytes()[0] as i32),
            I32Eq,
            If(E),
            LocalGet(bits),
        ]);
        native_access::unpack(p, c);
        c.extend([Call(l.wrapper_factory(p)), Return, End]);
    }
    c.extend([
        LocalGet(tag),
        I32Const(b'V' as i32),
        I32Eq,
        If(E),
        RefNull(NULL_REF),
        Return,
        End,
    ]);
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(End);
    Ok(())
}
