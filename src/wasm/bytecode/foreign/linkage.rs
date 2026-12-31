//! Foreign metadata for the 64-bit guest ABI. Lookups compose guest providers
//! without exposing addresses in the host process.
use super::*;
use crate::java::classfile::VARARGS;
use crate::wasm::bytecode::{
    Value as Slot,
    collections::{self, Class as C},
    concat::word,
    exceptions, http,
};
use W::*;
use wasm_encoder::HeapType;
use crate::wasm::bytecode::Code;
const E: BlockType = BlockType::Empty;
const OPT: Builtin = Builtin::Http(http::Class::Optional);
const FIND: &str = "(Ljava/lang/String;)Ljava/util/Optional;";
const HANDLE: &str = "(Ljava/lang/foreign/FunctionDescriptor;[Ljava/lang/foreign/Linker$Option;)Ljava/lang/invoke/MethodHandle;";
const BOUND: &str = "(Ljava/lang/foreign/MemorySegment;Ljava/lang/foreign/FunctionDescriptor;[Ljava/lang/foreign/Linker$Option;)Ljava/lang/invoke/MethodHandle;";
const STUB: &str = "(Ljava/lang/invoke/MethodHandle;Ljava/lang/foreign/FunctionDescriptor;Ljava/lang/foreign/Arena;[Ljava/lang/foreign/Linker$Option;)Ljava/lang/foreign/MemorySegment;";
#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Op {
    Abstract(bool),
    Native,
    NoBinding,
    #[cfg(feature = "native-access")]
    Downcall(bool),
    Layouts,
    Lookup(bool),
    Library,
    Missing,
    Chain,
    Find,
    Require,
    Variadic,
    Capture,
    State,
    Critical,
    Equals,
    Hash,
}
impl Op {
    runtime_methods! {
    [pub(super) fn] class,name,descriptor=>Self;
    (NativeLinker,"nativeLinker","()Ljava/lang/foreign/Linker;")=>Self::Native,
    (NativeLinker|NativeLinkerImpl,"downcallHandle",BOUND|HANDLE)=>if class==NativeLinker{Self::Abstract(true)}else{Self::downcall(descriptor)},
    (NativeLinker|NativeLinkerImpl,"upcallStub",STUB)=>if class==NativeLinker{Self::Abstract(true)}else{Self::NoBinding},
    (NativeLinker|NativeLinkerImpl,"canonicalLayouts","()Ljava/util/Map;")=>if class==NativeLinker{Self::Abstract(false)}else{Self::Layouts},
    (NativeLinker|NativeLinkerImpl,"defaultLookup","()Ljava/lang/foreign/SymbolLookup;")=>if class==NativeLinker{Self::Abstract(false)}else{Self::Lookup(false)},
    (Lookup,"loaderLookup","()Ljava/lang/foreign/SymbolLookup;")=>Self::Lookup(true),
    (Lookup,"libraryLookup","(Ljava/lang/String;Ljava/lang/foreign/Arena;)Ljava/lang/foreign/SymbolLookup;"|"(Ljava/nio/file/Path;Ljava/lang/foreign/Arena;)Ljava/lang/foreign/SymbolLookup;")=>Self::Library,
    (Lookup,"find",FIND)=>Self::Abstract(false),
    (Lookup,"findOrThrow","(Ljava/lang/String;)Ljava/lang/foreign/MemorySegment;")=>Self::Require,
    (Lookup,"or","(Ljava/lang/foreign/SymbolLookup;)Ljava/lang/foreign/SymbolLookup;")=>Self::Chain,
    (EmptyLookup,"find",FIND)=>Self::Missing,
    (LookupChain,"find",FIND)=>Self::Find,
    (LinkOption,"firstVariadicArg","(I)Ljava/lang/foreign/Linker$Option;")=>Self::Variadic,
    (LinkOption,"captureCallState","([Ljava/lang/String;)Ljava/lang/foreign/Linker$Option;")=>Self::Capture,
    (LinkOption,"captureStateLayout","()Ljava/lang/foreign/StructLayout;")=>Self::State,
    (LinkOption,"critical","(Z)Ljava/lang/foreign/Linker$Option;")=>Self::Critical,
    (OptionImpl,"equals","(Ljava/lang/Object;)Z")=>Self::Equals,
    (OptionImpl,"hashCode","()I")=>Self::Hash,
    }
    fn downcall(_descriptor: &str) -> Self {
        #[cfg(feature = "native-access")]
        { Self::Downcall(_descriptor == BOUND) }
        #[cfg(not(feature = "native-access"))]
        { Self::NoBinding }
    }
    pub(super) fn access(self) -> u16 {
        PUBLIC
            | match self {
                Self::Abstract(v) => ABSTRACT | if v { VARARGS } else { 0 },
                Self::NoBinding => VARARGS,
                #[cfg(feature = "native-access")]
                Self::Downcall(_) => VARARGS,
                Self::Capture => STATIC | VARARGS,
                Self::Native
                | Self::Lookup(true)
                | Self::Library
                | Self::Variadic
                | Self::State
                | Self::Critical => STATIC,
                _ => 0,
            }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        id: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Abstract(_) => c.push(Unreachable),
            Self::Native => {
                let ty = l.builtin_instance(Builtin::Foreign(NativeLinkerImpl));
                let slot = l.builtin_global("java/lang/foreign/Linker/nativeLinker", Slot::Ref(ty));
                c.extend([
                    GlobalGet(slot),
                    RefIsNull,
                    If(E),
                    StructNewDefault(ty),
                    GlobalSet(slot),
                    End,
                    GlobalGet(slot),
                ]);
            }
            Self::Layouts => return canonical(id, l, c),
            #[cfg(feature = "native-access")]
            Self::Lookup(loader) => return downcall::lookup(loader, l, c),
            #[cfg(feature = "native-access")]
            Self::Downcall(bound) => return downcall::bind(bound, l, c),
            #[cfg(feature = "native-access")]
            Self::Library => return downcall::library(l, c),
            #[cfg(feature = "native-access")]
            Self::Missing => return downcall::find(id, l, c),
            #[cfg(not(feature = "native-access"))]
            Self::Lookup(_) => c.push(StructNewDefault(
                l.builtin_instance(Builtin::Foreign(EmptyLookup)),
            )),
            Self::NoBinding => exceptions::throw_new_with_message(
                l.exception(Builtin::UnsupportedOperationException),
                Call(word("Native calls are unavailable in the Wasm guest", l)),
                c,
            ),
            #[cfg(not(feature = "native-access"))]
            Self::Library => {
                nonnull(0, l, c);
                nonnull(1, l, c);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    Call(word("Native library is unavailable in the Wasm guest", l)),
                    c,
                );
            }
            #[cfg(not(feature = "native-access"))]
            Self::Missing => {
                nonnull(1, l, c);
                c.push(Call(static_call(
                    id,
                    OPT,
                    "empty",
                    "()Ljava/util/Optional;",
                    l,
                )?));
            }
            Self::Chain => {
                nonnull(1, l, c);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    StructNew(l.builtin_instance(Builtin::Foreign(LookupChain))),
                ]);
            }
            Self::Find | Self::Require => {
                let find = virtual_call(Builtin::Foreign(Lookup), "find", FIND, l)?;
                let required = matches!(self, Self::Require);
                if required {
                    nonnull(1, l, c);
                    c.push(LocalGet(0));
                } else {
                    field(id, 0, 0, c);
                }
                c.extend([
                    LocalGet(1),
                    Call(find),
                    LocalTee(2),
                    Call(virtual_call(OPT, "isPresent", "()Z", l)?),
                    If(E),
                    LocalGet(2),
                ]);
                if required {
                    c.push(Call(virtual_call(OPT, "get", "()Ljava/lang/Object;", l)?));
                }
                c.extend([Return, End]);
                if required {
                    exceptions::throw_new_with_detail(
                        l.exception(Builtin::NoSuchElementException),
                        [
                            Call(word("Symbol not found: ", l)),
                            LocalGet(1),
                            Call(l.concatenate_strings(2)),
                        ],
                        c,
                    );
                } else {
                    field(id, 1, 0, c);
                    c.extend([LocalGet(1), Call(find)]);
                }
                return Ok(vec![PAYLOAD]);
            }
            Self::Variadic => c.extend([
                I32Const(0),
                LocalGet(0),
                StructNew(l.builtin_instance(Builtin::Foreign(OptionImpl))),
            ]),
            Self::Critical => {
                let ty = l.builtin_instance(Builtin::Foreign(OptionImpl));
                for (flag, key) in [
                    (1, "java/lang/foreign/Linker$Option/criticalHeap"),
                    (0, "java/lang/foreign/Linker$Option/critical"),
                ] {
                    let slot = l.builtin_global(key, Slot::Ref(ty));
                    if flag == 1 {
                        c.extend([LocalGet(0), If(E)]);
                    }
                    c.extend([
                        GlobalGet(slot),
                        RefIsNull,
                        If(E),
                        I32Const(1),
                        I32Const(flag),
                        StructNew(ty),
                        GlobalSet(slot),
                        End,
                        GlobalGet(slot),
                    ]);
                    if flag == 1 {
                        c.extend([Return, End]);
                    }
                }
            }
            Self::Capture => {
                nonnull(0, l, c);
                let array = l.classes.load("[Ljava/lang/String;")?;
                c.extend([
                    Block(E),
                    Loop(E),
                    LocalGet(1),
                    LocalGet(0),
                    cast(array),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(0),
                    cast(array),
                    LocalGet(1),
                    ArrayGet(array),
                    LocalSet(2),
                ]);
                nonnull(2, l, c);
                c.extend([
                    LocalGet(2),
                    Call(word("errno", l)),
                    Call(virtual_call(
                        Builtin::String,
                        "equals",
                        "(Ljava/lang/Object;)Z",
                        l,
                    )?),
                    I32Eqz,
                    If(E),
                ]);
                exceptions::throw_new_with_detail(
                    l.exception(Builtin::IllegalArgumentException),
                    [
                        Call(word("Unknown name: ", l)),
                        LocalGet(2),
                        Call(word(", must be one of: [errno]", l)),
                        Call(l.concatenate_strings(3)),
                    ],
                    c,
                );
                c.extend([
                    End,
                    LocalGet(1),
                    I32Const(1),
                    I32Add,
                    LocalSet(1),
                    Br(0),
                    End,
                    End,
                    I32Const(2),
                    LocalGet(1),
                    I32Eqz,
                    I32Eqz,
                    StructNew(l.builtin_instance(Builtin::Foreign(OptionImpl))),
                ]);
                return Ok(vec![ValType::I32, PAYLOAD]);
            }
            Self::State => {
                let slot = l.builtin_global(
                    "java/lang/foreign/Linker$Option/captureStateLayout",
                    Slot::Ref(crate::wasm::bytecode::classes::OBJECT),
                );
                c.extend([GlobalGet(slot), RefIsNull, If(E)]);
                let int = l.object_constant(Builtin::Foreign(Value), "JAVA_INT");
                let array = l.classes.load("[Ljava/lang/foreign/MemoryLayout;")?;
                c.extend([
                    Call(l.initialize(int.owner)),
                    GlobalGet(int.index),
                    Call(word("errno", l)),
                    Call(virtual_call(
                        Builtin::Foreign(Layout),
                        "withName",
                        "(Ljava/lang/String;)Ljava/lang/foreign/MemoryLayout;",
                        l,
                    )?),
                    ArrayNewFixed {
                        array_type_index: array,
                        array_size: 1,
                    },
                    Call(static_call(
                        id,
                        Builtin::Foreign(Layout),
                        "structLayout",
                        "([Ljava/lang/foreign/MemoryLayout;)Ljava/lang/foreign/StructLayout;",
                        l,
                    )?),
                    GlobalSet(slot),
                    End,
                    GlobalGet(slot),
                ]);
            }
            Self::Equals => {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(id)),
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                ]);
                for i in 0..2 {
                    field(id, i, 0, c);
                    field(id, i, 1, c);
                    c.push(I32Eq);
                }
                c.push(I32And);
            }
            Self::Hash => {
                field(id, 0, 0, c);
                c.extend([I32Const(31), I32Mul]);
                field(id, 1, 0, c);
                c.push(I32Add);
            }
        }
        Ok(vec![])
    }
}

fn canonical<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let map = Builtin::Collections(C::HashMap);
    let (ty, ctor) = collections::constructor(id, map, "()V", l)?;
    let put = virtual_call(
        map,
        "put",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        l,
    )?;
    let slot = l.builtin_global(
        "java/lang/foreign/Linker/canonicalLayouts",
        Slot::Ref(crate::wasm::bytecode::classes::OBJECT),
    );
    c.extend([
        GlobalGet(slot),
        RefIsNull,
        If(E),
        StructNewDefault(ty),
        LocalTee(1),
        Call(ctor),
    ]);
    for (name, keys) in [
        ("JAVA_BOOLEAN", &["bool", "jboolean"][..]),
        ("JAVA_BYTE", &["char", "int8_t", "jbyte"]),
        ("JAVA_SHORT", &["short", "int16_t", "jshort"]),
        ("JAVA_CHAR", &["jchar"]),
        ("JAVA_INT", &["int", "int32_t", "wchar_t", "jint"]),
        (
            "JAVA_LONG",
            &["long", "long long", "size_t", "int64_t", "jlong"],
        ),
        ("JAVA_FLOAT", &["float", "jfloat"]),
        ("JAVA_DOUBLE", &["double", "jdouble"]),
        ("ADDRESS", &["void*"]),
    ] {
        let value = l.object_constant(Builtin::Foreign(Value), name);
        c.push(Call(l.initialize(value.owner)));
        for key in keys {
            c.extend([
                LocalGet(1),
                Call(word(key, l)),
                GlobalGet(value.index),
                Call(put),
                Drop,
            ]);
        }
    }
    c.extend([
        LocalGet(1),
        Call(static_call(
            id,
            Builtin::Collections(C::Collections),
            "unmodifiableMap",
            "(Ljava/util/Map;)Ljava/util/Map;",
            l,
        )?),
        GlobalSet(slot),
        End,
        GlobalGet(slot),
    ]);
    Ok(vec![PAYLOAD])
}
