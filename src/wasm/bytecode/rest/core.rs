//! Default methods that delegate to the application's REST contracts.
use super::*;
use crate::wasm::bytecode::{
    boxing::Primitive,
    concat::word,
    documents::{nonnull, virtual_call},
};
use W::{Call, I32Eqz, LocalGet, RefIsNull};

const CONFIG: &str = "jakarta/ws/rs/SeBootstrap$Configuration";
const BUILDER: &str = "jakarta/ws/rs/SeBootstrap$Configuration$Builder";
const GET: &str = "(Ljava/lang/String;)Ljava/lang/Object;";

pub(super) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let receiver = builtin(owner);
    if owner != CONFIG || name != "baseUriBuilder" {
        c.push(LocalGet(0));
    }
    match (owner, name) {
        ("jakarta/ws/rs/core/Configuration" | CONFIG, "hasProperty") => {
            let getter = if owner == CONFIG {
                "property"
            } else {
                "getProperty"
            };
            c.extend([
                LocalGet(1),
                Call(virtual_call(receiver, getter, GET, l)?),
                RefIsNull,
                I32Eqz,
            ]);
        }
        // External configuration objects are provider-specific. The default
        // implementation leaves the builder unchanged.
        (BUILDER, "from") => {}
        (CONFIG, "baseUri" | "baseUriBuilder") => {
            let builder = builtin("jakarta/ws/rs/core/UriBuilder");
            let new = "()Ljakarta/ws/rs/core/UriBuilder;";
            if name == "baseUri" {
                c.extend([
                    Call(virtual_call(receiver, "baseUriBuilder", new, l)?),
                    W::I32Const(0),
                    W::ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
                    Call(virtual_call(
                        builder,
                        "build",
                        "([Ljava/lang/Object;)Ljava/net/URI;",
                        l,
                    )?),
                ]);
            } else {
                c.push(Call(crate::wasm::bytecode::instant::static_call(
                    id,
                    builder,
                    "newInstance",
                    new,
                    l,
                )?));
                for (getter, setter) in [
                    ("protocol", "scheme"),
                    ("host", "host"),
                    ("port", "port"),
                    ("rootPath", "path"),
                ] {
                    let number = getter == "port";
                    c.extend([
                        LocalGet(0),
                        Call(virtual_call(
                            receiver,
                            getter,
                            if number {
                                "()I"
                            } else {
                                "()Ljava/lang/String;"
                            },
                            l,
                        )?),
                    ]);
                    if getter == "protocol" {
                        c.push(Call(virtual_call(
                            Builtin::String,
                            "toLowerCase",
                            "()Ljava/lang/String;",
                            l,
                        )?));
                    }
                    c.push(Call(virtual_call(
                        builder,
                        setter,
                        if number {
                            "(I)Ljakarta/ws/rs/core/UriBuilder;"
                        } else {
                            "(Ljava/lang/String;)Ljakarta/ws/rs/core/UriBuilder;"
                        },
                        l,
                    )?));
                }
            }
        }
        (CONFIG | BUILDER, _) => {
            let Some(&(_, key, _)) = configuration::KEYS.iter().find(|item| item.0 == name) else {
                anyhow::bail!("unsupported REST configuration method {owner}.{name}{desc}");
            };
            c.push(Call(word(key, l)));
            if owner == BUILDER {
                c.extend([LocalGet(1), Call(virtual_call(receiver, "property",
                    "(Ljava/lang/String;Ljava/lang/Object;)Ljakarta/ws/rs/SeBootstrap$Configuration$Builder;", l)?)]);
            } else {
                c.push(Call(virtual_call(receiver, "property", GET, l)?));
                let target = match name {
                    "port" => "java/lang/Integer",
                    "sslContext" => "javax/net/ssl/SSLContext",
                    "sslClientAuthentication" => {
                        "jakarta/ws/rs/SeBootstrap$Configuration$SSLClientAuthentication"
                    }
                    _ => "java/lang/String",
                };
                let ty = l.classes.load(target)?;
                l.checked_cast(ty, 1, c);
                if name == "port" {
                    nonnull(1, l, c);
                    c.push(Call(virtual_call(
                        Builtin::Wrapper(Primitive::Int),
                        "intValue",
                        "()I",
                        l,
                    )?));
                }
                return Ok(vec![PAYLOAD]);
            }
        }
        ("jakarta/ws/rs/core/HttpHeaders", "containsHeaderString") => {
            c.extend([
                LocalGet(1),
                Call(word(",", l)),
                LocalGet(2),
                Call(virtual_call(
                    receiver,
                    name,
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/util/function/Predicate;)Z",
                    l,
                )?),
            ]);
        }
        ("jakarta/ws/rs/core/EntityPart$Builder", "content") => {
            if desc.starts_with("(Ljava/lang/String;Ljava/io/InputStream;)") {
                c.extend([
                    LocalGet(1),
                    Call(virtual_call(
                        receiver,
                        "fileName",
                        "(Ljava/lang/String;)Ljakarta/ws/rs/core/EntityPart$Builder;",
                        l,
                    )?),
                    LocalGet(2),
                    Call(virtual_call(
                        receiver,
                        "content",
                        "(Ljava/io/InputStream;)Ljakarta/ws/rs/core/EntityPart$Builder;",
                        l,
                    )?),
                ]);
            } else {
                nonnull(1, l, c);
                c.extend([LocalGet(1),LocalGet(1),
                    Call(virtual_call(Builtin::Object,"getClass","()Ljava/lang/Class;",l)?),
                    Call(virtual_call(receiver,"content","(Ljava/lang/Object;Ljava/lang/Class;)Ljakarta/ws/rs/core/EntityPart$Builder;",l)?)]);
            }
        }
        _ => anyhow::bail!("unsupported REST default method {owner}.{name}{desc}"),
    }
    Ok(vec![])
}
