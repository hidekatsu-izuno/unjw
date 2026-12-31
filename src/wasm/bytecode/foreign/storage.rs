//! Storage operations after the segment's bounds, scope and write checks.
//! Keep packed arrays on WasmGC and share the NIO host handle for mappings.
use super::*;
use crate::wasm::{archive_runtime::Import, bytecode::nio};
use wasm_encoder::HeapType;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Map,
    Alignment,
    Read,
    Write,
    Length,
    Copy,
    Fill,
}

const ALIGN_DESC: &str = "(Ljava/lang/foreign/MemorySegment;)J";
const READ_DESC: &str = "(Ljava/lang/Object;I)I";
const WRITE_DESC: &str = "(Ljava/lang/Object;II)V";
const LENGTH_DESC: &str = "(Ljava/lang/Object;)I";
const COPY_DESC: &str = "(Ljava/lang/Object;ILjava/lang/Object;II)V";
const FILL_DESC: &str = "(Ljava/lang/Object;III)V";

impl Op {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Heap, "mappedSegment", "(Ljava/nio/MappedByteBuffer;Ljava/lang/foreign/Arena;)Ljava/lang/foreign/MemorySegment;") => Self::Map,
        (Heap, "storageAlignment", ALIGN_DESC) => Self::Alignment,
        (Heap, "storageRead", READ_DESC) => Self::Read,
        (Heap, "storageWrite", WRITE_DESC) => Self::Write,
        (Heap, "storageLength", LENGTH_DESC) => Self::Length,
        (Heap, "storageCopy", COPY_DESC) => Self::Copy,
        (Heap, "storageFill", FILL_DESC) => Self::Fill,
    }
    pub(super) fn access(self) -> u16 {
        PUBLIC | STATIC | crate::java::classfile::SYNTHETIC
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        _class: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let heap = l.classes.load_builtin(Builtin::Foreign(Heap));
        if matches!(self, Self::Alignment) {
            native(heap, 0, l, c);
            c.extend([W::If(BlockType::Empty), W::I64Const(0), W::Return, W::End]);
            for (desc, width) in [
                ("[B", 1),
                ("[C", 2),
                ("[S", 2),
                ("[I", 4),
                ("[F", 4),
                ("[J", 8),
                ("[D", 8),
            ] {
                let ty = l.classes.load(desc)?;
                field(heap, 0, 0, c);
                c.extend([
                    W::RefTestNonNull(HeapType::Concrete(ty)),
                    W::If(BlockType::Empty),
                    W::I64Const(width),
                    W::Return,
                    W::End,
                ]);
            }
            c.push(W::Unreachable);
            return Ok(vec![]);
        }
        if matches!(self, Self::Map) {
            let layout = nio::Layout::load(l)?;
            layout.view_backing(0, c);
            layout.position_address(0, c);
            layout.remaining(0, c);
            layout.read_only(0, c);
            c.extend([
                W::LocalGet(1),
                W::Call(virtual_call(
                    Builtin::Foreign(Arena),
                    "scope",
                    "()Ljava/lang/foreign/MemorySegment$Scope;",
                    l,
                )?),
            ]);
            const OWNER: u32 = 2;
            const STORAGE: u32 = 3;
            c.push(W::LocalTee(OWNER));
            direct_base(l, c);
            c.push(W::StructNew(l.builtin_instance(Builtin::Foreign(Heap))));
            c.push(W::Call(static_call(
                heap,
                Builtin::Foreign(Heap),
                "registerAllocation",
                "(Ljava/lang/foreign/MemorySegment;)Ljava/lang/foreign/MemorySegment;",
                l,
            )?));
            let sc = l.classes.load_builtin(Builtin::Foreign(HeapScope));
            layout.view_backing(0, c);
            c.push(W::LocalSet(STORAGE));
            cleanup::register_resource(sc, OWNER, STORAGE, l, c)?;
            return Ok(vec![PAYLOAD; 2]);
        }
        let array = l.classes.load("[B")?;
        let mapped = l
            .classes
            .load_builtin(Builtin::Nio(nio::Class::MappedStorage));
        let test = || W::RefTestNonNull(HeapType::Concrete(array));
        c.extend([W::LocalGet(0), test()]);
        if matches!(self, Self::Copy) {
            c.extend([W::LocalGet(2), test(), W::I32And]);
        }
        c.push(W::If(if matches!(self, Self::Length | Self::Read) {
            BlockType::Result(ValType::I32)
        } else {
            BlockType::Empty
        }));
        c.extend([W::LocalGet(0), cast(array)]);
        match self {
            Self::Length => c.extend([
                W::ArrayLen,
                W::Else,
                W::LocalGet(0),
                cast(mapped),
                W::StructGet {
                    struct_type_index: mapped,
                    field_index: 1,
                },
            ]),
            Self::Copy => {
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    cast(array),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::ArrayCopy {
                        array_type_index_dst: array,
                        array_type_index_src: array,
                    },
                    W::Else,
                ]);
                // Only mapped handles and packed byte arrays can cross the NIO boundary.
                for index in [0, 2] {
                    c.extend([
                        W::LocalGet(index),
                        test(),
                        W::LocalGet(index),
                        W::RefTestNonNull(HeapType::Concrete(mapped)),
                        W::I32Or,
                    ]);
                }
                c.extend([W::I32And, W::If(BlockType::Empty)]);
                // NIO takes source first, Wasm array.copy takes destination first.
                for i in [2, 3, 0, 1, 4] {
                    c.push(W::LocalGet(i))
                }
                nio::mapping::copy_bytes(l, c);
                c.push(W::Else);
                // For overlapping views into one array, copy toward lower
                // addresses whenever the destination starts after the source.
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(2),
                    W::RefEq,
                    W::LocalGet(1),
                    W::LocalGet(3),
                    W::I32GtU,
                    W::I32And,
                    W::If(BlockType::Empty),
                ]);
                for backward in [true, false] {
                    c.extend([
                        W::Block(BlockType::Empty),
                        W::Loop(BlockType::Empty),
                        W::LocalGet(4),
                        W::I32Eqz,
                        W::BrIf(1),
                        W::LocalGet(4),
                        W::I32Const(1),
                        W::I32Sub,
                        W::LocalSet(4),
                    ]);
                    for object in [0, 2] {
                        c.extend([W::LocalGet(object), W::LocalGet(object + 1)]);
                        if backward {
                            c.extend([W::LocalGet(4), W::I32Add]);
                        }
                    }
                    c.extend([read(l)?, write(l)?]);
                    if !backward {
                        for pos in [1, 3] {
                            c.extend([
                                W::LocalGet(pos),
                                W::I32Const(1),
                                W::I32Add,
                                W::LocalSet(pos),
                            ]);
                        }
                    }
                    c.extend([
                        W::Br(0),
                        W::End,
                        W::End,
                        if backward { W::Else } else { W::End },
                    ]);
                }
                c.push(W::End);
            }
            Self::Fill => {
                c.extend([
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::ArrayFill(array),
                    W::Else,
                    W::LocalGet(3),
                    W::I32Eqz,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    write(l)?,
                    // Double the initialized prefix, truncating the final copy.
                    W::I32Const(1),
                    W::LocalSet(4),
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(3),
                    W::LocalGet(4),
                    W::I32Sub,
                    W::LocalTee(5),
                    W::I32Eqz,
                    W::BrIf(1),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::I32Add,
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(4),
                    W::LocalGet(5),
                    W::LocalGet(4),
                    W::LocalGet(5),
                    W::I32LtU,
                    W::Select,
                    W::LocalTee(5),
                    copy(l)?,
                    W::LocalGet(4),
                    W::LocalGet(5),
                    W::I32Add,
                    W::LocalSet(4),
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
            }
            Self::Read | Self::Write => {
                let store = matches!(self, Self::Write);
                c.push(W::LocalGet(1));
                if store {
                    c.extend([W::LocalGet(2), W::ArraySet(array)])
                } else {
                    c.push(W::ArrayGetU(array))
                }
                c.push(W::Else);
                primitive_storage::emit(store, l, c)?;
                c.extend([
                    W::LocalGet(0),
                    cast(mapped),
                    W::StructGet {
                        struct_type_index: mapped,
                        field_index: 0,
                    },
                    W::RefAsNonNull,
                    W::LocalGet(1),
                    W::I32Const(1),
                    W::I32Const(1),
                    W::I32Const(store as i32),
                ]);
                if store {
                    c.extend([W::LocalGet(2), W::I64ExtendI32U])
                } else {
                    c.push(W::I64Const(0))
                }
                c.push(W::Call(l.import(Import::NioMappedBits)));
                nio::mapping::reject_status(l, c);
                c.push(if store { W::Drop } else { W::I32WrapI64 });
            }
            Self::Map | Self::Alignment => unreachable!(),
        }
        c.push(W::End);
        Ok(if matches!(self, Self::Fill) {
            vec![ValType::I32; 2]
        } else {
            vec![]
        })
    }
}

pub(super) fn read<R: Read + Seek>(l: &mut Linker<R>) -> Result<W<'static>> {
    call(l, "storageRead", READ_DESC)
}

pub(super) fn write<R: Read + Seek>(l: &mut Linker<R>) -> Result<W<'static>> {
    call(l, "storageWrite", WRITE_DESC)
}

pub(super) fn length<R: Read + Seek>(l: &mut Linker<R>) -> Result<W<'static>> {
    call(l, "storageLength", LENGTH_DESC)
}

pub(super) fn copy<R: Read + Seek>(l: &mut Linker<R>) -> Result<W<'static>> {
    call(l, "storageCopy", COPY_DESC)
}

pub(super) fn fill<R: Read + Seek>(l: &mut Linker<R>) -> Result<W<'static>> {
    call(l, "storageFill", FILL_DESC)
}
fn call<R: Read + Seek>(l: &mut Linker<R>, name: &str, descriptor: &str) -> Result<W<'static>> {
    let owner = Builtin::Foreign(Heap);
    let heap = l.classes.load_builtin(owner);
    Ok(W::Call(static_call(heap, owner, name, descriptor, l)?))
}

// OR the effective address with the array element width. Its lowest set
// bit then gives the guaranteed alignment. Native storage contributes zero.
pub(super) fn limit_alignment<R: Read + Seek>(
    segment: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        W::LocalGet(segment),
        call(l, "storageAlignment", ALIGN_DESC)?,
        W::I64Or,
    ]);
    Ok(())
}
