//! Live request header views shared by client and container filters. Response
//! cookies use Set-Cookie and must remain on their separate NewCookie path.
use super::*;
use crate::wasm::archive_runtime::Import;

pub(in crate::wasm::bytecode::rest) fn values<R: Read + Seek>(
    id: u32,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let (kind, key) = match name {
        "getCookies" => (2, "Cookie"),
        "getAcceptableLanguages" => (1, "Accept-Language"),
        "getAcceptableMediaTypes" => (0, "Accept"),
        _ => unreachable!(),
    };
    let cookies = kind == 2;
    let target = if cookies {
        "java/util/LinkedHashMap"
    } else {
        "java/util/ArrayList"
    };
    let (ty, init) = constructor(id, builtin(target), "()V", l)?;
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    c.extend([
        StructNewDefault(ty),
        LocalTee(1),
        Call(init),
        I32Const(kind),
    ]);
    field(id, 1, 0, c);
    c.extend([
        Call(word(key, l)),
        virt(
            RSP,
            "getHeaderString",
            "(Ljava/lang/String;)Ljava/lang/String;",
            l,
        )?,
        LocalTee(2),
        RefIsNull,
        If(P),
        Call(word("", l)),
        Else,
        LocalGet(2),
        End,
        cast(l.runtime_string()),
        I32Const(0),
        ArrayNewDefault(objects),
        Call(l.import(Import::RestRequestValues)),
        LocalSet(2),
        I32Const(0),
        LocalSet(3),
        Block(E),
        Loop(E),
        LocalGet(3),
        LocalGet(2),
        cast(objects),
        ArrayLen,
        I32GeU,
        BrIf(1),
        LocalGet(1),
        LocalGet(2),
        cast(objects),
        LocalGet(3),
        ArrayGet(objects),
    ]);
    if cookies {
        let cookie = "jakarta/ws/rs/core/Cookie";
        c.extend([
            Call(static_call(
                id,
                builtin(cookie),
                "valueOf",
                "(Ljava/lang/String;)Ljakarta/ws/rs/core/Cookie;",
                l,
            )?),
            LocalTee(4),
            virt(cookie, "getName", STRING, l)?,
            LocalGet(4),
            virt(
                "java/util/Map",
                "putIfAbsent",
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                l,
            )?,
        ]);
    } else {
        if kind == 1 {
            let locale = builtin("java/util/Locale");
            let (ty, init) = constructor(id, locale, "(Ljava/lang/String;)V", l)?;
            c.extend([
                LocalTee(4),
                Call(word("*", l)),
                virt("java/lang/String", "equals", "(Ljava/lang/Object;)Z", l)?,
                If(P),
                StructNewDefault(ty),
                LocalTee(4),
                Call(word("*", l)),
                Call(init),
                LocalGet(4),
                Else,
                LocalGet(4),
                Call(static_call(
                    id,
                    locale,
                    "forLanguageTag",
                    "(Ljava/lang/String;)Ljava/util/Locale;",
                    l,
                )?),
                End,
            ]);
        } else {
            c.push(Call(static_call(
                id,
                builtin(MEDIA),
                "valueOf",
                "(Ljava/lang/String;)Ljakarta/ws/rs/core/MediaType;",
                l,
            )?));
        }
        c.push(virt(target, "add", "(Ljava/lang/Object;)Z", l)?);
    }
    let (wrap, desc) = if cookies {
        ("unmodifiableMap", "(Ljava/util/Map;)Ljava/util/Map;")
    } else {
        ("unmodifiableList", "(Ljava/util/List;)Ljava/util/List;")
    };
    c.extend([
        Drop,
        LocalGet(3),
        I32Const(1),
        I32Add,
        LocalSet(3),
        Br(0),
        End,
        End,
        LocalGet(1),
        Call(static_call(
            id,
            builtin("java/util/Collections"),
            wrap,
            desc,
            l,
        )?),
    ]);
    Ok(vec![PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD])
}
