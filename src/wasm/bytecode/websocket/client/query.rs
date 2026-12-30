//! Lazy client query parsing. Split before decoding so escaped separators stay
//! in the value. All values, including repeats, retain their request order.
use super::*;

pub(super) fn parameters<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    const QUERY: u32 = 1;
    const RESULT: u32 = 2;
    const TOKENS: u32 = 3;
    const PAIR: u32 = 4;
    const KEY: u32 = 5;
    const VALUES: u32 = 6;
    const EQ: u32 = 7;
    const MAP: Builtin = Builtin::Collections(Collection::Map);
    const TOKENIZER: Builtin = Builtin::Collections(Collection::StringTokenizer);
    const ENTRY: Builtin = Builtin::Collections(Collection::MapEntry);
    let (map, init) = constructor(
        class,
        Builtin::Collections(Collection::LinkedHashMap),
        "()V",
        l,
    )?;
    let (tokens, split) = constructor(
        class,
        TOKENIZER,
        "(Ljava/lang/String;Ljava/lang/String;)V",
        l,
    )?;
    let (list, new_list) =
        constructor(class, Builtin::Collections(Collection::ArrayList), "()V", l)?;
    let utf8 = concat::word("UTF-8", l);
    let decode = static_call(
        class,
        Builtin::UrlDecoder,
        "decode",
        "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
        l,
    )?;
    field(class, QUERY_MAP, 0, c);
    c.extend([
        LocalTee(RESULT),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(RESULT),
        Return,
        End,
    ]);
    field(class, URI, 0, c);
    c.extend([
        Call(virtual_call(
            Builtin::Http(Http::Uri),
            "getRawQuery",
            "()Ljava/lang/String;",
            l,
        )?),
        LocalTee(QUERY),
        RefIsNull,
        If(E),
        Call(static_call(
            class,
            COLLECTIONS,
            "emptyMap",
            "()Ljava/util/Map;",
            l,
        )?),
        Return,
        End,
        StructNewDefault(map),
        LocalTee(RESULT),
        Call(init),
        StructNewDefault(tokens),
        LocalTee(TOKENS),
        LocalGet(QUERY),
        Call(concat::word("&", l)),
        Call(split),
        Block(E),
        Loop(E),
        LocalGet(TOKENS),
        Call(virtual_call(TOKENIZER, "hasMoreTokens", "()Z", l)?),
        I32Eqz,
        BrIf(1),
        LocalGet(TOKENS),
        Call(virtual_call(
            TOKENIZER,
            "nextToken",
            "()Ljava/lang/String;",
            l,
        )?),
        LocalTee(PAIR),
        I32Const(61),
        Call(virtual_call(Builtin::String, "indexOf", "(I)I", l)?),
        LocalTee(EQ),
        I32Const(0),
        I32LtS,
        If(BlockType::Result(PAYLOAD)),
        LocalGet(PAIR),
        Else,
        LocalGet(PAIR),
        I32Const(0),
        LocalGet(EQ),
        Call(virtual_call(
            Builtin::String,
            "substring",
            "(II)Ljava/lang/String;",
            l,
        )?),
        End,
        Call(utf8),
        Call(decode),
        LocalSet(KEY),
        LocalGet(RESULT),
        LocalGet(KEY),
        Call(virtual_call(
            MAP,
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        LocalTee(VALUES),
        RefIsNull,
        If(E),
        StructNewDefault(list),
        LocalTee(VALUES),
        Call(new_list),
        LocalGet(RESULT),
        LocalGet(KEY),
        LocalGet(VALUES),
        Call(virtual_call(
            MAP,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        Drop,
        End,
        LocalGet(VALUES),
        LocalGet(EQ),
        I32Const(0),
        I32LtS,
        If(BlockType::Result(PAYLOAD)),
        Call(concat::word("", l)),
        Else,
        LocalGet(PAIR),
        LocalGet(EQ),
        I32Const(1),
        I32Add,
        Call(virtual_call(
            Builtin::String,
            "substring",
            "(I)Ljava/lang/String;",
            l,
        )?),
        Call(utf8),
        Call(decode),
        End,
        Call(virtual_call(
            Builtin::Collections(Collection::List),
            "add",
            "(Ljava/lang/Object;)Z",
            l,
        )?),
        Drop,
        Br(0),
        End,
        End,
    ]);
    let iter = Builtin::Collections(Collection::Iterator);
    c.extend([
        LocalGet(RESULT),
        Call(virtual_call(MAP, "entrySet", "()Ljava/util/Set;", l)?),
        Call(virtual_call(
            Builtin::Collections(Collection::Set),
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        LocalSet(TOKENS),
        Block(E),
        Loop(E),
        LocalGet(TOKENS),
        Call(virtual_call(iter, "hasNext", "()Z", l)?),
        I32Eqz,
        BrIf(1),
        LocalGet(TOKENS),
        Call(virtual_call(iter, "next", "()Ljava/lang/Object;", l)?),
        LocalTee(PAIR),
        LocalGet(PAIR),
        Call(virtual_call(ENTRY, "getValue", "()Ljava/lang/Object;", l)?),
        Call(static_call(
            class,
            COLLECTIONS,
            "unmodifiableList",
            "(Ljava/util/List;)Ljava/util/List;",
            l,
        )?),
        Call(virtual_call(
            ENTRY,
            "setValue",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        Drop,
        Br(0),
        End,
        End,
        LocalGet(RESULT),
        Call(static_call(
            class,
            COLLECTIONS,
            "unmodifiableMap",
            "(Ljava/util/Map;)Ljava/util/Map;",
            l,
        )?),
        LocalSet(RESULT),
    ]);
    set(class, QUERY_MAP, LocalGet(RESULT), c);
    c.push(LocalGet(RESULT));
    Ok(vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
    ])
}
