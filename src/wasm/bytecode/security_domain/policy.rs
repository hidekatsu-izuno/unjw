//! Policy identities and the no-permissions system policy in modern Java.

mod service;
use wasm_encoder::BlockType;

use crate::java::classfile::{ABSTRACT, PROTECTED, PUBLIC, STATIC};
use crate::wasm::bytecode::{
    concat::word,
    documents::virtual_call,
    exceptions::{self, PAYLOAD},
    instant::static_call,
    link::NULL_REF,
};

use super::{Builtin, Class, Linker, Read, Result, Seek, ValType, W};

pub(in crate::wasm::bytecode) const EMPTY_FIELD: &str = "UNSUPPORTED_EMPTY_COLLECTION";
pub(in crate::wasm::bytecode) const OBJECT_CONSTANTS: &[&str] = &[EMPTY_FIELD];
const OWNER: Builtin = Builtin::SecurityDomain(Class::Policy);
const COLLECTION: Builtin = Builtin::SecurityDomain(Class::PermissionCollection);
const GET: &str = "()Ljava/security/Policy;";
const SOURCE_COLLECTION: &str = "(Ljava/security/CodeSource;)Ljava/security/PermissionCollection;";
const DOMAIN_IMPLIES: &str = "(Ljava/security/ProtectionDomain;Ljava/security/Permission;)Z";
const DOMAIN_COLLECTION: &str =
    "(Ljava/security/ProtectionDomain;)Ljava/security/PermissionCollection;";
const IMPLIES: &str = "(Ljava/security/Permission;)Z";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Constructor,
    Auth,
    SpiAbstract,
    SpiEmpty,
    SpiRefresh,
    Factory(service::Selector),
    Reference(u32),
    Dispatch(&'static str, &'static str, u32),
    Global,
    Install,
    Empty,
    Domain,
    Implies,
    Noop,
    Missing,
    CollectionAdd,
    CollectionImplies,
    CollectionElements,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, _name, _descriptor => Self;
        (Class::AuthProvider, "login", "(Ljavax/security/auth/Subject;Ljavax/security/auth/callback/CallbackHandler;)V") => Self::Auth,
        (Class::AuthProvider, "logout", "()V") => Self::Auth,
        (Class::AuthProvider, "setCallbackHandler", "(Ljavax/security/auth/callback/CallbackHandler;)V") => Self::Auth,
        (Class::Policy | Class::PolicySpi, "<init>", "()V") => Self::Constructor,
        (Class::PolicySpi, "engineImplies", DOMAIN_IMPLIES) => Self::SpiAbstract,
        (Class::PolicySpi, "engineRefresh", "()V") => Self::SpiRefresh,
        (Class::PolicySpi, "engineGetPermissions", DOMAIN_COLLECTION | SOURCE_COLLECTION) => Self::SpiEmpty,
        (Class::Policy, "getInstance", "(Ljava/lang/String;Ljava/security/Policy$Parameters;)Ljava/security/Policy;") => Self::Factory(service::Selector::Preferred),
        (Class::Policy, "getInstance", "(Ljava/lang/String;Ljava/security/Policy$Parameters;Ljava/lang/String;)Ljava/security/Policy;") => Self::Factory(service::Selector::Named),
        (Class::Policy, "getInstance", "(Ljava/lang/String;Ljava/security/Policy$Parameters;Ljava/security/Provider;)Ljava/security/Policy;") => Self::Factory(service::Selector::Object),
        (Class::PolicyDelegate, "getProvider", "()Ljava/security/Provider;") => Self::Reference(0),
        (Class::PolicyDelegate, "getType", "()Ljava/lang/String;") => Self::Reference(1),
        (Class::PolicyDelegate, "getParameters", "()Ljava/security/Policy$Parameters;") => Self::Reference(2),
        (Class::PolicyDelegate, "refresh", "()V") => Self::Dispatch("engineRefresh", "()V", 0),
        (Class::PolicyDelegate, "getPermissions", DOMAIN_COLLECTION) => Self::Dispatch("engineGetPermissions", DOMAIN_COLLECTION, 1),
        (Class::PolicyDelegate, "getPermissions", SOURCE_COLLECTION) => Self::Dispatch("engineGetPermissions", SOURCE_COLLECTION, 1),
        (Class::PolicyDelegate, "implies", DOMAIN_IMPLIES) => Self::Dispatch("engineImplies", DOMAIN_IMPLIES, 2),
        (Class::Policy, "getPolicy", GET) => Self::Global,
        (Class::Policy, "setPolicy", "(Ljava/security/Policy;)V") => Self::Install,
        (Class::Policy, "getPermissions", "(Ljava/security/CodeSource;)Ljava/security/PermissionCollection;") => Self::Empty,
        (Class::Policy, "getPermissions", DOMAIN_COLLECTION) => Self::Domain,
        (Class::Policy, "implies", "(Ljava/security/ProtectionDomain;Ljava/security/Permission;)Z") => Self::Implies,
        (Class::Policy, "refresh", "()V") => Self::Noop,
        (Class::Policy, "getProvider", "()Ljava/security/Provider;") => Self::Missing,
        (Class::Policy, "getType", "()Ljava/lang/String;") => Self::Missing,
        (Class::Policy, "getParameters", "()Ljava/security/Policy$Parameters;") => Self::Missing,
        (Class::EmptyPolicyPermissions, "add", "(Ljava/security/Permission;)V") => Self::CollectionAdd,
        (Class::EmptyPolicyPermissions, "implies", IMPLIES) => Self::CollectionImplies,
        (Class::EmptyPolicyPermissions, "elements", "()Ljava/util/Enumeration;") => Self::CollectionElements,
    }

    pub(super) fn access(self) -> u16 {
        match self {
            Self::Global | Self::Install | Self::Factory(_) => PUBLIC | STATIC,
            Self::Auth => PUBLIC | ABSTRACT,
            Self::SpiAbstract => PROTECTED | ABSTRACT,
            Self::SpiEmpty | Self::SpiRefresh => PROTECTED,
            _ => PUBLIC,
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let legacy = linker.classes.target_release() < 25;
        match self {
            Self::Constructor | Self::Noop | Self::SpiRefresh => {}
            Self::Auth | Self::SpiAbstract => code.push(W::Unreachable),
            Self::SpiEmpty => empty_collection(linker, code),
            Self::Factory(selector) => return service::factory(class, selector, linker, code),
            Self::Reference(index) => super::field(class, index, 0, code),
            Self::Dispatch(name, descriptor, count) => {
                super::field(class, 3, 0, code);
                code.extend((1..=count).map(W::LocalGet));
                let method = crate::wasm::bytecode::documents::virtual_call_from(
                    class,
                    Class::PolicySpi.builtin(),
                    name,
                    descriptor,
                    linker,
                )?;
                code.push(W::Call(method));
            }
            Self::Global => {
                let slot = linker.system_policy();
                let runtime = linker.builtin_instance(Class::DefaultPolicy.builtin());
                crate::wasm::bytecode::resource::load_or_init_default(runtime, slot, code);
            }
            Self::Install if legacy => {
                linker.publish_shared_object(0, code);
                code.extend([W::LocalGet(0), W::GlobalSet(linker.system_policy())])
            }
            Self::Install => exceptions::throw_new_with_message(
                linker.exception(Builtin::UnsupportedOperationException),
                W::Call(word(
                    "Setting a system-wide Policy object is not supported",
                    linker,
                )),
                code,
            ),
            Self::Missing => code.push(W::RefNull(NULL_REF)),
            Self::Empty | Self::Domain => empty_collection(linker, code),
            Self::Implies if legacy => {
                let get = virtual_call(OWNER, "getPermissions", DOMAIN_COLLECTION, linker)?;
                let implies = virtual_call(COLLECTION, "implies", IMPLIES, linker)?;
                code.extend([
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(get),
                    W::LocalTee(3),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::I32)),
                    W::I32Const(0),
                    W::Else,
                    W::LocalGet(3),
                    W::LocalGet(2),
                    W::Call(implies),
                    W::End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Implies | Self::CollectionImplies => code.push(W::I32Const(0)),
            Self::CollectionAdd => exceptions::throw_new_with_message(
                linker.exception(Builtin::SecurityException),
                W::Call(word(
                    "attempt to add a Permission to a readonly Permissions object",
                    linker,
                )),
                code,
            ),
            Self::CollectionElements => {
                let collections =
                    Builtin::Collections(super::super::collections::Class::Collections);
                code.push(W::Call(static_call(
                    class,
                    collections,
                    "emptyEnumeration",
                    "()Ljava/util/Enumeration;",
                    linker,
                )?));
            }
        }
        Ok(vec![])
    }
}

fn empty_collection<R: Read + Seek>(linker: &mut Linker<R>, code: &mut Vec<W<'static>>) {
    let slot = linker.object_constant(OWNER, EMPTY_FIELD);
    code.extend([
        W::Call(linker.initialize(slot.owner)),
        W::GlobalGet(slot.index),
    ]);
}

pub(in crate::wasm::bytecode) fn empty_value<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    let empty = linker.builtin_instance(Class::EmptyPolicyPermissions.builtin());
    let read_only = i32::from(linker.classes.target_release() >= 25);
    code.extend([W::I32Const(read_only), W::StructNew(empty)]);
}
