//! Providers and singleton resources receive stable views. Only the server's dispatch
//! thread can resolve them, and only while a request is active.
use super::*;
const LOCAL: &str = "java/lang/ThreadLocal";
pub(super) const SLOT: u32 = 56;
const KEY: u32 = 16;
// Keep in binding order (20..24). The mask follows this order.
pub(super) const VIEWS: [(&str, &str); 5] = [
    ("jakarta/ws/rs/core/UriInfo$UnjwProxy", uri_info::API),
    ("jakarta/ws/rs/core/Request$UnjwProxy", request::API),
    (
        "jakarta/ws/rs/core/SecurityContext$UnjwProxy",
        "jakarta/ws/rs/core/SecurityContext",
    ),
    (
        "jakarta/ws/rs/core/HttpHeaders$UnjwProxy",
        "jakarta/ws/rs/core/HttpHeaders",
    ),
    (
        "jakarta/ws/rs/container/ResourceInfo$UnjwProxy",
        "jakarta/ws/rs/container/ResourceInfo",
    ),
];
pub(in crate::wasm::bytecode::rest) fn api(owner: &str) -> Option<&'static str> {
    VIEWS.iter().find(|v| v.0 == owner).map(|v| v.1)
}
pub(super) fn mask<R: Read + Seek>(l: &mut Linker<R>) -> Result<u8> {
    Ok(injection::plan(l)?.shared_mask & !contexts::APPLICATION)
}
fn ensure_key<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let (ty, init) = constructor(id, builtin(LOCAL), "()V", l)?;
    c.extend([
        LocalGet(SLOT),
        RefIsNull,
        If(E),
        StructNewDefault(ty),
        LocalTee(SLOT),
        Call(init),
        End,
    ]);

    Ok(())
}
fn argument<R: Read + Seek>(bit: u8, l: &mut Linker<R>, c: &mut Code) {
    if bit == contexts::APPLICATION {
        c.push(LocalGet(1));
    } else {
        let proxy = VIEWS[bit.trailing_zeros() as usize].0;
        c.extend([
            LocalGet(SLOT),
            StructNew(l.builtin_instance(builtin(proxy))),
        ]);
    }
}

// Only construct an explicitly registered, eligible provider. The caller
// caches it in local 6 before checking any other contracts.
pub(super) fn construct<R: Read + Seek>(
    id: u32,
    api: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let plan = injection::plan(l)?;
    let mut candidates = plan
        .constructors
        .iter()
        .filter(|ctor| ctor.contracts.contains(&api))
        .peekable();
    let custom = candidates.peek().is_some();
    if custom {
        c.push(Block(BlockType::Result(PAYLOAD)));
    }
    for ctor in candidates {
        c.extend([
            LocalGet(11),
            Call(l.class_mirror(ctor.class).1),
            RefEq,
            If(E),
        ]);
        if ctor.args.iter().any(|&bit| bit != contexts::APPLICATION) {
            ensure_key(id, l, c)?;
        }
        // Construct adapters share the reflective (receiver, arguments)
        // signature. The adapter allocates the receiver itself.
        c.push(NULL);
        for &bit in &ctor.args {
            argument(bit, l, c);
        }
        c.extend([
            ArrayNewFixed {
                array_type_index: l.classes.load("[Ljava/lang/Object;")?,
                array_size: ctor.args.len() as u32,
            },
            Call(ctor.adapter),
            Br(1),
            End,
        ]);
    }
    c.extend([LocalGet(10), v(CLASS, "newInstance", OBJ, l)?]);
    if custom {
        c.push(End);
    }
    Ok(())
}
pub(super) fn register<R: Read + Seek>(
    id: u32,
    provider: bool,
    single: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    for entry in &injection::plan(l)?.shared {
        // A dual-role singleton is injected once in the resource pass.
        if provider && (!entry.provider || (single && entry.resource))
            || !provider && !entry.resource
        {
            continue;
        }
        c.extend([LocalGet(11), Call(l.class_mirror(entry.class).1), RefEq]);
        if provider {
            c.extend([LocalGet(6), RefIsNull, I32Eqz, I32And]);
        }
        c.push(If(E));
        if let Some(members) = &entry.members {
            if members.iter().any(|m| m.2 != contexts::APPLICATION) {
                ensure_key(id, l, c)?;
            }
            for &(adapter, is_field, bit) in members {
                c.push(LocalGet(if provider { 6 } else { 10 }));
                argument(bit, l, c);
                if !is_field {
                    c.push(ArrayNewFixed {
                        array_type_index: l.classes.load("[Ljava/lang/Object;")?,
                        array_size: 1,
                    });
                }
                c.push(Call(adapter));
                if !is_field {
                    c.push(Drop);
                }
            }
        } else {
            throw(Builtin::IllegalArgumentException, l, c);
        }
        c.push(End);
    }
    Ok(())
}
// Resolve the current request on every proxy call so a filter replacing
// the SecurityContext or rewriting the URI cannot leave a stale view.
pub(super) fn enter<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(id, KEY, 0, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    filters::request(id, l, c)?;
    field(id, KEY, 0, c);
    c.extend([
        LocalGet(filters::REQUEST),
        v(LOCAL, "set", "(Ljava/lang/Object;)V", l)?,
        End,
    ]);
    Ok(())
}
pub(super) fn matched<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    let context = l.builtin_instance(builtin(filters::CONTEXT));
    field(id, KEY, 0, c);
    c.extend([
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(filters::REQUEST),
        cast(context),
    ]);
    contexts::view(id, contexts::ROUTE, l, c)?;
    c.extend([
        StructSet {
            struct_type_index: context,
            field_index: filters::RESOURCE_INFO,
        },
        End,
    ]);
    Ok(())
}
pub(super) fn leave<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(id, KEY, 0, c);
    c.extend([RefIsNull, I32Eqz, If(E)]);
    field(id, KEY, 0, c);
    c.extend([v(LOCAL, "remove", "()V", l)?, End]);
    Ok(())
}
pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    api: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let i = VIEWS.iter().position(|v| v.1 == api).unwrap();
    let (params, _) =
        crate::wasm::dynamic_class::method_signature(desc).expect("REST API descriptor");
    let tmp = 1 + params.len() as u32;
    field(id, 0, 0, c);
    c.extend([v(LOCAL, "get", OBJ, l)?, LocalSet(tmp)]);
    crate::wasm::bytecode::documents::nonnull_with(tmp, Builtin::IllegalStateException, l, c);
    let bit = 1u8 << i;
    if bit == contexts::ROUTE {
        let request = l.builtin_instance(builtin(filters::CONTEXT));
        field(request, filters::RESOURCE_INFO, tmp, c);
        c.extend([
            LocalTee(tmp),
            RefIsNull,
            If(E),
            NULL,
            Return,
            End,
            LocalGet(tmp),
        ]);
    } else {
        contexts::live(bit, tmp, l, c)?;
    }
    c.extend((1..tmp).map(LocalGet));
    c.push(v(api, name, desc, l)?);
    Ok(vec![PAYLOAD])
}
