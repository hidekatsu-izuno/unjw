//! Pass collection-backed revocation material to the OpenSSL validator.

use super::*;
use crate::wasm::bytecode::exceptions;

pub(super) const CERT_ANCHORS: u32 = 24;
pub(super) const TIME: u32 = 25;
pub(super) const DATE_MS: u32 = 31;
pub(super) const REASON: u32 = 32;
pub(super) const AUTHORITY: u32 = 33;

const STORES: u32 = 26;
const CRLS: u32 = 27;
const OUTPUT: u32 = 28;
const VALUE: u32 = 29;
const CERT_STORE: Builtin = Builtin::Crypto(Class::CertStore);
const COLLECTION_API: Builtin = Builtin::Collections(Collection::Collection);
const ITERATOR: Builtin = Builtin::Collections(Collection::Iterator);
const ARRAY_LIST: Builtin = Builtin::Collections(Collection::ArrayList);

pub(super) fn check<R: Read + Seek>(
    caller: u32,
    certs: u32,
    names: u32,
    base: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let enabled = virtual_call(PARAMS, "isRevocationEnabled", "()Z", linker)?;
    // An explicit PKIXRevocationChecker applies even when automatic
    // revocation checking is disabled. Only the provider checker is handled
    // here. Custom implementations still receive ordinary checker callbacks.
    let (list, index, explicit) = (base, base + 5, base + 6);
    let provider = linker.classes.load_builtin(Builtin::Crypto(Class::ProviderRevocationChecker));
    let option = Builtin::Crypto(Class::PkixRevocationOption);
    let option_ty = linker.classes.load_builtin(option);
    let contains = virtual_call(SET, "contains", "(Ljava/lang/Object;)Z", linker)?;
    code.extend([
        W::LocalGet(2),
        W::Call(virtual_call(PARAMS, "getCertPathCheckers", "()Ljava/util/List;", linker)?),
        W::LocalTee(list),
        W::Call(virtual_call(LIST, "size", "()I", linker)?),
        W::LocalSet(index),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(index), W::I32Eqz, W::BrIf(1),
        W::LocalGet(list), W::LocalGet(index), W::I32Const(1), W::I32Sub, W::LocalTee(index),
        W::Call(virtual_call(LIST, "get", "(I)Ljava/lang/Object;", linker)?),
        W::LocalTee(VALUE),
        W::RefTestNonNull(HeapType::Concrete(provider)),
        W::If(BlockType::Empty),
        W::LocalGet(explicit),
    ]);
    super::super::fail_if(PARAMETERS_ERROR, linker, code);
    code.extend([
        W::I32Const(1), W::LocalSet(explicit),
        // Never substitute a local CRL when the caller requires OCSP only.
        W::Call(linker.initialize(option_ty)),
        W::LocalGet(VALUE),
        W::Call(virtual_call(Builtin::Crypto(Class::PkixRevocationChecker),
            "getOptions", "()Ljava/util/Set;", linker)?),
        W::LocalTee(VALUE),
        W::GlobalGet(linker.object_constant(option, "NO_FALLBACK").index), W::Call(contains),
        W::LocalGet(VALUE),
        W::GlobalGet(linker.object_constant(option, "PREFER_CRLS").index), W::Call(contains),
        W::I32Eqz, W::I32And, W::LocalGet(STATUS), W::I32Eqz, W::I32And,
        W::If(BlockType::Empty),
        W::I32Const(status::REVOCATION_UNKNOWN), W::LocalSet(STATUS),
        W::I32Const(-1), W::LocalSet(INVALID_INDEX), W::End,
        W::End, W::Br(0), W::End, W::End,
        W::LocalGet(STATUS), W::I32Eqz,
        W::LocalGet(2), W::Call(enabled), W::LocalGet(explicit), W::I32Or, W::I32And,
        W::If(BlockType::Empty),
    ]);
    let array = collect(caller, linker, code)?;
    code.extend([
        W::LocalGet(NATIVE_CHAIN),
        cast(certs),
        W::LocalGet(CERT_ANCHORS),
        cast(certs),
        W::LocalGet(named::ANCHORS_LOCAL),
        cast(names),
        W::LocalGet(ANCHOR_INDEX),
        W::LocalGet(OUTPUT),
        cast(array),
        W::LocalGet(TIME),
        W::Call(linker.import(Import::CertificatePathCheckCrls)),
        W::LocalSet(AUTHORITY),
        W::LocalSet(REASON),
        W::LocalSet(DATE_MS),
        W::LocalSet(INVALID_INDEX),
        W::LocalSet(STATUS),
        W::End,
    ]);
    Ok(())
}

fn collect<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<u32> {
    let get_stores = virtual_call(PARAMS, "getCertStores", "()Ljava/util/List;", linker)?;
    let get_crls = virtual_call(
        CERT_STORE,
        "getCRLs",
        "(Ljava/security/cert/CRLSelector;)Ljava/util/Collection;",
        linker,
    )?;
    let iterate = virtual_call(COLLECTION_API, "iterator", "()Ljava/util/Iterator;", linker)?;
    let has_next = virtual_call(ITERATOR, "hasNext", "()Z", linker)?;
    let next = virtual_call(ITERATOR, "next", OBJECT_RESULT, linker)?;
    let certificate_list = linker.classes.load_builtin(Builtin::Crypto(Class::X509Crl));
    let native_crl = linker
        .classes
        .load_builtin(Builtin::Crypto(Class::X509CrlImpl));
    let encode = virtual_call(
        Builtin::Crypto(Class::X509Crl),
        "getEncoded",
        "()[B",
        linker,
    )?;
    let (list, init) = collections::constructor(caller, ARRAY_LIST, "()V", linker)?;
    let add = virtual_call(ARRAY_LIST, "add", "(Ljava/lang/Object;)Z", linker)?;
    let to_array = virtual_call(LIST, "toArray", "()[Ljava/lang/Object;", linker)?;
    let array = linker.classes.load("[Ljava/lang/Object;")?;
    let store_error = linker.exception(Builtin::Crypto(Class::CertStoreError));
    let crl_error = linker.exception(Builtin::Crypto(Class::CrlError));

    code.extend([
        W::StructNewDefault(list),
        W::LocalTee(OUTPUT),
        W::Call(init),
        W::LocalGet(2),
        W::Call(get_stores),
        W::Call(iterate),
        W::LocalSet(STORES),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(STORES),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(STORES),
        W::Call(next),
        W::RefNull(NULL_REF),
        W::Call(get_crls),
        W::Call(iterate),
        W::LocalSet(CRLS),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    discard_expected(store_error, code);
    code.extend([
        W::Br(1),
        W::End,
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(CRLS),
        W::Call(has_next),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(CRLS),
        W::Call(next),
        W::LocalTee(VALUE),
        W::RefTestNonNull(HeapType::Concrete(certificate_list)),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(VALUE),
        W::RefTestNonNull(HeapType::Concrete(native_crl)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::Block(BlockType::Empty),
    ]);
    exceptions::open_catch(code);
    code.extend([
        W::LocalGet(VALUE),
        W::Call(encode),
        W::LocalSet(VALUE),
        W::Br(2),
    ]);
    exceptions::close_catch(code);
    discard_expected(crl_error, code);
    code.extend([
        W::Br(2),
        W::End,
        W::End,
        W::LocalGet(OUTPUT),
        W::LocalGet(VALUE),
        W::Call(add),
        W::Drop,
        W::Br(0),
        W::End,
        W::End,
        W::Br(0),
        W::End,
        W::End,
        W::LocalGet(OUTPUT),
        W::Call(to_array),
        W::LocalSet(OUTPUT),
    ]);
    Ok(array)
}

fn discard_expected(class: u32, code: &mut Vec<W<'static>>) {
    code.extend([
        W::LocalTee(VALUE),
        W::RefTestNonNull(HeapType::Concrete(class)),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(VALUE),
        W::Throw(exceptions::TAG),
        W::End,
    ]);
}

pub(super) const CAUSE: u32 = 30;

pub(super) fn cause<R: Read + Seek>(
    caller: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    const REASONS: Builtin = Builtin::Crypto(Class::CrlReason);
    const COLLECTIONS: Builtin = Builtin::Collections(Collection::Collections);
    let reason_array = linker.classes.load("[Ljava/security/cert/CRLReason;")?;
    let reasons = static_call(
        caller,
        REASONS,
        "values",
        "()[Ljava/security/cert/CRLReason;",
        linker,
    )?;
    let (revoked, init) = collections::constructor(
        caller,
        Builtin::Crypto(Class::CertificateRevoked),
        super::super::revoked::INIT,
        linker,
    )?;
    let singleton = static_call(
        caller,
        COLLECTIONS,
        "singletonMap",
        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;",
        linker,
    )?;
    let empty = static_call(caller, COLLECTIONS, "emptyMap", "()Ljava/util/Map;", linker)?;
    code.extend([
        W::StructNewDefault(revoked),
        W::LocalTee(CAUSE),
        W::LocalGet(DATE_MS),
        crate::wasm::bytecode::date::EMPTY_PENDING,
        W::StructNew(linker.builtin_instance(Builtin::Date)),
        W::Call(reasons),
        cast(reason_array),
        W::LocalGet(REASON),
        W::I32Const(255),
        W::I32And,
    ]);
    code.extend([
        W::I32Const(super::super::revoked::REASONS.len() as i32),
        W::I32LtU,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(REASON),
        W::I32Const(255),
        W::I32And,
        W::Else,
        W::I32Const(0),
        W::End,
        W::ArrayGet(reason_array),
        W::LocalGet(AUTHORITY),
        W::StructNew(instance(Class::X500Principal, linker)),
        W::LocalGet(REASON),
        W::I32Const(0),
        W::I32LtS,
        W::If(BlockType::Result(PAYLOAD)),
        W::Call(empty),
        W::Else,
        W::Call(word("2.5.29.21", linker)),
        W::LocalGet(REASON),
        W::I32Const(255),
        W::I32And,
        W::LocalGet(REASON),
        W::I32Const(8),
        W::I32ShrU,
        W::StructNew(instance(Class::CrlReasonExtension, linker)),
        W::Call(singleton),
        W::End,
        W::Call(init),
        W::LocalGet(CAUSE),
    ]);
    Ok(())
}
