//! Caller-provided ResourceBundle.Control hooks for unnamed modules.
use super::super::control::CONTROL;
use super::*;
use crate::wasm::bytecode::collections::set::call;

const REQUESTED: u32 = 1;
const LOADER: u32 = 2;
const POLICY: u32 = 3;
const FOUND: u32 = 4;
const FORMATS: u32 = 5;
const CANDIDATES: u32 = 6;
const STATE: u32 = 7;
const CURRENT: u32 = 8;
const CANDIDATE: u32 = 9;
const PARENT: u32 = 10;
const INDEX: u32 = 11;
const ROOT_BUNDLE: u32 = 12;

pub(super) fn request<R: Read + Seek>(
    request: Request,
    scope: Scope,
    linker: &mut Linker<R>,
) -> Result<(Signature, Body)> {
    let bundle = linker.classes.load_builtin(BUNDLE);
    let locale = linker.classes.load_builtin(LOCALE);
    let loader = linker.classes.load_builtin(Builtin::ClassLoader);
    let policy = linker.classes.load_builtin(CONTROL);
    let mut params = vec![Value::Ref(linker.runtime_string())];
    if request != Request::Control {
        params.push(Value::Ref(locale));
    }
    if request == Request::LoaderControl {
        params.push(Value::Ref(loader));
    }
    let arg = params.len() as u32;
    params.push(Value::Ref(policy));
    let mut code = Vec::new();
    if !matches!(scope, Scope::Archive | Scope::Defined(_)) {
        exceptions::throw_new_with_message(
            linker.exception(Builtin::UnsupportedOperationException),
            W::Call(concat::word(
                "ResourceBundle.Control not supported in named modules",
                linker,
            )),
            &mut code,
        );
    }
    for index in 0..=arg {
        nonnull(index, linker, &mut code);
    }
    if arg != POLICY {
        code.extend([W::LocalGet(arg), W::LocalSet(POLICY)]);
    }
    if request == Request::Control {
        let default = linker.call(
            bundle,
            &MethodRef {
                class: LOCALE.name().into(),
                name: "getDefault".into(),
                descriptor: LOCALE_DESCRIPTOR.into(),
            },
            false,
        )?;
        code.extend([W::Call(default), W::LocalSet(REQUESTED)]);
    }
    if request != Request::LoaderControl {
        code.extend(scope.caller_loader(linker)?);
        code.push(W::LocalSet(LOADER));
    }
    loader::exact_hit(scope, linker, &mut code)?;
    let formats = virtual_call(
        CONTROL,
        "getFormats",
        "(Ljava/lang/String;)Ljava/util/List;",
        linker,
    )?;
    let candidates = virtual_call(
        CONTROL,
        "getCandidateLocales",
        "(Ljava/lang/String;Ljava/util/Locale;)Ljava/util/List;",
        linker,
    )?;
    let fallback = virtual_call(
        CONTROL,
        "getFallbackLocale",
        "(Ljava/lang/String;Ljava/util/Locale;)Ljava/util/Locale;",
        linker,
    )?;
    let size = call(linker, List, "size", "()I")?;
    let item = call(linker, List, "get", "(I)Ljava/lang/Object;")?;
    let lookup = linker.bundle_candidate(Scope::Controlled(scope.defined()));
    let root = linker.object_constant(LOCALE, "ROOT").index;
    let equals = virtual_call(LOCALE, "equals", LOCALE_EQUALS, linker)?;
    code.extend([
        W::Call(linker.initialize(locale)),
        W::StructNewDefault(linker.builtin_instance(FAILURE)),
        W::LocalSet(STATE),
        W::LocalGet(POLICY),
        W::LocalGet(BASE),
        W::Call(formats),
        W::LocalSet(FORMATS),
    ]);
    validate(FORMATS, "Invalid Control: getFormats", linker, &mut code)?;
    code.extend([
        W::LocalGet(REQUESTED),
        W::LocalSet(CURRENT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(POLICY),
        W::LocalGet(BASE),
        W::LocalGet(CURRENT),
        W::Call(candidates),
        W::LocalSet(CANDIDATES),
    ]);
    validate(
        CANDIDATES,
        "Invalid Control: getCandidateLocales",
        linker,
        &mut code,
    )?;
    // Candidate lists are most-specific first. Construct parents first.
    code.extend([
        W::LocalGet(CANDIDATES),
        W::Call(size),
        W::LocalSet(INDEX),
        W::RefNull(NULL_REF),
        W::LocalSet(PARENT),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(CANDIDATES),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(INDEX),
        W::Call(item),
        W::LocalSet(CANDIDATE),
        W::LocalGet(POLICY),
        W::LocalGet(FORMATS),
        W::LocalGet(BASE),
        W::LocalGet(CANDIDATE),
        W::LocalGet(PARENT),
        W::LocalGet(STATE),
        W::LocalGet(LOADER),
        W::Call(lookup),
        W::LocalTee(FOUND),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(FOUND),
        W::LocalSet(PARENT),
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(PARENT),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(get(bundle, BUNDLE_LOCALE, PARENT));
    code.extend([
        W::GlobalGet(root),
        W::Call(equals),
        W::I32Eqz,
        W::LocalGet(REQUESTED),
        W::GlobalGet(root),
        W::Call(equals),
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(PARENT),
        W::Return,
        W::End,
        W::LocalGet(PARENT),
        W::LocalSet(ROOT_BUNDLE),
        W::End,
        W::LocalGet(POLICY),
        W::LocalGet(BASE),
        W::LocalGet(CURRENT),
        W::Call(fallback),
        W::LocalTee(CURRENT),
        W::RefIsNull,
        W::BrIf(1),
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(ROOT_BUNDLE),
        W::LocalSet(FOUND),
    ]);
    finish(linker, &mut code)?;
    let mut locals = vec![PAYLOAD; INDEX as usize - params.len()];
    locals.extend([ValType::I32, PAYLOAD]);
    Ok((
        Signature {
            params,
            result: Some(Value::Ref(bundle)),
        },
        Body::new(locals, code),
    ))
}

fn validate<R: Read + Seek>(
    list: u32,
    message: &str,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let size = call(linker, List, "size", "()I")?;
    let get = call(linker, List, "get", "(I)Ljava/lang/Object;")?;
    code.extend([
        W::Block(BlockType::Empty),
        W::Block(BlockType::Empty),
        W::LocalGet(list),
        W::RefIsNull,
        W::BrIf(0),
        W::LocalGet(list),
        W::Call(size),
        W::LocalTee(INDEX),
        W::I32Eqz,
        W::BrIf(0),
        W::Loop(BlockType::Empty),
        W::LocalGet(list),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Sub,
        W::LocalTee(INDEX),
        W::Call(get),
        W::RefIsNull,
        W::BrIf(1),
        W::LocalGet(INDEX),
        W::BrIf(0),
        W::End,
        W::Br(1),
        W::End,
    ]);
    exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(concat::word(message, linker)),
        code,
    );
    code.push(W::End);
    Ok(())
}
