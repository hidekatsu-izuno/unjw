//! Method resolution and access checks precede publication of the handle.
//! The accessible Method or Constructor mirror is retained only by the handle.
use super::super::var_handle::{self, fields::policy};
use super::*;
use crate::wasm::bytecode::{
    classes::OBJECT,
    exceptions::{self, TAG},
    reflection::ACCESSIBLE,
};

pub(in crate::wasm::bytecode) const FIND: &str = "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;";
const CLASS: &str = "()Ljava/lang/Class;";
pub(in crate::wasm::bytecode) const LOOKUP: &str =
    "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;";
pub(in crate::wasm::bytecode) const FIND_CONSTRUCTOR: &str =
    "(Ljava/lang/Class;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;";
pub(in crate::wasm::bytecode) const CONSTRUCTOR_LOOKUP: &str =
    "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;";
pub(super) const SPECIAL_METHOD: i32 = 4;
pub(super) const CONSTRUCTOR: i32 = 5;
pub(super) const STATIC_METHOD: i32 = 2;
pub(super) const VIRTUAL_METHOD: i32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(in crate::wasm::bytecode) struct Search {
    pub declared: u32,
    pub public: u32,
    pub multiple_interfaces: bool,
    pub array_clone: bool,
    pub method_invoker: bool,
    pub var_invoker: bool,
}

pub(in crate::wasm::bytecode) fn find<R: Read + Seek>(
    lookup: u32,
    is_static: bool,
    scoped: Option<Search>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (member, flags, owner, receiver, temp) = (4, 5, 6, 7, 8);
    for arg in 0..=3 {
        nonnull(arg, linker, code);
    }
    let mut locals = vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD];
    locals.extend(policy::reference_access(lookup, temp, linker, code)?);
    if !is_static && scoped.is_none_or(|s| s.method_invoker) {
        // Signature-polymorphic methods have a descriptor supplied by the
        // caller. Use the same per-MethodType cache as the public factories.
        let handle = linker.classes.load_builtin(HANDLE);
        code.extend([
            W::LocalGet(1),
            W::Call(linker.class_mirror(handle).1),
            W::RefEq,
            W::If(BlockType::Empty),
        ]);
        for (name, factory) in [("invoke", "invoker"), ("invokeExact", "exactInvoker")] {
            code.extend([
                W::LocalGet(2),
                W::Call(concat::word(name, linker)),
                W::Call(linker.string_equals()),
                W::If(BlockType::Empty),
                W::LocalGet(3),
                W::Call(static_call(
                    lookup,
                    FACTORY,
                    factory,
                    adapt::AS_TYPE,
                    linker,
                )?),
                W::Return,
                W::End,
            ]);
        }
        code.push(W::End);
    }
    if !is_static && linker.classes.target_release() >= 9 && scoped.is_none_or(|s| s.var_invoker) {
        let handle = linker.classes.load_builtin(var_handle::HANDLE);
        let mode = linker.classes.load_builtin(var_handle::MODE);
        let factory = static_call(
            lookup,
            FACTORY,
            "varHandleInvoker",
            invoker::VAR_DESC,
            linker,
        )?;
        code.extend([
            W::LocalGet(1),
            W::Call(linker.class_mirror(handle).1),
            W::RefEq,
            W::If(BlockType::Empty),
        ]);
        // Non-access names, including ordinary methods such as varType(),
        // still go through regular resolution. Initialize AccessMode only
        // after matching a name.
        for (i, &(name, _, _)) in var_handle::modes::ACCESS.iter().enumerate() {
            let constant = linker.object_constant(var_handle::MODE, var_handle::modes::NAMES[i]);
            code.extend([
                W::LocalGet(2),
                W::Call(concat::word(name, linker)),
                W::Call(linker.string_equals()),
                W::If(BlockType::Empty),
                W::Call(linker.initialize(mode)),
                W::GlobalGet(constant.index),
                W::LocalGet(3),
                W::Call(factory),
                W::Return,
                W::End,
            ]);
        }
        code.push(W::End);
    }
    let params = virtual_call(
        method_type::BUILTIN,
        "parameterArray",
        "()[Ljava/lang/Class;",
        linker,
    )?;
    let (declared, public) = match scoped {
        Some(s) => (s.declared, s.public),
        None => (
            virtual_call(Builtin::Class, "getDeclaredMethod", LOOKUP, linker)?,
            virtual_call(Builtin::Class, "getMethod", LOOKUP, linker)?,
        ),
    };
    // Reflection's getMethod skips protected and package-private members.
    // Walk the class chain by full descriptor first. Keep the original
    // reference class for access checks and the handle's receiver type.
    let cursor = 4 + locals.len() as u32;
    locals.push(PAYLOAD);
    let conflict = (!is_static && scoped.is_none_or(|s| s.multiple_interfaces)).then(|| {
        linker.handle_features.conflicting_virtual = true;
        locals.push(PAYLOAD);
        cursor + 1
    });
    code.extend([
        W::LocalGet(3),
        W::Call(params),
        W::LocalSet(temp),
        W::LocalGet(1),
        W::LocalSet(cursor),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(cursor),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        // Once the class chain is exhausted, include inherited interfaces.
        W::LocalGet(1),
        W::LocalGet(2),
        W::LocalGet(temp),
    ]);
    if let Some(pair) = conflict {
        // Resolve competing defaults by full descriptor and classfile order.
        // Keep the first declaration for reflection and the symbolic owner
        // for revealDirect. A concrete receiver can still override the stub.
        let objects = linker.classes.load("[Ljava/lang/Object;")?;
        code.extend([
            W::LocalGet(3),
            W::Call(virtual_call(
                method_type::BUILTIN,
                "returnType",
                CLASS,
                linker,
            )?),
            W::Call(linker.runtime_special_method()),
            W::LocalTee(member),
            W::RefTestNonNull(crate::wasm::bytecode::arrays::ARRAY_HEAP),
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(member),
            W::LocalTee(pair),
            cast(objects),
            W::I32Const(0),
            W::ArrayGet(objects),
            W::Else,
            W::LocalGet(member),
            W::End,
        ]);
    } else {
        code.push(W::Call(public));
    }
    code.extend([
        W::Else,
        // An interface resolves public Object methods before inherited
        // interface methods. getMethod excludes protected clone/finalize.
        W::LocalGet(flags),
        W::If(BlockType::Result(PAYLOAD)),
        W::LocalGet(cursor),
        W::LocalGet(2),
        W::LocalGet(temp),
        W::Call(public),
        W::Else,
        W::LocalGet(cursor),
        W::LocalGet(2),
        W::LocalGet(temp),
        W::Call(declared),
        W::End,
        W::End,
        W::LocalSet(member),
        W::LocalGet(member),
        W::Call(virtual_call(
            Builtin::Method,
            "getReturnType",
            CLASS,
            linker,
        )?),
        W::LocalGet(3),
        W::Call(virtual_call(
            method_type::BUILTIN,
            "returnType",
            CLASS,
            linker,
        )?),
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    exact_declaration(lookup, linker, code)?;
    code.extend([W::End, W::Br(3)]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(member),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(
            linker.exception(Builtin::NoSuchMethodException),
        )),
        W::I32Eqz,
        W::LocalGet(cursor),
        W::RefIsNull,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(member),
        W::Throw(TAG),
        W::End,
        // Reuse flags until a member is found. The original interface
        // remains the receiver even when Object declares the method.
        W::LocalGet(cursor),
        W::Call(virtual_call(Builtin::Class, "isInterface", "()Z", linker)?),
        W::LocalTee(flags),
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(linker.class_mirror(OBJECT).1),
        W::Else,
        W::LocalGet(cursor),
        W::Call(virtual_call(
            Builtin::Class,
            "getSuperclass",
            CLASS,
            linker,
        )?),
        W::End,
        W::LocalSet(cursor),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(member),
        W::Call(virtual_call(
            Builtin::Method,
            "getModifiers",
            "()I",
            linker,
        )?),
        W::LocalTee(flags),
        W::I32Const(i32::from(STATIC)),
        W::I32And,
        W::I32Eqz,
        W::I32Const(i32::from(!is_static)),
        W::I32Ne,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::IllegalAccessException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(member),
        W::Call(virtual_call(
            Builtin::Method,
            "getDeclaringClass",
            CLASS,
            linker,
        )?),
        W::LocalSet(owner),
        W::LocalGet(1),
        W::LocalSet(receiver),
    ]);
    if !is_static && scoped.is_none_or(|s| s.array_clone) {
        code.extend([
            W::LocalGet(1),
            W::Call(virtual_call(Builtin::Class, "isArray", "()Z", linker)?),
            W::LocalGet(2),
            W::Call(concat::word("clone", linker)),
            W::Call(linker.string_equals()),
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        policy::array_clone(flags, receiver, linker.classes.target_release(), code);
        code.push(W::End);
    }
    policy::member_access(
        [flags, owner, receiver, temp],
        is_static,
        None,
        linker,
        code,
    )?;
    grant_access(member, linker, code);
    if let Some(pair) = conflict {
        code.extend([
            W::LocalGet(pair),
            W::RefIsNull,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(pair),
            W::LocalSet(member),
            W::End,
        ]);
    }
    if is_static {
        // An inherited method's declaring class need not be accessible.
        // Retain the symbolic reference for revealDirect's lookup check.
        code.extend([
            W::LocalGet(owner),
            W::LocalGet(1),
            W::RefEq,
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(member),
            W::LocalGet(1),
            W::ArrayNewFixed {
                array_type_index: linker.classes.load("[Ljava/lang/Object;")?,
                array_size: 2,
            },
            W::LocalSet(member),
            W::End,
        ]);
    }
    finish_method(is_static, linker, code)?;
    Ok(locals)
}

// Class.getDeclaredMethod / getMethod prefer the most specific return type.
// Lookup uses the full JVM descriptor, so a less specific bridge can still
// match. Only enumerate the selected owner on a return mismatch, using the
// same scoped reflection metadata as the initial search.
fn exact_declaration<R: Read + Seek>(
    lookup: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    use crate::wasm::bytecode::streams;
    let (member, index, result, candidates, parameters) = (4, 5, 6, 7, 8);
    let array = linker.classes.load("[Ljava/lang/reflect/Method;")?;
    let method = Builtin::Method;
    code.extend([
        W::LocalGet(3),
        W::Call(virtual_call(
            method_type::BUILTIN,
            "returnType",
            CLASS,
            linker,
        )?),
        W::LocalSet(result),
        W::LocalGet(member),
        W::Call(virtual_call(method, "getDeclaringClass", CLASS, linker)?),
        W::Call(linker.scoped_declared_methods(false)),
        W::LocalSet(candidates),
        W::I32Const(0),
        W::LocalSet(index),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index),
        W::LocalGet(candidates),
        cast(array),
        W::ArrayLen,
        W::I32GeU,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::NoSuchMethodException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(candidates),
        cast(array),
        W::LocalGet(index),
        W::ArrayGet(array),
        W::LocalSet(member),
        W::LocalGet(index),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(index),
        W::LocalGet(member),
        W::Call(virtual_call(method, "getReturnType", CLASS, linker)?),
        W::LocalGet(result),
        W::RefEq,
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(member),
        W::Call(virtual_call(
            method,
            "getName",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::LocalGet(2),
        W::Call(linker.string_equals()),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(member),
        W::Call(virtual_call(
            method,
            "getParameterTypes",
            "()[Ljava/lang/Class;",
            linker,
        )?),
        W::LocalGet(parameters),
        W::Call(static_call(
            lookup,
            Builtin::Streams(streams::Class::Arrays),
            "equals",
            "([Ljava/lang/Object;[Ljava/lang/Object;)Z",
            linker,
        )?),
        W::BrIf(1),
        W::Br(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

// Both find* and unreflect use the same type, member and receiver slots.
pub(super) fn finish_method<R: Read + Seek>(
    is_static: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let (member, flags, receiver, temp) = (4, 5, 7, 8);
    code.extend([W::LocalGet(3)]);
    if !is_static {
        code.extend([
            W::I32Const(0),
            W::LocalGet(receiver),
            W::ArrayNewFixed {
                array_type_index: linker.classes.load("[Ljava/lang/Class;")?,
                array_size: 1,
            },
            W::Call(virtual_call(
                method_type::BUILTIN,
                "insertParameterTypes",
                "(I[Ljava/lang/Class;)Ljava/lang/invoke/MethodType;",
                linker,
            )?),
        ]);
    }
    code.extend([
        W::LocalGet(member),
        W::I32Const(if is_static {
            STATIC_METHOD
        } else {
            VIRTUAL_METHOD
        }),
    ]);
    varargs::finish_member(flags, temp, linker, code);
    Ok(())
}

pub(super) fn grant_access<R: Read + Seek>(
    member: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let accessible = linker.classes.load_builtin(Builtin::AccessibleObject);
    code.extend([
        W::LocalGet(member),
        cast(accessible),
        W::I32Const(1),
        W::StructSet {
            struct_type_index: accessible,
            field_index: ACCESSIBLE,
        },
    ]);
}

pub(in crate::wasm::bytecode) fn constructor<R: Read + Seek>(
    lookup: u32,
    scoped: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let (member, flags, temp) = (3, 4, 8);
    nonnull(1, linker, code);
    code.extend([
        W::LocalGet(1),
        W::Call(virtual_call(Builtin::Class, "isArray", "()Z", linker)?),
        W::If(BlockType::Empty),
        W::Call(concat::word("no constructor for array class: ", linker)),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Class,
            "getName",
            "()Ljava/lang/String;",
            linker,
        )?),
        W::Call(linker.concatenate_strings(2)),
        W::LocalSet(temp),
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::NoSuchMethodException),
        W::LocalGet(temp),
        code,
    );
    code.push(W::End);
    nonnull(2, linker, code);
    let mut locals = vec![PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD];
    locals.extend(policy::reference_access(lookup, temp, linker, code)?);
    let declared = match scoped {
        Some(search) => search,
        None => virtual_call(
            Builtin::Class,
            "getDeclaredConstructor",
            CONSTRUCTOR_LOOKUP,
            linker,
        )?,
    };
    code.extend([
        W::LocalGet(2),
        W::Call(virtual_call(
            method_type::BUILTIN,
            "returnType",
            CLASS,
            linker,
        )?),
        W::Call(VOID.mirror(linker)),
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    throw(Builtin::NoSuchMethodException, linker, code);
    code.extend([
        W::End,
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(virtual_call(
            method_type::BUILTIN,
            "parameterArray",
            "()[Ljava/lang/Class;",
            linker,
        )?),
        W::Call(declared),
        W::LocalTee(member),
        W::Call(virtual_call(
            Builtin::ReflectConstructor,
            "getModifiers",
            "()I",
            linker,
        )?),
        W::LocalSet(flags),
    ]);
    policy::member_access([flags, 1, 7, temp], true, None, linker, code)?;
    grant_access(member, linker, code);
    linker.enable_constructor_handles()?;
    // The symbolic <init> descriptor returns void. Invocation returns a new
    // instance and takes only the constructor parameters, with no receiver.
    code.extend([
        W::LocalGet(2),
        W::LocalGet(1),
        W::Call(virtual_call(
            method_type::BUILTIN,
            "changeReturnType",
            "(Ljava/lang/Class;)Ljava/lang/invoke/MethodType;",
            linker,
        )?),
        W::LocalGet(member),
        W::I32Const(CONSTRUCTOR),
    ]);
    varargs::finish_member(flags, temp, linker, code);
    Ok(locals)
}

pub(super) fn static_pair(handle: u32, slot: u32, code: &mut Vec<W<'static>>) {
    field(handle, KIND, slot, code);
    code.extend([W::I32Const(STATIC_METHOD), W::I32Eq]);
    field(handle, TARGET, slot, code);
    code.extend([
        W::RefTestNonNull(crate::wasm::bytecode::arrays::ARRAY_HEAP),
        W::I32And,
    ]);
}

pub(super) fn dispatch<R: Read + Seek>(
    class: u32,
    array: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, KIND, 0, code);
    code.extend([
        W::I32Const(STATIC_METHOD),
        W::I32GeS,
        W::If(BlockType::Empty),
    ]);
    field(class, KIND, 0, code);
    code.extend([W::I32Const(VIRTUAL_METHOD), W::I32GeS]);
    field(class, KIND, 0, code);
    code.extend([
        W::I32Const(SPECIAL_METHOD),
        W::I32LeS,
        W::I32And,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        cast(array),
        W::I32Const(0),
        W::ArrayGet(array),
        W::LocalSet(3),
    ]);
    nonnull(3, linker, code);
    // explicitCastArguments can pass an unchecked interface reference.
    // Method.invoke would only check Object for toString/equals/hashCode.
    field(class, TYPE, 0, code);
    code.extend([
        W::I32Const(0),
        W::Call(virtual_call(method_type::BUILTIN, "parameterType", "(I)Ljava/lang/Class;", linker)?),
        W::LocalGet(3),
        W::Call(virtual_call(Builtin::Class, "cast", "(Ljava/lang/Object;)Ljava/lang/Object;", linker)?),
        W::Drop,
    ]);
    // The leading receiver isn't part of Method.invoke's argument array.
    code.extend([
        W::LocalGet(1),
        cast(array),
        W::ArrayLen,
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(4),
        W::ArrayNewDefault(array),
        W::LocalTee(2),
        cast(array),
        W::I32Const(0),
        W::LocalGet(1),
        cast(array),
        W::I32Const(1),
        W::LocalGet(4),
        W::ArrayCopy {
            array_type_index_dst: array,
            array_type_index_src: array,
        },
        W::LocalGet(2),
        W::LocalSet(1),
        W::End,
    ]);
    exceptions::open_catch(code);
    field(class, KIND, 0, code);
    code.extend([W::I32Const(CONSTRUCTOR), W::I32Eq, W::If(BlockType::Empty)]);
    field(class, TARGET, 0, code);
    code.extend([
        W::LocalGet(1),
        W::Call(linker.constructor_handle_dispatch()),
        W::Return,
        W::End,
    ]);
    if linker.handle_features.defined_special {
        special::is_conflict(class, 0, code);
        field(class, KIND, 0, code);
        code.extend([
            W::I32Const(SPECIAL_METHOD),
            W::I32Eq,
            W::I32And,
            W::If(BlockType::Empty),
        ]);
        throw(Builtin::IncompatibleClassChangeError, linker, code);
        code.push(W::End);
        field(class, KIND, 0, code);
        code.extend([
            W::I32Const(SPECIAL_METHOD),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        field(class, TARGET, 0, code);
        code.extend([
            W::LocalGet(3),
            W::LocalGet(1),
            W::Call(linker.invoke_defined_special()),
            W::Return,
            W::End,
        ]);
    }
    static_pair(class, 0, code);
    code.push(W::If(BlockType::Result(PAYLOAD)));
    field(class, TARGET, 0, code);
    code.extend([cast(array), W::I32Const(0), W::ArrayGet(array), W::Else]);
    field(class, TARGET, 0, code);
    code.push(W::End);
    if linker.handle_features.conflicting_virtual {
        code.extend([
            W::LocalTee(2),
            W::RefTestNonNull(crate::wasm::bytecode::arrays::ARRAY_HEAP),
            W::If(BlockType::Result(PAYLOAD)),
        ]);
        if matches!(linker.classes.target_release(), 11 | 17 | 21) {
            // The exact class owns a throwing virtual stub. Invoking the
            // interface declaration instead would report a missing itable
            // entry on these profiles. A subclass may override that stub.
            code.extend([
                W::LocalGet(2),
                cast(array),
                W::I32Const(1),
                W::ArrayGet(array),
                W::LocalGet(3),
                W::Call(virtual_call(Builtin::Object, "getClass", CLASS, linker)?),
                W::RefEq,
                W::If(BlockType::Empty),
            ]);
            throw(Builtin::IncompatibleClassChangeError, linker, code);
            code.push(W::End);
        }
        code.extend([
            W::LocalGet(2),
            cast(array),
            W::I32Const(0),
            W::ArrayGet(array),
            W::Else,
            W::LocalGet(2),
            W::End,
        ]);
    }
    code.extend([
        W::LocalGet(3),
        W::LocalGet(1),
        W::Call(virtual_call(
            Builtin::Method,
            "invoke",
            "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(2),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(
            linker.exception(Builtin::InvocationTargetException),
        )),
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(virtual_call(
            Builtin::Throwable,
            "getCause",
            "()Ljava/lang/Throwable;",
            linker,
        )?),
        W::Throw(TAG),
        W::End,
        W::LocalGet(2),
        W::Throw(TAG),
        W::End,
    ]);
    Ok(())
}
