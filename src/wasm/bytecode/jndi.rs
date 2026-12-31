//! JNDI context delegation and application-supplied service providers.
mod environment;
mod ldap;
mod providers;
use super::{
    Body,
    concat::word,
    documents::{cast, field, throw, virtual_call as call},
    exceptions::{Builtin, PAYLOAD},
    link::Linker,
};
use crate::java::classfile::{ABSTRACT, INTERFACE, MethodRef, PROTECTED, PUBLIC};
use Builtin::Jndi as B;
use Class::*;
use anyhow::{Context, Result};
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, Instruction as W, ValType};
use crate::wasm::bytecode::NIL;
const E: BlockType = BlockType::Empty;
const CTX: Builtin = Builtin::Naming(super::naming::Class::Context);
const FACTORY: &str = "(Ljava/util/Hashtable;)Ljavax/naming/Context;";
const KEY: &str = "java.naming.factory.initial";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
pub(super) const RESOLVE_FIELDS: &[(u16, &str, &str)] = &[
    (PROTECTED, "resolvedObj", "Ljava/lang/Object;"),
    (PROTECTED, "remainingName", "Ljavax/naming/Name;"),
];
pub(super) const CONTROL_FIELDS: &[(u16, &str, &str)] = &[
    (PROTECTED, "id", "Ljava/lang/String;"),
    (PROTECTED, "criticality", "Z"),
    (PROTECTED, "value", "[B"),
];
pub(super) const FIELDS: &[(u16, &str, &str)] = &[
    (PROTECTED, "myProps", "Ljava/util/Hashtable;"),
    (PROTECTED, "defaultInitCtx", "Ljavax/naming/Context;"),
    (PROTECTED, "gotDefault", "Z"),
];
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    Initial,
    Factory,
    FactoryBuilder,
    ObjectBuilder,
    StateFactory,
    Resolver,
    Manager,
    Control,
    Basic,
    DirFactory,
    DirState,
    DirResult,
    ReferralControl,
    ControlFactory,
    ExtendedRequest,
    ExtendedResponse,
    HasControls,
    InitialLdapContext,
    LdapContext,
    PagedResultsControl,
    PagedResultsResponseControl,
    SortControl,
    SortKey,
    SortResponseControl,
    StartTlsRequest,
    StartTlsResponse,
    UnsolicitedNotification,
    UnsolicitedNotificationEvent,
    UnsolicitedNotificationListener,
    DirectoryManager,
}
impl Class {
    pub(super) const ALL: &[Self] = &[
        Initial,
        Factory,
        FactoryBuilder,
        ObjectBuilder,
        StateFactory,
        Resolver,
        Manager,
        Control,
        Basic,
        DirFactory,
        DirState,
        DirResult,
        ReferralControl,
        ControlFactory,
        ExtendedRequest,
        ExtendedResponse,
        HasControls,
        InitialLdapContext,
        LdapContext,
        PagedResultsControl,
        PagedResultsResponseControl,
        SortControl,
        SortKey,
        SortResponseControl,
        StartTlsRequest,
        StartTlsResponse,
        UnsolicitedNotification,
        UnsolicitedNotificationEvent,
        UnsolicitedNotificationListener,
        DirectoryManager,
    ];
    pub(super) fn name(self) -> &'static str {
        match self {
            Initial => "javax/naming/InitialContext",
            Factory => "javax/naming/spi/InitialContextFactory",
            FactoryBuilder => "javax/naming/spi/InitialContextFactoryBuilder",
            ObjectBuilder => "javax/naming/spi/ObjectFactoryBuilder",
            StateFactory => "javax/naming/spi/StateFactory",
            Resolver => "javax/naming/spi/Resolver",
            Manager => "javax/naming/spi/NamingManager",
            Control => "javax/naming/ldap/Control",
            Basic => "javax/naming/ldap/BasicControl",
            DirFactory => "javax/naming/spi/DirObjectFactory",
            DirState => "javax/naming/spi/DirStateFactory",
            DirResult => "javax/naming/spi/DirStateFactory$Result",
            ReferralControl => "javax/naming/ldap/ManageReferralControl",
            ControlFactory => "javax/naming/ldap/ControlFactory",
            ExtendedRequest => "javax/naming/ldap/ExtendedRequest",
            ExtendedResponse => "javax/naming/ldap/ExtendedResponse",
            HasControls => "javax/naming/ldap/HasControls",
            InitialLdapContext => "javax/naming/ldap/InitialLdapContext",
            LdapContext => "javax/naming/ldap/LdapContext",
            PagedResultsControl => "javax/naming/ldap/PagedResultsControl",
            PagedResultsResponseControl => "javax/naming/ldap/PagedResultsResponseControl",
            SortControl => "javax/naming/ldap/SortControl",
            SortKey => "javax/naming/ldap/SortKey",
            SortResponseControl => "javax/naming/ldap/SortResponseControl",
            StartTlsRequest => "javax/naming/ldap/StartTlsRequest",
            StartTlsResponse => "javax/naming/ldap/StartTlsResponse",
            UnsolicitedNotification => "javax/naming/ldap/UnsolicitedNotification",
            UnsolicitedNotificationEvent => "javax/naming/ldap/UnsolicitedNotificationEvent",
            UnsolicitedNotificationListener => "javax/naming/ldap/UnsolicitedNotificationListener",
            DirectoryManager => "javax/naming/spi/DirectoryManager",

        }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn access(self) -> u16 {
        match self {
            Initial | Manager | DirectoryManager | Basic | DirResult | SortKey | StartTlsRequest
            | InitialLdapContext | UnsolicitedNotificationEvent => PUBLIC,
            ControlFactory | StartTlsResponse => PUBLIC | ABSTRACT,
            PagedResultsControl | PagedResultsResponseControl | SortControl | SortResponseControl => PUBLIC | crate::java::classfile::FINAL,
            ReferralControl => PUBLIC | crate::java::classfile::FINAL,
            _ => PUBLIC | INTERFACE | ABSTRACT,
        }
    }
    pub(super) fn parent(self) -> Builtin {
        match self {
            ReferralControl | PagedResultsControl | PagedResultsResponseControl | SortControl | SortResponseControl => B(Basic),
            UnsolicitedNotificationEvent => Builtin::Beans(super::beans::Class::EventObject),
            DirectoryManager => B(Manager),
            InitialLdapContext => Builtin::JndiDir(super::jndidir::Class::InitialDirContext),
            _ => Builtin::Object,
        }
    }
    pub(super) fn interfaces(self) -> Vec<Builtin> {
        match self {
            Initial => vec![CTX],
            Control | ExtendedRequest | ExtendedResponse => vec![Builtin::Serializable],
            LdapContext => vec![Builtin::JndiDir(super::jndidir::Class::DirContext)],
            InitialLdapContext => vec![B(LdapContext)],
            StartTlsRequest => vec![B(ExtendedRequest)],
            StartTlsResponse => vec![B(ExtendedResponse)],
            UnsolicitedNotification => vec![B(ExtendedResponse), B(HasControls)],
            UnsolicitedNotificationListener => vec![Builtin::JndiEvent(super::jndievent::Class::NamingListener)],
            Basic => vec![B(Control)],
            DirFactory => vec![Builtin::Naming(super::naming::Class::ObjectFactory)],
            DirState => vec![B(StateFactory)],
            _ => vec![],
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            Initial => &[PAYLOAD, PAYLOAD, ValType::I32],
            Basic | SortKey => &[PAYLOAD, ValType::I32, PAYLOAD],
            PagedResultsResponseControl | SortResponseControl => &[ValType::I32, PAYLOAD],
            UnsolicitedNotificationEvent => &[PAYLOAD],
            DirResult => &[PAYLOAD, PAYLOAD],
            _ => &[],
        }
    }
    fn api(self) -> &'static [Entry] {
        match self {
            Initial => &[
                ("<init>", "(Z)V", 4, &["javax/naming/NamingException"]),
                ("<init>", "()V", 1, &["javax/naming/NamingException"]),
                (
                    "<init>",
                    "(Ljava/util/Hashtable;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "init",
                    "(Ljava/util/Hashtable;)V",
                    4,
                    &["javax/naming/NamingException"],
                ),
                (
                    "doLookup",
                    "(Ljavax/naming/Name;)Ljava/lang/Object;",
                    9,
                    &["javax/naming/NamingException"],
                ),
                (
                    "doLookup",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    9,
                    &["javax/naming/NamingException"],
                ),
                (
                    "getDefaultInitCtx",
                    "()Ljavax/naming/Context;",
                    4,
                    &["javax/naming/NamingException"],
                ),
                (
                    "getURLOrDefaultInitCtx",
                    "(Ljava/lang/String;)Ljavax/naming/Context;",
                    4,
                    &["javax/naming/NamingException"],
                ),
                (
                    "getURLOrDefaultInitCtx",
                    "(Ljavax/naming/Name;)Ljavax/naming/Context;",
                    4,
                    &["javax/naming/NamingException"],
                ),
                (
                    "lookup",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "lookup",
                    "(Ljavax/naming/Name;)Ljava/lang/Object;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "bind",
                    "(Ljava/lang/String;Ljava/lang/Object;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "bind",
                    "(Ljavax/naming/Name;Ljava/lang/Object;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "rebind",
                    "(Ljava/lang/String;Ljava/lang/Object;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "rebind",
                    "(Ljavax/naming/Name;Ljava/lang/Object;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "unbind",
                    "(Ljava/lang/String;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "unbind",
                    "(Ljavax/naming/Name;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "rename",
                    "(Ljava/lang/String;Ljava/lang/String;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "rename",
                    "(Ljavax/naming/Name;Ljavax/naming/Name;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "list",
                    "(Ljava/lang/String;)Ljavax/naming/NamingEnumeration;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "list",
                    "(Ljavax/naming/Name;)Ljavax/naming/NamingEnumeration;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "listBindings",
                    "(Ljava/lang/String;)Ljavax/naming/NamingEnumeration;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "listBindings",
                    "(Ljavax/naming/Name;)Ljavax/naming/NamingEnumeration;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "destroySubcontext",
                    "(Ljava/lang/String;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "destroySubcontext",
                    "(Ljavax/naming/Name;)V",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "createSubcontext",
                    "(Ljava/lang/String;)Ljavax/naming/Context;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "createSubcontext",
                    "(Ljavax/naming/Name;)Ljavax/naming/Context;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "lookupLink",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "lookupLink",
                    "(Ljavax/naming/Name;)Ljava/lang/Object;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "getNameParser",
                    "(Ljava/lang/String;)Ljavax/naming/NameParser;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "getNameParser",
                    "(Ljavax/naming/Name;)Ljavax/naming/NameParser;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "composeName",
                    "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "composeName",
                    "(Ljavax/naming/Name;Ljavax/naming/Name;)Ljavax/naming/Name;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "addToEnvironment",
                    "(Ljava/lang/String;Ljava/lang/Object;)Ljava/lang/Object;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "removeFromEnvironment",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                (
                    "getEnvironment",
                    "()Ljava/util/Hashtable;",
                    1,
                    &["javax/naming/NamingException"],
                ),
                ("close", "()V", 1, &["javax/naming/NamingException"]),
                (
                    "getNameInNamespace",
                    "()Ljava/lang/String;",
                    1,
                    &["javax/naming/NamingException"],
                ),
            ],
            Factory => &[(
                "getInitialContext",
                "(Ljava/util/Hashtable;)Ljavax/naming/Context;",
                1025,
                &["javax/naming/NamingException"],
            )],
            FactoryBuilder => &[(
                "createInitialContextFactory",
                "(Ljava/util/Hashtable;)Ljavax/naming/spi/InitialContextFactory;",
                1025,
                &["javax/naming/NamingException"],
            )],
            ObjectBuilder => &[(
                "createObjectFactory",
                "(Ljava/lang/Object;Ljava/util/Hashtable;)Ljavax/naming/spi/ObjectFactory;",
                1025,
                &["javax/naming/NamingException"],
            )],
            StateFactory => &[(
                "getStateToBind",
                "(Ljava/lang/Object;Ljavax/naming/Name;Ljavax/naming/Context;Ljava/util/Hashtable;)Ljava/lang/Object;",
                1025,
                &["javax/naming/NamingException"],
            )],
            Resolver => &[
                (
                    "resolveToClass",
                    "(Ljavax/naming/Name;Ljava/lang/Class;)Ljavax/naming/spi/ResolveResult;",
                    1025,
                    &["javax/naming/NamingException"],
                ),
                (
                    "resolveToClass",
                    "(Ljava/lang/String;Ljava/lang/Class;)Ljavax/naming/spi/ResolveResult;",
                    1025,
                    &["javax/naming/NamingException"],
                ),
            ],
            Manager => &[
                ("setObjectFactoryBuilder","(Ljavax/naming/spi/ObjectFactoryBuilder;)V",9,&["javax/naming/NamingException"]),
                ("setInitialContextFactoryBuilder","(Ljavax/naming/spi/InitialContextFactoryBuilder;)V",41,&["javax/naming/NamingException"]),
                ("hasInitialContextFactoryBuilder","()Z",9,&[]),
                ("getContinuationContext","(Ljavax/naming/CannotProceedException;)Ljavax/naming/Context;",9,&["javax/naming/NamingException"]),
                ("getURLContext","(Ljava/lang/String;Ljava/util/Hashtable;)Ljavax/naming/Context;",9,&["javax/naming/NamingException"]),
                (
                    "getObjectInstance",
                    "(Ljava/lang/Object;Ljavax/naming/Name;Ljavax/naming/Context;Ljava/util/Hashtable;)Ljava/lang/Object;",
                    9,
                    &["java/lang/Exception"],
                ),
                (
                    "getInitialContext",
                    "(Ljava/util/Hashtable;)Ljavax/naming/Context;",
                    9,
                    &["javax/naming/NamingException"],
                ),
                (
                    "getStateToBind",
                    "(Ljava/lang/Object;Ljavax/naming/Name;Ljavax/naming/Context;Ljava/util/Hashtable;)Ljava/lang/Object;",
                    9,
                    &["javax/naming/NamingException"],
                ),
            ],
            Control => &[
                ("getID", "()Ljava/lang/String;", 1025, &[]),
                ("isCritical", "()Z", 1025, &[]),
                ("getEncodedValue", "()[B", 1025, &[]),
            ],
            Basic => &[
                ("<init>", "(Ljava/lang/String;)V", 1, &[]),
                ("<init>", "(Ljava/lang/String;Z[B)V", 1, &[]),
                ("getID", "()Ljava/lang/String;", 1, &[]),
                ("isCritical", "()Z", 1, &[]),
                ("getEncodedValue", "()[B", 1, &[]),
            ],
            DirFactory => &[(
                "getObjectInstance",
                "(Ljava/lang/Object;Ljavax/naming/Name;Ljavax/naming/Context;Ljava/util/Hashtable;Ljavax/naming/directory/Attributes;)Ljava/lang/Object;",
                1025,
                &["java/lang/Exception"],
            )],
            DirState => &[(
                "getStateToBind",
                "(Ljava/lang/Object;Ljavax/naming/Name;Ljavax/naming/Context;Ljava/util/Hashtable;Ljavax/naming/directory/Attributes;)Ljavax/naming/spi/DirStateFactory$Result;",
                1025,
                &["javax/naming/NamingException"],
            )],
            DirResult => &[
                (
                    "<init>",
                    "(Ljava/lang/Object;Ljavax/naming/directory/Attributes;)V",
                    1,
                    &[],
                ),
                ("getObject", "()Ljava/lang/Object;", 1, &[]),
                (
                    "getAttributes",
                    "()Ljavax/naming/directory/Attributes;",
                    1,
                    &[],
                ),
            ],
            ReferralControl => &[("<init>", "()V", 1, &[]), ("<init>", "(Z)V", 1, &[])],
            _ => ldap::api(self),
        }
    }
}
type Entry = (&'static str, &'static str, u16, &'static [&'static str]);
pub(super) fn checked(owner: &str, name: &str, desc: &str) -> Option<&'static [&'static str]> {
    if !owner.starts_with("javax/naming/") {
        return None;
    }
    Some(
        Method::find(*Class::ALL.iter().find(|k| k.name() == owner)?, name, desc)?
            .1
            .3,
    )
}
#[derive(Clone, Copy)]
pub(super) struct Method(Class, Entry);
impl Method {
    pub(super) fn signatures(k: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        k.api().iter().map(|e| (e.0, e.1))
    }
    pub(super) fn find(k: Class, n: &str, d: &str) -> Option<Self> {
        Some(Self(k, *k.api().iter().find(|e| (e.0, e.1) == (n, d))?))
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn access(self) -> u16 {
        self.1.2
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let Self(owner, (name, d, flags, _)) = self;
        let mut locals = vec![];
        let c = &mut code;
        let put = |index| W::StructSet {
            struct_type_index: class,
            field_index: index,
        };
        let assign = |index, v| [W::LocalGet(0), cast(class), v, put(index)];
        match (owner, name) {
            _ if flags & ABSTRACT != 0 => c.push(W::Unreachable),
            (Basic, "<init>") => {
                c.extend(assign(0, W::LocalGet(1)));
                if d.ends_with("Z[B)V") {
                    c.extend(assign(1, W::LocalGet(2)));
                    c.extend(assign(2, W::LocalGet(3)));
                }
            }
            (ReferralControl, "<init>") => {
                c.extend(assign(0, W::Call(word("2.16.840.1.113730.3.4.2", l))));
                c.extend(assign(
                    1,
                    if d == "()V" {
                        W::I32Const(1)
                    } else {
                        W::LocalGet(1)
                    },
                ));
            }
            (DirResult, "<init>") => {
                c.extend(assign(0, W::LocalGet(1)));
                c.extend(assign(1, W::LocalGet(2)));
            }
            (Basic | DirResult, _) => field(
                class,
                match name {
                    "getObject" | "getID" => 0,
                    "getEncodedValue" => 2,
                    _ => 1,
                },
                0,
                c,
            ),
            (Initial, "<init>") => {
                if d == "(Z)V" {
                    c.extend([W::LocalGet(1), W::If(E), W::Return, W::End]);
                }
                c.extend([
                    W::LocalGet(0),
                    if d.starts_with("(L") {
                        W::LocalGet(1)
                    } else {
                        NIL
                    },
                    W::Call(context_call("init", "(Ljava/util/Hashtable;)V", l)?),
                ]);
            }
            (Initial, "init") => {
                let table = Builtin::by_name("java/util/Hashtable").unwrap();
                locals.push(PAYLOAD);
                providers::copy_environment(1, l, c)?;
                c.extend(assign(0, W::LocalGet(1)));
                c.extend([
                    W::LocalGet(1),
                    W::Call(word(KEY, l)),
                    W::Call(call(table, "get", GET, l)?),
                    W::RefIsNull,
                    W::If(E),
                    W::Call(word(KEY, l)),
                    W::Call(super::instant::static_call(
                        class,
                        Builtin::System,
                        "getProperty",
                        "(Ljava/lang/String;)Ljava/lang/String;",
                        l,
                    )?),
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::If(E),
                    W::Return,
                    W::End,
                    W::LocalGet(1),
                    W::Call(word(KEY, l)),
                    W::LocalGet(2),
                    W::Call(call(
                        table,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                        l,
                    )?),
                    W::Drop,
                    W::End,
                    W::LocalGet(0),
                    W::Call(default_context(l)?),
                    W::Drop,
                ]);
            }
            (Initial, "getDefaultInitCtx") => {
                field(class, 2, 0, c);
                c.extend([W::I32Eqz, W::If(E), W::LocalGet(0), cast(class)]);
                field(class, 0, 0, c);
                c.extend([
                    W::Call(super::instant::static_call(
                        class,
                        B(Manager),
                        "getInitialContext",
                        FACTORY,
                        l,
                    )?),
                    put(1),
                ]);
                c.extend(assign(2, W::I32Const(1)));
                c.push(W::End);
                field(class, 1, 0, c);
                c.extend([W::RefIsNull, W::If(E)]);
                missing(l, c);
                c.push(W::End);
                field(class, 1, 0, c);
            }
            (Initial, "getURLOrDefaultInitCtx") => {
                locals = providers::url_or_default(class, d, l, c)?;
            }
            (Initial, "composeName") => {
                c.push(W::LocalGet(1));
                if d.starts_with("(Ljavax/") {
                    c.push(W::Call(call(
                        Builtin::Naming(super::naming::Class::Name),
                        "clone",
                        "()Ljava/lang/Object;",
                        l,
                    )?));
                }
            }
            (Initial, "close") => {
                field(class, 1, 0, c);
                c.extend([W::RefIsNull, W::I32Eqz, W::If(E)]);
                field(class, 1, 0, c);
                c.extend([W::Call(call(CTX, name, d, l)?), W::End]);
                c.extend(assign(0, NIL));
                c.extend(assign(1, NIL));
                c.extend(assign(2, W::I32Const(0)));
            }
            (Initial, "doLookup") => {
                l.builtin_instance(B(Initial));
                locals.push(PAYLOAD);
                c.extend([
                    W::StructNewDefault(class),
                    W::LocalTee(1),
                    W::Call(constructor(class, owner.name(), l)?),
                    W::LocalGet(1),
                    W::LocalGet(0),
                    W::Call(call(CTX, "lookup", d, l)?),
                ]);
            }
            (Initial, _) => {
                locals = environment::dispatch(name, d, l, c)?;
                if name == "lookup" && d.starts_with("(Ljava/lang/String;") {
                    field(class, 2, 0, c);
                    c.extend([W::I32Eqz, W::If(E)]);
                    super::transaction::lookup(l, c)?;
                    c.push(W::End);
                }
                c.push(W::LocalGet(0));
                if matches!(
                    name,
                    "getEnvironment"
                        | "getNameInNamespace"
                        | "addToEnvironment"
                        | "removeFromEnvironment"
                ) {
                    c.push(W::Call(default_context(l)?));
                } else {
                    let desc = if d.starts_with("(Ljavax/") {
                        "(Ljavax/naming/Name;)Ljavax/naming/Context;"
                    } else {
                        "(Ljava/lang/String;)Ljavax/naming/Context;"
                    };
                    c.extend([
                        W::LocalGet(1),
                        W::Call(context_call("getURLOrDefaultInitCtx", desc, l)?),
                    ]);
                }
                let args = d.split(')').next().unwrap().matches(';').count();
                for i in 1..=args {
                    c.push(W::LocalGet(i as u32));
                }
                c.push(W::Call(call(CTX, name, d, l)?));
            }
            (Manager, "getInitialContext") => {
                providers::builder(class, true, l, c)?;
                locals.extend([PAYLOAD, PAYLOAD]);
                if l.classes.target_release() >= 11 {
                    locals.extend([PAYLOAD, PAYLOAD]); // context loader and its factory cache
                }
                c.extend([W::LocalGet(0), W::RefIsNull, W::If(E)]);
                missing(l, c);
                c.push(W::End);
                c.extend([
                    W::LocalGet(0),
                    W::Call(word(KEY, l)),
                    W::Call(call(
                        Builtin::by_name("java/util/Hashtable").unwrap(),
                        "get",
                        GET,
                        l,
                    )?),
                    W::LocalSet(1),
                ]);
                c.extend([W::LocalGet(1), W::RefIsNull, W::I32Eqz, W::If(E)]);
                providers::check_property(1, l, c);
                c.push(W::End);
                dispatch(class, B(Factory), name, FACTORY, 1, 2, &[0], FactoryResult::Return, l, c)?;
                missing(l, c);
            }
            (Manager, "getObjectInstance" | "getStateToBind") => {
                let object = name == "getObjectInstance";
                if object { providers::builder(class, false, l, c)?; }
                let service = if object {
                    Builtin::Naming(super::naming::Class::ObjectFactory)
                } else {
                    B(StateFactory)
                };
                let op = name;
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
                if object {
                    let reference = Builtin::Naming(super::naming::Class::Reference);
                    let referenceable = Builtin::Naming(super::naming::Class::Referenceable);
                    let ty = l.classes.load_builtin(reference);
                    let convertible = l.classes.load_builtin(referenceable);
                    c.push(W::LocalGet(0));
                    l.type_test(ty, c);
                    c.extend([
                        W::If(E),
                        W::LocalGet(0),
                        W::LocalSet(6),
                        W::Else,
                        W::LocalGet(0),
                    ]);
                    l.type_test(convertible, c);
                    c.extend([
                        W::If(E),
                        W::LocalGet(0),
                        W::Call(call(
                            referenceable,
                            "getReference",
                            "()Ljavax/naming/Reference;",
                            l,
                        )?),
                        W::LocalSet(6),
                        W::End,
                        W::End,
                        W::LocalGet(6),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(E),
                        W::LocalGet(6),
                        W::Call(call(
                            reference,
                            "getFactoryClassName",
                            "()Ljava/lang/String;",
                            l,
                        )?),
                        W::LocalTee(4),
                        W::RefIsNull,
                        W::I32Eqz,
                        W::If(E),
                    ]);
                    dispatch(class, service, op, d, 4, 5, &[6, 1, 2, 3], FactoryResult::Return, l, c)?;
                    c.extend([W::LocalGet(0), W::Return, W::End]);
                    locals.extend(providers::URL_LOCALS);
                    providers::reference_urls(class, 6, l, c)?;
                    c.push(W::End);
                }
                // Try application factories in the environment's declared order.
                let array = l.classes.load("[Ljava/lang/String;")?;
                let key = if object {
                    "java.naming.factory.object"
                } else {
                    "java.naming.factory.state"
                };
                c.extend([
                    W::LocalGet(3),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(E),
                    W::LocalGet(3),
                    W::Call(word(key, l)),
                    W::Call(call(
                        Builtin::by_name("java/util/Hashtable").unwrap(),
                        "get",
                        GET,
                        l,
                    )?),
                    W::LocalTee(4),
                    W::RefIsNull,
                    W::I32Eqz,
                    W::If(E),
                ]);
                providers::check_property(4, l, c);
                c.extend([
                    W::LocalGet(4),
                    W::Call(word(":", l)),
                    W::Call(call(
                        Builtin::String,
                        "split",
                        "(Ljava/lang/String;)[Ljava/lang/String;",
                        l,
                    )?),
                    W::LocalSet(7),
                    W::Block(E),
                    W::Loop(E),
                    W::LocalGet(8),
                    W::LocalGet(7),
                    cast(array),
                    W::ArrayLen,
                    W::I32GeU,
                    W::BrIf(1),
                    W::LocalGet(7),
                    cast(array),
                    W::LocalGet(8),
                    W::ArrayGet(array),
                    W::LocalSet(4),
                ]);
                dispatch(class, service, op, d, 4, 5, &[0, 1, 2, 3], FactoryResult::FirstNonNull, l, c)?;
                c.extend([
                    W::LocalGet(8),
                    W::I32Const(1),
                    W::I32Add,
                    W::LocalSet(8),
                    W::Br(0),
                    W::End,
                    W::End,
                    W::End,
                    W::End,
                    W::LocalGet(0),
                ]);
            }
            (Manager | DirectoryManager | ControlFactory, _) => locals = providers::emit(owner, name, d, class, l, c)?,
            _ => locals = ldap::emit(owner, name, d, class, l, c)?,
        }
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}
fn constructor<R: Read + Seek>(id: u32, name: &str, l: &mut Linker<R>) -> Result<u32> {
    l.construct(
        id,
        &MethodRef {
            class: name.into(),
            name: "<init>".into(),
            descriptor: "()V".into(),
        },
        id,
        id,
    )?
    .context("JNDI constructor")
}
fn missing<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    throw(
        Builtin::Naming(super::naming::Class::NoInitialContextException),
        l,
        c,
    );
}
// The protected extension points are invoked by InitialContext itself.
pub(super) fn context_call<R: Read + Seek>(
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
) -> Result<u32> {
    let caller = l.classes.load_builtin(B(Initial));
    let method = MethodRef {
        class: Initial.name().into(),
        name: name.into(),
        descriptor: desc.into(),
    };
    Ok(l.virtual_call(caller, &method, false)?.0)
}

fn default_context<R: Read + Seek>(l: &mut Linker<R>) -> Result<u32> {
    context_call("getDefaultInitCtx", "()Ljavax/naming/Context;", l)
}

enum FactoryResult {
    Return,
    FirstNonNull,
    UrlContext,
    UrlObject,
}

#[allow(clippy::too_many_arguments)]
fn dispatch<R: Read + Seek>(
    class: u32,
    service: Builtin,
    operation: &str,
    descriptor: &str,
    key: u32,
    instance: u32,
    args: &[u32],
    result: FactoryResult,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    // Only providers packaged in this deployment can be constructed.
    let graph = l.classes.bean_subtypes(|_| {});
    let mut queue = vec![service.name().to_owned()];
    let ordinary = match service {
        B(DirFactory) => Some(Builtin::Naming(super::naming::Class::ObjectFactory)),
        B(DirState) => Some(B(StateFactory)),
        _ => None,
    };
    if let Some(base) = ordinary {
        queue.push(base.name().to_owned());
    } else {
        // The deployment graph omits inheritance edges between built-in
        // interfaces. Directory providers also implement the ordinary SPI.
        match service {
            Builtin::Naming(super::naming::Class::ObjectFactory) => queue.push(DirFactory.name().to_owned()),
            B(StateFactory) => queue.push(DirState.name().to_owned()),
            _ => {}
        }
    }
    let mut seen = std::collections::HashSet::new();
    while let Some(provider) = queue.pop() {
        if !seen.insert(provider.clone()) {
            continue;
        }
        if let Some(children) = graph.get(&provider) {
            queue.extend(children.iter().cloned());
        }
        if provider == service.name() {
            continue;
        }
        let ty = l.classes.load(&provider)?;
        if l.classes.access(ty) & (PUBLIC | ABSTRACT | INTERFACE) != PUBLIC
            || !l.classes.file(ty).is_some_and(|file| {
                file.methods
                    .iter()
                    .any(|m| m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0)
            })
        {
            continue;
        }
        l.allocate(class, &provider)?;
        c.extend([
            W::Call(word(&provider.replace('/', "."), l)),
            W::LocalGet(key),
            W::Call(call(Builtin::String, "equals", "(Ljava/lang/Object;)Z", l)?),
            W::If(E),
        ]);
        // Java 8 constructs the factory on each lookup. In subsequent
        // releases only the factory is cached, never the returned context.
        let cache = service == B(Factory) && l.classes.target_release() >= 11;
        if cache {
            providers::lookup_factory(class, ty, instance, l, c)?;
        }
        c.extend([
            W::Call(l.initialize(ty)),
            l.new_object(ty),
            W::LocalTee(instance),
            W::Call(constructor(ty, &provider, l)?),
        ]);
        if cache {
            providers::publish_factory(ty, instance, l, c)?;
        }
        c.push(W::LocalGet(instance));
        // DirectoryManager interleaves ordinary and directory-aware providers
        // in property order. A declined directory result must not trigger the
        // same provider a second time through its four-argument method.
        let base = ordinary.filter(|_| {
            let requested = l.classes.load_builtin(service);
            !l.assignable(super::Value::Ref(ty), super::Value::Ref(requested))
        });
        let (selected, desc, params) = if let Some(base) = base {
            (base, providers::OBJECT_METHOD, &args[..4])
        } else {
            (service, descriptor, args)
        };
        for arg in params {
            c.push(W::LocalGet(*arg));
        }
        c.push(W::Call(call(selected, operation, desc, l)?));
        if matches!(result, FactoryResult::UrlContext) {
            // URL context factories receive null object/name/context. Only a
            // Context result can be returned by NamingManager.getURLContext.
            c.push(W::LocalTee(instance));
            let context = l.classes.load_builtin(CTX);
            l.type_test(context, c);
            c.extend([W::If(E), W::LocalGet(instance), W::Return, W::End, NIL, W::Return]);
        } else if matches!(result, FactoryResult::Return) {
            c.push(W::Return);
        } else {
            c.extend([
                W::LocalTee(instance),
                W::RefIsNull,
                W::I32Eqz,
                W::If(E),
                W::LocalGet(instance),
            ]);
            if base.is_some() && service == B(DirState) {
                c.extend([W::LocalGet(4), W::StructNew(l.builtin_instance(B(DirResult)))]);
            }
            c.extend([W::Return, W::End]);
            if matches!(result, FactoryResult::UrlObject) {
                // A matching factory declined this URL. Try the next address.
                c.push(W::Br(2));
            }
        }
        c.push(W::End);
    }
    Ok(())
}
