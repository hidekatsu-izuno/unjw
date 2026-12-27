//! MediaType values, case-insensitive parameter maps and header delegates.
use super::*;
const TOKEN: &str = "[a-zA-Z0-9!#$%&'*+.^_\x60|~-]+";
const MATCH: &str = "(Ljava/lang/String;)Z";
const REPLACE: &str = "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;";
const MAP: &str = "java/util/Map";
const TREE: &str = "java/util/TreeMap";
const COLLECTIONS: &str = "java/util/Collections";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const HEADER: &str = "jakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate";
const MAP_CTOR: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/util/Map;)V";
macro_rules! types {
    ($($field:literal => ($kind:literal,$sub:literal)),+ $(,)?) => {
        pub(super) const FIELDS:&[&str]=&[$($field),+];
        fn parts(name:&str)->(&'static str,&'static str){match name {$($field=>($kind,$sub)),+, _=>unreachable!()}}
    }
}
types! {
"WILDCARD_TYPE"=>("*","*"),
"APPLICATION_XML_TYPE"=>("application","xml"),
"APPLICATION_ATOM_XML_TYPE"=>("application","atom+xml"),
"APPLICATION_XHTML_XML_TYPE"=>("application","xhtml+xml"),
"APPLICATION_SVG_XML_TYPE"=>("application","svg+xml"),
"APPLICATION_JSON_TYPE"=>("application","json"),
"APPLICATION_FORM_URLENCODED_TYPE"=>("application","x-www-form-urlencoded"),
"MULTIPART_FORM_DATA_TYPE"=>("multipart","form-data"),
"APPLICATION_OCTET_STREAM_TYPE"=>("application","octet-stream"),
"TEXT_PLAIN_TYPE"=>("text","plain"),
"TEXT_XML_TYPE"=>("text","xml"),
"TEXT_HTML_TYPE"=>("text","html"),
"SERVER_SENT_EVENTS_TYPE"=>("text","event-stream"),
"APPLICATION_JSON_PATCH_JSON_TYPE"=>("application","json-patch+json"),
"APPLICATION_MERGE_PATCH_JSON_TYPE"=>("application","merge-patch+json"),
}
pub(super) fn constant<R: Read + Seek>(
    name: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (a, b) = parts(name);
    c.extend([
        literal(a, l),
        literal(b, l),
        Call(static_call(
            id,
            builtin(COLLECTIONS),
            "emptyMap",
            "()Ljava/util/Map;",
            l,
        )?),
        StructNew(l.builtin_instance(builtin(MEDIA))),
    ]);
    Ok(())
}
fn map<R: Read + Seek>(
    id: u32,
    temp: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let (ty, init) = constructor(id, builtin(TREE), "(Ljava/util/Comparator;)V", l)?;
    let order = l.object_constant(Builtin::String, "CASE_INSENSITIVE_ORDER");
    c.extend([
        StructNewDefault(ty),
        LocalTee(temp),
        Call(l.initialize(order.owner)),
        GlobalGet(order.index),
        Call(init),
    ]);
    Ok(())
}
fn init<R: Read + Seek>(
    id: u32,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let with = desc.starts_with("(Ljava/lang/String;)L");
    let count = desc.split_once(')').unwrap().0.matches(';').count() as u32;
    let temp = count + 1;
    if !with {
        for i in 0..2 {
            if count == 0 {
                put(id, i, [literal("*", l)], c);
            } else {
                put(
                    id,
                    i,
                    [
                        LocalGet(i + 1),
                        RefIsNull,
                        If(REF),
                        literal("*", l),
                        Else,
                        LocalGet(i + 1),
                        End,
                    ],
                    c,
                );
            }
        }
    }
    map(id, temp, l, c)?;
    let insert = virtual_call(builtin(MAP), "put", PUT, l)?;
    if with || desc == MAP_CTOR {
        let iter = builtin("java/util/Iterator");
        let entry = builtin("java/util/Map$Entry");
        if with {
            get(id, 2, 0, c);
        } else {
            c.push(LocalGet(3));
        }
        c.extend([
            LocalTee(temp + 1),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(temp + 1),
            Call(virtual_call(
                builtin(MAP),
                "entrySet",
                "()Ljava/util/Set;",
                l,
            )?),
            Call(virtual_call(
                builtin("java/util/Set"),
                "iterator",
                "()Ljava/util/Iterator;",
                l,
            )?),
            LocalSet(temp + 1),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(temp + 1),
            Call(virtual_call(iter, "hasNext", "()Z", l)?),
            I32Eqz,
            BrIf(1),
            LocalGet(temp),
            LocalGet(temp + 1),
            Call(virtual_call(iter, "next", NO_ARGS, l)?),
            LocalTee(temp + 2),
            Call(virtual_call(entry, "getKey", NO_ARGS, l)?),
            Call(virtual_call(Builtin::String, "toLowerCase", STR, l)?),
            LocalGet(temp + 2),
            Call(virtual_call(entry, "getValue", NO_ARGS, l)?),
            Call(insert),
            Drop,
            Br(0),
            End,
            End,
            End,
        ]);
    }
    if with || count == 3 && desc != MAP_CTOR {
        c.extend([
            LocalGet(count),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(count),
            Call(virtual_call(Builtin::String, "isEmpty", "()Z", l)?),
            I32Eqz,
            If(EMPTY),
            LocalGet(temp),
            literal("charset", l),
            LocalGet(count),
            Call(insert),
            Drop,
            End,
            End,
        ]);
    }
    let freeze = static_call(
        id,
        builtin(COLLECTIONS),
        "unmodifiableMap",
        "(Ljava/util/Map;)Ljava/util/Map;",
        l,
    )?;
    if with {
        get(id, 0, 0, c);
        get(id, 1, 0, c);
        c.extend([
            LocalGet(temp),
            Call(freeze),
            StructNew(l.builtin_instance(builtin(MEDIA))),
        ]);
    } else {
        put(id, 2, [LocalGet(temp), Call(freeze)], c);
    }
    Ok(vec![PAYLOAD; 3])
}
fn header<R: Read + Seek>(
    parse: bool,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let slot = crate::wasm::bytecode::rest::delegate::is_default(id, l, c)?;
    let (op, desc) = if parse {
        ("fromString", "(Ljava/lang/String;)Ljava/lang/Object;")
    } else {
        ("toString", "(Ljava/lang/Object;)Ljava/lang/String;")
    };
    c.extend([
        I32Eqz,
        If(EMPTY),
        GlobalGet(slot),
        Call(l.class_mirror(id).1),
        Call(virtual_call(
            builtin(DELEGATE),
            "createHeaderDelegate",
            "(Ljava/lang/Class;)Ljakarta/ws/rs/ext/RuntimeDelegate$HeaderDelegate;",
            l,
        )?),
        LocalGet(0),
        Call(virtual_call(builtin(HEADER), op, desc, l)?),
        Return,
        End,
    ]);
    if parse {
        return parse_header(id, l, c);
    }
    get(id, 0, 0, c);
    c.push(literal("/", l));
    get(id, 1, 0, c);
    c.extend([Call(l.concatenate_strings(3)), LocalSet(1)]);
    get(id, 2, 0, c);
    let iter = builtin("java/util/Iterator");
    let entry = builtin("java/util/Map$Entry");
    c.extend([
        Call(virtual_call(
            builtin(MAP),
            "entrySet",
            "()Ljava/util/Set;",
            l,
        )?),
        Call(virtual_call(
            builtin("java/util/Set"),
            "iterator",
            "()Ljava/util/Iterator;",
            l,
        )?),
        LocalSet(2),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(2),
        Call(virtual_call(iter, "hasNext", "()Z", l)?),
        I32Eqz,
        BrIf(1),
        LocalGet(1),
        literal(";", l),
        LocalGet(2),
        Call(virtual_call(iter, "next", NO_ARGS, l)?),
        LocalTee(3),
        Call(virtual_call(entry, "getKey", NO_ARGS, l)?),
        literal("=", l),
        LocalGet(3),
        Call(virtual_call(entry, "getValue", NO_ARGS, l)?),
        LocalTee(4),
        literal(TOKEN, l),
        Call(virtual_call(Builtin::String, "matches", MATCH, l)?),
        If(REF),
        LocalGet(4),
        Else,
        literal("\"", l),
        LocalGet(4),
        literal(r#"(["\\])"#, l),
        literal(r"\\$1", l),
        Call(virtual_call(Builtin::String, "replaceAll", REPLACE, l)?),
        literal("\"", l),
        Call(l.concatenate_strings(3)),
        End,
        Call(l.concatenate_strings(5)),
        LocalSet(1),
        Br(0),
        End,
        End,
        LocalGet(1),
    ]);
    Ok(vec![PAYLOAD; 4])
}
pub(super) fn emit<R: Read + Seek>(
    name: &str,
    desc: &str,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    match name {
        "<init>" | "withCharset" => return init(id, desc, l, c),
        "valueOf" | "toString" => return header(name == "valueOf", id, l, c),
        "getType" => get(id, 0, 0, c),
        "getSubtype" => get(id, 1, 0, c),
        "getParameters" => get(id, 2, 0, c),
        "isWildcardType" | "isWildcardSubtype" => {
            get(id, u32::from(name == "isWildcardSubtype"), 0, c);
            c.extend([literal("*", l), Call(l.string_equals())]);
        }
        "equals" | "isCompatible" => {
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(id)),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
            ]);
            for i in 0..2 {
                get(id, i, 0, c);
                get(id, i, 1, c);
                c.push(Call(virtual_call(
                    Builtin::String,
                    "equalsIgnoreCase",
                    "(Ljava/lang/String;)Z",
                    l,
                )?));
                if name == "isCompatible" {
                    for arg in 0..2 {
                        get(id, i, arg, c);
                        c.extend([literal("*", l), Call(l.string_equals()), I32Or]);
                    }
                }
                c.extend([I32Eqz, If(EMPTY), I32Const(0), Return, End]);
            }
            if name == "equals" {
                get(id, 2, 0, c);
                get(id, 2, 1, c);
                c.push(Call(virtual_call(
                    builtin(MAP),
                    "equals",
                    "(Ljava/lang/Object;)Z",
                    l,
                )?));
            } else {
                c.push(I32Const(1));
            }
        }
        "hashCode" => {
            for i in 0..2 {
                get(id, i, 0, c);
                c.push(Call(virtual_call(Builtin::String, "toLowerCase", STR, l)?));
            }
            get(id, 2, 0, c);
            c.extend([
                ArrayNewFixed {
                    array_type_index: l.classes.load("[Ljava/lang/Object;")?,
                    array_size: 3,
                },
                Call(static_call(
                    id,
                    Builtin::Objects,
                    "hash",
                    "([Ljava/lang/Object;)I",
                    l,
                )?),
            ]);
        }
        _ => anyhow::bail!("unexpected MediaType method {name}"),
    }
    Ok(vec![])
}
// Split only on unquoted semicolons. Locals 1..5 hold map, type, subtype,
// parameter name and value. Locals 6..11 hold cursor, start, length, '='
// position, quote state and the current UTF-16 unit.
fn parse_header<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let string = Builtin::String;
    let trim = virtual_call(string, "trim", STR, l)?;
    let length = virtual_call(string, "length", "()I", l)?;
    let sub = virtual_call(string, "substring", "(II)Ljava/lang/String;", l)?;
    let ch = virtual_call(string, "charAt", "(I)C", l)?;
    let lower = virtual_call(string, "toLowerCase", STR, l)?;
    let invalid = |c: &mut Vec<W<'static>>, l: &mut Linker<R>| {
        c.push(If(EMPTY));
        throw(Builtin::IllegalArgumentException, l, c);
        c.push(End);
    };
    c.extend([LocalGet(0), RefIsNull]);
    invalid(c, l);
    let matches = virtual_call(string, "matches", MATCH, l)?;
    c.extend([LocalGet(0), literal(r"[^\r\n]*", l), Call(matches), I32Eqz]);
    invalid(c, l);
    map(id, 1, l, c)?;
    c.extend([
        LocalGet(0),
        Call(trim),
        LocalTee(0),
        Call(length),
        LocalTee(8),
        I32Eqz,
    ]);
    invalid(c, l);
    c.extend([
        I32Const(-1),
        LocalSet(9),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(6),
        LocalGet(8),
        I32GtU,
        BrIf(1),
        LocalGet(6),
        LocalGet(8),
        I32Eq,
        If(BlockType::Result(ValType::I32)),
        I32Const(59),
        Else,
        LocalGet(0),
        LocalGet(6),
        Call(ch),
        End,
        LocalSet(11),
        LocalGet(10),
        LocalGet(11),
        I32Const(92),
        I32Eq,
        I32And,
        If(EMPTY),
        LocalGet(6),
        I32Const(2),
        I32Add,
        LocalSet(6),
        Br(1),
        End,
        LocalGet(11),
        I32Const(34),
        I32Eq,
        If(EMPTY),
        LocalGet(10),
        I32Eqz,
        LocalSet(10),
        End,
        LocalGet(10),
        I32Eqz,
        If(EMPTY),
        LocalGet(11),
        LocalGet(7),
        I32Eqz,
        If(BlockType::Result(ValType::I32)),
        I32Const(47),
        Else,
        I32Const(61),
        End,
        I32Eq,
        LocalGet(9),
        I32Const(-1),
        I32Eq,
        I32And,
        If(EMPTY),
        LocalGet(6),
        LocalSet(9),
        End,
        LocalGet(11),
        I32Const(59),
        I32Eq,
        If(EMPTY),
        LocalGet(7),
        I32Eqz,
        LocalGet(6),
        I32Const(1),
        I32Eq,
        I32And,
        LocalGet(0),
        I32Const(0),
        Call(ch),
        I32Const(42),
        I32Eq,
        I32And,
        If(EMPTY),
        literal("*", l),
        LocalSet(2),
        literal("*", l),
        LocalSet(3),
        Else,
        LocalGet(9),
        LocalGet(7),
        I32LeS,
        LocalGet(9),
        I32Const(1),
        I32Add,
        LocalGet(6),
        I32GeS,
        I32Or,
    ]);
    invalid(c, l);
    c.extend([
        LocalGet(0),
        LocalGet(7),
        LocalGet(9),
        Call(sub),
        Call(trim),
        Call(lower),
        LocalSet(4),
        LocalGet(0),
        LocalGet(9),
        I32Const(1),
        I32Add,
        LocalGet(6),
        Call(sub),
        Call(trim),
        LocalSet(5),
        LocalGet(4),
        literal(TOKEN, l),
        Call(matches),
        I32Eqz,
    ]);
    invalid(c, l);
    c.extend([
        LocalGet(7),
        I32Eqz,
        If(EMPTY),
        LocalGet(5),
        literal(TOKEN, l),
        Call(matches),
        I32Eqz,
    ]);
    invalid(c, l);
    c.extend([
        LocalGet(4),
        LocalSet(2),
        LocalGet(5),
        Call(lower),
        LocalSet(3),
        Else,
        LocalGet(5),
        literal(TOKEN, l),
        Call(matches),
        I32Eqz,
        If(EMPTY),
        LocalGet(5),
        literal(r#""(?:[^"\\]|\\.)*""#, l),
        Call(matches),
        I32Eqz,
    ]);
    invalid(c, l);
    c.extend([
        LocalGet(5),
        I32Const(1),
        LocalGet(5),
        Call(length),
        I32Const(1),
        I32Sub,
        Call(sub),
        literal(r"\\(.)", l),
        literal("$1", l),
        Call(virtual_call(string, "replaceAll", REPLACE, l)?),
        LocalSet(5),
        End,
        LocalGet(1),
        LocalGet(4),
        LocalGet(5),
        Call(virtual_call(builtin(MAP), "put", PUT, l)?),
        Drop,
        End,
        End,
        I32Const(-1),
        LocalSet(9),
        LocalGet(6),
        I32Const(1),
        I32Add,
        LocalSet(7),
        End,
        End,
        LocalGet(6),
        I32Const(1),
        I32Add,
        LocalSet(6),
        Br(0),
        End,
        End,
        LocalGet(10),
    ]);
    invalid(c, l);
    c.extend([
        LocalGet(2),
        LocalGet(3),
        LocalGet(1),
        Call(static_call(
            id,
            builtin(COLLECTIONS),
            "unmodifiableMap",
            "(Ljava/util/Map;)Ljava/util/Map;",
            l,
        )?),
        StructNew(l.builtin_instance(builtin(MEDIA))),
    ]);
    let mut locals = vec![PAYLOAD; 5];
    locals.extend([ValType::I32; 6]);
    Ok(locals)
}
