//! Resolve name bindings once at startup. Globally bound chains use the original sorted list.
use super::*;

pub(super) fn index<R: Read + Seek>(
    id: u32,
    api: &str,
    slot: u32,
    selected: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let targets = contracts::bound_providers(api, l)?;
    if targets.is_empty() {
        return Ok(());
    }
    // start() has finished registering all routes. Reuse the emptied
    // registration map and the route discovery scratch locals. A null key
    // covers failures before route selection (e.g. a mapped 404 response).
    const LIST: &str = "java/util/ArrayList";
    const ENTRY: &str = "java/util/Map$Entry";
    const ITER: &str = "java/util/Iterator";
    let iter = v(
        "java/lang/Iterable",
        "iterator",
        "()Ljava/util/Iterator;",
        l,
    )?;
    let (list, init) = constructor(id, builtin(LIST), "()V", l)?;
    c.extend([
        LocalGet(selected),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(1),
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        LocalSet(11),
        LocalGet(7),
        v("java/util/Map", "entrySet", "()Ljava/util/Set;", l)?,
        iter.clone(),
        LocalSet(9),
        Block(E),
        Loop(E),
        LocalGet(9),
        v(ITER, "hasNext", "()Z", l)?,
        If(E),
        LocalGet(9),
        v(ITER, "next", OBJ, l)?,
        LocalTee(10),
        v(ENTRY, "getKey", OBJ, l)?,
        LocalSet(12),
        LocalGet(10),
        v(ENTRY, "getValue", OBJ, l)?,
    ]);
    if !injection::routes(l)?.is_empty() {
        let objects = l.classes.load("[Ljava/lang/Object;")?;
        c.extend([cast(objects), I32Const(0), ArrayGet(objects)]);
    }
    c.extend([
        LocalSet(10),
        // The declaring class can be a superclass. Bind the class or
        // singleton that was actually registered for this route.
        LocalGet(8),
        LocalGet(12),
        v(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;", l)?,
        LocalTee(18),
    ]);
    let class = l.classes.load_builtin(builtin(CLASS));
    l.type_test(class, c);
    c.extend([
        I32Eqz,
        If(E),
        LocalGet(18),
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        LocalSet(18),
        End,
        Else,
        NULL,
        LocalSet(10),
        NULL,
        LocalSet(12),
        End,
        LocalGet(selected),
        iter,
        LocalSet(13),
        NULL,
        LocalSet(14),
        Block(E),
        Loop(E),
        LocalGet(13),
        v(ITER, "hasNext", "()Z", l)?,
        I32Eqz,
        BrIf(1),
        LocalGet(13),
        v(ITER, "next", OBJ, l)?,
        LocalTee(15),
        v("java/lang/Object", "getClass", "()Ljava/lang/Class;", l)?,
        v(CLASS, "getName", STR, l)?,
        LocalSet(19), // route discovery has finished using this scratch slot
    ]);
    for (name, bindings) in targets.iter() {
        c.extend([LocalGet(19), lit(name, l), Call(l.string_equals()), If(E)]);
        for binding in bindings {
            let ty = l.classes.load(binding)?;
            let mirror = Call(l.class_mirror(ty).1);
            let get = "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;";
            c.push(LocalGet(11));
            c.extend([
                mirror.clone(),
                v(CLASS, "getAnnotation", get, l)?,
                RefIsNull,
                If(E),
                LocalGet(10),
                RefIsNull,
                BrIf(2),
                LocalGet(10),
                mirror.clone(),
                v(METHOD, "getAnnotation", get, l)?,
                RefIsNull,
                LocalGet(18),
                mirror,
                v(CLASS, "getAnnotation", get, l)?,
                RefIsNull,
                I32And,
                BrIf(2),
                End,
            ]);
        }
        c.push(End);
    }
    c.extend([
        LocalGet(14),
        RefIsNull,
        If(E),
        StructNewDefault(list),
        LocalTee(14),
        Call(init),
        End,
        LocalGet(14),
        LocalGet(15),
        v(LIST, "add", "(Ljava/lang/Object;)Z", l)?,
        Drop,
        Br(0),
        End,
        End,
        LocalGet(14),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(slot),
        LocalGet(12),
        // A fully matched route can share the original, immutable list.
        LocalGet(14),
        v(LIST, "size", "()I", l)?,
        LocalGet(selected),
        v(LIST, "size", "()I", l)?,
        I32Eq,
        If(BlockType::Result(PAYLOAD)),
        LocalGet(selected),
        Else,
        LocalGet(14),
        End,
        v(
            MAP,
            "put",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?,
        Drop,
        End,
        LocalGet(12),
        RefIsNull,
        I32Eqz,
        BrIf(0),
        End,
        End,
        LocalGet(slot),
        LocalSet(selected),
        End,
    ]);
    Ok(())
}

// Only the iterator is request-local. No annotation lookup or list copy
// is necessary when a request reaches the reader or writer.
pub(super) fn prepare<R: Read + Seek>(
    id: u32,
    slot: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let api = match slot {
        WRITE_CHAIN => Some(WRITE),
        READ_CHAIN => Some(READ),
        12 => Some(filters::FILTER),
        13 => Some(outgoing::FILTER),
        filters::EARLY => None,
        _ => unreachable!(),
    };
    field(id, slot, 0, c);
    // index() stores a map for every non-null name-bound chain. Otherwise
    // the field holds the original list, including pre-matching filters.
    if let Some(api) = api
        && !contracts::bound_providers(api, l)?.is_empty()
    {
        c.extend([
            LocalTee(ACTIVE_CHAIN),
            RefIsNull,
            If(BlockType::Result(PAYLOAD)),
            NULL,
            Else,
            LocalGet(ACTIVE_CHAIN),
            LocalGet(3),
            RefIsNull,
            If(BlockType::Result(PAYLOAD)),
            NULL,
            Else,
            LocalGet(2),
            End,
            v(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;", l)?,
            End,
        ]);
    }
    c.extend([
        LocalTee(ACTIVE_CHAIN),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(ACTIVE_CHAIN),
        v(
            "java/lang/Iterable",
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?,
        LocalSet(ACTIVE_CHAIN),
        End,
    ]);
    Ok(())
}
