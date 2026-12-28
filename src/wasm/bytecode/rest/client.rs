//! Jakarta REST 4 client context, reactive invoker bridges and SSE defaults.
use super::*;
use crate::wasm::bytecode::{
    collections::constructor, documents::throw, instant::static_call, link::NULL_REF,
};
use crate::wasm::bytecode::{concurrent, documents::virtual_call, exceptions};
use W::*;
use wasm_encoder::HeapType;
pub(super) mod builders;
mod entity;
mod media;
pub(super) mod provider;
pub(super) mod variants;
const MEDIA: &str = "jakarta/ws/rs/core/MediaType";
const VARIANT: &str = "jakarta/ws/rs/core/Variant";
pub(super) const VARIANTS: &str = "jakarta/ws/rs/core/Variant$VariantListBuilder";
const ENTITY: &str = "jakarta/ws/rs/client/Entity";
const BUILDER: &str = "jakarta/ws/rs/client/ClientBuilder";
const SOURCE: &str = "jakarta/ws/rs/sse/SseEventSource";
const SSE_BUILDER: &str = "jakarta/ws/rs/sse/SseEventSource$Builder";
const DELEGATE: &str = "jakarta/ws/rs/ext/RuntimeDelegate";
const EMPTY: BlockType = BlockType::Empty;
const REF: BlockType = BlockType::Result(PAYLOAD);
const NULL: W<'static> = RefNull(NULL_REF);
const STR: &str = "()Ljava/lang/String;";
const NO_ARGS: &str = "()Ljava/lang/Object;";
const SINGLE: &str = "(Ljava/lang/String;)Ljava/lang/String;";
pub(super) fn layout(owner: &str) -> &'static [ValType] {
    match owner {
        variants::IMPL => &[PAYLOAD; 4],
        ENTITY | VARIANT | MEDIA => &[PAYLOAD; 3],
        _ => &[],
    }
}
pub(super) fn static_fields(owner: &str) -> Option<&'static [&'static str]> {
    (owner == MEDIA).then_some(media::FIELDS)
}

pub(super) fn initialize<R: Read + Seek>(
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    media::constant(name, id, l, c)
}

fn literal<R: Read + Seek>(s: &str, l: &mut Linker<R>) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
fn get(class: u32, index: u32, local: u32, c: &mut Vec<W<'static>>) {
    c.extend([
        LocalGet(local),
        RefCastNonNull(HeapType::Concrete(class)),
        StructGet {
            struct_type_index: class,
            field_index: index,
        },
    ])
}
fn put(
    class: u32,
    index: u32,
    value: impl IntoIterator<Item = W<'static>>,
    c: &mut Vec<W<'static>>,
) {
    c.extend([LocalGet(0), RefCastNonNull(HeapType::Concrete(class))]);
    c.extend(value);
    c.push(StructSet {
        struct_type_index: class,
        field_index: index,
    });
}
fn delegate<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.push(Call(static_call(
        id,
        builtin(DELEGATE),
        "getInstance",
        "()Ljakarta/ws/rs/ext/RuntimeDelegate;",
        l,
    )?));
    Ok(())
}

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let ty = super::builtin(owner);
    match (owner, name) {
        (MEDIA, _) => return media::emit(name, desc, id, l, c),
        (ENTITY | VARIANT | VARIANTS, _) => return entity::emit(owner, name, desc, id, l, c),
        (BUILDER | SSE_BUILDER, _) | (SOURCE, "target") => {
            return builders::emit(owner, name, desc, id, l, c);
        }
        ("jakarta/ws/rs/client/ClientRequestContext", "hasProperty") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(virtual_call(
                    ty,
                    "getProperty",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    l,
                )?),
                RefIsNull,
                I32Eqz,
            ]);
        }
        (
            "jakarta/ws/rs/client/ClientRequestContext"
            | "jakarta/ws/rs/client/ClientResponseContext",
            "containsHeaderString",
        ) => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.string_literal(&[b',' as u16]).1),
                LocalGet(2),
                Call(virtual_call(
                    ty,
                    name,
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/util/function/Predicate;)Z",
                    l,
                )?),
            ]);
        }
        ("jakarta/ws/rs/client/CompletionStageRxInvoker", _) => {
            // The erased RxInvoker bridge forwards all reference arguments to
            // the covariant overload, preserving the returned stage identity.
            let Some(params) = desc.strip_suffix("Ljava/lang/Object;") else {
                anyhow::bail!("unexpected reactive invoker bridge {name}{desc}");
            };
            let target = format!("{params}Ljava/util/concurrent/CompletionStage;");
            c.extend((0..=params.matches(';').count() as u32).map(LocalGet));
            c.push(Call(virtual_call(ty, name, &target, l)?));
        }
        ("jakarta/ws/rs/sse/SseEventSource", "close") => {
            let seconds =
                l.object_constant(Builtin::Concurrent(concurrent::Class::TimeUnit), "SECONDS");
            c.extend([
                Call(l.initialize(seconds.owner)),
                LocalGet(0),
                I64Const(5),
                GlobalGet(seconds.index),
                Call(virtual_call(
                    ty,
                    "close",
                    "(JLjava/util/concurrent/TimeUnit;)Z",
                    l,
                )?),
                Drop,
            ]);
        }
        ("jakarta/ws/rs/sse/Sse", "newEvent") => {
            let named = desc.starts_with("(Ljava/lang/String;Ljava/lang/String;");
            let data = if named { 2 } else { 1 };
            for (arg, message) in [
                (data, "Parameter 'data' must not be null."),
                (1, "Parameter 'name' must not be null."),
            ]
            .into_iter()
            .take(data as usize)
            {
                c.extend([LocalGet(arg), RefIsNull, If(BlockType::Empty)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    Call(
                        l.string_literal(&message.encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    c,
                );
                c.push(End);
            }
            let builder = super::builtin("jakarta/ws/rs/sse/OutboundSseEvent$Builder");
            let string = l.classes.load_builtin(Builtin::String);
            c.extend([
                LocalGet(0), Call(virtual_call(ty, "newEventBuilder", "()Ljakarta/ws/rs/sse/OutboundSseEvent$Builder;", l)?),
                Call(l.class_mirror(string).1), LocalGet(data),
                Call(virtual_call(builder, "data", "(Ljava/lang/Class;Ljava/lang/Object;)Ljakarta/ws/rs/sse/OutboundSseEvent$Builder;", l)?),
            ]);
            if named {
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(
                        builder,
                        "name",
                        "(Ljava/lang/String;)Ljakarta/ws/rs/sse/OutboundSseEvent$Builder;",
                        l,
                    )?),
                ]);
            }
            c.push(Call(virtual_call(
                builder,
                "build",
                "()Ljakarta/ws/rs/sse/OutboundSseEvent;",
                l,
            )?));
        }
        _ => anyhow::bail!("unsupported REST client method {owner}.{name}{desc}"),
    }
    Ok(vec![])
}
