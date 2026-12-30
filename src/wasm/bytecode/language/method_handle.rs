//! Method handles carry an interned MethodType and a guest target.
//! Signature-polymorphic call sites box their arguments at the dispatch boundary.
mod adapt;
mod array;
mod array_factory;
mod basic;
pub(in crate::wasm::bytecode) mod binding;
mod clauses;
mod describe;
mod combine;
pub(in crate::wasm::bytecode) mod direct;
pub(in crate::wasm::bytecode) mod explicit;
pub(in crate::wasm::bytecode) mod fields;
pub(in crate::wasm::bytecode) mod info;
pub(in crate::wasm::bytecode) mod initialization;
mod invoker;
mod loops;
mod pattern;
mod object_methods;
mod string_concat;
pub(in crate::wasm::bytecode) mod member;
pub(super) mod routing;
pub(in crate::wasm::bytecode) mod special;
mod unreflect;
mod unwind;
pub(in crate::wasm::bytecode) mod varargs;
pub(super) mod variable;
use super::var_handle::fields::{self as field_lookup, Access};
use super::{Class, method_type};
use crate::java::classfile::{FINAL, MethodRef, NATIVE, STATIC, VARARGS};
use crate::wasm::bytecode::{
    Body, Signature, Value,
    boxing::Primitive,
    concat,
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    instant::static_call,
    link::{Linker, NULL_REF},
    reflection::{InvokeHelper, Type},
};
use anyhow::{Context, Result};
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};

pub(in crate::wasm::bytecode) const HANDLE: Builtin = Builtin::Language(Class::MethodHandle);
const FACTORY: Builtin = Builtin::Language(Class::MethodHandles);
const TYPE: u32 = 0;
const TARGET: u32 = 1;
const KIND: u32 = 2;
const VARARGS_FLAG: u32 = 3;
const AS_TYPE_CACHE: u32 = 4;
pub(in crate::wasm::bytecode) const FIELDS: &[ValType] =
    &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD];
const IDENTITY: i32 = 1;
pub(in crate::wasm::bytecode) const LAYOUT_BASE: i32 = LAMBDA_FACTORY + 1;
pub(super) const LAMBDA_FACTORY: i32 = variable::END;
pub(super) const SITE_INVOKER: i32 = clauses::KIND_ID + 1;
pub(super) const UNINITIALIZED: i32 = SITE_INVOKER + 1;
pub(super) const FORMAT_TEMPLATE: i32 = UNINITIALIZED + 1;
pub(super) const CONCAT_SITE: i32 = FORMAT_TEMPLATE + 3;
const ERASED: &str = "([Ljava/lang/Object;)Ljava/lang/Object;";
const FROM_CLASS: &str = "(Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;";
const WRONG: Builtin = Builtin::WrongMethodTypeException;
const VOID: Type = Type::Primitive(Primitive::Void);

/// Only factories linked into this deployment can create these adapters.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::wasm::bytecode) struct Features {
    defined_special: bool,
    conflicting_virtual: bool,
    binding: bool,
    permute: bool,
    guard: bool,
    switch_point: bool,
    table_switch: bool,
    pattern: bool,
    object_methods: bool,
    pub(super) lambda_factory: bool,
    string_concat: bool,
    invoker: bool,
    var_invoker: bool,
    variable: bool,
    combine: bool,
    thrower: bool,
    catching: bool,
    cleanup: bool,
    clauses: bool,
    loops: bool,
    counted: bool,
    iterated: bool,
    adapt: bool,
    array: bool,
    array_factories: u8,
    pub(in crate::wasm::bytecode) layout_handles: u8,
    #[cfg(feature = "native-access")]
    pub(in crate::wasm::bytecode) downcall: bool,
    explicit: bool,
    pub(super) call_site: bool,
    pub(super) format_template: bool,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Info(info::Operation),
    ReflectAs,
    Find(bool),
    FindConstructor,
    FindSpecial,
    Bind,
    BindTo,
    AsType,
    Explicit,
    Array { spread: bool, positional: bool },
    Insert,
    Permute,
    Guard,
    TableSwitch,
    ObjectMethods,
    Pattern(bool),
    StringConcat(bool),
    Invoker(invoker::Mode),
    Throw,
    Catch,
    Finally,
    Collect,
    Fold(bool),
    FilterArguments,
    FilterReturn,
    Drop { list: bool },
    Clauses,
    Loop(loops::Kind),
    CountFromZero,
    DropToMatch,
    DropReturn,
    Unreflect(unreflect::Operation),
    FindField(bool, Access),
    Identity,
    ArrayFactory(array_factory::Operation),
    Constant,
    Zero,
    Empty,
    Type,
    Varargs,
    FixedArity,
    Collector,
    WithVarargs,
    Describe,
    DescribeConstable,
    Invoke,
    InvokeList,
    Erased,
}

impl Method {
    const METHODS: &[(Builtin, &str, &str, Self)] = &[
        (string_concat::OWNER, "makeConcat", string_concat::SIMPLE, Self::StringConcat(false)),
        (string_concat::OWNER, "makeConcatWithConstants", string_concat::RECIPE, Self::StringConcat(true)),
        (Builtin::Language(Class::ObjectMethods), "bootstrap", super::super::record::BOOTSTRAP, Self::ObjectMethods),
        (pattern::OWNER, "typeSwitch", pattern::DESC, Self::Pattern(false)),
        (pattern::OWNER, "enumSwitch", pattern::DESC, Self::Pattern(true)),
        (
            FACTORY,
            "reflectAs",
            "(Ljava/lang/Class;Ljava/lang/invoke/MethodHandle;)Ljava/lang/reflect/Member;",
            Self::ReflectAs,
        ),
        (
            super::lookup::BUILTIN,
            "findStatic",
            member::FIND,
            Self::Find(true),
        ),
        (
            super::lookup::BUILTIN,
            "findVirtual",
            member::FIND,
            Self::Find(false),
        ),
        (
            super::lookup::BUILTIN,
            "findConstructor",
            member::FIND_CONSTRUCTOR,
            Self::FindConstructor,
        ),
        (
            super::lookup::BUILTIN,
            "findGetter",
            fields::FIND,
            Self::FindField(false, Access::Getter),
        ),
        (
            super::lookup::BUILTIN,
            "findSetter",
            fields::FIND,
            Self::FindField(false, Access::Setter),
        ),
        (
            super::lookup::BUILTIN,
            "findStaticGetter",
            fields::FIND,
            Self::FindField(true, Access::Getter),
        ),
        (
            super::lookup::BUILTIN,
            "findStaticSetter",
            fields::FIND,
            Self::FindField(true, Access::Setter),
        ),
        (
            super::lookup::BUILTIN,
            "findSpecial",
            special::FIND,
            Self::FindSpecial,
        ),
        (
            super::lookup::BUILTIN,
            "unreflect",
            "(Ljava/lang/reflect/Method;)Ljava/lang/invoke/MethodHandle;",
            Self::Unreflect(unreflect::Operation::Invoke),
        ),
        (
            super::lookup::BUILTIN,
            "unreflectSpecial",
            "(Ljava/lang/reflect/Method;Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;",
            Self::Unreflect(unreflect::Operation::Special),
        ),
        (
            super::lookup::BUILTIN,
            "unreflectConstructor",
            "(Ljava/lang/reflect/Constructor;)Ljava/lang/invoke/MethodHandle;",
            Self::Unreflect(unreflect::Operation::Construct),
        ),
        (
            super::lookup::BUILTIN,
            "unreflectGetter",
            "(Ljava/lang/reflect/Field;)Ljava/lang/invoke/MethodHandle;",
            Self::Unreflect(unreflect::Operation::Field(Access::Getter)),
        ),
        (
            super::lookup::BUILTIN,
            "unreflectSetter",
            "(Ljava/lang/reflect/Field;)Ljava/lang/invoke/MethodHandle;",
            Self::Unreflect(unreflect::Operation::Field(Access::Setter)),
        ),
        (
            super::lookup::BUILTIN,
            "unreflectVarHandle",
            "(Ljava/lang/reflect/Field;)Ljava/lang/invoke/VarHandle;",
            Self::Unreflect(unreflect::Operation::Field(Access::Variable)),
        ),
        (super::lookup::BUILTIN, "bind", binding::BIND, Self::Bind),
        (
            FACTORY,
            "explicitCastArguments",
            explicit::CAST,
            Self::Explicit,
        ),
        (HANDLE, "asType", adapt::AS_TYPE, Self::AsType),
        (
            HANDLE,
            "asCollector",
            array::TRAILING,
            Self::Array {
                spread: false,
                positional: false,
            },
        ),
        (
            HANDLE,
            "asCollector",
            array::POSITIONAL,
            Self::Array {
                spread: false,
                positional: true,
            },
        ),
        (
            HANDLE,
            "asSpreader",
            array::TRAILING,
            Self::Array {
                spread: true,
                positional: false,
            },
        ),
        (
            HANDLE,
            "asSpreader",
            array::POSITIONAL,
            Self::Array {
                spread: true,
                positional: true,
            },
        ),
        (HANDLE, "bindTo", binding::BIND_TO, Self::BindTo),
        (
            FACTORY,
            "dropArguments",
            binding::DROP,
            Self::Drop { list: false },
        ),
        (
            FACTORY,
            "dropArguments",
            binding::DROP_LIST,
            Self::Drop { list: true },
        ),
        (
            FACTORY,
            "loop",
            "([[Ljava/lang/invoke/MethodHandle;)Ljava/lang/invoke/MethodHandle;",
            Self::Clauses,
        ),
        (
            FACTORY,
            "iteratedLoop",
            routing::GUARD_DESC,
            Self::Loop(loops::Kind::Iterated),
        ),
        (
            FACTORY,
            "countedLoop",
            routing::GUARD_DESC,
            Self::CountFromZero,
        ),
        (
            FACTORY,
            "countedLoop",
            loops::RANGE,
            Self::Loop(loops::Kind::Counted),
        ),
        (
            FACTORY,
            "whileLoop",
            routing::GUARD_DESC,
            Self::Loop(loops::Kind::While),
        ),
        (
            FACTORY,
            "doWhileLoop",
            routing::GUARD_DESC,
            Self::Loop(loops::Kind::DoWhile),
        ),
        (
            FACTORY,
            "dropArgumentsToMatch",
            loops::MATCH_DESC,
            Self::DropToMatch,
        ),
        (
            FACTORY,
            "dropReturn",
            "(Ljava/lang/invoke/MethodHandle;)Ljava/lang/invoke/MethodHandle;",
            Self::DropReturn,
        ),
        (
            FACTORY,
            "permuteArguments",
            routing::PERMUTE_DESC,
            Self::Permute,
        ),
        (
            FACTORY,
            "collectArguments",
            combine::POSITIONAL,
            Self::Collect,
        ),
        (
            FACTORY,
            "foldArguments",
            combine::POSITIONAL,
            Self::Fold(true),
        ),
        (FACTORY, "foldArguments", combine::PAIR, Self::Fold(false)),
        (
            FACTORY,
            "filterArguments",
            combine::FILTERS,
            Self::FilterArguments,
        ),
        (
            FACTORY,
            "filterReturnValue",
            combine::PAIR,
            Self::FilterReturn,
        ),
        (FACTORY, "throwException", unwind::THROW_DESC, Self::Throw),
        (FACTORY, "catchException", unwind::CATCH_DESC, Self::Catch),
        (FACTORY, "tryFinally", combine::PAIR, Self::Finally),
        (FACTORY, "guardWithTest", routing::GUARD_DESC, Self::Guard),
        (
            FACTORY,
            "tableSwitch",
            "(Ljava/lang/invoke/MethodHandle;[Ljava/lang/invoke/MethodHandle;)Ljava/lang/invoke/MethodHandle;",
            Self::TableSwitch,
        ),
        (FACTORY, "insertArguments", binding::INSERT, Self::Insert),
        (
            FACTORY,
            "invoker",
            adapt::AS_TYPE,
            Self::Invoker(invoker::Mode::Generic),
        ),
        (
            FACTORY,
            "exactInvoker",
            adapt::AS_TYPE,
            Self::Invoker(invoker::Mode::Exact),
        ),
        (
            FACTORY,
            "varHandleInvoker",
            invoker::VAR_DESC,
            Self::Invoker(invoker::Mode::VarGeneric),
        ),
        (
            FACTORY,
            "varHandleExactInvoker",
            invoker::VAR_DESC,
            Self::Invoker(invoker::Mode::VarExact),
        ),
        (
            FACTORY,
            "spreadInvoker",
            "(Ljava/lang/invoke/MethodType;I)Ljava/lang/invoke/MethodHandle;",
            Self::Invoker(invoker::Mode::Spread),
        ),
        (
            FACTORY,
            "arrayElementGetter",
            FROM_CLASS,
            Self::ArrayFactory(array_factory::Operation::Get),
        ),
        (
            FACTORY,
            "arrayElementSetter",
            FROM_CLASS,
            Self::ArrayFactory(array_factory::Operation::Set),
        ),
        (
            FACTORY,
            "arrayLength",
            FROM_CLASS,
            Self::ArrayFactory(array_factory::Operation::Length),
        ),
        (
            FACTORY,
            "arrayConstructor",
            FROM_CLASS,
            Self::ArrayFactory(array_factory::Operation::New),
        ),
        (FACTORY, "identity", FROM_CLASS, Self::Identity),
        (
            FACTORY,
            "constant",
            "(Ljava/lang/Class;Ljava/lang/Object;)Ljava/lang/invoke/MethodHandle;",
            Self::Constant,
        ),
        (FACTORY, "zero", FROM_CLASS, Self::Zero),
        (
            FACTORY,
            "empty",
            "(Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;",
            Self::Empty,
        ),
        (
            HANDLE,
            "type",
            "()Ljava/lang/invoke/MethodType;",
            Self::Type,
        ),
        (
            HANDLE,
            "asFixedArity",
            "()Ljava/lang/invoke/MethodHandle;",
            Self::FixedArity,
        ),
        (
            HANDLE,
            "asVarargsCollector",
            "(Ljava/lang/Class;)Ljava/lang/invoke/MethodHandle;",
            Self::Collector,
        ),
        (
            HANDLE,
            "withVarargs",
            "(Z)Ljava/lang/invoke/MethodHandle;",
            Self::WithVarargs,
        ),
        (HANDLE, "isVarargsCollector", "()Z", Self::Varargs),
        (HANDLE, "describeConstable", "()Ljava/util/Optional;", Self::DescribeConstable),
        (HANDLE, "toString", "()Ljava/lang/String;", Self::Describe),
        (HANDLE, "invokeWithArguments", ERASED, Self::Invoke),
        (
            HANDLE,
            "invokeWithArguments",
            "(Ljava/util/List;)Ljava/lang/Object;",
            Self::InvokeList,
        ),
        (HANDLE, "invoke", ERASED, Self::Erased),
        (HANDLE, "invokeExact", ERASED, Self::Erased),
    ];
    pub(super) fn find(owner: Builtin, name: &str, descriptor: &str) -> Option<Self> {
        if let Some(operation) = info::Operation::find(owner, name, descriptor) {
            return Some(Self::Info(operation));
        }
        Self::METHODS
            .iter()
            .find_map(|&(b, n, d, m)| ((b, n, d) == (owner, name, descriptor)).then_some(m))
    }
    pub(super) fn signatures(owner: Builtin) -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::METHODS
            .iter()
            .filter_map(move |&(b, n, d, _)| (b == owner).then_some((n, d)))
            .chain(info::Operation::signatures(owner))
    }
    pub(super) fn since(self) -> u16 {
        match self {
            Self::Invoker(invoker::Mode::VarGeneric | invoker::Mode::VarExact) => 9,
            Self::StringConcat(_) => 9,
            Self::ObjectMethods => 16,
            Self::Pattern(_) => 21,
            Self::DescribeConstable => 12,
            Self::TableSwitch => 17,
            Self::DropReturn => 16,
            Self::Clauses | Self::Loop(_) | Self::CountFromZero | Self::DropToMatch => 9,
            Self::Array {
                positional: true, ..
            }
            | Self::ArrayFactory(
                array_factory::Operation::New | array_factory::Operation::Length,
            )
            | Self::Finally
            | Self::Fold(true)
            | Self::Zero
            | Self::Empty
            | Self::WithVarargs
            | Self::Unreflect(unreflect::Operation::Field(Access::Variable)) => 9,
            _ => 8,
        }
    }
    pub(super) fn flags(self) -> u16 {
        match self {
            Self::Info(op) => op.flags(),
            Self::ReflectAs
            | Self::Invoker(_)
            | Self::Explicit
            | Self::ArrayFactory(_)
            | Self::Identity
            | Self::Constant
            | Self::Zero
            | Self::Empty => STATIC,
            Self::Invoke => VARARGS,
            Self::StringConcat(false) => STATIC,
            Self::StringConcat(true)
            | Self::ObjectMethods
            | Self::Pattern(_)
            | Self::TableSwitch
            | Self::FilterArguments
            | Self::Insert
            | Self::Permute
            | Self::Clauses
            | Self::Drop { list: false } => STATIC | VARARGS,
            Self::Throw
            | Self::Catch
            | Self::Finally
            | Self::Collect
            | Self::Fold(_)
            | Self::FilterReturn
            | Self::Guard
            | Self::Loop(_)
            | Self::CountFromZero
            | Self::DropToMatch
            | Self::DropReturn
            | Self::Drop { list: true } => STATIC,
            Self::Erased => NATIVE | FINAL | VARARGS,
            _ => 0,
        }
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let features = &mut linker.handle_features;
        match self {
            Self::Insert | Self::Drop { .. } => features.binding = true,
            Self::Permute | Self::DropToMatch => features.permute = true,
            Self::Clauses => features.clauses = true,
            Self::Loop(loops::Kind::Counted) => features.counted = true,
            Self::Loop(loops::Kind::Iterated) => features.iterated = true,
            Self::Loop(_) => features.loops = true,
            Self::Guard => features.guard = true,
            Self::StringConcat(_) => features.string_concat = true,
            Self::ObjectMethods => features.object_methods = true,
            Self::Pattern(_) => features.pattern = true,
            Self::TableSwitch => features.table_switch = true,
            Self::Invoker(mode) => {
                features.invoker = true;
                features.var_invoker |=
                    matches!(mode, invoker::Mode::VarGeneric | invoker::Mode::VarExact);
            }
            Self::Throw => features.thrower = true,
            Self::Catch => features.catching = true,
            Self::Finally => features.cleanup = true,
            Self::Collect | Self::Fold(_) => features.combine = true,
            Self::AsType | Self::DropReturn => features.adapt = true,
            Self::ArrayFactory(op) => features.array_factories |= op.bit(),
            Self::Array { .. } => features.array = true,
            Self::Explicit => features.explicit = true,
            _ => {}
        }
        match self {
            Self::Info(op) => return op.emit(class, linker, code),
            Self::ReflectAs => return unreflect::reflect_as(linker, code),
            Self::ArrayFactory(op) => return op.create(class, linker, code),
            Self::FindField(static_field, access) => {
                let search = linker.handle_field_search(None, None)?;
                return field_lookup::create(access, static_field, class, search, linker, code);
            }
            Self::Unreflect(operation) => return operation.emit(class, linker, code),
            Self::Bind => {
                let find =
                    virtual_call(super::lookup::BUILTIN, "findVirtual", member::FIND, linker)?;
                return binding::lookup(find, linker, code);
            }
            Self::Array { spread, positional } => {
                return array::create(spread, positional, class, linker, code);
            }
            Self::Explicit => explicit::create(linker, code)?,
            Self::AsType => return adapt::create(class, linker, code),
            Self::BindTo => return binding::bind_to(class, linker, code),
            Self::Drop { list } => return binding::drop_arguments(list, linker, code),
            Self::Clauses => return clauses::create(class, linker, code),
            Self::CountFromZero => return loops::from_zero(class, linker, code),
            Self::Loop(kind) => return loops::create(kind, class, linker, code),
            Self::DropToMatch => return routing::drop_to_match(linker, code),
            Self::DropReturn => return adapt::drop_return(linker, code),
            Self::Permute => return routing::permute(linker, code),
            Self::Collect => return combine::create(false, true, linker, code),
            Self::Fold(positional) => return combine::create(true, positional, linker, code),
            Self::FilterArguments => return combine::arguments(class, linker, code),
            Self::FilterReturn => return combine::result(class, linker, code),
            Self::Throw => unwind::thrower(class, linker, code)?,
            Self::Catch => return unwind::create(false, linker, code),
            Self::Finally => return unwind::create(true, linker, code),
            Self::Guard => return routing::guard(linker, code),
            Self::StringConcat(constants) => return string_concat::create(constants, class, linker, code),
            Self::ObjectMethods => return object_methods::create(class, linker, code),
            Self::Pattern(enums) => return pattern::create(enums, linker, code),
            Self::TableSwitch => return routing::table_switch(linker, code),
            Self::Invoker(mode) => return mode.create(linker, code),
            Self::Insert => return binding::insert(linker, code),
            Self::FindSpecial => {
                code.extend((0..=4).map(W::LocalGet));
                code.push(W::Call(linker.find_special(None, None, None)));
            }
            Self::FindConstructor => return member::constructor(class, None, linker, code),
            Self::Find(is_static) => return member::find(class, is_static, None, linker, code),
            Self::Type => field(class, TYPE, 0, code),
            Self::Varargs => field(class, VARARGS_FLAG, 0, code),
            Self::DescribeConstable => return describe::emit(class, linker, code),
            Self::Describe => {
                code.push(W::Call(concat::word("MethodHandle", linker)));
                field(class, TYPE, 0, code);
                code.extend([
                    W::Call(virtual_call(
                        method_type::BUILTIN,
                        "toString",
                        "()Ljava/lang/String;",
                        linker,
                    )?),
                    W::Call(linker.concatenate_strings(2)),
                ]);
            }
            Self::Erased => throw(Builtin::UnsupportedOperationException, linker, code),
            Self::FixedArity => varargs::fixed(class, code),
            Self::Collector => return varargs::collector(class, linker, code),
            Self::WithVarargs => varargs::with_varargs(class, linker, code)?,
            Self::Invoke | Self::InvokeList => {
                // Both overloads erase the arguments to Object.
                code.extend([W::LocalGet(0), W::LocalGet(1)]);
                if matches!(self, Self::InvokeList) {
                    nonnull(1, linker, code);
                    code.push(W::Call(virtual_call(
                        Builtin::Collections(super::super::collections::Class::List),
                        "toArray",
                        "()[Ljava/lang/Object;",
                        linker,
                    )?));
                }
                // Adapters expect an Object[] of boxed arguments. A Java array
                // with a narrower component type has a distinct WasmGC layout.
                let array = linker.classes.load("[Ljava/lang/Object;")?;
                let storage = linker
                    .classes
                    .reference_array()
                    .expect("reference array storage");
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::LocalGet(1),
                    W::RefTestNonNull(wasm_encoder::HeapType::Concrete(array)),
                    W::I32Or,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(1),
                    W::Else,
                    W::LocalGet(1),
                    cast(storage),
                    W::ArrayLen,
                    W::ArrayNewDefault(array),
                    W::LocalTee(2),
                    cast(array),
                    W::I32Const(0),
                    W::LocalGet(1),
                    cast(storage),
                    W::I32Const(0),
                    W::LocalGet(1),
                    cast(storage),
                    W::ArrayLen,
                    W::ArrayCopy {
                        array_type_index_dst: array,
                        array_type_index_src: storage,
                    },
                    W::LocalGet(2),
                    W::End,
                    W::RefNull(NULL_REF),
                    W::Call(linker.handle_dispatch()),
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Identity | Self::Constant | Self::Zero | Self::Empty => {
                return basic::create(self, class, linker, code);
            }
        }
        Ok(vec![])
    }
}

fn zero(primitive: Primitive) -> W<'static> {
    match primitive {
        Primitive::Long => W::I64Const(0),
        Primitive::Float => W::F32Const(0f32.into()),
        Primitive::Double => W::F64Const(0f64.into()),
        _ => W::I32Const(0),
    }
}

// Convert to the requested mirror and retain the boxed representation.
fn value<R: Read + Seek>(
    mirror: u32,
    input: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::Block(BlockType::Result(PAYLOAD)));
    for primitive in Primitive::VALUES {
        let kind = Type::Primitive(primitive);
        code.extend([
            W::LocalGet(mirror),
            W::Call(kind.mirror(linker)),
            W::RefEq,
            W::If(BlockType::Empty),
        ]);
        if let Some(local) = input {
            nonnull(local, linker, code);
            code.extend([
                W::LocalGet(local),
                W::Call(linker.reflect_helper(InvokeHelper::HandleArgument(kind))),
            ]);
        } else {
            code.push(zero(primitive));
        }
        code.extend([W::Call(linker.wrapper_factory(primitive)), W::Br(1), W::End]);
    }
    if let Some(local) = input {
        code.extend([
            W::LocalGet(mirror),
            W::LocalGet(local),
            W::Call(virtual_call(
                Builtin::Class,
                "cast",
                "(Ljava/lang/Object;)Ljava/lang/Object;",
                linker,
            )?),
        ]);
    } else {
        code.push(W::RefNull(NULL_REF));
    }
    code.push(W::End);
    Ok(())
}

/// Lambda implementations must identify a method or constructor.
pub(super) fn is_direct_method<R: Read + Seek>(
    handle: u32, local: u32, linker: &mut Linker<R>, code: &mut Vec<W<'static>>,
) {
    field(handle, KIND, local, code);
    code.extend([
        W::I32Const(direct::BASE),
        W::I32GeS,
        W::If(BlockType::Result(ValType::I32)),
    ]);
    field(handle, KIND, local, code);
    code.extend([
        W::I32Const(direct::BASE),
        W::I32Sub,
        W::Call(linker.direct_handle_kind()),
        W::I32Const(5),
        W::I32GeS,
        W::Else,
    ]);
    field(handle, KIND, local, code);
    code.extend([
        W::I32Const(member::STATIC_METHOD),
        W::I32Sub,
        W::I32Const(member::CONSTRUCTOR - member::STATIC_METHOD),
        W::I32LeU,
        W::End,
    ]);
}

pub(in crate::wasm::bytecode) fn dispatch<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = linker.classes.load_builtin(HANDLE);
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let signature = Signature {
        params: vec![
            Value::Ref(class),
            Value::Ref(array),
            Value::Ref(linker.classes.load_builtin(method_type::BUILTIN)),
        ],
        result: Some(Value::Ref(super::super::classes::OBJECT)),
    };
    let mut instructions = Vec::new();
    let code = &mut instructions;
    let mut locals = varargs::prepare(class, array, linker, code)?;
    let features = linker.handle_features;
    if features.array || features.combine {
        locals.extend([ValType::I32; 4]);
    }
    varargs::fixed(class, code);
    code.push(W::LocalSet(0));
    let routing =
        features.guard || features.permute || features.switch_point || features.table_switch;
    let reroute = routing || features.combine;
    if reroute {
        code.push(W::Loop(BlockType::Empty));
    }
    if features.binding {
        binding::restore(class, array, code);
    }
    if routing {
        routing::dispatch(class, array, linker, code)?;
    }
    if features.combine {
        combine::dispatch(class, array, linker, code)?;
    }
    if reroute {
        code.push(W::End);
    }
    if features.lambda_factory {
        super::lambda_metafactory::dispatch(class, array, &mut locals, linker, code)?;
    }
    if features.string_concat {
        string_concat::dispatch(class, array, &mut locals, linker, code)?;
    }
    if features.object_methods {
        object_methods::dispatch(class,array,&mut locals,linker,code)?;
    }
    if features.pattern {
        pattern::dispatch(class, array, &mut locals, linker, code)?;
    }
    if features.format_template {
        field(class, KIND, 0, code);
        code.extend([W::I32Const(FORMAT_TEMPLATE), W::I32Eq, W::If(BlockType::Empty)]);
        field(class, TARGET, 0, code);
        super::template::invoke_format(class, array, linker, code)?;
        code.push(W::End);
    }
    if features.invoker {
        invoker::dispatch(class, array, linker, code)?;
    }
    if features.call_site {
        field(class, KIND, 0, code);
        code.extend([
            W::I32Const(UNINITIALIZED),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IllegalStateException, linker, code);
        code.push(W::End);
        field(class, KIND, 0, code);
        code.extend([W::I32Const(SITE_INVOKER), W::I32Eq, W::If(BlockType::Empty)]);
        field(class, TARGET, 0, code);
        code.extend([
            W::Call(super::call_site::get_target(linker)?),
            W::LocalGet(1),
            W::LocalGet(2),
            W::Call(linker.handle_dispatch()),
            W::Return,
            W::End,
        ]);
    }
    if features.thrower || features.catching || features.cleanup {
        unwind::dispatch(class, array, linker, code)?;
    }
    if features.clauses {
        clauses::dispatch(class, array, linker, code)?;
    }
    if features.counted {
        loops::sequence_dispatch(false, class, array, linker, code)?;
    }
    if features.iterated {
        loops::sequence_dispatch(true, class, array, linker, code)?;
    }
    if features.loops {
        loops::dispatch(class, array, linker, code)?;
    }
    if features.adapt {
        adapt::invoke(class, linker, code)?;
    }
    if features.array {
        array::invoke(class, array, linker, code)?;
    }
    if features.explicit {
        explicit::invoke(class, array, linker, code)?;
    }
    if features.array_factories != 0 {
        array_factory::dispatch(features.array_factories, class, linker, code)?;
    }
    if features.variable {
        variable::dispatch(class, array, linker, code)?;
    }
    #[cfg(feature = "native-access")]
    if features.downcall {
        super::super::foreign::downcall::dispatch(class, KIND, TARGET, &mut locals, linker, code)?;
    }
    if features.layout_handles != 0 {
        super::super::foreign::handles::dispatch(
            features.layout_handles,
            class,
            KIND,
            TARGET,
            &mut locals,
            linker,
            code,
        )?;
    }
    fields::dispatch(class, array, linker, code)?;
    direct::invoke(class, linker, code);
    member::dispatch(class, array, linker, code)?;
    field(class, KIND, 0, code);
    code.extend([
        W::I32Const(IDENTITY),
        W::I32Eq,
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(2),
        W::Call(virtual_call(
            method_type::BUILTIN,
            "returnType",
            "()Ljava/lang/Class;",
            linker,
        )?),
        W::LocalSet(2),
        W::LocalGet(1),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        W::LocalSet(3),
    ]);
    value(2, Some(3), linker, code)?;
    code.push(W::Else);
    field(class, TARGET, 0, code);
    code.push(W::End);
    code.push(W::End);
    Ok((signature, Body::new(locals, instructions)))
}

pub(in crate::wasm::bytecode) fn invoke<R: Read + Seek>(
    site: u32,
    reference: &MethodRef,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let (mut args, mut ret) = reference
        .descriptor
        .strip_prefix('(')
        .and_then(|s| s.split_once(')'))
        .context("invalid method handle descriptor")?;
    let handle = linker.classes.load_builtin(HANDLE);
    let mut params = vec![Value::Ref(handle)];
    let mut code = Vec::new();
    nonnull(0, linker, &mut code);
    if reference.name == "invokeExact" {
        field(handle, TYPE, 0, &mut code);
        code.extend([W::Call(site), W::RefEq, W::I32Eqz, W::If(BlockType::Empty)]);
        throw(WRONG, linker, &mut code);
        code.push(W::End);
    }
    code.push(W::LocalGet(0));
    while !args.is_empty() {
        let kind = Type::parse(&mut args, linker)?;
        code.push(W::LocalGet(params.len() as u32));
        params.push(kind.value().context("void method handle argument")?);
        if let Type::Primitive(p) = kind {
            code.push(W::Call(linker.wrapper_factory(p)));
        }
    }
    let result = Type::parse(&mut ret, linker)?;
    code.extend([
        W::ArrayNewFixed {
            array_type_index: linker.classes.load("[Ljava/lang/Object;")?,
            array_size: params.len() as u32 - 1,
        },
        W::Call(site),
        W::Call(linker.handle_dispatch()),
    ]);
    let mut locals = Vec::new();
    if result == VOID {
        code.push(W::Drop);
    } else if let Type::Primitive(p) = result
        && reference.name != "invokeExact"
    {
        // Adapting a void target produces a primitive zero. A real null
        // returned by a reference target still fails unboxing.
        let returned = params.len() as u32;
        locals.push(PAYLOAD);
        code.push(W::LocalSet(returned));
        field(handle, TYPE, 0, &mut code);
        code.extend([
            W::Call(virtual_call(
                method_type::BUILTIN,
                "returnType",
                "()Ljava/lang/Class;",
                linker,
            )?),
            W::Call(VOID.mirror(linker)),
            W::RefEq,
            W::If(BlockType::Result(p.value().unwrap().wasm())),
            zero(p),
            W::Else,
            W::LocalGet(returned),
            W::Call(linker.reflect_helper(InvokeHelper::HandleArgument(result))),
            W::End,
        ]);
    } else if !matches!(result, Type::Reference(id) if reference.name == "invokeExact" && linker.classes.is_interface(id))
    {
        code.push(W::Call(
            linker.reflect_helper(InvokeHelper::HandleArgument(result)),
        ));
    }
    code.push(W::End);
    Ok((
        Signature {
            params,
            result: result.value(),
        },
        Body::new(locals, code),
    ))
}
