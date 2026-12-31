//! Heap and direct memory segments use packed WasmGC storage. Guest addresses
//! are virtual identifiers and never expose pointers into the host process.
mod address_io;
mod address_layout;
mod allocate_from;
mod arena;
mod array_copy;
mod cleanup;
mod descriptor;
#[cfg(feature = "native-access")]
pub(super) mod downcall;
mod linkage;
mod descriptor_text;
mod descriptor_type;
mod diagnostics;
use diagnostics::{Error, reject_layout, reject_message};
mod elements;
mod group;
mod group_text;
pub(super) mod handles;
mod layout_copy;
mod live_addresses;
mod mapping;
mod padding;
mod path;
mod pointers;
mod primitive_storage;
pub(super) use primitive_storage::emit as primitive_bytes;
mod reinterpret;
mod sequence;
mod slicing;
mod storage;
mod strings;
mod var_access;
pub(super) mod variable;
use arena::{array_scope, check_segment};
pub(super) use arena::{direct_base, direct_scope, scope_check_function};
mod buffer;
pub(super) mod layouts;
mod ranges;
use super::boxing::Primitive;
use super::{
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    instant::static_call,
    link::{Linker, NULL_REF},
};
use crate::java::classfile::{ABSTRACT, FINAL, INTERFACE, PUBLIC, STATIC};
use Class::*;
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    Segment,
    Heap,
    Layout,
    Value,
    Of(Primitive),
    Impl(Primitive),
    Scope,
    HeapScope,
    Arena,
    Allocator,
    ArenaImpl,
    SliceAllocator,
    Padding,
    PaddingImpl,
    Sequence,
    SequenceImpl,
    Group,
    Struct,
    Union,
    StructImpl,
    UnionImpl,
    Path,
    PathImpl,
    Descriptor,
    DescriptorImpl,
    Address,
    AddressImpl,
    AddressEntry,
    CleanupEntry,
    AutoCleanup,
    LiveEntry,
    SegmentSplit,
    NativeLinker, NativeLinkerImpl, LinkOption, OptionImpl, Lookup, LookupChain, EmptyLookup,
}
impl Class {
    pub(super) fn name(self) -> &'static str {
        match self {
            NativeLinker => "java/lang/foreign/Linker",
            LinkOption => "java/lang/foreign/Linker$Option",
            Lookup => "java/lang/foreign/SymbolLookup",
            NativeLinkerImpl => "unjw/internal/GuestLinker",
            OptionImpl => "unjw/internal/LinkOption",
            LookupChain => "unjw/internal/LookupChain",
            EmptyLookup => "unjw/internal/EmptyLookup",
            Arena => "java/lang/foreign/Arena",
            Allocator => "java/lang/foreign/SegmentAllocator",
            ArenaImpl => "unjw/internal/Arena",
            SliceAllocator => "unjw/internal/SliceAllocator",
            Scope => "java/lang/foreign/MemorySegment$Scope",
            HeapScope => "unjw/internal/HeapScope",
            Padding => "java/lang/foreign/PaddingLayout",
            PaddingImpl => "unjw/internal/PaddingLayout",
            Sequence => "java/lang/foreign/SequenceLayout",
            SequenceImpl => "unjw/internal/SequenceLayout",
            Group => "java/lang/foreign/GroupLayout",
            Struct => "java/lang/foreign/StructLayout",
            Union => "java/lang/foreign/UnionLayout",
            StructImpl => "unjw/internal/StructLayout",
            UnionImpl => "unjw/internal/UnionLayout",
            Address => "java/lang/foreign/AddressLayout",
            AddressImpl => "unjw/internal/AddressLayout",
            AutoCleanup => "unjw/internal/AutoSegmentCleanup",
            CleanupEntry => "unjw/internal/SegmentCleanup",
            SegmentSplit => "unjw/internal/SegmentSpliterator",
            LiveEntry => "unjw/internal/LiveAllocation",
            AddressEntry => "unjw/internal/AddressEntry",
            Descriptor => "java/lang/foreign/FunctionDescriptor",
            DescriptorImpl => "unjw/internal/FunctionDescriptor",
            Path => "java/lang/foreign/MemoryLayout$PathElement",
            PathImpl => "unjw/internal/LayoutPathElement",
            Layout => "java/lang/foreign/MemoryLayout",
            Value => "java/lang/foreign/ValueLayout",
            Of(p) => layouts::info(p).interface,
            Impl(p) => layouts::info(p).implementation,
            Segment => "java/lang/foreign/MemorySegment",
            Heap => "unjw/internal/HeapSegment",
        }
    }
    pub(super) fn access(self) -> u16 {
        match self {
            NativeLinker | LinkOption | Lookup | Segment | Layout | Value | Of(_) | Scope | Arena | Allocator | Padding | Sequence
            | Struct | Union | Group | Path | Descriptor | Address => PUBLIC | INTERFACE | ABSTRACT,
            Heap | Impl(_) | HeapScope | ArenaImpl | SliceAllocator | PaddingImpl
            | SequenceImpl | StructImpl | UnionImpl | PathImpl | DescriptorImpl | AddressImpl
            | AddressEntry | CleanupEntry | AutoCleanup | LiveEntry | SegmentSplit | NativeLinkerImpl | OptionImpl | LookupChain | EmptyLookup => FINAL,
        }
    }
    pub(super) fn interfaces(self) -> &'static [Builtin] {
        match self {
            NativeLinker | LinkOption | Lookup => &[],
            NativeLinkerImpl => &[Builtin::Foreign(NativeLinker)],
            OptionImpl => &[Builtin::Foreign(LinkOption)],
            LookupChain | EmptyLookup => &[Builtin::Foreign(Lookup)],
            Segment | Layout | Scope | Allocator | Path | Descriptor | AddressEntry
            | CleanupEntry | LiveEntry => &[],
            AutoCleanup => &[Builtin::Sam(super::sam::RUNNABLE)],
            SegmentSplit => &[Builtin::Collections(super::collections::Class::Spliterator)],
            AddressImpl => &[Builtin::Foreign(Address)],
            DescriptorImpl => &[Builtin::Foreign(Descriptor)],
            PathImpl => &[Builtin::Foreign(Path)],
            StructImpl => &[Builtin::Foreign(Struct)],
            UnionImpl => &[Builtin::Foreign(Union)],
            Struct | Union => &[Builtin::Foreign(Group)],
            Arena => &[Builtin::Foreign(Allocator), Builtin::AutoCloseable],
            ArenaImpl => &[Builtin::Foreign(Arena)],
            SliceAllocator => &[Builtin::Foreign(Allocator)],
            HeapScope => &[Builtin::Foreign(Scope)],
            Value | Padding | Sequence | Group => &[Builtin::Foreign(Layout)],
            PaddingImpl => &[Builtin::Foreign(Padding)],
            SequenceImpl => &[Builtin::Foreign(Sequence)],
            Address | Of(_) => &[Builtin::Foreign(Value)],
            Impl(p) => layouts::info(p).interfaces,
            Heap => &[Builtin::Foreign(Segment), Builtin::Foreign(Allocator)],
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            Heap => &[
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I64,
            ],
            HeapScope => &[
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,      // public scope when this is a guarded view
                PAYLOAD,      // pending cleanups
                PAYLOAD,      // first confined cleanup
                ValType::I32, // first confined resource already registered
                #[cfg(feature = "native-access")]
                PAYLOAD, // defining loader retained by a loader lookup and its symbols
            ],
            ArenaImpl | AutoCleanup => &[PAYLOAD],
            SliceAllocator => &[PAYLOAD, ValType::I64],
            PaddingImpl => &[ValType::I64, ValType::I64, PAYLOAD],
            AddressImpl => &[ValType::I64, ValType::I32, PAYLOAD, PAYLOAD],
            CleanupEntry => &[PAYLOAD; 3],
            OptionImpl => &[ValType::I32; 2],
            #[cfg(feature = "native-access")]
            EmptyLookup => &[ValType::I32, PAYLOAD],
            LookupChain => &[PAYLOAD; 2],
            SegmentSplit => elements::FIELDS,
            LiveEntry | AddressEntry => &[PAYLOAD, PAYLOAD],
            DescriptorImpl => &[PAYLOAD, PAYLOAD],
            PathImpl => &[ValType::I32, PAYLOAD, ValType::I64, ValType::I64],
            StructImpl | UnionImpl | SequenceImpl => {
                &[ValType::I64, ValType::I64, PAYLOAD, PAYLOAD, ValType::I64]
            }
            Impl(_) => &[ValType::I64, ValType::I32, PAYLOAD],
            _ => &[],
        }
    }
}
const BASE: u32 = 5;
const SCOPE: u32 = 4;
const OFFSET: u32 = 1;
const SIZE: u32 = 2;
const READ_ONLY: u32 = 3;
#[derive(Clone, Copy)]
pub(super) enum Method {
    Abstract,
    Array(Primitive),
    Copy,
    CopyFrom,
    Fill,
    Slice(bool),
    ReadOnly,
    LongField(u32),
    Flag,
    Alignment,
    Base,
    Buffer,
    Mismatch,
    GetScope,
    Accessible,
    Alive,
    Equals(bool),
    Hash(bool),
    SegmentText,
    RunCleanup,
    Overlap,
    LayoutOp(layouts::Op),
    OfBuffer,
    RangeMismatch,
    AlignedSlice,
    LayoutSlice,
    Native,
    ArenaOp(arena::Op),
    AllocateFrom(allocate_from::Op),
    ArrayCopy(bool),
    LayoutCopy(bool),
    Slicing(Option<bool>),
    StringOp(strings::Op),
    Prefix,
    Scale,
    PaddingOp(padding::Op),
    SequenceOp(sequence::Op),
    GroupOp(group::Op),
    PathOp(path::Op),
    HandleOp(handles::Op),
    VariableOp(variable::Op),
    PointerOp(pointers::Op),
    StorageOp(storage::Op),
    LiveOp(live_addresses::Op),
    MappingOp(mapping::Op),
    ElementsOp(elements::Op),
    ReinterpretOp(reinterpret::Op),
    AddressIoOp(address_io::Op),
    AddressLayoutOp(address_layout::Op),
    DescriptorOp(descriptor::Op),
    Linkage(linkage::Op),
}
impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (Segment,"copy","(Ljava/lang/foreign/MemorySegment;Ljava/lang/foreign/ValueLayout;JLjava/lang/Object;II)V")=>Self::ArrayCopy(true),
        (Segment,"copy","(Ljava/lang/Object;ILjava/lang/foreign/MemorySegment;Ljava/lang/foreign/ValueLayout;JI)V")=>Self::ArrayCopy(false),
        (Segment,"copy","(Ljava/lang/foreign/MemorySegment;Ljava/lang/foreign/ValueLayout;JLjava/lang/foreign/MemorySegment;Ljava/lang/foreign/ValueLayout;JJ)V")=>Self::LayoutCopy(false),
        (Allocator | ArenaImpl | SliceAllocator | Heap,"allocateFrom","(Ljava/lang/foreign/ValueLayout;Ljava/lang/foreign/MemorySegment;Ljava/lang/foreign/ValueLayout;JJ)Ljava/lang/foreign/MemorySegment;")=>Self::LayoutCopy(true),
        (Allocator,"slicingAllocator"|"prefixAllocator","(Ljava/lang/foreign/MemorySegment;)Ljava/lang/foreign/SegmentAllocator;")=>Self::Slicing(Some(name=="slicingAllocator")),
        (SliceAllocator,"allocate","(JJ)Ljava/lang/foreign/MemorySegment;")=>Self::Slicing(None),
        (Heap,"allocate","(JJ)Ljava/lang/foreign/MemorySegment;")=>Self::Prefix,
        (Layout | Impl(_) | PaddingImpl | SequenceImpl | StructImpl | UnionImpl | AddressImpl,"scale","(JJ)J")=>Self::Scale,
        (AutoCleanup, "run", "()V") => Self::RunCleanup,
        (Segment, "ofBuffer", "(Ljava/nio/Buffer;)Ljava/lang/foreign/MemorySegment;") => Self::OfBuffer,
        (Segment, "mismatch", "(Ljava/lang/foreign/MemorySegment;JJLjava/lang/foreign/MemorySegment;JJ)J") => Self::RangeMismatch,
        (Segment | Heap, "asSlice", "(JLjava/lang/foreign/MemoryLayout;)Ljava/lang/foreign/MemorySegment;") => Self::LayoutSlice,
        (Segment | Heap, "asSlice", "(JJJ)Ljava/lang/foreign/MemorySegment;") => Self::AlignedSlice,
        (Segment | Heap, "scope", "()Ljava/lang/foreign/MemorySegment$Scope;") => Self::GetScope,
        (Segment | Heap, "isAccessibleBy", "(Ljava/lang/Thread;)Z") => Self::Accessible,
        (Segment | Heap, "asOverlappingSlice", "(Ljava/lang/foreign/MemorySegment;)Ljava/util/Optional;") => Self::Overlap,
        (Scope | HeapScope, "isAlive", "()Z") => Self::Alive,
        (Scope | HeapScope | Segment | Heap, "equals", "(Ljava/lang/Object;)Z") => Self::Equals(matches!(class, Scope | HeapScope)),
        (Heap | Segment, "toString", "()Ljava/lang/String;") => Self::SegmentText,
        (Scope | HeapScope | Segment | Heap, "hashCode", "()I") => Self::Hash(matches!(class, Scope | HeapScope)),
        (Segment, "ofArray", "([B)Ljava/lang/foreign/MemorySegment;") => Self::Array(Primitive::Byte),
        (Segment, "ofArray", "([C)Ljava/lang/foreign/MemorySegment;") => Self::Array(Primitive::Char),
        (Segment, "ofArray", "([S)Ljava/lang/foreign/MemorySegment;") => Self::Array(Primitive::Short),
        (Segment, "ofArray", "([I)Ljava/lang/foreign/MemorySegment;") => Self::Array(Primitive::Int),
        (Segment, "ofArray", "([F)Ljava/lang/foreign/MemorySegment;") => Self::Array(Primitive::Float),
        (Segment, "ofArray", "([J)Ljava/lang/foreign/MemorySegment;") => Self::Array(Primitive::Long),
        (Segment, "ofArray", "([D)Ljava/lang/foreign/MemorySegment;") => Self::Array(Primitive::Double),
        (Segment, "copy", "(Ljava/lang/foreign/MemorySegment;JLjava/lang/foreign/MemorySegment;JJ)V") => Self::Copy,
        (Segment | Heap, "address", "()J") => Self::LongField(OFFSET),
        (Segment | Heap, "byteSize", "()J") => Self::LongField(SIZE),
        (Segment | Heap, "maxByteAlignment", "()J") => Self::Alignment,
        (Segment | Heap, "isNative", "()Z")=>Self::Native,
        (Segment | Heap, "isReadOnly", "()Z") => Self::Flag,
        (Segment | Heap, "asReadOnly", "()Ljava/lang/foreign/MemorySegment;") => Self::ReadOnly,
        (Segment | Heap, "asSlice", "(J)Ljava/lang/foreign/MemorySegment;") => Self::Slice(false),
        (Segment | Heap, "asSlice", "(JJ)Ljava/lang/foreign/MemorySegment;") => Self::Slice(true),
        (Segment | Heap, "fill", "(B)Ljava/lang/foreign/MemorySegment;") => Self::Fill,
        (Segment | Heap, "copyFrom", "(Ljava/lang/foreign/MemorySegment;)Ljava/lang/foreign/MemorySegment;") => Self::CopyFrom,
        (Segment | Heap, "mismatch", "(Ljava/lang/foreign/MemorySegment;)J") => Self::Mismatch,
        (Segment | Heap, "heapBase", "()Ljava/util/Optional;") => Self::Base,
        (Segment | Heap, "asByteBuffer", "()Ljava/nio/ByteBuffer;") => Self::Buffer,
    }
    pub(super) fn signatures(class: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::operation_signatures(class)
            .chain(layouts::entries(class).map(|(n, d, _)| (n, d)))
            .chain(arena::Op::operation_signatures(class))
            .chain(padding::Op::operation_signatures(class))
            .chain(group::entries(class).map(|(n, d, _)| (n, d)))
            .chain(path::Op::operation_signatures(class))
            .chain(handles::Op::operation_signatures(class))
            .chain(variable::Op::operation_signatures(class))
            .chain(pointers::Op::operation_signatures(class))
            .chain(storage::Op::operation_signatures(class))
            .chain(live_addresses::Op::operation_signatures(class))
            .chain(mapping::Op::operation_signatures(class))
            .chain(elements::Op::operation_signatures(class))
            .chain(reinterpret::Op::operation_signatures(class))
            .chain(address_io::Op::operation_signatures(class))
            .chain(address_layout::Op::operation_signatures(class))
            .chain(descriptor::Op::operation_signatures(class))
            .chain(linkage::Op::operation_signatures(class))
            .chain(sequence::Op::operation_signatures(class))
            .chain(strings::Op::operation_signatures(class))
            .chain(allocate_from::entries(class).map(|(n, d, _)| (n, d)))
    }
    pub(super) fn find(class: Class, name: &str, descriptor: &str) -> Option<Self> {
        if let Some(op) = linkage::Op::operation(class, name, descriptor) { return Some(Self::Linkage(op)); }
        if let Some((_, _, op)) =
            group::entries(class).find(|(n, d, _)| *n == name && *d == descriptor)
        {
            return Some(Self::GroupOp(op));
        }
        if let Some(op) = path::Op::operation(class, name, descriptor) {
            return Some(Self::PathOp(op));
        }
        if let Some(op) = handles::Op::operation(class, name, descriptor) {
            return Some(Self::HandleOp(op));
        }
        if let Some(op) = variable::Op::operation(class, name, descriptor) {
            return Some(Self::VariableOp(op));
        }
        if let Some(op) = pointers::Op::operation(class, name, descriptor) {
            return Some(Self::PointerOp(op));
        }
        if let Some(op) = storage::Op::operation(class, name, descriptor) {
            return Some(Self::StorageOp(op));
        }
        if let Some(op) = live_addresses::Op::operation(class, name, descriptor) {
            return Some(Self::LiveOp(op));
        }
        if let Some(op) = mapping::Op::operation(class, name, descriptor) {
            return Some(Self::MappingOp(op));
        }
        if let Some(op) = elements::Op::operation(class, name, descriptor) {
            return Some(Self::ElementsOp(op));
        }
        if let Some(op) = reinterpret::Op::operation(class, name, descriptor) {
            return Some(Self::ReinterpretOp(op));
        }
        if let Some(op) = address_io::Op::operation(class, name, descriptor) {
            return Some(Self::AddressIoOp(op));
        }
        if let Some(op) = address_layout::Op::operation(class, name, descriptor) {
            return Some(Self::AddressLayoutOp(op));
        }
        if let Some(op) = descriptor::Op::operation(class, name, descriptor) {
            return Some(Self::DescriptorOp(op));
        }
        if let Some(op) = padding::Op::operation(class, name, descriptor) {
            return Some(Self::PaddingOp(op));
        }
        if let Some(op) = sequence::Op::operation(class, name, descriptor) {
            return Some(Self::SequenceOp(op));
        }
        if let Some(op) = strings::Op::operation(class, name, descriptor) {
            return Some(if class == Segment {
                Self::Abstract
            } else {
                Self::StringOp(op)
            });
        }
        if let Some(op) = arena::Op::operation(class, name, descriptor) {
            return Some(if op.is_abstract(class) {
                Self::Abstract
            } else {
                Self::ArenaOp(op)
            });
        }
        if let Some((_, _, op)) =
            allocate_from::entries(class).find(|(n, d, _)| *n == name && *d == descriptor)
        {
            return Some(Self::AllocateFrom(op));
        }
        let op = Self::operation(class, name, descriptor).or_else(|| {
            layouts::entries(class)
                .find(|(n, d, _)| *n == name && *d == descriptor)
                .map(|(_, _, op)| Self::LayoutOp(op))
        })?;
        Some(
            if class.access() & INTERFACE != 0
                && op.access() & STATIC == 0
                && !matches!(op, Self::LayoutCopy(true))
            {
                Self::Abstract
            } else {
                op
            },
        )
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Self::ArenaOp(op) => op.access(),
            Self::PaddingOp(op) => op.access(),
            Self::SequenceOp(op) => op.access(),
            Self::PathOp(op) => op.access(),
            Self::HandleOp(op) => op.access(),
            Self::VariableOp(op) => op.access(),
            Self::PointerOp(op) => op.access(),
            Self::StorageOp(op) => op.access(),
            Self::LiveOp(op) => op.access(),
            Self::MappingOp(op) => op.access(),
            Self::ElementsOp(op) => op.access(),
            Self::ReinterpretOp(op) => op.access(),
            Self::AddressIoOp(op) => op.access(),
            Self::AddressLayoutOp(op) => op.access(),
            Self::DescriptorOp(op) => op.access(),
            Self::Linkage(op) => op.access(),
            Self::GroupOp(op) => op.access(),
            Self::AllocateFrom(op) => op.access(),
            Self::Abstract => PUBLIC | ABSTRACT,
            Self::ArrayCopy(_)
            | Self::LayoutCopy(false)
            | Self::Slicing(Some(_))
            | Self::Array(_)
            | Self::Copy
            | Self::OfBuffer
            | Self::RangeMismatch => PUBLIC | STATIC,
            _ => PUBLIC,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<super::Body> {
        let mut locals = vec![];
        let heap = linker.builtin_instance(Builtin::Foreign(Heap));
        let array = linker.classes.load("[B")?;
        let c = &mut code;
        let backing = |local, c: &mut Vec<_>| {
            field(heap, 0, local, c);
        };
        let index = |local, start, c: &mut Vec<_>| {
            field(heap, OFFSET, local, c);
            c.extend([W::LocalGet(start), W::I32WrapI64, W::I32Add]);
        };
        let bounds = Builtin::IndexOutOfBoundsException;
        match self {
            Self::PaddingOp(op) => locals = op.emit(class, linker, c)?,
            Self::SequenceOp(op) => locals = op.emit(class, linker, c)?,
            Self::PathOp(op) => locals = op.emit(class, linker, c)?,
            Self::HandleOp(op) => locals = op.emit(class, linker, c)?,
            Self::VariableOp(op) => locals = op.emit(class, linker, c)?,
            Self::PointerOp(op) => locals = op.emit(class, linker, c)?,
            Self::StorageOp(op) => locals = op.emit(class, linker, c)?,
            Self::LiveOp(op) => locals = op.emit(class, linker, c)?,
            Self::MappingOp(op) => locals = op.emit(class, linker, c)?,
            Self::ElementsOp(op) => locals = op.emit(class, linker, c)?,
            Self::ReinterpretOp(op) => locals = op.emit(class, linker, c)?,
            Self::AddressIoOp(op) => locals = op.emit(class, linker, c)?,
            Self::AddressLayoutOp(op) => locals = op.emit(class, linker, c)?,
            Self::Linkage(op) => locals = op.emit(class, linker, c)?,
            Self::DescriptorOp(op) => locals = op.emit(class, linker, c)?,
            Self::GroupOp(op) => locals = op.emit(class, linker, c)?,
            Self::Prefix => locals = slicing::prefix(linker, c)?,
            Self::Scale => {
                for arg in [1, 2] {
                    c.extend([W::LocalGet(arg), W::I64Const(0), W::I64LtS]);
                    reject(Builtin::IllegalArgumentException, linker, c);
                }
                locals.push(ValType::I64);
                c.extend([
                    W::LocalGet(0),
                    W::Call(virtual_call(
                        Builtin::Foreign(Layout),
                        "byteSize",
                        "()J",
                        linker,
                    )?),
                    W::LocalTee(3),
                    W::I64Eqz,
                    W::If(BlockType::Empty),
                    W::LocalGet(1),
                    W::Return,
                    W::End,
                    W::LocalGet(2),
                    W::I64Const(i64::MAX),
                    W::LocalGet(1),
                    W::I64Sub,
                    W::LocalGet(3),
                    W::I64DivU,
                    W::I64GtU,
                ]);
                reject(Builtin::ArithmeticException, linker, c);
                c.extend([
                    W::LocalGet(2),
                    W::LocalGet(3),
                    W::I64Mul,
                    W::LocalGet(1),
                    W::I64Add,
                ]);
            }
            Self::StringOp(op) => locals = op.emit(class, heap, array, linker, c)?,
            Self::ArrayCopy(to_array) => {
                locals = array_copy::emit(to_array, heap, array, linker, c)?
            }
            Self::LayoutCopy(allocate) => {
                locals = layout_copy::emit(allocate, class, heap, linker, c)?
            }
            Self::Slicing(factory) => locals = slicing::emit(factory, heap, linker, c)?,
            Self::ArenaOp(op) => locals = op.emit(heap, array, linker, c)?,
            Self::AllocateFrom(op) => locals = op.emit(class, linker, c)?,
            Self::RunCleanup => locals = cleanup::drain(class, None, linker, c)?,
            Self::SegmentText => diagnostics::segment_text(heap, linker, c)?,
            Self::Native => native(heap, 0, linker, c),
            Self::Abstract => c.push(W::Unreachable),
            Self::Array(p) => {
                let ty = linker.classes.load(&format!("[{}", p.descriptor()))?;
                let width = match p {
                    Primitive::Byte => 1,
                    Primitive::Short | Primitive::Char => 2,
                    Primitive::Int | Primitive::Float => 4,
                    Primitive::Long | Primitive::Double => 8,
                    Primitive::Boolean | Primitive::Void => unreachable!(),
                };
                nonnull(0, linker, c);
                // Segment byte offsets are unsigned Wasm32 indices.
                c.extend([
                    W::LocalGet(0),
                    cast(ty),
                    W::ArrayLen,
                    W::I32Const((u32::MAX / width) as i32),
                    W::I32GtU,
                ]);
                reject(Builtin::UnsupportedOperationException, linker, c);
                c.extend([
                    W::LocalGet(0),
                    W::I32Const(0),
                    W::LocalGet(0),
                    cast(ty),
                    W::ArrayLen,
                    W::I32Const(width as i32),
                    W::I32Mul,
                    W::I32Const(0),
                    W::LocalGet(0),
                ]);
                array_scope(linker, c);
                c.extend([W::I64Const(0), W::StructNew(heap)]);
            }
            Self::LongField(OFFSET) => address(heap, 0, c),
            Self::LongField(i) => {
                field(heap, i, 0, c);
                c.push(W::I64ExtendI32U);
            }
            Self::Flag => field(heap, READ_ONLY, 0, c),
            Self::Alignment => {
                address(heap, 0, c);
                storage::limit_alignment(0, linker, c)?;
                c.extend([
                    W::LocalTee(1),
                    W::I64Const(0),
                    W::LocalGet(1),
                    W::I64Sub,
                    W::I64And,
                    W::I64Const(1 << 62),
                    W::LocalGet(1),
                    W::I64Eqz,
                    W::I32Eqz,
                    W::Select,
                ]);
                locals.push(ValType::I64);
            }
            Self::ReadOnly => {
                for i in 0..3 {
                    field(heap, i, 0, c);
                }
                c.push(W::I32Const(1));
                field(heap, SCOPE, 0, c);
                field(heap, BASE, 0, c);
                c.push(W::StructNew(heap));
            }
            Self::Slice(has_size) => {
                range(heap, 0, 1, has_size.then_some(2), linker, c);
                field(heap, 0, 0, c);
                index(0, 1, c);
                if has_size {
                    c.extend([W::LocalGet(2), W::I32WrapI64]);
                } else {
                    field(heap, SIZE, 0, c);
                    c.extend([W::LocalGet(1), W::I32WrapI64, W::I32Sub]);
                }
                field(heap, READ_ONLY, 0, c);
                field(heap, SCOPE, 0, c);
                field(heap, BASE, 0, c);
                c.push(W::StructNew(heap));
            }
            Self::Copy | Self::CopyFrom | Self::Fill => {
                let dst = if matches!(self, Self::Copy) { 2 } else { 0 };
                if dst == 2 {
                    nonnull(0, linker, c);
                    nonnull(2, linker, c);
                }
                if matches!(self, Self::CopyFrom) {
                    nonnull(1, linker, c);
                }
                field(heap, READ_ONLY, dst, c);
                reject(Builtin::IllegalArgumentException, linker, c);
                check_segment(heap, dst, linker, c)?;
                if dst == 2 {
                    check_segment(heap, 0, linker, c)?;
                }
                if matches!(self, Self::CopyFrom) {
                    check_segment(heap, 1, linker, c)?;
                }
                if dst == 2 {
                    range(heap, 0, 1, Some(4), linker, c);
                    range(heap, 2, 3, Some(4), linker, c);
                    backing(2, c);
                    index(2, 3, c);
                    backing(0, c);
                    index(0, 1, c);
                    c.extend([W::LocalGet(4), W::I32WrapI64]);
                } else {
                    if matches!(self, Self::CopyFrom) {
                        field(heap, SIZE, 1, c);
                        field(heap, SIZE, 0, c);
                        c.push(W::I32GtU);
                        reject(bounds, linker, c);
                    }
                    backing(0, c);
                    field(heap, OFFSET, 0, c);
                    if matches!(self, Self::Fill) {
                        c.push(W::LocalGet(1));
                        field(heap, SIZE, 0, c);
                    } else {
                        backing(1, c);
                        field(heap, OFFSET, 1, c);
                        field(heap, SIZE, 1, c);
                    }
                }
                c.push(if matches!(self, Self::Fill) {
                    storage::fill(linker)?
                } else {
                    storage::copy(linker)?
                });
                if dst == 0 {
                    c.push(W::LocalGet(0));
                }
            }
            Self::Base => {
                field(heap, READ_ONLY, 0, c);
                native(heap, 0, linker, c);
                c.push(W::I32Or);
                c.extend([
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                ]);
                field(heap, 0, 0, c);
                c.extend([
                    W::End,
                    W::Call(static_call(
                        class,
                        Builtin::Http(super::http::Class::Optional),
                        "ofNullable",
                        "(Ljava/lang/Object;)Ljava/util/Optional;",
                        linker,
                    )?),
                ]);
            }
            Self::Buffer => {
                let sc = linker.classes.load_builtin(Builtin::Foreign(HeapScope));
                field(heap, SCOPE, 0, c);
                c.extend([
                    cast(sc),
                    W::StructGet {
                        struct_type_index: sc,
                        field_index: 2,
                    },
                    W::I32Const(pointers::UNMAPPED),
                    W::I32Eq,
                ]);
                reject(Builtin::UnsupportedOperationException, linker, c);
                native(heap, 0, linker, c);
                c.push(W::If(BlockType::Result(PAYLOAD)));
                buffer::as_direct(heap, linker, c);
                c.push(W::Else);
                field(heap, 0, 0, c);
                c.extend([
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(array)),
                    W::I32Eqz,
                ]);
                reject_message(
                    Builtin::UnsupportedOperationException,
                    "Not an address to an heap-allocated byte array",
                    linker,
                    c,
                );
                let buffer = Builtin::Nio(super::nio::Class::ByteBuffer);
                locals.push(PAYLOAD);
                for i in 0..3 {
                    field(heap, i, 0, c);
                }
                c.extend([
                    W::Call(static_call(
                        class,
                        buffer,
                        "wrap",
                        "([BII)Ljava/nio/ByteBuffer;",
                        linker,
                    )?),
                    W::Call(virtual_call(
                        buffer,
                        "slice",
                        "()Ljava/nio/ByteBuffer;",
                        linker,
                    )?),
                    W::LocalSet(1),
                ]);
                field(heap, READ_ONLY, 0, c);
                c.extend([
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        buffer,
                        "asReadOnlyBuffer",
                        "()Ljava/nio/ByteBuffer;",
                        linker,
                    )?),
                    W::Else,
                    W::LocalGet(1),
                    W::End,
                ]);
                c.push(W::End);
            }
            Self::LayoutOp(op) => locals = op.emit(heap, array, linker, c)?,
            Self::OfBuffer => locals = buffer::of_buffer(heap, linker, c)?,
            Self::RangeMismatch => locals = ranges::mismatch(heap, linker, c)?,
            Self::LayoutSlice => {
                nonnull(2, linker, c);
                let layout = Builtin::Foreign(Layout);
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::LocalGet(2),
                    W::Call(virtual_call(layout, "byteSize", "()J", linker)?),
                    W::LocalGet(2),
                    W::Call(virtual_call(layout, "byteAlignment", "()J", linker)?),
                    W::Call(virtual_call(
                        Builtin::Foreign(Segment),
                        "asSlice",
                        "(JJJ)Ljava/lang/foreign/MemorySegment;",
                        linker,
                    )?),
                ]);
            }
            Self::AlignedSlice => locals = ranges::slice(heap, linker, c)?,
            Self::GetScope => pointers::public_scope(heap, linker, c)?,
            Self::Accessible => {
                nonnull(1, linker, c);
                let scope = linker.classes.load_builtin(Builtin::Foreign(HeapScope));
                for i in 0..2 {
                    field(heap, SCOPE, 0, c);
                    c.extend([
                        cast(scope),
                        W::StructGet {
                            struct_type_index: scope,
                            field_index: 1,
                        },
                    ]);
                    if i == 0 {
                        c.push(W::RefIsNull);
                    }
                }
                c.extend([W::LocalGet(1), W::RefEq, W::I32Or]);
            }
            Self::Alive => {
                field(
                    linker.classes.load_builtin(Builtin::Foreign(HeapScope)),
                    2,
                    0,
                    c,
                );
                c.push(W::I32Eqz);
            }
            Self::Equals(scope) | Self::Hash(scope) => {
                let ty = if scope {
                    linker.builtin_instance(Builtin::Foreign(HeapScope))
                } else {
                    heap
                };
                if !scope {
                    pointers::native_identity(heap, matches!(self, Self::Equals(_)), linker, c);
                }
                if matches!(self, Self::Equals(_)) {
                    c.extend([
                        W::LocalGet(1),
                        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(ty)),
                        W::If(BlockType::Result(ValType::I32)),
                    ]);
                    field(ty, 0, 0, c);
                    field(ty, 0, 1, c);
                    c.push(W::RefEq);
                    if scope {
                        field(ty, 0, 0, c);
                        c.extend([
                            W::RefIsNull,
                            W::I32Eqz,
                            W::LocalGet(0),
                            W::LocalGet(1),
                            W::RefEq,
                            W::I32Or,
                            W::I32And,
                        ]);
                    }
                    if !scope {
                        native(heap, 1, linker, c);
                        c.extend([W::I32Eqz, W::I32And]);
                        field(heap, OFFSET, 0, c);
                        field(heap, OFFSET, 1, c);
                        c.extend([W::I32Eq, W::I32And]);
                    }
                    c.extend([W::Else, W::I32Const(0), W::End]);
                } else {
                    field(ty, 0, 0, c);
                    c.push(W::Call(static_call(
                        class,
                        Builtin::System,
                        "identityHashCode",
                        "(Ljava/lang/Object;)I",
                        linker,
                    )?));
                    if !scope {
                        field(heap, OFFSET, 0, c);
                        c.push(W::I32Add);
                    }
                }
            }
            Self::Overlap => {
                nonnull(1, linker, c);
                locals.extend([ValType::I32; 3]);
                // OpenJDK 25 tests both start/end pairs independently. Its
                // length uses the other end relative to this segment's origin,
                // including when the other segment is strictly contained.
                field(heap, 0, 0, c);
                field(heap, 0, 1, c);
                c.push(W::RefEq);
                for i in 0..2 {
                    field(heap, OFFSET, i, c);
                    field(heap, SIZE, i, c);
                    c.extend([W::I32Add, W::LocalTee(2 + i)]);
                    field(heap, OFFSET, 1 - i, c);
                    c.extend([W::I32GtU, W::I32And]);
                }
                c.push(W::If(BlockType::Result(PAYLOAD)));
                field(heap, 0, 0, c);
                for local in [0, 1, 0, 1] {
                    field(heap, OFFSET, local, c);
                }
                c.extend([W::I32GtU, W::Select, W::LocalTee(4)]);
                for _ in 0..2 {
                    c.extend([W::LocalGet(2), W::LocalGet(4), W::I32Sub, W::LocalGet(3)]);
                    field(heap, OFFSET, 0, c);
                    c.push(W::I32Sub);
                }
                c.extend([W::I32LtU, W::Select]);
                field(heap, READ_ONLY, 0, c);
                field(heap, SCOPE, 0, c);
                field(heap, BASE, 0, c);
                c.extend([
                    W::StructNew(heap),
                    W::Else,
                    W::RefNull(NULL_REF),
                    W::End,
                    W::Call(static_call(
                        class,
                        Builtin::Http(super::http::Class::Optional),
                        "ofNullable",
                        "(Ljava/lang/Object;)Ljava/util/Optional;",
                        linker,
                    )?),
                ]);
            }
            Self::Mismatch => {
                nonnull(1, linker, c);
                check_segment(heap, 0, linker, c)?;
                check_segment(heap, 1, linker, c)?;
                locals.push(ValType::I32);
                c.extend([W::Block(BlockType::Empty), W::Loop(BlockType::Empty)]);
                for local in 0..2 {
                    field(heap, SIZE, local, c);
                    c.extend([W::LocalGet(2), W::I32Eq, W::BrIf(1)]);
                }
                for local in 0..2 {
                    backing(local, c);
                    field(heap, OFFSET, local, c);
                    c.extend([W::LocalGet(2), W::I32Add, storage::read(linker)?]);
                }
                c.extend([
                    W::I32Ne,
                    W::If(BlockType::Empty),
                    W::LocalGet(2),
                    W::I64ExtendI32U,
                    W::Return,
                    W::End,
                    W::LocalGet(2),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(2),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::I64Const(-1),
                    W::LocalGet(2),
                    W::I64ExtendI32U,
                ]);
                field(heap, SIZE, 0, c);
                field(heap, SIZE, 1, c);
                c.extend([W::I32Eq, W::Select]);
            }
        }
        c.push(W::End);
        Ok(super::Body::new(locals, code))
    }
}
fn reject<R: Read + Seek>(ex: Builtin, linker: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(W::If(BlockType::Empty));
    throw(ex, linker, c);
    c.push(W::End);
}
// Check in 64 bits before narrowing. Subtraction avoids offset + length overflow.
fn range<R: Read + Seek>(
    heap: u32,
    local: u32,
    start: u32,
    len: Option<u32>,
    linker: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    c.push(W::LocalGet(start));
    field(heap, SIZE, local, c);
    c.extend([W::I64ExtendI32U, W::I64GtU]);
    reject(Builtin::IndexOutOfBoundsException, linker, c);
    if let Some(n) = len {
        c.push(W::LocalGet(n));
        field(heap, SIZE, local, c);
        c.extend([W::I64ExtendI32U, W::LocalGet(start), W::I64Sub, W::I64GtU]);
        reject(Builtin::IndexOutOfBoundsException, linker, c);
    }
}

fn native<R: Read + Seek>(heap: u32, local: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    field(heap, SCOPE, local, c);
    let sc = l.classes.load_builtin(Builtin::Foreign(HeapScope));
    c.extend([
        cast(sc),
        W::StructGet {
            struct_type_index: sc,
            field_index: 0,
        },
        W::RefIsNull,
    ]);
}
fn address(heap: u32, local: u32, c: &mut Vec<W<'static>>) {
    field(heap, BASE, local, c);
    field(heap, OFFSET, local, c);
    c.extend([W::I64ExtendI32U, W::I64Add]);
}
