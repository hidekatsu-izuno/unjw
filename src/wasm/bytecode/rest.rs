//! Jakarta REST contracts used by application classes and virtual class files.
mod cache_control;
mod client;
mod cookie;
mod core;
mod configuration;
mod contracts;
pub(in crate::wasm) fn client_only_provider(file: &crate::java::classfile::ClassFile) -> anyhow::Result<bool> {
    Ok(contracts::read_provider_info(file)?.client_only)
}

pub(super) use contracts::Index as ContractIndex;
mod delegate;
mod exceptions;
mod ext;
mod generic;
mod links;
mod multivalued;
pub(super) mod outbound;
mod part;
mod response;
mod shutdown;
mod server;
pub(in crate::wasm::bytecode) use server::{converters::servlet_converter, events::servlet_context, readers::servlet_reader};
pub(super) use server::{direct::Dispatch, injection::Plan as InjectionPlan};
mod uri;

pub(super) fn initialize_media_type<R: Read + Seek>(
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    client::initialize(name, id, l, code)
}

use super::{
    Body,
    exceptions::{Builtin, PAYLOAD},
    link::Linker,
};
use crate::java::classfile::ABSTRACT;
use anyhow::Result;
use std::{
    io::{Read, Seek},
    sync::LazyLock,
};
use wasm_encoder::{BlockType, Instruction as W, ValType};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Class(usize);
#[derive(Clone, Copy)]
pub(super) struct Method(Class, usize);

struct Interface {
    access: u16,
    owner: &'static str,
    parents: Vec<&'static str>,
    signature: Option<&'static str>,
    methods: Vec<Entry>,
}
struct Entry {
    name: &'static str,
    descriptor: &'static str,
    access: u16,
    exceptions: Vec<&'static str>,
    signature: Option<&'static str>,
}

fn names(list: &'static str) -> Vec<&'static str> {
    list.split(',')
        .filter(|s| !s.is_empty() && *s != "-")
        .collect()
}

static API: LazyLock<Vec<Interface>> = LazyLock::new(|| {
    static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let text = TEXT.get_or_init(|| super::declarations::read_compiler_table("rest-interfaces.tsv"));
    let mut api: Vec<Interface> = Vec::new();
    for line in text.lines() {
        if line.starts_with('#') {
            continue;
        }
        let mut columns = line.split('\t');
        let owner = columns.next().unwrap();
        if !owner.is_empty() {
            api.push(Interface {
                owner,
                parents: names(columns.next().unwrap()),
                signature: columns.next().filter(|s| !s.is_empty() && *s != "-"),
                access: u16::from_str_radix(columns.next().unwrap(), 16).unwrap(),
                methods: vec![],
            });
            continue;
        }
        let interface = api.last_mut().unwrap();
        let name = columns.next().unwrap();
        let descriptor = columns.next().unwrap();
        let access = u16::from_str_radix(columns.next().unwrap(), 16).unwrap();
        interface.methods.push(Entry {
            name,
            descriptor,
            access,
            exceptions: names(columns.next().unwrap()),
            signature: columns.next().filter(|s| !s.is_empty() && *s != "-"),
        });
    }
    delegate::register(&mut api);
    client::provider::register(&mut api);
    response::register(&mut api);
    uri::register(&mut api);
    links::register(&mut api);
    shutdown::register(&mut api);
    server::register(&mut api);
    server::events::register(&mut api);
    api
});

fn builtin(owner: &str) -> Builtin {
    Builtin::by_name(owner).unwrap_or_else(|| panic!("missing REST dependency {owner}"))
}
pub(super) fn lookup(owner: &str) -> Option<Class> {
    if !owner.starts_with("jakarta/ws/rs/") {
        return None;
    }
    Class::all().find(|k| k.name() == owner)
}
impl Class {
    pub(super) fn all() -> impl Iterator<Item = Self> {
        (0..API.len()).map(Self)
    }
    pub(super) fn access(self) -> u16 {
        API[self.0].access
    }
    pub(super) fn name(self) -> &'static str {
        API[self.0].owner
    }
    pub(super) fn parent(self) -> Builtin {
        let owner = self.name();
        exceptions::parent(owner)
            .or_else(|| delegate::parent(owner))
            .or_else(|| response::parent(owner))
            .or_else(|| cookie::parent(owner))
            .or_else(|| links::parent(owner))
            .or_else(|| uri::parent(owner))
            .unwrap_or_else(|| match owner {
                client::provider::sse::FACTORY => builtin("jakarta/ws/rs/sse/SseEventSource$Builder"),
                client::provider::FACTORY => builtin("jakarta/ws/rs/client/ClientBuilder"),
                multivalued::HASH => builtin(multivalued::BASE),
                _ => Builtin::Object,
            })
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        let owner = self.name();
        exceptions::fields(owner)
            .or_else(|| server::events::fields(owner))
            .or_else(|| client::provider::layout(owner))
            .or_else(|| response::fields(owner))
            .or_else(|| cookie::fields(owner))
            .or_else(|| links::fields(owner))
            .or_else(|| uri::fields(owner))
            .or_else(|| generic::fields(owner))
            .unwrap_or_else(|| match owner {
                multivalued::BASE | multivalued::FORM => &[PAYLOAD],
                server::LIVE => &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::Ref(wasm_encoder::RefType::EXTERNREF), ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
                _ if server::shared::api(owner).is_some() => &[PAYLOAD],
                server::contexts::HEADERS => &[PAYLOAD],
                server::contexts::RESOURCE => &[PAYLOAD;2],
                server::uri_info::SEGMENT => &[PAYLOAD;2],
                server::request::CONTEXT => &[PAYLOAD],
                server::uri_info::CONTEXT => server::uri_info::FIELDS,
                server::outgoing::CONTEXT => server::outgoing::FIELDS,
                server::filters::CONTEXT => server::filters::FIELDS,
                server::filters::SECURITY => &[ValType::I32],
                server::BOUND | shutdown::HOOK => &[PAYLOAD; 2],
                configuration::VALUE | configuration::BUILDER => &[PAYLOAD],
                part::VALUE | part::BUILDER => &[PAYLOAD; 5],
                cache_control::OWNER => cache_control::FIELDS,
                _ => client::layout(owner),
            })
    }
    pub(super) fn constants(self) -> Option<&'static [&'static str]> {
        response::constants(self.name()).or_else(|| cookie::constants(self.name()))
    }
    pub(super) fn static_fields(self) -> Option<&'static [&'static str]> {
        client::static_fields(self.name())
    }
    pub(super) fn interfaces(self) -> Vec<Builtin> {
        API[self.0].parents.iter().map(|n| builtin(n)).collect()
    }
    pub(super) fn signature(self) -> Option<&'static str> {
        API[self.0].signature
    }
    pub(super) fn find(self, name: &str, desc: &str) -> Option<Method> {
        API[self.0]
            .methods
            .iter()
            .position(|m| m.name == name && m.descriptor == desc)
            .map(|i| Method(self, i))
    }
    pub(super) fn signatures(self) -> impl Iterator<Item = (&'static str, &'static str)> {
        API[self.0].methods.iter().map(|m| (m.name, m.descriptor))
    }
}
impl Method {
    fn entry(self) -> &'static Entry {
        &API[self.0.0].methods[self.1]
    }
    pub(super) fn access(self) -> u16 {
        self.entry().access
    }
    pub(super) fn signature(self) -> Option<&'static str> {
        self.entry().signature
    }
    pub(super) fn exceptions(self) -> &'static [&'static str] {
        &self.entry().exceptions
    }
    pub(super) fn emit<R: Read + Seek>(
        self,
        id: u32,
        l: &mut Linker<R>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let owner = self.0.name();
        let m = self.entry();
        let locals = if m.access & ABSTRACT != 0 {
            code.push(W::Unreachable);
            vec![]
        } else if owner == server::outgoing::CONTEXT {
            server::outgoing::emit(m.name, m.descriptor, id, l, &mut code)?
        } else if owner == server::uri_info::SEGMENT {
            server::uri_info::segment(m.name,id,&mut code)
        } else if let Some(api) = server::shared::api(owner) {
            server::shared::emit(api,m.name,m.descriptor,id,l,&mut code)?
        } else if matches!(owner,server::contexts::HEADERS|server::contexts::RESOURCE) {
            server::contexts::emit(owner,m.name,m.descriptor,id,l,&mut code)?
        } else if owner == server::request::CONTEXT {
            server::request::emit(m.name,m.descriptor,id,l,&mut code)?
        } else if owner == server::uri_info::CONTEXT {
            server::uri_info::emit(m.name,m.descriptor,id,l,&mut code)?
        } else if owner == server::filters::SECURITY {
            server::filters::security(m.name, id, &mut code)?
        } else if owner == server::filters::CONTEXT {
            server::filters::emit(m.name, m.descriptor, id, l, &mut code)?
        } else if server::events::fields(owner).is_some() {
            server::events::emit(owner,m.name,m.descriptor,id,l,&mut code)?
        } else if client::provider::layout(owner).is_some() {
            client::provider::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if matches!(owner, part::VALUE | part::BUILDER) {
            part::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if owner == client::variants::IMPL {
            client::variants::emit(m.name, id, l, &mut code)?
        } else if matches!(owner, configuration::VALUE | configuration::BUILDER) {
            configuration::emit(owner, m.name, id, l, &mut code)?
        } else if delegate::handles(owner) {
            delegate::default_method(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if matches!(owner, server::LIVE | server::STOP | server::BOUND) {
            server::emit(m.name, id, l, &mut code)?
        } else if matches!(owner, shutdown::HOOK | shutdown::INSTANCE) {
            shutdown::emit(owner, id, l, &mut code)?
        } else if exceptions::owns(owner) {
            exceptions::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if matches!(
            owner,
            "jakarta/ws/rs/core/GenericType" | "jakarta/ws/rs/core/GenericEntity"
        ) {
            generic::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if owner == cache_control::OWNER {
            cache_control::emit(m.name, m.descriptor, id, l, &mut code)?
        } else if cookie::handles(owner) {
            cookie::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if links::handles(owner) {
            links::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if uri::handles(owner) {
            uri::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if response::handles(owner) {
            response::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if matches!(
            owner,
            multivalued::BASE | multivalued::HASH | multivalued::FORM
        ) {
            multivalued::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if matches!(
            owner,
            "jakarta/ws/rs/client/ClientBuilder"
                | "jakarta/ws/rs/client/Entity"
                | "jakarta/ws/rs/core/Variant"
                | "jakarta/ws/rs/core/Variant$VariantListBuilder"
                | "jakarta/ws/rs/core/MediaType"
                | "jakarta/ws/rs/sse/SseEventSource$Builder"
                | "jakarta/ws/rs/sse/SseEventSource"
        ) {
            client::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else if m.name == "<init>" {
            vec![]
        } else if self.0.access() & crate::java::classfile::INTERFACE == 0
            || m.access & crate::java::classfile::STATIC != 0
        {
            delegate::emit(owner, m.name, m.descriptor, id, l, &mut code)?
        } else {
            let emit = match owner.rsplit_once('/').unwrap().0 {
                "jakarta/ws/rs/container" | "jakarta/ws/rs/ext" => ext::emit::<R>,
                "jakarta/ws/rs/client" | "jakarta/ws/rs/sse" => client::emit::<R>,
                _ => core::emit::<R>,
            };
            emit(owner, m.name, m.descriptor, id, l, &mut code)?
        };
        code.push(W::End);
        Ok(Body::new(locals, code))
    }
}
