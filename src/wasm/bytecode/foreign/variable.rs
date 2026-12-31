//! Segment VarHandles use the same compiled coordinates as layout handles.
//! The ordinary MethodHandle machinery checks and adapts call-site types.
use super::*;
use crate::java::classfile::{MethodRef, SYNTHETIC, VARARGS};
use crate::wasm::bytecode::{
    Value as Slot,
    language::{
        method_handle,
        var_handle::{self, SEGMENT_HANDLE, modes},
    },
    reflection::{InvokeHelper, Type},
};
use wasm_encoder::HeapType;

const FACTORY: &str = "([Ljava/lang/foreign/MemoryLayout$PathElement;)Ljava/lang/invoke/VarHandle;";
const MAKE: &str = "(Ljava/lang/foreign/MemoryLayout;[Ljava/lang/foreign/MemoryLayout$PathElement;Z)Ljava/lang/invoke/VarHandle;";
const ACCESS: &str = "(Ljava/lang/invoke/VarHandle;[Ljava/lang/Object;I)Ljava/lang/Object;";
const LAYOUT: Builtin = Builtin::Foreign(Layout);
const SEGMENT: Builtin = Builtin::Foreign(Segment);
const OWNER: Builtin = Builtin::Foreign(PathImpl);

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Abstract(bool),
    Factory(bool, bool),
    Make,
    Access,
}
impl Op {
    runtime_methods! {
       [pub(super) fn] class, name, descriptor => Self;
       (Value, "varHandle", "()Ljava/lang/invoke/VarHandle;") => Self::Abstract(false),
       (Layout, "varHandle" | "arrayElementVarHandle", FACTORY) => Self::Abstract(true),
       (Impl(_) | AddressImpl, "varHandle", "()Ljava/lang/invoke/VarHandle;") => Self::Factory(false,false),
       (Impl(_) | PaddingImpl | SequenceImpl | StructImpl | UnionImpl | AddressImpl, "varHandle", FACTORY) => Self::Factory(true,false),
       (Impl(_) | PaddingImpl | SequenceImpl | StructImpl | UnionImpl | AddressImpl, "arrayElementVarHandle", FACTORY) => Self::Factory(true,true),
       (PathImpl, "segmentHandle", MAKE) => Self::Make,
       (PathImpl, "segmentAccess", ACCESS) => Self::Access,
    }
    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Abstract(args) => ABSTRACT | if args { VARARGS } else { 0 },
                Self::Factory(args, _) => {
                    if args {
                        VARARGS
                    } else {
                        0
                    }
                }
                _ => STATIC | SYNTHETIC,
            }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract(_) => c.push(W::Unreachable),
            Self::Factory(path, array) => {
                c.push(W::LocalGet(0));
                if path {
                    c.push(W::LocalGet(1));
                } else {
                    c.extend([
                        W::I32Const(0),
                        W::ArrayNewDefault(
                            l.classes
                                .load("[Ljava/lang/foreign/MemoryLayout$PathElement;")?,
                        ),
                    ]);
                }
                c.extend([
                    W::I32Const(array as i32),
                    W::Call(static_call(class, OWNER, "segmentHandle", MAKE, l)?),
                ]);
            }
            Self::Make => return make(class, l, c),
            Self::Access => return access(l, c),
        }
        Ok(vec![])
    }
}

// Locals shared by make and compile_runs.
const PLAN: u32 = 3;
const SELECTED: u32 = 4;
const DIMENSIONS: u32 = 11;
// A dereference ends a run of ordinary layout steps. Compile each run once,
// linking [root, address layout, strides, next] to the next run. Keep the
// original three-slot plan for the last run and for paths without pointers.
fn compile_runs<R: Read + Seek>(
    class: u32,
    objects: u32,
    longs: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const CURSOR: u32 = 12;
    const START: u32 = 13;
    const ROOT: u32 = 14;
    const PART: u32 = 15;
    const RUN: u32 = 16;
    const PREVIOUS: u32 = 17;
    const END: u32 = 18;
    let elements = l.classes.load(path::ELEMENTS)?;
    let element = l.builtin_instance(OWNER);
    let address = l.builtin_instance(Builtin::Foreign(AddressImpl));
    let get = |slot| {
        [
            W::LocalGet(RUN),
            cast(objects),
            W::I32Const(slot),
            W::ArrayGet(objects),
        ]
    };
    nonnull(1, l, c);
    c.extend([
        W::LocalGet(0),
        W::LocalSet(ROOT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::LocalGet(1),
        cast(elements),
        W::ArrayLen,
        W::I32Eq,
        W::LocalTee(END),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        cast(elements),
        W::LocalGet(CURSOR),
        W::ArrayGet(elements),
        W::LocalSet(PART),
    ]);
    nonnull(PART, l, c);
    field(element, path::KIND, PART, c);
    c.extend([
        W::I32Const(path::DEREFERENCE),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::LocalGet(CURSOR),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(CURSOR),
        W::Br(2),
        W::End,
        W::End,
    ]);
    // Reuse the caller's array for the common, unsplit path.
    c.extend([
        W::LocalGet(ROOT),
        W::LocalGet(END),
        W::LocalGet(START),
        W::I32Eqz,
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(1),
        W::Else,
        W::LocalGet(CURSOR),
        W::LocalGet(START),
        W::I32Sub,
        W::ArrayNewDefault(elements),
        W::LocalTee(PART),
        cast(elements),
        W::I32Const(0),
        W::LocalGet(1),
        cast(elements),
        W::LocalGet(START),
        W::LocalGet(CURSOR),
        W::LocalGet(START),
        W::I32Sub,
        W::ArrayCopy {
            array_type_index_dst: elements,
            array_type_index_src: elements,
        },
        W::LocalGet(PART),
        W::End,
        W::Call(static_call(class, OWNER, "compilePath", handles::PLAN, l)?),
        W::LocalSet(RUN),
    ]);
    c.extend(get(1));
    c.push(W::LocalSet(SELECTED));
    c.extend(get(2));
    c.extend([
        cast(longs),
        W::ArrayLen,
        W::I32Const(1),
        W::I32ShrU,
        W::LocalGet(DIMENSIONS),
        W::I32Add,
        W::LocalSet(DIMENSIONS),
        W::LocalGet(END),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(SELECTED),
        W::RefTestNonNull(HeapType::Concrete(address)),
        W::I32Eqz,
    ]);
    reject(Builtin::IllegalArgumentException, l, c);
    field(address, address_layout::TARGET, SELECTED, c);
    c.extend([W::LocalTee(ROOT), W::RefIsNull]);
    reject(Builtin::IllegalArgumentException, l, c);
    for slot in 0..3 {
        c.extend(get(slot));
    }
    c.extend([
        W::RefNull(NULL_REF),
        W::ArrayNewFixed {
            array_type_index: objects,
            array_size: 4,
        },
        W::LocalSet(RUN),
        W::End,
        W::LocalGet(PREVIOUS),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::LocalGet(RUN),
        W::LocalSet(PLAN),
        W::Else,
        W::LocalGet(PREVIOUS),
        cast(objects),
        W::I32Const(3),
        W::LocalGet(RUN),
        W::ArraySet(objects),
        W::End,
        W::LocalGet(END),
        W::BrIf(1),
        W::LocalGet(RUN),
        W::LocalSet(PREVIOUS),
        W::LocalGet(CURSOR),
        W::I32Const(1),
        W::I32Add,
        W::LocalTee(CURSOR),
        W::LocalSet(START),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(vec![
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}

fn make<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const COORDS: u32 = 5;
    const KIND: u32 = 6;
    const LITTLE: u32 = 7;
    const MASK: u32 = 8;
    const CACHE_INDEX: u32 = 9;
    const RESULT: u32 = 10;
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let longs = l.classes.load("[J")?;
    let classes = l.classes.load("[Ljava/lang/Class;")?;
    let segment = l.classes.load_builtin(SEGMENT);
    let vh = l.builtin_instance(SEGMENT_HANDLE);
    let run_locals = compile_runs(class, objects, longs, l, c)?;
    c.push(W::Block(BlockType::Empty));
    // The support mask is indexed by VarHandle.AccessMode ordinal.
    for p in Primitive::VALUES.into_iter().chain([Primitive::Void]) {
        use Primitive::*;
        let (kind, width, mask) = match p {
            Boolean | Byte => (Impl(p), 1, 0xff),
            Char | Short => (Impl(p), 2, 0xff),
            Int => (Impl(p), 4, i32::MAX),
            Long => (Impl(p), 8, i32::MAX),
            Float => (Impl(p), 4, 0x7ffff),
            Double => (Impl(p), 8, 0x7ffff),
            Void => (AddressImpl, 8, i32::MAX),
        };
        let ty = l.classes.load_builtin(Builtin::Foreign(kind));
        c.extend([
            W::LocalGet(SELECTED),
            W::RefTestNonNull(HeapType::Concrete(ty)),
            W::If(BlockType::Empty),
            W::I32Const(p as i32),
            W::LocalSet(KIND),
        ]);
        field(ty, 1, SELECTED, c);
        c.extend([W::LocalSet(LITTLE), W::I32Const(mask), W::I32Const(3)]);
        field(ty, 0, SELECTED, c);
        c.extend([W::I64Const(width), W::I64GeU, W::Select, W::LocalSet(MASK)]);
        // Cache only root layouts. A target-bearing address also depends on
        // the pointee layout and cannot use this finite primitive cache.
        c.extend([
            W::LocalGet(0),
            W::LocalGet(SELECTED),
            W::RefEq,
            W::LocalGet(2),
            W::I32Eqz,
            W::I32And,
        ]);
        if p == Void {
            field(ty, 3, SELECTED, c);
            c.extend([W::RefIsNull, W::I32And]);
        }
        c.push(W::If(BlockType::Empty));
        field(ty, 0, SELECTED, c);
        c.extend([
            W::I64Ctz,
            W::I32WrapI64,
            W::I32Const(2),
            W::I32Mul,
            W::LocalGet(LITTLE),
            W::I32Add,
            W::I32Const(1 + 128 * p as i32),
            W::I32Add,
            W::LocalSet(CACHE_INDEX),
            W::End,
            W::Br(1),
            W::End,
        ]);
    }
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(W::End);
    let cache = l.builtin_global(
        "java/lang/foreign/ValueLayout/rootVarHandles",
        Slot::Ref(objects),
    );
    c.extend([
        W::LocalGet(CACHE_INDEX),
        W::If(BlockType::Empty),
        W::GlobalGet(cache),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::I32Const(1 + 9 * 128),
        W::ArrayNewDefault(objects),
        W::GlobalSet(cache),
        W::End,
        W::GlobalGet(cache),
        cast(objects),
        W::LocalGet(CACHE_INDEX),
        W::ArrayGet(objects),
        W::LocalTee(RESULT),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(RESULT),
        W::Return,
        W::End,
        W::End,
    ]);
    c.extend([
        W::Call(l.primitive_mirror(Primitive::Long).1),
        W::LocalGet(DIMENSIONS),
        W::I32Const(2),
        W::I32Add,
        W::LocalGet(2),
        W::I32Add,
        W::ArrayNew(classes),
        W::LocalTee(COORDS),
        cast(classes),
        W::I32Const(0),
        W::Call(l.class_mirror(segment).1),
        W::ArraySet(classes),
        W::LocalGet(KIND),
        W::LocalGet(LITTLE),
        W::I32Const(0),
        W::LocalGet(PLAN),
        W::LocalGet(2),
        W::LocalGet(COORDS),
        W::LocalGet(SELECTED),
        W::Call(virtual_call(
            Builtin::Foreign(Value),
            "carrier",
            "()Ljava/lang/Class;",
            l,
        )?),
        W::LocalGet(MASK),
        W::StructNew(vh),
        W::LocalSet(RESULT),
        W::LocalGet(CACHE_INDEX),
        W::If(BlockType::Empty),
        W::GlobalGet(cache),
        cast(objects),
        W::LocalGet(CACHE_INDEX),
        W::LocalGet(RESULT),
        W::ArraySet(objects),
        W::End,
        W::LocalGet(RESULT),
    ]);
    let mut locals = vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
    ];
    locals.extend(run_locals);
    Ok(locals)
}

pub(in crate::wasm::bytecode) fn call_site<R: Read + Seek>(
    reference: &MethodRef,
    n: usize,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let ty = l.classes.load_builtin(SEGMENT_HANDLE);
    let mode = l.classes.load_builtin(var_handle::MODE);
    let id = modes::ACCESS
        .iter()
        .position(|m| m.0 == reference.name)
        .unwrap();
    c.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(ty)),
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(var_handle::adapt::ADAPTED))),
        W::I32Or,
        W::If(BlockType::Empty),
        W::Call(l.initialize(mode)),
    ]);
    field(l.classes.load_builtin(var_handle::HANDLE), 2, 0, c);
    c.push(W::If(BlockType::Empty));
    for exact in [true, false] {
        c.extend([
            W::LocalGet(0),
            W::GlobalGet(l.object_constant(var_handle::MODE, modes::NAMES[id]).index),
            W::Call(virtual_call(
                var_handle::HANDLE,
                "toMethodHandle",
                "(Ljava/lang/invoke/VarHandle$AccessMode;)Ljava/lang/invoke/MethodHandle;",
                l,
            )?),
        ]);
        for arg in 1..=n {
            c.push(W::LocalGet(arg as u32));
        }
        c.extend([
            W::Call(virtual_call(
                method_handle::HANDLE,
                if exact { "invokeExact" } else { "invoke" },
                &reference.descriptor,
                l,
            )?),
            W::Return,
            if exact { W::Else } else { W::End },
        ]);
    }
    c.push(W::End);
    Ok(())
}

pub(in crate::wasm::bytecode) fn dispatch<R: Read + Seek>(
    handle: u32,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let ty = l.classes.load_builtin(SEGMENT_HANDLE);
    let caller = l.classes.load_builtin(OWNER);
    c.extend([
        W::LocalGet(handle),
        W::RefTestNonNull(HeapType::Concrete(ty)),
        W::If(BlockType::Empty),
        W::LocalGet(handle),
        W::LocalGet(1),
        W::LocalGet(id),
        W::Call(static_call(caller, OWNER, "segmentAccess", ACCESS, l)?),
        W::Return,
        W::End,
    ]);
    Ok(())
}

fn access<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<Vec<ValType>> {
    const VIEW: u32 = 3;
    const SELECTED: u32 = 4;
    const ROOT: u32 = 11;
    const BASE: u32 = 12;
    const PLAN: u32 = 13;
    const CURSOR: u32 = 14;
    const OFFSET: u32 = 15;
    const INDEX: u32 = 16;
    const FIRST: u32 = 17;
    const RUN: u32 = 18;
    let ty = l.classes.load_builtin(SEGMENT_HANDLE);
    let args = l.classes.load("[Ljava/lang/Object;")?;
    let longs = l.classes.load("[J")?;
    let unbox = l.reflect_helper(InvokeHelper::HandleArgument(Type::Primitive(
        Primitive::Long,
    )));
    let arg = |i| {
        [
            W::LocalGet(1),
            cast(args),
            W::I32Const(i),
            W::ArrayGet(args),
        ]
    };
    let part = |i, c: &mut Vec<W<'static>>| {
        c.extend([
            W::LocalGet(RUN),
            cast(args),
            W::I32Const(i),
            W::ArrayGet(args),
        ]);
    };
    field(ty, 3, 0, c);
    c.push(W::LocalSet(RUN));
    part(0, c);
    c.push(W::LocalSet(ROOT));
    part(1, c);
    c.push(W::LocalSet(SELECTED));
    c.extend(arg(0));
    c.push(W::LocalSet(VIEW));
    nonnull(VIEW, l, c);
    c.extend(arg(1));
    c.extend([W::Call(unbox), W::LocalSet(BASE)]);
    field(ty, 4, 0, c);
    c.extend([
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(ROOT),
        W::LocalGet(BASE),
    ]);
    c.extend(arg(2));
    c.extend([
        W::Call(unbox),
        W::Call(virtual_call(LAYOUT, "scale", "(JJ)J", l)?),
        W::LocalSet(BASE),
        W::I32Const(3),
        W::Else,
        W::I32Const(2),
        W::End,
        W::LocalSet(FIRST),
    ]);
    c.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
    part(2, c);
    handles::evaluate(
        args,
        longs,
        unbox,
        PLAN,
        CURSOR,
        OFFSET,
        INDEX,
        W::LocalGet(FIRST),
        l,
        c,
    );
    c.extend([
        W::LocalGet(VIEW),
        W::LocalGet(BASE),
        W::LocalGet(ROOT),
        W::Call(virtual_call(
            SEGMENT,
            "asSlice",
            "(JLjava/lang/foreign/MemoryLayout;)Ljava/lang/foreign/MemorySegment;",
            l,
        )?),
        W::LocalSet(VIEW),
        W::LocalGet(RUN),
        cast(args),
        W::ArrayLen,
        W::I32Const(3),
        W::I32Eq,
        W::BrIf(1),
        // Resolve only through the guest address table, preserving the
        // address layout's byte order and the target allocation's guards.
        W::LocalGet(VIEW),
        W::LocalGet(SELECTED),
        W::LocalGet(OFFSET),
        W::Call(virtual_call(SEGMENT, "get", address_io::GET, l)?),
        W::LocalSet(VIEW),
        W::LocalGet(FIRST),
        W::LocalGet(CURSOR),
        W::I32Const(1),
        W::I32ShrU,
        W::I32Add,
        W::LocalSet(FIRST),
        W::I64Const(0),
        W::LocalSet(BASE),
    ]);
    part(3, c);
    c.push(W::LocalSet(RUN));
    part(0, c);
    c.push(W::LocalSet(ROOT));
    part(1, c);
    c.extend([
        W::LocalSet(SELECTED),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(VIEW),
        W::LocalGet(OFFSET),
        W::LocalGet(SELECTED),
        W::Call(virtual_call(LAYOUT, "byteSize", "()J", l)?),
        W::Call(virtual_call(
            SEGMENT,
            "asSlice",
            "(JJ)Ljava/lang/foreign/MemorySegment;",
            l,
        )?),
        W::LocalSet(VIEW),
    ]);
    let mut locals = vec![PAYLOAD; 2];
    locals.extend(var_access::access(ty, l, c)?);
    locals.extend([
        PAYLOAD,
        ValType::I64,
        PAYLOAD,
        ValType::I32,
        ValType::I64,
        ValType::I64,
        ValType::I32,
        PAYLOAD,
    ]);
    Ok(locals)
}
