//! Scoped guest storage. Every allocation owns one WasmGC array. Closing an
//! arena invalidates its views together; reclamation is left to WasmGC.
use super::*;
const ALLOC: &str = "(JJ)Ljava/lang/foreign/MemorySegment;";
const FACTORY: &str = "()Ljava/lang/foreign/Arena;";
const CHECK: &str = "(Ljava/lang/Object;)V";
const THREAD: u32 = 1;
const CLOSED: u32 = 2;
const CLOSEABLE: u32 = 3;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    New {
        confined: bool,
        closeable: bool,
        global: bool,
    },
    Check,
    Scope,
    Close,
    Allocate,
    Bytes,
    Layout(bool),
}

pub(in crate::wasm::bytecode) fn scope_check_function<R: Read + Seek>(
    l: &mut Linker<R>,
) -> Result<u32> {
    let owner = Builtin::Foreign(HeapScope);
    let class = l.classes.load_builtin(owner);
    static_call(class, owner, "checkAccess", CHECK, l)
}
pub(super) fn check_segment<R: Read + Seek>(
    heap: u32,
    local: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    field(heap, SCOPE, local, c);
    c.push(W::Call(scope_check_function(l)?));
    Ok(())
}
fn scope<R: Read + Seek>(
    confined: bool,
    closeable: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    c.push(if confined {
        W::Call(l.current_thread())
    } else {
        W::RefNull(NULL_REF)
    });
    c.extend([
        W::I32Const(0),
        W::I32Const(closeable as i32),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
    ]);
    finish_scope(l.builtin_instance(Builtin::Foreign(HeapScope)), c);
}

pub(super) fn finish_scope(sc: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        W::RefNull(NULL_REF),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        #[cfg(feature = "native-access")]
        W::RefNull(NULL_REF),
        W::StructNew(sc),
    ]);
}
pub(super) fn array_scope<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    scope(false, false, l, c)
}
pub(in crate::wasm::bytecode) fn direct_scope<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    c.push(W::RefNull(NULL_REF));
    if l.classes.target_release() >= 22 {
        scope(false, false, l, c);
    }
}
// Reserve a distinct address window for each array. The backing length is
// limited to a signed i32. The guest never dereferences a numeric address.
pub(in crate::wasm::bytecode) fn direct_base<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    if l.classes.target_release() < 22 {
        c.push(W::I64Const(0));
        return;
    }
    let next = l.foreign_memory().0;
    c.extend([
        W::GlobalGet(next),
        W::I64Const(1 << 32),
        W::I64Add,
        W::GlobalSet(next),
        W::GlobalGet(next),
        W::I64Eqz,
    ]);
    reject(Builtin::OutOfMemoryError, l, c);
    c.push(W::GlobalGet(next));
}
impl Op {
    runtime_methods! {
        [pub(super) fn] class,name,descriptor=>Self;
        (Arena,"ofConfined"|"ofAuto"|"ofShared"|"global",FACTORY)=>Self::New{confined:name=="ofConfined",closeable:matches!(name,"ofConfined"|"ofShared"),global:name=="global"},
        (Arena|ArenaImpl,"scope","()Ljava/lang/foreign/MemorySegment$Scope;")=>Self::Scope,
        (Arena|ArenaImpl,"close","()V")=>Self::Close,
        (Allocator|Arena|ArenaImpl,"allocate",ALLOC)=>Self::Allocate,
        (Allocator|ArenaImpl|SliceAllocator|Heap,"allocate","(J)Ljava/lang/foreign/MemorySegment;")=>Self::Bytes,
        (Allocator|ArenaImpl|SliceAllocator|Heap,"allocate","(Ljava/lang/foreign/MemoryLayout;)Ljava/lang/foreign/MemorySegment;"|"(Ljava/lang/foreign/MemoryLayout;J)Ljava/lang/foreign/MemorySegment;")=>Self::Layout(descriptor.contains(";J")),
        (HeapScope,"checkAccess",CHECK)=>Self::Check,
    }
    pub(super) fn is_abstract(self, class: Class) -> bool {
        matches!(class, Arena | Allocator)
            && matches!(self, Self::Scope | Self::Close | Self::Allocate)
    }
    pub(super) fn access(self) -> u16 {
        if matches!(self, Self::New { .. } | Self::Check) {
            PUBLIC | STATIC
        } else {
            PUBLIC
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        heap: u32,
        array: u32,
        l: &mut Linker<R>,
        c: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let arena = l.classes.load_builtin(Builtin::Foreign(ArenaImpl));
        let sc = l.classes.load_builtin(Builtin::Foreign(HeapScope));
        let mut locals = vec![];
        match self {
            Self::Check => {
                c.extend([
                    W::LocalGet(0),
                    W::RefIsNull,
                    W::If(BlockType::Empty),
                    W::Return,
                    W::End,
                ]);
                field(sc, CLOSED, 0, c);
                c.extend([W::I32Const(pointers::UNMAPPED), W::I32Eq]);
                reject(Builtin::UnsupportedOperationException, l, c);
                field(sc, reinterpret::VISIBLE, 0, c);
                c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                field(sc, reinterpret::VISIBLE, 0, c);
                c.extend([
                    cast(sc),
                    W::StructGet {
                        struct_type_index: sc,
                        field_index: CLOSED,
                    },
                ]);
                reject_message(Builtin::IllegalStateException, "Already closed", l, c);
                field(sc, THREAD, 0, c);
                c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                field(sc, THREAD, 0, c);
                c.extend([W::Call(l.current_thread()), W::RefEq, W::I32Eqz]);
                reject_message(
                    Builtin::WrongThread,
                    "Attempted access outside owning thread",
                    l,
                    c,
                );
                c.extend([W::End, W::End]);
                field(sc, pointers::OWNER, 0, c);
                c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                field(sc, pointers::OWNER, 0, c);
                c.extend([W::LocalSet(0), W::End]);
                field(sc, THREAD, 0, c);
                c.extend([W::RefIsNull, W::I32Eqz, W::If(BlockType::Empty)]);
                field(sc, THREAD, 0, c);
                c.extend([W::Call(l.current_thread()), W::RefEq, W::I32Eqz]);
                reject_message(
                    Builtin::WrongThread,
                    "Attempted access outside owning thread",
                    l,
                    c,
                );
                c.push(W::End);
                field(sc, CLOSED, 0, c);
                reject_message(Builtin::IllegalStateException, "Already closed", l, c);
            }
            Self::New {
                confined,
                closeable,
                global,
            } => {
                let slot = l.foreign_memory().1;
                if global {
                    c.extend([W::GlobalGet(slot), W::RefIsNull, W::If(BlockType::Empty)]);
                }
                c.push(W::RefNull(NULL_REF));
                scope(confined, closeable, l, c);
                c.push(W::StructNew(
                    l.builtin_instance(Builtin::Foreign(ArenaImpl)),
                ));
                if global {
                    c.extend([W::GlobalSet(slot), W::End, W::GlobalGet(slot)]);
                }
            }
            Self::Scope => field(arena, 0, 0, c),
            Self::Close => {
                field(arena, 0, 0, c);
                c.push(W::Call(scope_check_function(l)?));
                field(arena, 0, 0, c);
                c.extend([
                    cast(sc),
                    W::StructGet {
                        struct_type_index: sc,
                        field_index: CLOSEABLE,
                    },
                    W::I32Eqz,
                ]);
                reject(Builtin::UnsupportedOperationException, l, c);
                field(arena, 0, 0, c);
                c.extend([
                    cast(sc),
                    W::RefNull(NULL_REF),
                    W::StructSet {
                        struct_type_index: sc,
                        field_index: pointers::TARGETS,
                    },
                ]);
                field(arena, 0, 0, c);
                c.extend([
                    cast(sc),
                    W::I32Const(1),
                    W::StructSet {
                        struct_type_index: sc,
                        field_index: CLOSED,
                    },
                ]);
                field(arena, 0, 0, c);
                c.push(W::Call(static_call(
                    arena,
                    Builtin::Foreign(Heap),
                    "forgetAllocations",
                    "(Ljava/lang/foreign/MemorySegment$Scope;)V",
                    l,
                )?));
                locals = cleanup::drain(arena, Some(sc), l, c)?;
            }
            Self::Allocate => {
                c.extend([
                    W::LocalGet(1),
                    W::I64Const(0),
                    W::I64LtS,
                    W::LocalGet(2),
                    W::I64Const(0),
                    W::I64LeS,
                    W::I32Or,
                    W::LocalGet(2),
                    W::I64Popcnt,
                    W::I64Const(1),
                    W::I64Ne,
                    W::I32Or,
                ]);
                reject(Builtin::IllegalArgumentException, l, c);
                field(arena, 0, 0, c);
                c.push(W::Call(scope_check_function(l)?));
                c.extend([W::LocalGet(1), W::I64Const(i32::MAX as i64), W::I64GtU]);
                reject(Builtin::OutOfMemoryError, l, c);
                direct_base(l, c);
                let next = l.foreign_memory().0;
                // Round up for alignments larger than the standard window.
                c.extend([
                    W::LocalGet(2),
                    W::I64Const(1),
                    W::I64Sub,
                    W::I64Add,
                    W::I64Const(0),
                    W::LocalGet(2),
                    W::I64Sub,
                    W::I64And,
                    W::GlobalSet(next),
                    W::GlobalGet(next),
                    W::I64Eqz,
                ]);
                reject(Builtin::OutOfMemoryError, l, c);
                c.extend([
                    W::LocalGet(1),
                    W::I32WrapI64,
                    W::ArrayNewDefault(array),
                    W::I32Const(0),
                    W::LocalGet(1),
                    W::I32WrapI64,
                    W::I32Const(0),
                ]);
                field(arena, 0, 0, c);
                c.extend([
                    W::GlobalGet(next),
                    W::StructNew(heap),
                    W::Call(static_call(
                        arena,
                        Builtin::Foreign(Heap),
                        "registerAllocation",
                        "(Ljava/lang/foreign/MemorySegment;)Ljava/lang/foreign/MemorySegment;",
                        l,
                    )?),
                ]);
                field(arena, 0, 0, c);
                c.extend([
                    cast(sc),
                    W::I32Const(1),
                    W::StructSet {
                        struct_type_index: sc,
                        field_index: reinterpret::OCCUPIED,
                    },
                ]);
            }
            Self::Bytes | Self::Layout(_) => {
                c.push(W::LocalGet(0));
                if let Self::Layout(count) = self {
                    nonnull(1, l, c);
                    let layout = Builtin::Foreign(Layout);
                    c.extend([
                        W::LocalGet(1),
                        W::Call(virtual_call(layout, "byteSize", "()J", l)?),
                    ]);
                    if count {
                        locals.push(ValType::I64);
                        // A repeated layout must keep each element aligned, even
                        // when this particular allocation has zero or one element.
                        c.extend([
                            W::LocalTee(3),
                            W::LocalGet(3),
                            W::LocalGet(1),
                            W::Call(virtual_call(layout, "byteAlignment", "()J", l)?),
                            W::I64RemU,
                            W::I64Eqz,
                            W::I32Eqz,
                            W::LocalGet(2),
                            W::I64Const(0),
                            W::I64LtS,
                            W::I32Or,
                        ]);
                        reject(Builtin::IllegalArgumentException, l, c);
                        c.extend([
                            W::LocalGet(3),
                            W::I64Eqz,
                            W::I32Eqz,
                            W::If(BlockType::Empty),
                            W::LocalGet(2),
                            W::I64Const(i64::MAX),
                            W::LocalGet(3),
                            W::I64DivU,
                            W::I64GtU,
                        ]);
                        reject(Builtin::IllegalArgumentException, l, c);
                        c.extend([W::End, W::LocalGet(2), W::I64Mul]);
                    }
                    c.extend([
                        W::LocalGet(1),
                        W::Call(virtual_call(layout, "byteAlignment", "()J", l)?),
                    ]);
                } else {
                    c.extend([W::LocalGet(1), W::I64Const(1)]);
                }
                c.push(W::Call(virtual_call(
                    Builtin::Foreign(Allocator),
                    "allocate",
                    ALLOC,
                    l,
                )?));
            }
        }
        Ok(locals)
    }
}
