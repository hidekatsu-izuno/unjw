//! Client endpoint configuration and application provider discovery.
use super::*;
const COLLECTIONS: Builtin = Builtin::Collections(Collection::Collections);
const EMPTY: &str = "()Ljava/util/List;";

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    match name {
        "create" => {
            let empty = static_call(class, COLLECTIONS, "emptyList", EMPTY, l)?;
            for _ in 0..4 {
                c.push(Call(empty));
            }
            c.extend([
                RefNull(NULL_REF),
                StructNewDefault(l.builtin_instance(B(DefaultConfigurator))),
                StructNew(l.builtin_instance(B(ClientEndpointConfigBuilder))),
            ]);
        }
        "build" => {
            // Retain read-only views of the supplied lists, but allocate a
            // separate mutable user property map on every build.
            let view = static_call(
                class,
                COLLECTIONS,
                "unmodifiableList",
                "(Ljava/util/List;)Ljava/util/List;",
                l,
            )?;
            for i in 0..6 {
                field(class, i, 0, c);
                if i < 4 {
                    c.push(Call(view));
                }
            }
            let map = Builtin::Collections(Collection::HashMap);
            let id = l.builtin_instance(map);
            let init = l
                .construct(
                    class,
                    &MethodRef {
                        class: map.name().into(),
                        name: "<init>".into(),
                        descriptor: "()V".into(),
                    },
                    id,
                    id,
                )?
                .expect("HashMap constructor");
            c.extend([
                StructNewDefault(id),
                LocalTee(1),
                Call(init),
                LocalGet(1),
                StructNew(l.builtin_instance(B(DefaultClientEndpointConfig))),
            ]);
            return Ok(vec![PAYLOAD]);
        }
        _ => {
            let slot = match name {
                "getPreferredSubprotocols" | "preferredSubprotocols" => 0,
                "getExtensions" | "extensions" => 1,
                "getEncoders" | "encoders" => 2,
                "getDecoders" | "decoders" => 3,
                "getSSLContext" | "sslContext" => 4,
                "getConfigurator" | "configurator" => 5,
                "getUserProperties" => 6,
                _ => unreachable!(),
            };
            if name.starts_with("get") {
                field(class, slot, 0, c);
            } else {
                if slot < 4 {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(E),
                        Call(static_call(class, COLLECTIONS, "emptyList", EMPTY, l)?),
                        LocalSet(1),
                        End,
                    ]);
                }
                set(class, slot, LocalGet(1), c);
                c.push(LocalGet(0));
            }
        }
    }
    Ok(vec![])
}

pub(super) fn provider<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let loader = Builtin::by_name("java/util/ServiceLoader").unwrap();
    let iterator = Builtin::Collections(Collection::Iterator);
    let next = virtual_call(iterator, "hasNext", "()Z", l)?;
    let get = l
        .virtual_call(
            class,
            &MethodRef {
                class: ContainerProvider.name().into(),
                name: "getContainer".into(),
                descriptor: "()Ljakarta/websocket/WebSocketContainer;".into(),
            },
            false,
        )?
        .0;
    c.extend([
        Call(l.class_mirror(class).1),
        Call(static_call(
            class,
            loader,
            "load",
            "(Ljava/lang/Class;)Ljava/util/ServiceLoader;",
            l,
        )?),
        Call(virtual_call(
            loader,
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        LocalTee(0),
        Call(next),
        I32Eqz,
        If(E),
    ]);
    let failure = l.exception(Builtin::RuntimeException);
    // An explicitly installed provider retains control over discovery.
    // Only an empty service list selects the built-in client.
    client::create(l, c);
    c.push(Return);
    c.extend([
        End,
        Loop(E),
        LocalGet(0),
        Call(virtual_call(iterator, "next", "()Ljava/lang/Object;", l)?),
        Call(get),
        LocalTee(1),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(1),
        Return,
        End,
        LocalGet(0),
        Call(next),
        BrIf(0),
        End,
    ]);
    exceptions::throw_new_with_message(
        failure,
        Call(concat::word(
            "Could not find an implementation class with a non-null WebSocketContainer.",
            l,
        )),
        c,
    );
    Ok(vec![PAYLOAD; 2])
}
