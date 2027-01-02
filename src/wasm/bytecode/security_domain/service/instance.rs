//! Instantiate a registered service through its provider's defining loader.

use super::*;
use crate::wasm::bytecode::{
    crypto,
    exceptions::{self, TAG},
    link::NULL_REF,
};

const PARAMETER_TYPE: u32 = 2;
const IMPLEMENTATION_TYPE: u32 = 3;
const ERROR: u32 = 4;
const ALL_CONSTRUCTORS: u32 = 5;
const INDEX: u32 = 6;
const CONSTRUCTOR: u32 = 7;
const PARAMETERS: u32 = 8;
const MESSAGE: u32 = 9;
const ORIGINAL_ERROR: u32 = 10;
const CLASS_FOR_NAME: &str = "(Ljava/lang/String;)Ljava/lang/Class;";
const CONSTRUCTOR_SIGNATURE: &str = "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;";
const RECEIVER: Builtin = Builtin::SecurityDomain(Class::Provider);
const NO_ALGORITHM: Builtin = Builtin::Crypto(crypto::Class::NoAlgorithm);
const INVALID_PARAMETER: Builtin = Builtin::Crypto(crypto::Class::InvalidParameter);

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    check_registered(class, linker, code)?;
    exceptions::open_catch(code);
    find_parameter_type(class, linker, code)?;
    // Internal engine types are deliberately hidden from Class.forName.
    native_engines(class, linker, code)?;
    native_agreement(class, linker, code);
    implementation_type(class, linker, code)?;
    let old = linker.classes.target_release() < 11;
    if old {
        field(class, PARAMETER_USE, 0, code);
        code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
        legacy_constructor(class, linker, code)?;
        code.push(W::End);
    }
    invoke_constructor(old, linker, code)?;
    exceptions::close_catch(code);
    wrap_exception(class, linker, code)?;
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
    ])
}

fn native_engines<R: Read + Seek>(
    class: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>,
) -> Result<()> {
    use crypto::Class::*;
    use W::*;
    for (provider, kind, api, spi) in [
        (Class::SunProvider,"KeyStore",KeyStore,PlatformKeyStore),
        (Class::SunJsse,"KeyStore",KeyStore,PlatformKeyStore),
        (Class::SunJsse,"KeyManagerFactory",KeyFactory,PlatformKeyManager),
        (Class::SunJsse,"TrustManagerFactory",TrustFactory,PlatformTrustManager),
        (Class::SunJsse,"SSLContext",SslContext,PlatformTls),
    ] {
        field(class, PROVIDER, 0, c);
        c.push(RefTestNonNull(HeapType::Concrete(l.classes.load_builtin(provider.builtin()))));
        field(class, TYPE, 0, c);
        c.extend([Call(word(kind,l)), Call(l.string_equals()), I32And]);
        if api == KeyStore {
            field(class, ALGORITHM, 0, c);
            c.extend([Call(word("PKCS12",l)), Call(l.string_equals()), I32And]);
        }
        c.push(If(BlockType::Empty));
        field(class, ALGORITHM, 0, c);
        field(class, PROVIDER, 0, c);
        let desc = format!("(Ljava/lang/String;Ljava/security/Provider;)L{};",api.name());
        c.extend([Call(static_call(class,Builtin::Crypto(api),"getInstance",&desc,l)?),
            StructNew(l.builtin_instance(Builtin::Crypto(spi))),Return,End]);
    }
    Ok(())
}

fn native_agreement<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    use crypto::Class::{DhAgreement, EcAgreement, X448Agreement, X25519Agreement, XdhAgreement};
    field(class, TYPE, 0, code);
    code.extend([
        W::Call(word("KeyAgreement", linker)),
        W::Call(linker.string_equals()),
        W::If(BlockType::Empty),
    ]);
    for implementation in [
        DhAgreement,
        EcAgreement,
        XdhAgreement,
        X25519Agreement,
        X448Agreement,
    ] {
        if linker.classes.target_release() < 11
            && !matches!(implementation, DhAgreement | EcAgreement)
        {
            continue;
        }
        let provider = if implementation == DhAgreement {
            Class::SunJce
        } else {
            Class::SunEc
        };
        field(class, PROVIDER, 0, code);
        code.push(W::RefTestNonNull(HeapType::Concrete(
            linker.classes.load_builtin(provider.builtin()),
        )));
        field(class, IMPLEMENTATION, 0, code);
        code.extend([
            W::Call(word(&implementation.name().replace('/', "."), linker)),
            W::Call(linker.string_equals()),
            W::I32And,
            W::If(BlockType::Empty),
            W::StructNewDefault(linker.builtin_instance(Builtin::Crypto(implementation))),
            W::Return,
            W::End,
        ]);
    }
    code.push(W::End);
}

fn check_registered<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, REGISTERED, 0, code);
    code.extend([W::I32Eqz, W::If(BlockType::Empty)]);
    field(class, PROVIDER, 0, code);
    field(class, TYPE, 0, code);
    field(class, ALGORITHM, 0, code);
    code.extend([
        W::Call(virtual_call(
            RECEIVER,
            "getService",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/security/Provider$Service;",
            linker,
        )?),
        W::LocalGet(0),
        W::RefEq,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Call(word("Service not registered with Provider ", linker)),
    ]);
    provider_name(class, linker, code)?;
    code.push(W::Call(word(": ", linker)));
    object_string(0, linker, code)?;
    fail(NO_ALGORITHM, 4, None, linker, code);
    code.push(W::End);
    permission::store(class, REGISTERED, 0, W::I32Const(1), code);
    code.push(W::End);
    Ok(())
}

fn find_parameter_type<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, PARAMETER_USE, 0, code);
    code.extend([
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(1),
        W::Call(linker.object_class_function()),
        W::LocalSet(PARAMETER_TYPE),
        W::End,
        W::Else,
        W::Block(BlockType::Empty),
    ]);
    let target = linker.classes.target_release();
    let for_name = static_call(class, Builtin::Class, "forName", CLASS_FOR_NAME, linker)?;
    let assignable = virtual_call(
        Builtin::Class,
        "isAssignableFrom",
        "(Ljava/lang/Class;)Z",
        linker,
    )?;
    let equal = linker.string_equals();
    let engines = [
        ("CertStore", "java.security.cert.CertStoreParameters", 8),
        ("Policy", "java.security.Policy$Parameters", 8),
        (
            "Configuration",
            "javax.security.auth.login.Configuration$Parameters",
            8,
        ),
        ("TerminalFactory", "java.lang.Object", 8),
        ("SecureRandom", "java.security.SecureRandomParameters", 11),
        ("KDF", "javax.crypto.KDFParameters", 25),
    ];
    for (engine, parameter, _) in engines.into_iter().filter(|&(_, _, since)| since <= target) {
        field(class, TYPE, 0, code);
        code.extend([
            W::Call(word(engine, linker)),
            W::Call(equal),
            W::If(BlockType::Empty),
            W::Call(word(parameter, linker)),
            W::Call(for_name),
            W::LocalSet(PARAMETER_TYPE),
            W::LocalGet(1),
            W::RefIsNull,
            W::BrIf(1),
            W::LocalGet(PARAMETER_TYPE),
            W::LocalGet(1),
            W::Call(linker.object_class_function()),
            W::Call(assignable),
            W::BrIf(1),
            W::Call(word("constructorParameter must be instanceof ", linker)),
            W::Call(word(&parameter.replace('$', "."), linker)),
            W::Call(word(" for engine type ", linker)),
        ]);
        field(class, TYPE, 0, code);
        fail(INVALID_PARAMETER, 4, None, linker, code);
        code.push(W::End);
    }
    code.extend([
        W::LocalGet(1),
        W::RefIsNull,
        W::BrIf(0),
        W::Call(word("constructorParameter not used with ", linker)),
    ]);
    field(class, TYPE, 0, code);
    code.push(W::Call(word(" engines", linker)));
    fail(INVALID_PARAMETER, 3, None, linker, code);
    code.extend([W::End, W::End]);
    Ok(())
}

fn implementation_type<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let bootstrap = static_call(class, Builtin::Class, "forName", CLASS_FOR_NAME, linker)?;
    let load = virtual_call(Builtin::ClassLoader, "loadClass", CLASS_FOR_NAME, linker)?;
    let loader = virtual_call(
        Builtin::Class,
        "getClassLoader",
        "()Ljava/lang/ClassLoader;",
        linker,
    )?;
    let modifiers = virtual_call(Builtin::Class, "getModifiers", "()I", linker)?;
    field(class, IMPLEMENTATION_CLASS, 0, code);
    code.extend([
        W::LocalTee(IMPLEMENTATION_TYPE),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    field(class, PROVIDER, 0, code);
    code.extend([
        W::Call(linker.object_class_function()),
        W::Call(loader),
        W::LocalTee(IMPLEMENTATION_TYPE),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    field(class, IMPLEMENTATION, 0, code);
    code.extend([
        W::Call(bootstrap),
        W::Else,
        W::LocalGet(IMPLEMENTATION_TYPE),
    ]);
    field(class, IMPLEMENTATION, 0, code);
    code.extend([
        W::Call(load),
        W::End,
        W::LocalSet(IMPLEMENTATION_TYPE),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(ERROR),
        W::RefTestNonNull(HeapType::Concrete(
            linker.exception(Builtin::ClassNotFoundException),
        )),
    ]);
    code.push(W::If(BlockType::Empty));
    configuration_error(class, true, linker, code)?;
    code.extend([
        W::End,
        W::LocalGet(ERROR),
        W::Throw(TAG),
        W::End,
        W::LocalGet(IMPLEMENTATION_TYPE),
        W::Call(modifiers),
        W::I32Const(i32::from(PUBLIC)),
        W::I32And,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    configuration_error(class, false, linker, code)?;
    code.push(W::End);
    permission::store(
        class,
        IMPLEMENTATION_CLASS,
        0,
        W::LocalGet(IMPLEMENTATION_TYPE),
        code,
    );
    code.push(W::End);
    Ok(())
}

fn invoke_constructor<R: Read + Seek>(
    old: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(PARAMETER_TYPE),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    call_constructor(false, linker, code)?;
    code.push(W::End);
    if old {
        return call_constructor(true, linker, code);
    }
    exceptions::open_catch(code);
    call_constructor(true, linker, code)?;
    exceptions::close_catch(code);
    let no_method = linker.exception(Builtin::NoSuchMethodException);
    code.extend([
        W::LocalTee(ORIGINAL_ERROR),
        W::RefTestNonNull(HeapType::Concrete(no_method)),
        W::LocalGet(1),
        W::RefIsNull,
        W::I32And,
        W::If(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    call_constructor(false, linker, code)?;
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(ERROR),
        W::RefTestNonNull(HeapType::Concrete(no_method)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::Throw(TAG),
        W::End,
        W::LocalGet(ORIGINAL_ERROR),
        W::LocalGet(ERROR),
        W::Call(virtual_call(
            Builtin::Throwable,
            "addSuppressed",
            "(Ljava/lang/Throwable;)V",
            linker,
        )?),
        W::End,
        W::LocalGet(ORIGINAL_ERROR),
        W::Throw(TAG),
    ]);
    Ok(())
}

fn call_constructor<R: Read + Seek>(
    has_parameter: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let parameters = linker.classes.load("[Ljava/lang/Class;")?;
    let get = virtual_call(
        Builtin::Class,
        "getConstructor",
        CONSTRUCTOR_SIGNATURE,
        linker,
    )?;
    code.push(W::LocalGet(IMPLEMENTATION_TYPE));
    if has_parameter {
        code.push(W::LocalGet(PARAMETER_TYPE));
    }
    code.extend([
        W::ArrayNewFixed {
            array_type_index: parameters,
            array_size: u32::from(has_parameter),
        },
        W::Call(get),
    ]);
    invoke(has_parameter, linker, code)
}

fn invoke<R: Read + Seek>(
    has_parameter: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let arguments = linker.classes.load("[Ljava/lang/Object;")?;
    let invoke = linker.invoke_provider_constructor()?;
    if has_parameter {
        code.push(W::LocalGet(1));
    }
    code.extend([
        W::ArrayNewFixed {
            array_type_index: arguments,
            array_size: u32::from(has_parameter),
        },
        W::Call(invoke),
        W::Return,
    ]);
    Ok(())
}

fn legacy_constructor<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalGet(PARAMETER_TYPE),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    call_constructor(false, linker, code)?;
    exceptions::close_catch(code);
    code.extend([
        W::LocalTee(ERROR),
        W::RefTestNonNull(HeapType::Concrete(
            linker.exception(Builtin::NoSuchMethodException),
        )),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::Throw(TAG),
        W::End,
        W::Call(word("No public no-arg constructor found in class ", linker)),
    ]);
    field(class, IMPLEMENTATION, 0, code);
    fail(NO_ALGORITHM, 2, None, linker, code);
    code.push(W::End);

    let constructors = linker.classes.load("[Ljava/lang/reflect/Constructor;")?;
    let parameters = linker.classes.load("[Ljava/lang/Class;")?;
    let all = virtual_call(
        Builtin::Class,
        "getConstructors",
        "()[Ljava/lang/reflect/Constructor;",
        linker,
    )?;
    let parameter_types = virtual_call(
        Builtin::ReflectConstructor,
        "getParameterTypes",
        "()[Ljava/lang/Class;",
        linker,
    )?;
    let assignable = virtual_call(
        Builtin::Class,
        "isAssignableFrom",
        "(Ljava/lang/Class;)Z",
        linker,
    )?;
    let ctor_heap = HeapType::Concrete(constructors);
    let param_heap = HeapType::Concrete(parameters);
    code.extend([
        W::LocalGet(IMPLEMENTATION_TYPE),
        W::Call(all),
        W::LocalSet(ALL_CONSTRUCTORS),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(INDEX),
        W::LocalGet(ALL_CONSTRUCTORS),
        W::RefCastNonNull(ctor_heap),
        W::ArrayLen,
        W::I32GeU,
        W::BrIf(1),
        W::LocalGet(ALL_CONSTRUCTORS),
        W::RefCastNonNull(ctor_heap),
        W::LocalGet(INDEX),
        W::ArrayGet(constructors),
        W::LocalTee(CONSTRUCTOR),
        W::Call(parameter_types),
        W::LocalTee(PARAMETERS),
        W::RefCastNonNull(param_heap),
        W::ArrayLen,
        W::I32Const(1),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(PARAMETERS),
        W::RefCastNonNull(param_heap),
        W::I32Const(0),
        W::ArrayGet(parameters),
        W::LocalGet(PARAMETER_TYPE),
        W::Call(assignable),
        W::If(BlockType::Empty),
        W::LocalGet(CONSTRUCTOR),
    ]);
    invoke(true, linker, code)?;
    code.extend([
        W::End,
        W::End,
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        W::LocalSet(INDEX),
        W::Br(0),
        W::End,
        W::End,
        W::Call(word("No public constructor matching ", linker)),
        W::LocalGet(PARAMETER_TYPE),
        W::Call(virtual_call(Builtin::Class, "getName", STRING, linker)?),
        W::Call(word(" found in class ", linker)),
    ]);
    field(class, IMPLEMENTATION, 0, code);
    fail(NO_ALGORITHM, 4, None, linker, code);
    Ok(())
}

fn wrap_exception<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.extend([
        W::LocalTee(ERROR),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(NO_ALGORITHM))),
        W::LocalGet(ERROR),
        W::RefTestNonNull(HeapType::Concrete(linker.exception(Builtin::Exception))),
        W::I32Eqz,
        W::I32Or,
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::Throw(TAG),
        W::End,
        W::LocalGet(ERROR),
        W::RefTestNonNull(HeapType::Concrete(
            linker.exception(Builtin::InvocationTargetException),
        )),
        W::If(BlockType::Empty),
        W::LocalGet(ERROR),
        W::Call(virtual_call(
            Builtin::Throwable,
            "getCause",
            "()Ljava/lang/Throwable;",
            linker,
        )?),
        W::LocalSet(ERROR),
        W::End,
        W::Call(word(
            "Error constructing implementation (algorithm: ",
            linker,
        )),
    ]);
    field(class, ALGORITHM, 0, code);
    code.push(W::Call(word(", provider: ", linker)));
    provider_name(class, linker, code)?;
    code.push(W::Call(word(", class: ", linker)));
    field(class, IMPLEMENTATION, 0, code);
    code.push(W::Call(word(")", linker)));
    fail(NO_ALGORITHM, 7, Some(ERROR), linker, code);
    Ok(())
}

fn configuration_error<R: Read + Seek>(
    class: u32,
    missing: bool,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    code.push(W::Call(word("class configured for ", linker)));
    field(class, TYPE, 0, code);
    code.push(W::Call(word(" (provider: ", linker)));
    provider_name(class, linker, code)?;
    let suffix = if missing {
        ") cannot be found."
    } else {
        ") is not public."
    };
    code.push(W::Call(word(suffix, linker)));
    fail(NO_ALGORITHM, 5, missing.then_some(ERROR), linker, code);
    Ok(())
}

fn provider_name<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    field(class, PROVIDER, 0, code);
    code.push(W::Call(virtual_call(RECEIVER, "getName", STRING, linker)?));
    Ok(())
}

fn fail<R: Read + Seek>(
    exception: Builtin,
    parts: u32,
    cause: Option<u32>,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend([
        W::Call(linker.concatenate_strings(parts)),
        W::LocalSet(MESSAGE),
    ]);
    code.extend(exceptions::new_throwable(
        linker.exception(exception),
        cause.map_or(W::RefNull(NULL_REF), W::LocalGet),
        W::LocalGet(MESSAGE),
        cause.is_some(),
    ));
    code.push(W::Throw(TAG));
}
