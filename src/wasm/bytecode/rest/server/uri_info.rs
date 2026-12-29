//! A single view shared by request and response filters. Resolve the original
//! request lazily so header-only filters do not construct Java URIs.
use super::*;
pub(in crate::wasm::bytecode::rest) const CONTEXT: &str = "jakarta/ws/rs/core/UriInfo$Unjw";
pub(super) const API: &str = "jakarta/ws/rs/core/UriInfo";
pub(in crate::wasm::bytecode::rest) const FIELDS: &[ValType] = &[
    PAYLOAD,
    PAYLOAD,
    PAYLOAD,
    ValType::I32,
    bindings::EXT,
    PAYLOAD,
];
const URI: &str = "java/net/URI";
const BUILDER: &str = "jakarta/ws/rs/core/UriBuilder";
const WITH_URI: &str = "(Ljava/net/URI;)Ljava/net/URI;";
pub(super) fn create<R: Read + Seek>(id: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(id, 0, 0, c);
    c.extend([NULL, NULL, I32Const(0), LocalGet(6), LocalGet(4)]);
    // A constructor failure leaves the Class token in the receiver slot.
    let class = l.classes.load_builtin(builtin(CLASS));
    l.type_test(class, c);
    c.extend([
        If(BlockType::Result(PAYLOAD)),
        NULL,
        Else,
        LocalGet(4),
        End,
        StructNew(l.builtin_instance(builtin(CONTEXT))),
    ]);
    Ok(())
}
pub(super) fn matched<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    let request = l.builtin_instance(builtin(filters::CONTEXT));
    let info = l.builtin_instance(builtin(CONTEXT));
    c.extend([LocalGet(filters::REQUEST), RefIsNull, I32Eqz, If(E)]);
    field(request, filters::URI_INFO, filters::REQUEST, c);
    c.extend([
        cast(info),
        LocalGet(4),
        StructSet {
            struct_type_index: info,
            field_index: 5,
        },
        End,
    ]);
}

fn base<R: Read + Seek>(
    id: u32,
    ctx: u32,
    info: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    c.extend([
        Call(l.object_to_string()?),
        LocalTee(tmp),
        lit("/", l),
        v(STRING, "endsWith", "(Ljava/lang/String;)Z", l)?,
        I32Eqz,
        If(E),
        LocalGet(tmp),
        lit("/", l),
        v(
            STRING,
            "concat",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?,
        LocalSet(tmp),
        End,
        LocalGet(info),
        cast(ctx),
        LocalGet(tmp),
        Call(static_call(
            id,
            builtin(URI),
            "create",
            "(Ljava/lang/String;)Ljava/net/URI;",
            l,
        )?),
        StructSet {
            struct_type_index: ctx,
            field_index: 1,
        },
    ]);
    Ok(())
}
fn init<R: Read + Seek>(
    id: u32,
    ctx: u32,
    info: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    field(ctx, 2, info, c);
    c.extend([RefIsNull, If(E)]);
    field(ctx, 0, info, c);
    c.push(v(CONFIG, "baseUri", "()Ljava/net/URI;", l)?);
    base(id, ctx, info, tmp, l, c)?;
    c.extend([LocalGet(info), cast(ctx)]);
    field(ctx, 1, info, c);
    field(ctx, 4, info, c);
    let chars = l.classes.load("[C")?;
    c.extend([
        RefAsNonNull,
        I32Const(-5),
        I32Const(0),
        ArrayNewDefault(chars),
        I32Const(0),
        ArrayNewDefault(l.classes.load("[B")?),
    ]);
    filters::read_view(tmp, l, c);
    c.extend([
        LocalGet(tmp),
        cast(chars),
        StructNew(l.runtime_string()),
        v(URI, "resolve", "(Ljava/lang/String;)Ljava/net/URI;", l)?,
        StructSet {
            struct_type_index: ctx,
            field_index: 2,
        },
        End,
    ]);
    Ok(())
}
pub(super) fn update<R: Read + Seek>(
    id: u32,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let ctx = l.builtin_instance(builtin(CONTEXT));
    let arg = if desc == "(Ljava/net/URI;)V" { 1 } else { 2 };
    let info = arg + 1;
    field(id, filters::URI_INFO, 0, c);
    c.push(LocalSet(info));
    if arg == 1 {
        init(id, ctx, info, info + 1, l, c)?;
    } else {
        crate::wasm::bytecode::documents::nonnull_with(2, Builtin::IllegalArgumentException, l, c);
        c.extend([LocalGet(1), v(URI, "isAbsolute", "()Z", l)?, I32Eqz, If(E)]);
        throw(Builtin::IllegalArgumentException, l, c);
        c.extend([End, LocalGet(1)]);
        base(id, ctx, info, info + 1, l, c)?;
    }
    c.extend([LocalGet(info), cast(ctx)]);
    field(ctx, 1, info, c);
    c.extend([
        LocalGet(arg),
        v(URI, "resolve", WITH_URI, l)?,
        StructSet {
            struct_type_index: ctx,
            field_index: 2,
        },
        LocalGet(info),
        cast(ctx),
        I32Const(1),
        StructSet {
            struct_type_index: ctx,
            field_index: 3,
        },
    ]);
    Ok(())
}
// Prefix the header pairs with the method and optional routing override.
pub(super) fn route_values<R: Read + Seek>(
    context: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let ctx = l.builtin_instance(builtin(CONTEXT));
    let add = v("java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", l)?;
    c.push(LocalGet(18));
    field(context, 2, filters::REQUEST, c);
    c.extend([add.clone(), Drop]);
    field(context, filters::URI_INFO, filters::REQUEST, c);
    c.push(LocalSet(19));
    field(ctx, 3, 19, c);
    c.push(If(E));
    for index in [2, 1, 0] {
        c.push(LocalGet(18));
        field(ctx, index, 19, c);
        c.push(if index == 0 {
            v(CONFIG, "rootPath", STR, l)?
        } else {
            v(URI, "toASCIIString", STR, l)?
        });
        c.extend([add.clone(), Drop]);
    }
    c.push(Else);
    for _ in 0..3 {
        c.extend([LocalGet(18), NULL, add.clone(), Drop]);
    }
    c.push(End);
    Ok(())
}
// Build from the live URI, which may already differ from the exchange
// while a pre-matching filter is running. Freeze both map and value lists.
fn parameters<R: Read + Seek>(
    path: bool,
    id: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let pairs = tmp + 3;
    c.extend([NULL, LocalSet(pairs)]);
    if !path {
        field(id, 2, 0, c);
        c.extend([
            v(URI, "getRawQuery", STR, l)?,
            LocalTee(tmp),
            RefIsNull,
            I32Eqz,
            If(E),
        ]);
    }
    field(id, 4, 0, c);
    let kind = if path { -8 } else { -6 };
    c.extend([RefAsNonNull, I32Const(kind)]);
    if tmp == 2 {
        c.extend([I32Const(kind - 1), LocalGet(1), Select]);
    }
    if path {
        c.extend([I32Const(0), ArrayNewDefault(l.classes.load("[C")?)]);
    } else {
        field(l.runtime_string(), 0, tmp, c);
        c.push(cast(l.classes.load("[C")?));
    }
    c.extend([
        I32Const(0),
        ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
    ]);
    filters::read_view(pairs, l, c);
    if !path {
        c.push(End);
    }
    parameter_map(id, tmp, 0, false, l, c)?;
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

pub(super) fn parameter_map<R: Read + Seek>(
    id: u32,
    tmp: u32,
    start: i32,
    headers: bool,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let backing = tmp + 1;
    let map = tmp + 2;
    let pairs = tmp + 3;
    let index = tmp + 4;
    let multi = l.builtin_instance(builtin(multivalued::HASH));
    if headers {
        multivalued::header_map(id, backing, l, c)?;
    } else {
        let (ty, init) = constructor(id, builtin("java/util/LinkedHashMap"), "()V", l)?;
        c.extend([StructNewDefault(ty), LocalTee(backing), Call(init)]);
    }
    c.extend([LocalGet(backing), StructNew(multi), LocalSet(map)]);
    c.extend([LocalGet(pairs), RefIsNull, I32Eqz, If(E)]);
    readers::append_pairs(map, pairs, index, start, l, c)?;
    let collections = builtin("java/util/Collections");
    let entry = "java/util/Map$Entry";
    c.extend([
        LocalGet(backing),
        v("java/util/Map", "entrySet", "()Ljava/util/Set;", l)?,
    ]);
    bindings::iterate(pairs, l, c)?;
    c.extend([
        LocalTee(tmp),
        LocalGet(tmp),
        v(entry, "getValue", OBJ, l)?,
        Call(static_call(
            id,
            collections,
            "unmodifiableList",
            "(Ljava/util/List;)Ljava/util/List;",
            l,
        )?),
        v(
            entry,
            "setValue",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?,
        Drop,
        Br(0),
        End,
        End,
        End,
        LocalGet(backing),
        Call(static_call(
            id,
            collections,
            "unmodifiableMap",
            "(Ljava/util/Map;)Ljava/util/Map;",
            l,
        )?),
        StructNew(multi),
    ]);
    Ok(())
}
pub(in crate::wasm::bytecode::rest) const SEGMENT: &str = "jakarta/ws/rs/core/PathSegment$Unjw";
pub(in crate::wasm::bytecode::rest) fn segment(name: &str, id: u32, c: &mut Code) -> Vec<ValType> {
    field(id, u32::from(name == "getMatrixParameters"), 0, c);
    vec![]
}
fn segments<R: Read + Seek>(
    matched_uris: bool,
    id: u32,
    tmp: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let all = tmp + 5;
    let list = tmp + 6;
    let outer = tmp + 7;
    let pairs = tmp + 3;
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let chars = l.classes.load("[C")?;
    let (ty, new) = constructor(id, builtin("java/util/ArrayList"), "()V", l)?;
    c.extend([StructNewDefault(ty), LocalTee(list), Call(new)]);
    if !matched_uris {
        field(id, 1, 0, c);
        field(id, 2, 0, c);
        c.extend([
            v(URI, "relativize", WITH_URI, l)?,
            v(URI, "getRawPath", STR, l)?,
            LocalSet(tmp),
        ]);
    }
    field(id, 4, 0, c);
    let kind = if matched_uris { -12 } else { -10 };
    c.extend([RefAsNonNull, I32Const(kind)]);
    if tmp == 2 {
        c.extend([I32Const(kind - 1), LocalGet(1), Select]);
    }
    if matched_uris {
        c.extend([I32Const(0), ArrayNewDefault(chars)]);
    } else {
        field(l.runtime_string(), 0, tmp, c);
    }
    c.extend([cast(chars), I32Const(0), ArrayNewDefault(objects)]);
    filters::read_view(all, l, c);
    c.extend([
        I32Const(0),
        LocalSet(outer),
        Block(E),
        Loop(E),
        LocalGet(outer),
        LocalGet(all),
        cast(objects),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(list),
        LocalGet(all),
        cast(objects),
        LocalGet(outer),
        ArrayGet(objects),
    ]);
    if matched_uris {
        c.extend([cast(chars), StructNew(l.runtime_string())]);
    } else {
        c.extend([
            LocalTee(pairs),
            cast(objects),
            I32Const(0),
            ArrayGet(objects),
            cast(chars),
            StructNew(l.runtime_string()),
        ]);
        parameter_map(id, tmp, 1, false, l, c)?;
        c.push(StructNew(l.builtin_instance(builtin(SEGMENT))));
    }
    c.extend([
        v("java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", l)?,
        Drop,
        LocalGet(outer),
        I32Const(1),
        I32Add,
        LocalSet(outer),
        Br(0),
        End,
        End,
        LocalGet(list),
        Call(static_call(
            id,
            builtin("java/util/Collections"),
            "unmodifiableList",
            "(Ljava/util/List;)Ljava/util/List;",
            l,
        )?),
    ]);
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}
// UriInfo resolves input against the application base, but generates
// links from the directory of the current request (UriInfo.relativize).
// java.net.URI.relativize by itself requires the whole path as a prefix.
fn relative<R: Read + Seek>(id: u32, tmp: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    field(id, 2, 0, c);
    c.extend([
        lit(".", l),
        v(URI, "resolve", "(Ljava/lang/String;)Ljava/net/URI;", l)?,
    ]);
    field(id, 1, 0, c);
    c.extend([
        LocalGet(1),
        v(URI, "resolve", WITH_URI, l)?,
        v(URI, "relativize", WITH_URI, l)?,
        LocalTee(tmp),
        v(URI, "isAbsolute", "()Z", l)?,
        If(E),
        LocalGet(tmp),
        Return,
        End,
        LocalGet(tmp),
        v(URI, "getRawPath", STR, l)?,
        v(STRING, "isEmpty", "()Z", l)?,
        If(E),
    ]);
    // An empty path would inherit the request's last segment and query.
    // Keep the raw query and fragment, including encoded delimiters.
    c.extend([
        lit("./", l),
        LocalGet(tmp),
        Call(l.object_to_string()?),
        v(
            STRING,
            "concat",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?,
        Call(static_call(
            id,
            builtin(URI),
            "create",
            "(Ljava/lang/String;)Ljava/net/URI;",
            l,
        )?),
        Return,
        End,
        LocalGet(tmp),
    ]);
    Ok(())
}

pub(in crate::wasm::bytecode::rest) fn emit<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let tmp = if desc.starts_with("()") { 1 } else { 2 };
    filters::require_active(id, 4, l, c);
    if name == "getMatchedResources" {
        let collections = builtin("java/util/Collections");
        field(id, 5, 0, c);
        c.extend([
            LocalTee(tmp),
            RefIsNull,
            If(BlockType::Result(PAYLOAD)),
            Call(static_call(
                id,
                collections,
                "emptyList",
                "()Ljava/util/List;",
                l,
            )?),
            Else,
            LocalGet(tmp),
            Call(static_call(
                id,
                collections,
                "singletonList",
                "(Ljava/lang/Object;)Ljava/util/List;",
                l,
            )?),
            End,
        ]);
        return Ok(vec![PAYLOAD]);
    }
    init(id, id, 0, tmp, l, c)?;
    match name {
        "getPathSegments" | "getMatchedURIs" => {
            return segments(name == "getMatchedURIs", id, tmp, l, c);
        }
        "getMatchedResourceTemplate" => {
            field(id, 4, 0, c);
            let chars = l.classes.load("[C")?;
            c.extend([
                RefAsNonNull,
                I32Const(-14),
                I32Const(0),
                ArrayNewDefault(chars),
                I32Const(0),
                ArrayNewDefault(l.classes.load("[B")?),
            ]);
            filters::read_view(tmp, l, c);
            c.extend([LocalGet(tmp), cast(chars), StructNew(l.runtime_string())]);
        }
        "getQueryParameters" | "getPathParameters" => {
            return parameters(name == "getPathParameters", id, tmp, l, c);
        }
        "getBaseUri" | "getRequestUri" => field(id, if name == "getBaseUri" { 1 } else { 2 }, 0, c),
        "getPath" => {
            field(id, 1, 0, c);
            field(id, 2, 0, c);
            c.push(v(URI, "relativize", WITH_URI, l)?);
            if tmp == 1 {
                c.push(v(URI, "getPath", STR, l)?);
            } else {
                c.extend([
                    LocalSet(tmp),
                    LocalGet(1),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(tmp),
                    v(URI, "getPath", STR, l)?,
                    Else,
                    LocalGet(tmp),
                    v(URI, "getRawPath", STR, l)?,
                    End,
                ]);
            }
        }
        "relativize" => relative(id, tmp, l, c)?,
        "resolve" => {
            field(id, 1, 0, c);
            c.extend([LocalGet(1), v(URI, "resolve", WITH_URI, l)?]);
        }
        "getBaseUriBuilder"
        | "getRequestUriBuilder"
        | "getAbsolutePathBuilder"
        | "getAbsolutePath" => {
            field(id, if name == "getBaseUriBuilder" { 1 } else { 2 }, 0, c);
            c.push(Call(static_call(
                id,
                builtin(BUILDER),
                "fromUri",
                "(Ljava/net/URI;)Ljakarta/ws/rs/core/UriBuilder;",
                l,
            )?));
            if name.starts_with("getAbsolutePath") {
                for op in ["replaceQuery", "fragment"] {
                    c.extend([
                        NULL,
                        v(
                            BUILDER,
                            op,
                            "(Ljava/lang/String;)Ljakarta/ws/rs/core/UriBuilder;",
                            l,
                        )?,
                    ]);
                }
                if name == "getAbsolutePath" {
                    c.extend([
                        I32Const(0),
                        ArrayNewDefault(l.classes.load("[Ljava/lang/Object;")?),
                        v(BUILDER, "build", "([Ljava/lang/Object;)Ljava/net/URI;", l)?,
                    ]);
                }
            }
        }
        _ => throw(Builtin::UnsupportedOperationException, l, c),
    }
    Ok(vec![PAYLOAD])
}
