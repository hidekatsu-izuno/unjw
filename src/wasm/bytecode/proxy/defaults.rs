//! Invoke an interface default method directly on a generated Java proxy.

use std::io::{Read, Seek};

use anyhow::{Context, Result, ensure};
use wasm_encoder::{AbstractHeapType, BlockType, HeapType, Instruction as W};

use crate::{java::classfile::MethodRef, wasm::archive_runtime::Import};

use super::super::{
    Body, Signature, Value,
    arrays::ARRAY_HEAP,
    classes::OBJECT,
    concat::word,
    documents::{cast, field, nonnull, virtual_call},
    exceptions::{self, Builtin, PAYLOAD, TAG},
    link::{Linker, NULL_REF},
    reflection::{Call, InvokeHelper, Type},
    resource::class_type::CLASS_KIND,
};

pub(in crate::wasm::bytecode) const DESCRIPTOR: &str =
    "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;";

pub(in crate::wasm::bytecode) fn matches(name: &str, descriptor: &str) -> bool {
    name == "invokeDefault" && descriptor == DESCRIPTOR
}

pub(in crate::wasm::bytecode) fn is_call(method: &MethodRef) -> bool {
    method.class == super::HANDLER.name() && matches(&method.name, &method.descriptor)
}

pub(in crate::wasm::bytecode) fn invoke<R: Read + Seek>(
    caller: Option<u32>,
    inherited: u32,
    linker: &mut Linker<R>,
    mut code: Vec<W<'static>>,
) -> Result<Body> {
    const PROXY: u32 = 0;
    const METHOD: u32 = 1;
    const ARGS: u32 = 2;
    const PROXY_CLASS: u32 = 3;
    const DECLARING: u32 = 4;

    linker.enable_runtime_class_definition()?;
    let method = linker.builtin_instance(Builtin::Method);
    let class = linker.builtin_instance(Builtin::Class);
    let default = virtual_call(Builtin::Method, "isDefault", "()Z", linker)?;
    let declaring = virtual_call(
        Builtin::Method,
        "getDeclaringClass",
        "()Ljava/lang/Class;",
        linker,
    )?;
    let invalid = linker.exception(Builtin::IllegalArgumentException);
    nonnull(PROXY, linker, &mut code);
    nonnull(METHOD, linker, &mut code);
    code.extend([
        W::LocalGet(PROXY),
        W::Call(linker.object_class_function()),
        W::LocalSet(PROXY_CLASS),
    ]);
    field(class, CLASS_KIND, PROXY_CLASS, &mut code);
    super::proxy_kind(&mut code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    exceptions::throw_new_with_message(
        invalid,
        W::Call(word("'proxy' is not a proxy instance", linker)),
        &mut code,
    );
    code.extend([W::End, W::LocalGet(METHOD), W::Call(default)]);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    let display = virtual_call(Builtin::Method, "toString", "()Ljava/lang/String;", linker)?;
    let quote = word("\"", linker);
    let join = linker.concatenate_strings(3);
    exceptions::throw_new_with_detail(
        invalid,
        [
            W::Call(quote),
            W::LocalGet(METHOD),
            W::Call(display),
            W::Call(word("\" is not a default method", linker)),
            W::Call(join),
        ],
        &mut code,
    );
    code.extend([
        W::End,
        W::LocalGet(METHOD),
        W::Call(declaring),
        W::LocalSet(DECLARING),
    ]);
    if let Some(caller) = caller {
        let modifiers = virtual_call(Builtin::Method, "getModifiers", "()I", linker)?;
        code.push(W::Call(linker.class_mirror(caller).1));
        code.extend([
            W::LocalGet(DECLARING),
            W::LocalGet(METHOD),
            W::Call(modifiers),
        ]);
        field(
            class,
            crate::wasm::dynamic_class::MIRROR_FLAGS,
            DECLARING,
            &mut code,
        );
        code.extend([
            W::I32Const(i32::from(crate::java::classfile::PUBLIC)),
            W::I32And,
            W::I32Const(crate::wasm::dynamic_class::PUBLIC_DECLARING_CLASS),
            W::I32Mul,
            W::I32Or,
            W::LocalGet(PROXY),
            W::Call(linker.check_defined_member_access()),
            W::I32Eqz,
            W::If(BlockType::Empty),
        ]);
        access_error(caller, DECLARING, linker, &mut code)?;
        code.push(W::End);
    }
    let structure = HeapType::Abstract {
        shared: false,
        ty: AbstractHeapType::Struct,
    };
    code.extend([
        W::LocalGet(PROXY),
        W::RefCastNonNull(structure),
        W::LocalGet(PROXY_CLASS),
        cast(class),
        W::LocalGet(DECLARING),
        cast(class),
        W::LocalGet(METHOD),
        cast(method),
        W::LocalGet(METHOD),
        W::Call(linker.defined_method_metadata()),
        W::RefCastNonNull(ARRAY_HEAP),
        W::LocalGet(ARGS),
        W::RefCastNullable(ARRAY_HEAP),
        W::I32Const(i32::from(linker.classes.target_release())),
        W::RefFunc(inherited),
        W::Call(linker.import(Import::InvokeProxyDefault)),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    // Only format the method on the failing path. If the proxy implements
    // the declaring interface, a more specific declaration hid this default.
    exceptions::throw_new_with_detail(
        invalid,
        [
            W::Call(quote),
            W::LocalGet(METHOD),
            W::Call(display),
            W::LocalGet(PROXY_CLASS),
            W::LocalGet(DECLARING),
            W::Call(linker.class_assignable()),
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(word(
                "\" is overridden directly or indirectly by the proxy interfaces",
                linker,
            )),
            W::Else,
            W::Call(word(
                "\" is not a method declared in the proxy class",
                linker,
            )),
            W::End,
            W::Call(join),
        ],
        &mut code,
    );
    code.extend([W::End, W::End]);
    Ok(Body::new([PAYLOAD; 4], code))
}

// Only executed on a denied call. Use live modules so qualified exports and
// grants made after linkage affect the diagnostic just like the access check.
fn access_error<R: Read + Seek>(
    caller: u32,
    declaring: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const FROM: u32 = 5;
    const OWNER: u32 = 6;
    const MODULE: Builtin = Builtin::Language(super::super::language::Class::Module);
    let caller = linker.class_mirror(caller).1;
    let class_text = virtual_call(Builtin::Class, "toString", "()Ljava/lang/String;", linker)?;
    // Internal proxy dispatch also uses this helper on Java 8, before modules.
    if linker.classes.target_release() < 9 {
        exceptions::throw_new_with_detail(
            linker.exception(Builtin::IllegalAccessException),
            [
                W::Call(caller),
                W::Call(class_text),
                W::Call(word(" cannot access a member of ", linker)),
                W::LocalGet(declaring),
                W::Call(class_text),
                W::Call(word(" with modifiers \"public\"", linker)),
                W::Call(linker.concatenate_strings(4)),
            ],
            code,
        );
        return Ok(());
    }
    let module = virtual_call(Builtin::Class, "getModule", "()Ljava/lang/Module;", linker)?;
    let package = virtual_call(
        Builtin::Class,
        "getPackageName",
        "()Ljava/lang/String;",
        linker,
    )?;
    let named = virtual_call(MODULE, "isNamed", "()Z", linker)?;
    let text = virtual_call(MODULE, "toString", "()Ljava/lang/String;", linker)?;
    let exported = virtual_call(
        MODULE,
        "isExported",
        "(Ljava/lang/String;Ljava/lang/Module;)Z",
        linker,
    )?;
    let mut detail = Vec::new();
    code.extend([
        W::Call(caller),
        W::Call(module),
        W::LocalSet(FROM),
        W::LocalGet(declaring),
        W::Call(module),
        W::LocalSet(OWNER),
    ]);
    let suffix = |local, linker: &mut Linker<R>| {
        [
            W::LocalGet(local),
            W::Call(named),
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(word(" (in ", linker)),
            W::LocalGet(local),
            W::Call(text),
            W::Call(word(")", linker)),
            W::Call(linker.concatenate_strings(3)),
            W::Else,
            W::Call(word("", linker)),
            W::End,
        ]
    };
    detail.extend([W::Call(caller), W::Call(class_text)]);
    detail.extend(suffix(FROM, linker));
    detail.extend([
        W::Call(word(" cannot access ", linker)),
        W::LocalGet(OWNER),
        W::LocalGet(declaring),
        W::Call(package),
        W::LocalGet(FROM),
        W::Call(exported),
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(word("a member of ", linker)),
        W::LocalGet(declaring),
        W::Call(class_text),
    ]);
    detail.extend(suffix(OWNER, linker));
    // isDefault has already established that this is a public instance method.
    detail.extend([
        W::Call(word(" with modifiers \"public\"", linker)),
        W::Call(linker.concatenate_strings(4)),
        W::Else,
        W::LocalGet(declaring),
        W::Call(class_text),
    ]);
    detail.extend(suffix(OWNER, linker));
    detail.extend([
        W::Call(word(" because ", linker)),
        W::LocalGet(OWNER),
        W::Call(text),
        W::Call(word(" does not export ", linker)),
        W::LocalGet(declaring),
        W::Call(package),
        W::Call(word(" to ", linker)),
        W::LocalGet(FROM),
        W::Call(text),
        W::Call(linker.concatenate_strings(8)),
        W::End,
        W::Call(linker.concatenate_strings(4)),
    ]);
    exceptions::throw_new_with_detail(
        linker.exception(Builtin::IllegalAccessException),
        detail,
        code,
    );
    Ok(())
}

pub(in crate::wasm::bytecode) fn inherited<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    const INTERFACE: u32 = 0;
    const METHOD: u32 = 1;
    const OWNER: u32 = 2;
    const EXCEPTION: u32 = 3;

    let class = linker.builtin_instance(Builtin::Class);
    let method = linker.builtin_instance(Builtin::Method);
    let declaring = virtual_call(
        Builtin::Method,
        "getDeclaringClass",
        "()Ljava/lang/Class;",
        linker,
    )?;
    let name = virtual_call(Builtin::Method, "getName", "()Ljava/lang/String;", linker)?;
    let parameters = virtual_call(
        Builtin::Method,
        "getParameterTypes",
        "()[Ljava/lang/Class;",
        linker,
    )?;
    let lookup = linker.public_method_lookup()?;
    let mut code = Vec::new();
    code.extend([W::LocalGet(METHOD), W::Call(declaring)]);
    code.push(W::LocalSet(OWNER));
    code.extend([
        W::LocalGet(INTERFACE),
        W::LocalGet(OWNER),
        W::Call(linker.class_assignable()),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
    ]);
    exceptions::open_catch(&mut code);
    code.push(W::LocalGet(INTERFACE));
    code.extend([
        W::LocalGet(METHOD),
        W::Call(name),
        W::LocalGet(METHOD),
        W::Call(parameters),
        W::Call(lookup),
        W::Call(declaring),
        W::LocalGet(OWNER),
        W::RefEq,
        W::Return,
    ]);
    exceptions::close_catch(&mut code);
    let missing = linker.exception(Builtin::NoSuchMethodException);
    code.extend([
        W::LocalTee(EXCEPTION),
        W::RefTestNonNull(HeapType::Concrete(missing)),
        W::If(BlockType::Empty),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(EXCEPTION),
        W::Throw(TAG),
        W::End,
    ]);
    Ok((
        Signature {
            params: vec![Value::Ref(class), Value::Ref(method)],
            result: Some(Value::Int),
        },
        Body::new([PAYLOAD; 2], code),
    ))
}

pub(in crate::wasm::bytecode) fn adapter<R: Read + Seek>(
    owner: u32,
    descriptor: &str,
    target: u32,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let (mut parameters, mut result) = descriptor
        .strip_prefix('(')
        .and_then(|signature| signature.split_once(')'))
        .context("invalid default method descriptor")?;
    let mut params = Vec::new();
    while !parameters.is_empty() {
        let parameter = Type::parse(&mut parameters, linker)?;
        ensure!(parameter.value().is_some(), "void default method argument");
        params.push(parameter);
    }
    let result = Type::parse(&mut result, linker)?;
    let signature = Call::Invoke.signature(false, linker)?;
    let array = linker.classes.reference_array().expect("Object[]");
    let mut code = vec![
        W::LocalGet(1),
        W::I32Const(params.len() as i32),
        W::Call(linker.reflect_helper(InvokeHelper::DefaultArity)),
        W::LocalGet(0),
    ];
    for (index, parameter) in params.into_iter().enumerate() {
        code.extend([
            W::LocalGet(1),
            W::RefCastNonNull(HeapType::Concrete(array)),
            W::I32Const(index as i32),
            W::ArrayGet(array),
        ]);
        if parameter != Type::Reference(OBJECT) {
            code.push(W::Call(
                linker.reflect_helper(InvokeHelper::DefaultArgument(parameter)),
            ));
        }
    }
    code.extend([W::Call(linker.initialize(owner)), W::Call(target)]);
    match result {
        Type::Primitive(primitive) if primitive.value().is_some() => {
            code.push(W::Call(linker.wrapper_factory(primitive)));
        }
        Type::Primitive(_) => code.push(W::RefNull(NULL_REF)),
        Type::Reference(_) => {}
    }
    code.push(W::End);
    Ok((signature, Body::new([], code)))
}
