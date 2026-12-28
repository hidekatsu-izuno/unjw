//! REST factories with a replaceable, lazily created built-in delegate.
use super::*;
use crate::wasm::bytecode::{
    Value,
    documents::{throw, virtual_call},
    instant::static_call,
};
use W::*;

const DELEGATE: &str = "jakarta/ws/rs/ext/RuntimeDelegate";
const CONFIG: &str = "jakarta/ws/rs/SeBootstrap$Configuration";
const BUILDER: &str = "jakarta/ws/rs/SeBootstrap$Configuration$Builder";
const CONFIG_FACTORY: &str = "()Ljakarta/ws/rs/SeBootstrap$Configuration$Builder;";

const DEFAULT: &str = "jakarta/ws/rs/ext/RuntimeDelegate$Unjw";
const HEADER: &str = "jakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate";
const HEADERS: &[(&str, &str)] = &[
    (
        "jakarta/ws/rs/core/MediaType",
        "jakarta/ws/rs/ext/RuntimeDelegate$UnjwMedia",
    ),
    (
        "jakarta/ws/rs/core/EntityTag",
        "jakarta/ws/rs/ext/RuntimeDelegate$UnjwTag",
    ),
    (
        "jakarta/ws/rs/core/CacheControl",
        "jakarta/ws/rs/ext/RuntimeDelegate$UnjwCache",
    ),
    (
        "jakarta/ws/rs/core/Cookie",
        "jakarta/ws/rs/ext/RuntimeDelegate$UnjwCookie",
    ),
    (
        "jakarta/ws/rs/core/NewCookie",
        "jakarta/ws/rs/ext/RuntimeDelegate$UnjwNewCookie",
    ),
    (
        "jakarta/ws/rs/core/Link",
        "jakarta/ws/rs/ext/RuntimeDelegate$UnjwLink",
    ),
];

pub(super) fn register(api: &mut Vec<Interface>) {
    for (owner, base) in [
        (DEFAULT, DELEGATE),
        (part::VALUE, part::API),
        (part::BUILDER, part::BUILDER_API),
        (configuration::VALUE, CONFIG),
        (configuration::BUILDER, BUILDER),
        (client::variants::IMPL, client::VARIANTS),
    ]
    .into_iter()
    .chain(HEADERS.iter().map(|&(_, name)| (name, HEADER)))
    {
        let methods = api
            .iter()
            .find(|it| it.owner == base)
            .expect("REST delegate API")
            .methods
            .iter()
            .filter(|m| {
                // The API default dereferences null. Only our builder enforces
                // the documented IllegalArgumentException for content(Object).
                m.access & ABSTRACT != 0
                    || (owner == part::BUILDER
                        && m.name == "content"
                        && m.descriptor.starts_with("(Ljava/lang/Object;)"))
            })
            .map(|m| Entry {
                access: m.access & !ABSTRACT,
                name: m.name,
                descriptor: m.descriptor,
                exceptions: m.exceptions.clone(),
                signature: m.signature,
            })
            .collect();
        api.push(Interface {
            owner,
            parents: if matches!(
                base,
                HEADER | CONFIG | BUILDER | part::API | part::BUILDER_API
            ) {
                vec![base]
            } else {
                vec![]
            },
            access: 0x11,
            signature: None,
            methods,
        });
    }
}

pub(super) fn parent(owner: &str) -> Option<Builtin> {
    match owner {
        DEFAULT => Some(builtin(DELEGATE)),
        client::variants::IMPL => Some(builtin(client::VARIANTS)),
        _ => None,
    }
}

pub(super) fn handles(owner: &str) -> bool {
    owner.starts_with("jakarta/ws/rs/ext/RuntimeDelegate$Unjw")
}

pub(super) fn default_method<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    if let Some(&(value, _)) = HEADERS.iter().find(|&&(_, header)| header == owner) {
        super::super::documents::nonnull_with(1, Builtin::IllegalArgumentException, l, c);
        c.push(LocalGet(1));
        if name == "fromString" {
            c.push(Call(static_call(
                id,
                builtin(value),
                "valueOf",
                &format!("(Ljava/lang/String;)L{value};"),
                l,
            )?));
        } else {
            c.push(Call(virtual_call(
                Builtin::Object,
                "toString",
                "()Ljava/lang/String;",
                l,
            )?));
        }
        return Ok(vec![]);
    }
    match name {
        "bootstrap" => return server::start(desc, id, l, c),
        "createUriBuilder" => c.push(StructNewDefault(l.builtin_instance(builtin(uri::IMPL)))),
        "createEntityPartBuilder" => return part::create(id, l, c),
        "createConfigurationBuilder" => return configuration::create(id, l, c),
        "createResponseBuilder" => {
            response::new_builder(id, 1, l, c)?;
            return Ok(vec![PAYLOAD]);
        }
        "createVariantListBuilder" => {
            client::variants::create(id, l, c)?;
            return Ok(vec![PAYLOAD]);
        }
        "createLinkBuilder" => {
            links::new_builder(id, 1, l, c)?;
            return Ok(vec![PAYLOAD]);
        }
        "createHeaderDelegate" => {
            super::super::documents::nonnull_with(1, Builtin::IllegalArgumentException, l, c);
            for &(value, header) in HEADERS {
                let ty = l.classes.load_builtin(builtin(value));
                c.extend([
                    LocalGet(1),
                    Call(l.class_mirror(ty).1),
                    RefEq,
                    If(BlockType::Empty),
                    StructNewDefault(l.builtin_instance(builtin(header))),
                    Return,
                    End,
                ]);
            }
            c.push(RefNull(super::super::link::NULL_REF));
        }
        _ => throw(Builtin::UnsupportedOperationException, l, c),
    }
    Ok(vec![])
}

pub(in crate::wasm::bytecode::rest) fn slot<R: Read + Seek>(l: &mut Linker<R>) -> u32 {
    if let Some(slot) = l.rest_delegate {
        return slot;
    }
    let ty = l.builtin_instance(builtin(DELEGATE));
    let slot = l.builtin_global("jakarta/ws/rs/ext/RuntimeDelegate/instance", Value::Ref(ty));
    l.rest_delegate = Some(slot);
    slot
}

// All entry points trigger discovery, including a first call through a
// header or builder. Only the built-in delegate uses the direct path.
pub(super) fn is_default<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<u32> {
    c.push(Call(static_call(
        id,
        builtin(DELEGATE),
        "getInstance",
        "()Ljakarta/ws/rs/ext/RuntimeDelegate;",
        l,
    )?));
    let default = l.builtin_instance(builtin(DEFAULT));
    l.type_test(default, c);
    Ok(slot(l))
}

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let delegate = builtin(DELEGATE);
    if owner == DELEGATE {
        let slot = slot(l);
        if name == "setInstance" {
            l.publish_shared_object(0, c);
            c.extend([LocalGet(0), GlobalSet(slot)]);
            return Ok(vec![]);
        }
        c.extend([GlobalGet(slot), RefIsNull, If(BlockType::Empty)]);
        client::builders::resolve(
            id,
            delegate,
            "ws.rs.ext.RuntimeDelegate",
            0,
            Some(builtin(DEFAULT)),
            l,
            c,
        )?;
        c.push(LocalSet(0));
        l.publish_shared_object(0, c);
        c.extend([LocalGet(0), GlobalSet(slot), End, GlobalGet(slot)]);
        return Ok(vec![PAYLOAD]);
    }
    if owner == "jakarta/ws/rs/core/Application" {
        let factory = if name == "getProperties" {
            "emptyMap"
        } else {
            "emptySet"
        };
        c.push(Call(static_call(
            id,
            builtin("java/util/Collections"),
            factory,
            desc,
            l,
        )?));
        return Ok(vec![]);
    }
    if owner == "jakarta/ws/rs/core/Response" {
        c.extend([
            LocalGet(0),
            Call(virtual_call(builtin(owner), "getMetadata", desc, l)?),
        ]);
        return Ok(vec![]);
    }

    // Building a default configuration may itself replace the delegate.
    let implicit = owner == "jakarta/ws/rs/SeBootstrap" && !desc.contains("$Configuration;");
    if implicit {
        c.extend([
            Call(static_call(
                id,
                builtin(CONFIG),
                "builder",
                CONFIG_FACTORY,
                l,
            )?),
            Call(virtual_call(
                builtin(BUILDER),
                "build",
                "()Ljakarta/ws/rs/SeBootstrap$Configuration;",
                l,
            )?),
            LocalSet(1),
        ]);
    }
    c.push(Call(static_call(
        id,
        delegate,
        "getInstance",
        "()Ljakarta/ws/rs/ext/RuntimeDelegate;",
        l,
    )?));
    match owner {
        CONFIG => c.push(Call(virtual_call(
            delegate,
            "createConfigurationBuilder",
            CONFIG_FACTORY,
            l,
        )?)),
        "jakarta/ws/rs/SeBootstrap" => {
            let sig = if desc.starts_with("(Ljava/lang/Class;") {
                "(Ljava/lang/Class;Ljakarta/ws/rs/SeBootstrap$Configuration;)Ljava/util/concurrent/CompletionStage;"
            } else {
                "(Ljakarta/ws/rs/core/Application;Ljakarta/ws/rs/SeBootstrap$Configuration;)Ljava/util/concurrent/CompletionStage;"
            };
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(virtual_call(delegate, "bootstrap", sig, l)?),
            ]);
            if implicit {
                return Ok(vec![PAYLOAD]);
            }
        }
        "jakarta/ws/rs/core/EntityPart" => {
            c.extend([
                LocalGet(0),
                Call(virtual_call(delegate, "createEntityPartBuilder", desc, l)?),
            ]);
            if name == "withFileName" {
                c.extend([
                    LocalGet(0),
                    Call(virtual_call(
                        builtin("jakarta/ws/rs/core/EntityPart$Builder"),
                        "fileName",
                        desc,
                        l,
                    )?),
                ]);
            }
        }
        _ => anyhow::bail!("unsupported REST factory {owner}.{name}{desc}"),
    }
    Ok(vec![])
}
