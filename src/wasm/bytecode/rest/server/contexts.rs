//! The compiler only emits context bindings for reachable injection types.
//! No context instance is stored on the shared Application or route table.
use super::*;
pub(in crate::wasm::bytecode::rest) const HEADERS: &str = "jakarta/ws/rs/core/HttpHeaders$Unjw";
pub(in crate::wasm::bytecode::rest) const RESOURCE: &str =
    "jakarta/ws/rs/container/ResourceInfo$Unjw";
const INFO: u8 = 1;
const REQUEST: u8 = 2;
const SECURITY: u8 = 4;
const HTTP: u8 = 8;
pub(super) const ROUTE: u8 = 16;
pub(super) const APPLICATION: u8 = 32;
const EVENT: u8 = 64;
const SCOPED: u8 = INFO | REQUEST | SECURITY | HTTP;
pub(super) fn kind(ty: &str, attrs: &[crate::java::classfile::RuntimeAnnotation]) -> u8 {
    if !attrs
        .iter()
        .any(|a| a.descriptor == "Ljakarta/ws/rs/core/Context;")
    {
        return 0;
    }
    match ty {
        "Ljakarta/ws/rs/core/UriInfo;" => INFO,
        "Ljakarta/ws/rs/core/Request;" => REQUEST,
        "Ljakarta/ws/rs/core/SecurityContext;" => SECURITY,
        "Ljakarta/ws/rs/core/HttpHeaders;" => HTTP,
        "Ljakarta/ws/rs/container/ResourceInfo;" => ROUTE,
        "Ljakarta/ws/rs/core/Application;" => APPLICATION,
        "Ljakarta/ws/rs/sse/Sse;" | "Ljakarta/ws/rs/sse/SseEventSink;" => EVENT,
        _ => 128, // keep @Context metadata so unknown types fail during registration
    }
}
pub(super) fn scoped<R: Read + Seek>(mask: u8, l: &mut Linker<R>) -> bool {
    mask & SCOPED != 0
        || l.classes.may_supply_spi(filters::FILTER)
        || l.classes.may_supply_spi(outgoing::FILTER)
}
pub(super) fn events(mask: u8) -> bool {
    mask & EVENT != 0
}

pub(super) fn prepare<R: Read + Seek>(
    id: u32,
    mask: u8,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if mask & SCOPED != 0 {
        c.extend([LocalGet(filters::REQUEST), RefIsNull, If(E)]);
        filters::request(id, l, c)?;
        c.push(End);
    }
    Ok(())
}

pub(super) fn view<R: Read + Seek>(
    id: u32,
    bit: u8,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if bit == APPLICATION {
        field(id, 15, 0, c);
    } else if bit == ROUTE {
        let get_class = v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?;
        field(id, 3, 0, c);
        c.extend([
            LocalGet(2),
            v(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;", l)?,
            LocalTee(10),
        ]);
        let class = l.classes.load_builtin(builtin(CLASS));
        l.type_test(class, c);
        c.extend([
            If(BlockType::Result(PAYLOAD)),
            LocalGet(10),
            Else,
            LocalGet(10),
            get_class,
            End,
        ]);
        c.extend([
            LocalGet(3),
            StructNew(l.builtin_instance(builtin(RESOURCE))),
        ]);
    } else {
        live(bit, filters::REQUEST, l, c)?;
    }
    Ok(())
}
pub(super) fn live<R: Read + Seek>(
    bit: u8,
    request: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.push(LocalGet(request));
    if bit == HTTP {
        c.push(StructNew(l.builtin_instance(builtin(HEADERS))));
    } else {
        let (method, ret) = match bit {
            INFO => ("getUriInfo", "UriInfo"),
            REQUEST => ("getRequest", "Request"),
            SECURITY => ("getSecurityContext", "SecurityContext"),
            _ => unreachable!(),
        };
        c.push(v(
            filters::API,
            method,
            &format!("()Ljakarta/ws/rs/core/{ret};"),
            l,
        )?);
    }
    Ok(())
}

pub(super) fn bind<R: Read + Seek>(
    id: u32,
    mask: u8,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    if mask & SCOPED != 0 {
        c.extend([
            LocalGet(9),
            I32Const(20),
            I32Sub,
            I32Const(4),
            I32LtU,
            If(E),
        ]);
        prepare(id, mask, l, c)?;
        c.push(End);
    }
    for (index, bit) in [INFO, REQUEST, SECURITY, HTTP, ROUTE, APPLICATION]
        .into_iter()
        .enumerate()
    {
        if mask & bit != 0 {
            c.extend([LocalGet(9), I32Const(20 + index as i32), I32Eq, If(E)]);
            view(id, bit, l, c)?;
            c.extend([LocalSet(10), End]);
        }
    }
    Ok(())
}

pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    owner: &str,
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    if owner == RESOURCE {
        field(id, u32::from(name == "getResourceMethod"), 0, c);
        return Ok(vec![]);
    }
    field(id, 0, 0, c);
    match name {
        "getRequestHeaders" => {
            let context = l.builtin_instance(builtin(filters::CONTEXT));
            c.extend([
                cast(context),
                StructGet {
                    struct_type_index: context,
                    field_index: filters::EXCHANGE,
                },
                LocalTee(6),
                RefIsNull,
                If(E),
            ]);
            throw(Builtin::IllegalStateException, l, c);
            c.extend([
                End,
                LocalGet(6),
                RefAsNonNull,
                I32Const(-2),
                I32Const(0),
                ArrayNewDefault(l.classes.load("[C")?),
                I32Const(0),
                ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
            ]);
            filters::read_view(4, l, c);
            uri_info::parameter_map(id, 1, 0, true, l, c)?;
            return Ok(vec![
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                bindings::EXT,
            ]);
        }
        "getRequestHeader" => {
            c.extend([
                v(
                    filters::API,
                    "getHeaders",
                    "()Ljakarta/ws/rs/core/MultivaluedMap;",
                    l,
                )?,
                LocalGet(1),
                v(
                    "java/util/Map",
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?,
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                NULL,
                Else,
                LocalGet(2),
                Call(static_call(
                    id,
                    builtin("java/util/Collections"),
                    "unmodifiableList",
                    "(Ljava/util/List;)Ljava/util/List;",
                    l,
                )?),
                End,
            ]);
            return Ok(vec![PAYLOAD]);
        }
        _ => {
            if name == "getHeaderString" {
                c.push(LocalGet(1));
            }
            if name == "containsHeaderString" {
                c.extend([LocalGet(1), LocalGet(2), LocalGet(3)]);
            }
            c.push(v(filters::API, name, desc, l)?);
        }
    }
    Ok(vec![])
}
