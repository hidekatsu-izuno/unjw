//! Format late proxy validation failures with guest class and loader names.
use super::super::{instant::static_call, resource};
use super::*;
use crate::wasm::dynamic_class::{MIRROR_NAME, ProxyRejection as Reason};

pub(in crate::wasm::bytecode) fn invalid<R: Read + Seek>(
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let class = linker.builtin_instance(Builtin::Class);
    let invalid = linker.exception(Builtin::IllegalArgumentException);
    let join = linker.concatenate_strings(2);
    let mut code = vec![
        W::LocalGet(0),
        W::I32Const(Reason::Access as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::StructNewDefault(linker.exception(Builtin::IllegalAccessError)),
        W::Throw(TAG),
        W::End,
    ];
    code.extend([
        W::LocalGet(0),
        W::I32Const(Reason::ReturnConflict as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    exceptions::throw_new_with_message(invalid, W::LocalGet(3), &mut code);
    code.push(W::End);
    for (reason, text) in [
        (
            Reason::PrivateLoader,
            "non-public interface is not defined by the given loader",
        ),
        (
            Reason::PrivatePackage,
            "cannot have non-public interfaces in different packages",
        ),
    ] {
        code.extend([
            W::LocalGet(0),
            W::I32Const(reason as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        exceptions::throw_new_with_message(invalid, W::Call(concat::word(text, linker)), &mut code);
        code.push(W::End);
    }
    let release = linker.classes.target_release();
    if release >= 9 {
        // The two mirrors identify the inaccessible type and the owner of
        // the non-public proxy package, for both linked and late proxies.
        code.extend([
            W::LocalGet(0),
            W::I32Const(Reason::ModuleAccess as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        let mut message = Vec::new();
        field(
            class,
            crate::wasm::dynamic_class::MIRROR_MODULE,
            2,
            &mut message,
        );
        let module = Builtin::Language(crate::wasm::bytecode::language::Class::Module);
        message.extend([
            W::Call(virtual_call(
                module,
                "toString",
                "()Ljava/lang/String;",
                linker,
            )?),
            W::Call(concat::word(" can't access ", linker)),
        ]);
        field(class, MIRROR_NAME, 1, &mut message);
        message.push(W::Call(linker.concatenate_strings(3)));
        exceptions::throw_new_with_detail(invalid, message, &mut code);
        code.push(W::End);
    }
    for (reason, text) in [
        (Reason::NotInterface, " is not an interface"),
        (Reason::Duplicate, "repeated interface: "),
        (Reason::Hidden, " is a hidden interface"),
        (Reason::Sealed, " is a sealed interface"),
    ] {
        if release < 17 && matches!(reason, Reason::Hidden | Reason::Sealed) {
            continue;
        }
        code.extend([
            W::LocalGet(0),
            W::I32Const(reason as i32),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        let mut message = Vec::new();
        let text = concat::word(text, linker);
        if matches!(reason, Reason::Duplicate) {
            message.push(W::Call(text));
            field(class, MIRROR_NAME, 1, &mut message);
        } else {
            field(class, MIRROR_NAME, 1, &mut message);
            message.push(W::Call(text));
        }
        message.push(W::Call(join));
        exceptions::throw_new_with_detail(invalid, message, &mut code);
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(0),
        W::I32Const(Reason::Invisible as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
    ]);
    let mut message = Vec::new();
    let legacy = release == 8;
    if legacy {
        message.extend([
            W::LocalGet(1),
            W::Call(virtual_call(
                Builtin::Class,
                "toString",
                "()Ljava/lang/String;",
                linker,
            )?),
        ]);
    } else {
        field(class, MIRROR_NAME, 1, &mut message);
    }
    let prefix = if legacy {
        " is not visible from class loader: "
    } else {
        " referenced from a method is not visible from class loader: "
    };
    message.extend([
        W::Call(concat::word(prefix, linker)),
        W::LocalGet(2),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(concat::word("null", linker)),
        W::Else,
    ]);
    if !legacy {
        let name = virtual_call(
            Builtin::ClassLoader,
            "getName",
            "()Ljava/lang/String;",
            linker,
        )?;
        let quote = concat::word("'", linker);
        message.extend([
            W::LocalGet(2),
            W::Call(name),
            W::LocalTee(4),
            W::RefIsNull,
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(2),
            W::Call(linker.object_class_function()),
            W::Call(virtual_call(
                Builtin::Class,
                "getName",
                "()Ljava/lang/String;",
                linker,
            )?),
            W::Else,
            W::Call(quote),
            W::LocalGet(4),
            W::Call(quote),
            W::Call(linker.concatenate_strings(3)),
            W::End,
            W::LocalGet(2),
            W::Call(linker.loader(resource::SYSTEM)),
            W::RefEq,
            W::LocalGet(2),
            W::Call(linker.loader(resource::PLATFORM)),
            W::RefEq,
            W::I32Or,
            W::If(BlockType::Result(PAYLOAD)),
            W::Call(concat::word("", linker)),
            W::Else,
            W::Call(concat::word(" @", linker)),
            W::LocalGet(2),
            W::Call(static_call(
                class,
                Builtin::System,
                "identityHashCode",
                "(Ljava/lang/Object;)I",
                linker,
            )?),
            W::Call(static_call(
                class,
                Builtin::Wrapper(Primitive::Int),
                "toHexString",
                "(I)Ljava/lang/String;",
                linker,
            )?),
            W::Call(join),
            W::End,
            W::Call(join),
        ]);
    } else {
        let display = virtual_call(
            Builtin::ClassLoader,
            "toString",
            "()Ljava/lang/String;",
            linker,
        )?;
        message.extend([W::LocalGet(2), W::Call(display)]);
    }
    message.extend([W::End, W::Call(linker.concatenate_strings(3))]);
    exceptions::throw_new_with_detail(invalid, message, &mut code);
    code.push(W::End);
    code.extend(exceptions::throw_new(invalid));
    code.push(W::End);
    Ok((
        Signature {
            params: vec![Value::Int, Value::Ref(OBJECT), Value::Ref(OBJECT), Value::Ref(OBJECT)],
            result: None,
        },
        Body::new([PAYLOAD], code),
    ))
}
