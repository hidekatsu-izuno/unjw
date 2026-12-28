//! KeyStore entry access through the existing key and certificate operations.

use super::*;

const TYPE_TEST: &str = "(Ljava/lang/String;)Z";
const GET_CERT: &str = "(Ljava/lang/String;)Ljava/security/cert/Certificate;";
const GET_CHAIN: &str = "(Ljava/lang/String;)[Ljava/security/cert/Certificate;";
const GET_KEY: &str = "(Ljava/lang/String;[C)Ljava/security/Key;";
const SET_CERT: &str = "(Ljava/lang/String;Ljava/security/cert/Certificate;)V";
const SET_KEY: &str = "(Ljava/lang/String;Ljava/security/Key;[C[Ljava/security/cert/Certificate;)V";

pub(super) fn get<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    non_null(1, linker, code);
    check_store(class, linker, code);
    let contains = virtual_call(STORE, "containsAlias", TYPE_TEST, linker)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(contains),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::Return,
        W::End,
    ]);
    let password = linker.builtin_instance(PASSWORD);
    code.extend([
        W::LocalGet(2),
        W::RefIsNull,
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(password)),
        W::I32Or,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    code.extend(exceptions::throw_new(
        linker.exception(Builtin::UnsupportedOperationException),
    ));
    code.push(W::End);

    let trusted = virtual_call(STORE, "isCertificateEntry", TYPE_TEST, linker)?;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(trusted),
        W::If(BlockType::Empty),
    ]);
    code.extend([W::LocalGet(2), W::RefIsNull, W::I32Eqz]);
    reject(
        Builtin::UnsupportedOperationException,
        "trusted certificate entries are not password-protected",
        linker,
        code,
    );
    let certificate = virtual_call(STORE, "getCertificate", GET_CERT, linker)?;
    let (wrapper, init) = collections::constructor(
        class,
        TRUSTED,
        "(Ljava/security/cert/Certificate;Ljava/util/Set;)V",
        linker,
    )?;
    code.extend([
        W::StructNewDefault(wrapper),
        W::LocalTee(3),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(certificate),
    ]);
    attributes::load(class, 4, linker, code)?;
    code.extend([
        W::Call(init),
        W::LocalGet(3),
        W::Return,
        W::End,
        W::LocalGet(2),
        W::RefIsNull,
    ]);
    reject(
        Builtin::Crypto(UnrecoverableKey),
        "requested entry requires a password",
        linker,
        code,
    );
    let get_password = virtual_call(PASSWORD, "getPassword", "()[C", linker)?;
    let key = virtual_call(STORE, "getKey", GET_KEY, linker)?;
    let chain = virtual_call(STORE, "getCertificateChain", GET_CHAIN, linker)?;
    let (wrapper, init) = collections::constructor(
        class,
        PRIVATE,
        "(Ljava/security/PrivateKey;[Ljava/security/cert/Certificate;Ljava/util/Set;)V",
        linker,
    )?;
    // Recover the key, chain and attributes before entering the constructor
    // so password and provider failures retain their original exception.
    let key_local = 4 + attributes::LOCALS.len() as u32;
    let chain_local = key_local + 1;
    let attrs_local = chain_local + 1;
    code.extend([
        W::LocalGet(0),
        W::LocalGet(1),
        W::LocalGet(2),
        W::Call(get_password),
        W::Call(key),
        W::LocalSet(key_local),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(chain),
        W::LocalSet(chain_local),
    ]);
    attributes::load(class, 4, linker, code)?;
    code.push(W::LocalSet(attrs_local));
    exceptions::open_catch(code);
    code.extend([
        W::StructNewDefault(wrapper),
        W::LocalTee(3),
        W::LocalGet(key_local),
        W::LocalGet(chain_local),
        W::LocalGet(attrs_local),
        W::Call(init),
        W::LocalGet(3),
        W::Return,
    ]);
    exceptions::close_catch(code);
    code.push(W::LocalSet(3));
    for error in [Builtin::NullPointerException, Builtin::IllegalArgumentException] {
        code.push(W::LocalGet(3));
        let ty = linker.exception(error);
        linker.type_test(ty, code);
    }
    code.extend([W::I32Or, W::If(BlockType::Empty)]);
    code.extend(exceptions::new_throwable(
        linker.exception(Builtin::Crypto(UnrecoverableEntry)),
        W::LocalGet(3),
        literal("Missing or invalid private key certificate chain", linker),
        true,
    ));
    code.extend([
        W::Throw(exceptions::TAG),
        W::End,
        W::LocalGet(3),
        W::Throw(exceptions::TAG),
    ]);
    Ok([&[PAYLOAD], attributes::LOCALS.as_slice(), &[PAYLOAD; 3]].concat())
}

pub(super) fn set<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const PASSWORD_CHARS: u32 = 4;
    let error = Builtin::Crypto(KeyStoreException);
    non_null(1, linker, code);
    non_null(2, linker, code);
    check_store(class, linker, code);
    let password = linker.builtin_instance(PASSWORD);
    let get_password = virtual_call(PASSWORD, "getPassword", "()[C", linker)?;
    code.extend([
        W::LocalGet(3),
        W::RefIsNull,
        W::If(BlockType::Result(PAYLOAD)),
        W::RefNull(NULL_REF),
        W::Else,
        W::LocalGet(3),
        W::RefTestNonNull(HeapType::Concrete(password)),
        W::I32Eqz,
    ]);
    reject(error, "unsupported protection parameter", linker, code);
    code.extend([
        W::LocalGet(3),
        W::Call(get_password),
        W::End,
        W::LocalSet(PASSWORD_CHARS),
    ]);
    let trusted = linker.builtin_instance(TRUSTED);
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(trusted)),
        W::If(BlockType::Empty),
    ]);
    code.extend([W::LocalGet(PASSWORD_CHARS), W::RefIsNull, W::I32Eqz]);
    reject(
        error,
        "trusted certificate entries are not password-protected",
        linker,
        code,
    );
    let save_cert = virtual_call(STORE, "setCertificateEntry", SET_CERT, linker)?;
    code.extend([W::LocalGet(0), W::LocalGet(1)]);
    field(trusted, 0, 2, code);
    code.extend([W::Call(save_cert), W::Return, W::End]);
    let private = linker.builtin_instance(PRIVATE);
    code.extend([
        W::LocalGet(2),
        W::RefTestNonNull(HeapType::Concrete(private)),
        W::If(BlockType::Empty),
    ]);
    code.extend([W::LocalGet(PASSWORD_CHARS), W::RefIsNull]);
    reject(
        error,
        "non-null password required to create PrivateKeyEntry",
        linker,
        code,
    );
    let save_key = virtual_call(STORE, "setKeyEntry", SET_KEY, linker)?;
    code.extend([W::LocalGet(0), W::LocalGet(1)]);
    field(private, 0, 2, code);
    code.push(W::LocalGet(PASSWORD_CHARS));
    field(private, 1, 2, code);
    code.extend([W::Call(save_key), W::Return, W::End]);

    let get_class = virtual_call(Builtin::Object, "getClass", "()Ljava/lang/Class;", linker)?;
    let name = virtual_call(Builtin::Class, "getName", STRING, linker)?;
    let concat = virtual_call(
        Builtin::String,
        "concat",
        "(Ljava/lang/String;)Ljava/lang/String;",
        linker,
    )?;
    code.extend([
        literal("unsupported entry type: ", linker),
        W::LocalGet(2),
        W::Call(get_class),
        W::Call(name),
        W::Call(concat),
        W::LocalSet(PASSWORD_CHARS),
    ]);
    exceptions::throw_new_with_message(linker.exception(error), W::LocalGet(PASSWORD_CHARS), code);
    Ok(vec![PAYLOAD])
}

pub(super) fn is<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    non_null(1, linker, code);
    non_null(2, linker, code);
    check_store(class, linker, code);
    for (entry, method) in [(TRUSTED, "isCertificateEntry"), (PRIVATE, "isKeyEntry")] {
        let entry_type = linker.classes.load_builtin(entry);
        let mirror = linker.class_mirror(entry_type).1;
        let query = virtual_call(STORE, method, TYPE_TEST, linker)?;
        code.extend([
            W::LocalGet(2),
            W::Call(mirror),
            W::RefEq,
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::LocalGet(1),
            W::Call(query),
            W::Return,
            W::End,
        ]);
    }
    code.push(W::I32Const(0));
    Ok(Vec::new())
}
