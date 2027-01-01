//! Guest DTD objects are mutable. Resolve their fields at the point of use,
//! including for application-defined DTD subclasses and content models.
use super::*;
use t::{ATTR, DTD, ELEMENT, ENTITY, MODEL, TAG};
use unjw_swing::api::{dtd as t, html};
const E: BlockType = BlockType::Empty;
const STR: &str = "java/lang/String";
const VECTOR: &str = "java/util/Vector";
const TABLE: &str = "java/util/Hashtable";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const ADD: &str = "(Ljava/lang/Object;)V";
const CLASS: &str = "java/lang/Integer";
const BOX: &str = "(I)Ljava/lang/Integer;";
const CHARACTERS: &str = "()[C";
const AS_STRING: &str = "([C)Ljava/lang/String;";
const FROM_CHARS: &str =
    "(Ljava/lang/String;ILjava/lang/String;)Ljavax/swing/text/html/parser/Entity;";
const DEF_MODEL: &str = "(ILjava/lang/Object;Ljavax/swing/text/html/parser/ContentModel;)Ljavax/swing/text/html/parser/ContentModel;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let static_method = matches!(
        k,
        "name2type" | "type2name" | "getDTD" | "putDTDHash" | "<clinit>"
    );
    if !static_method || matches!(k, "name2type" | "getDTD" | "putDTDHash") {
        nonnull(0, l, &mut c);
    }
    macro_rules! get {
        ($name:expr,$sig:expr) => {
            field(class, read_slot(l, class, m, n, $name, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put {($name:expr,$sig:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$name,$sig)?)])}}
    macro_rules! vf {
        ($ty:expr,$key:expr,$sig:expr) => {
            l.virtual_call(class, &method($ty, $key, $sig), false)?.0
        };
    }
    macro_rules! call {
        ($ty:expr,$key:expr,$sig:expr) => {
            Call(vf!($ty, $key, $sig))
        };
    }
    macro_rules! stat {
        ($ty:expr,$key:expr,$sig:expr) => {
            Call(l.call(class, &method($ty, $key, $sig), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($ty:expr,$sig:expr,$local:expr $(,$v:expr)*)=>{{
    let ty=l.allocate(class,$ty)?;
    let init=l.construct(class,&method($ty,"<init>",$sig),ty,ty)?.context("HTML DTD constructor")?;
    c.extend([l.new_object(ty),LocalTee($local),$($v,)*Call(init)]);
 }}}
    macro_rules! cache {
        () => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: DTD.into(),
                    name: "cache".into(),
                    descriptor: t::HASH.into(),
                },
                true,
                k == "<clinit>",
            )?
            .index
        };
    }
    match (n, k) {
        (_, "name2type") => {
            let chars = l.classes.load("[C")?;
            c.extend([
                LocalGet(0),
                call!(STR, "toCharArray", CHARACTERS),
                cast(chars),
                I32Const(if n == ATTR {
                    0
                } else if n == ENTITY {
                    1
                } else {
                    2
                }),
                Call(l.import(Import::SwingDtdNumber)),
            ]);
        }
        (ATTR, "type2name") => {
            for (i, key) in t::TYPES[..15].iter().enumerate() {
                c.extend([
                    LocalGet(0),
                    I32Const(i as i32 + 1),
                    I32Eq,
                    If(E),
                    lit!(key),
                    Return,
                    End,
                ]);
            }
            c.push(RefNull(NULL_REF));
        }
        (_, "getName") | (ATTR | ELEMENT | DTD, "toString") => get!("name", t::S),
        (_, "getType") => {
            get!("type", "I");
            if n == ENTITY {
                c.extend([I32Const(65535), I32And]);
            }
        }
        (ENTITY, "<init>") => {
            put!("name", t::S, LocalGet(1));
            put!("type", "I", LocalGet(2));
            put!("data", "[C", LocalGet(3));
        }
        (ENTITY, "getData" | "getString") => {
            get!("data", "[C");
            if k == "getString" {
                c.push(stat!(STR, "valueOf", AS_STRING));
            }
        }
        (ENTITY, "isGeneral" | "isParameter") => {
            get!("type", "I");
            c.extend([
                I32Const(if k == "isGeneral" { 65536 } else { 262144 }),
                I32And,
                I32Eqz,
                I32Eqz,
            ]);
        }
        (ATTR, "<init>") => {
            for (i, (key, sig)) in t::ATTR_FIELDS.iter().enumerate() {
                if i == 0 || d == t::ATTR_CTOR {
                    put!(key, sig, LocalGet(i as u32 + 1));
                }
            }
        }
        (ATTR, "getValue") => get!("value", t::S),
        (ATTR, "getModifier") => get!("modifier", "I"),
        (ATTR, "getNext") => get!("next", t::A),
        (ATTR, "getValues") => {
            get!("values", t::VEC);
            c.extend([
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
            ]);
            get!("values", t::VEC);
            c.extend([call!(VECTOR, "elements", "()Ljava/util/Enumeration;"), End]);
        }
        (ELEMENT, "<init>") => {
            put!("name", t::S, LocalGet(1));
            put!("index", "I", LocalGet(2));
            put!("type", "I", I32Const(19));
        }
        (ELEMENT, "getIndex") => get!("index", "I"),
        (ELEMENT, "getAttributes") => get!("atts", t::A),
        (ELEMENT, "getContent") => get!("content", t::M),
        (ELEMENT, "omitStart") => get!("oStart", "Z"),
        (ELEMENT, "omitEnd") => get!("oEnd", "Z"),
        (ELEMENT, "isEmpty") => {
            get!("type", "I");
            c.extend([I32Const(17), I32Eq]);
        }
        (ELEMENT, "getAttribute" | "getAttributeByValue") => {
            let id = l.classes.load(ATTR)?;
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("atts", t::A);
            c.extend([
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                RefIsNull,
                BrIf(1),
            ]);
            if k == "getAttribute" {
                field(id, read_slot(l, class, m, ATTR, "name", t::S)?, 2, &mut c);
                c.extend([LocalGet(1), call!(STR, "equals", "(Ljava/lang/Object;)Z")]);
            } else {
                field(
                    id,
                    read_slot(l, class, m, ATTR, "values", t::VEC)?,
                    2,
                    &mut c,
                );
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(0),
                    Else,
                    LocalGet(3),
                    LocalGet(1),
                    call!(VECTOR, "contains", "(Ljava/lang/Object;)Z"),
                    End,
                ]);
            }
            c.extend([If(E), LocalGet(2), Return, End]);
            field(id, read_slot(l, class, m, ATTR, "next", t::A)?, 2, &mut c);
            c.extend([LocalSet(2), Br(0), End, End, RefNull(NULL_REF)]);
        }
        (TAG, "<init>") => {
            let tmp = if d.contains(";Z)") { 3 } else { 2 };
            locals.push(PAYLOAD);
            put!("elem", t::ELEM, LocalGet(1));
            if tmp == 3 {
                put!("fictional", "Z", LocalGet(2));
            }
            c.extend([
                LocalGet(1),
                call!(ELEMENT, "getName", t::TO_STRING),
                stat!(html::HTML, "getTag", html::GET_TAG),
                LocalTee(tmp),
                RefIsNull,
                If(E),
            ]);
            new!(
                html::UNKNOWN,
                html::INIT,
                tmp,
                LocalGet(1),
                call!(ELEMENT, "getName", t::TO_STRING)
            );
            c.push(End);
            put!("htmlTag", html::TAG_TYPE, LocalGet(tmp));
        }
        (TAG, "getElement") => get!("elem", t::ELEM),
        (TAG, "fictional") => get!("fictional", "Z"),
        (TAG, "getHTMLTag" | "breaksFlow" | "isPreformatted") => {
            get!("htmlTag", html::TAG_TYPE);
            if k != "getHTMLTag" {
                c.push(call!(html::TAG, k, d));
            }
        }
        (MODEL, "<init>") => {
            if d != "()V" {
                if d.starts_with("(I") {
                    put!("type", "I", LocalGet(1));
                    put!("content", t::OBJ, LocalGet(2));
                    if d == t::MODEL_CTOR {
                        put!("next", t::M, LocalGet(3));
                    }
                } else {
                    put!("content", t::OBJ, LocalGet(1));
                }
            }
        }
        (MODEL, _) => {
            let op = match k {
                "empty" => 0,
                "first" if d.ends_with("Z") => 1,
                "first" => 2,
                "getElements" => 3,
                "toString" => 4,
                _ => bail!("unknown HTML content model method {m:?}"),
            };
            let chars = l.classes.load("[C")?;
            c.extend([
                LocalGet(0),
                if matches!(op, 1 | 3) {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                I32Const(op),
            ]);
            for (key, sig) in [("type", "I"), ("content", t::OBJ), ("next", t::M)] {
                c.push(I32Const(read_slot(l, class, m, MODEL, key, sig)? as i32));
            }
            c.extend([
                I32Const(0),
                l.new_array(chars),
                RefFunc(vf!(VECTOR, "addElement", ADD)),
                RefFunc(vf!("java/lang/Object", "toString", t::TO_STRING)),
                RefFunc(vf!(STR, "toCharArray", CHARACTERS)),
                Call(l.import(Import::SwingDtdModel)),
            ]);
            if op < 2 {
                c.push(Drop);
            } else if op == 3 {
                c.extend([Drop, Drop]);
            } else {
                locals.push(PAYLOAD);
                c.extend([LocalSet(1), Drop, LocalGet(1)]);
                if op == 4 {
                    c.push(stat!(STR, "valueOf", AS_STRING));
                }
            }
        }
        (DTD, "<clinit>") => {
            locals.push(PAYLOAD);
            new!(TABLE, "()V", 0);
            c.extend([LocalGet(0), GlobalSet(cache!())]);
        }
        (DTD, "putDTDHash") => c.extend([
            Call(l.initialize(class)),
            GlobalGet(cache!()),
            LocalGet(0),
            LocalGet(1),
            call!(TABLE, "put", PUT),
            Drop,
        ]),
        (DTD, "getDTD") => {
            locals.push(PAYLOAD);
            let locale = "java/util/Locale";
            let ty = l.classes.load(locale)?;
            let root = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: locale.into(),
                        name: "ROOT".into(),
                        descriptor: "Ljava/util/Locale;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                Call(l.initialize(class)),
                LocalGet(0),
                Call(l.initialize(ty)),
                GlobalGet(root),
                call!(STR, "toLowerCase", "(Ljava/util/Locale;)Ljava/lang/String;"),
                LocalSet(0),
                GlobalGet(cache!()),
                LocalGet(0),
                call!(TABLE, "get", GET),
                LocalTee(1),
                RefIsNull,
                If(E),
            ]);
            new!(DTD, "(Ljava/lang/String;)V", 1, LocalGet(0));
            c.extend([End, LocalGet(1)]);
        }
        (DTD, "<init>") => {
            locals.push(PAYLOAD);
            put!("name", t::S, LocalGet(1));
            new!(VECTOR, "()V", 2);
            put!("elements", t::VEC, LocalGet(2));
            for key in ["elementHash", "entityHash"] {
                new!(TABLE, "()V", 2);
                put!(key, t::HASH, LocalGet(2));
            }
            for key in t::ELEMENTS {
                let name = if key == "pcdata" { "#pcdata" } else { key };
                put!(
                    key,
                    t::ELEM,
                    LocalGet(0),
                    lit!(name),
                    call!(DTD, "getElement", t::ELEM_BY_NAME)
                );
            }
            for (key, ch) in [("#RE", 13), ("#RS", 10), ("#SPACE", 32)] {
                c.extend([
                    LocalGet(0),
                    lit!(key),
                    I32Const(65536),
                    I32Const(ch),
                    call!(DTD, "defEntity", t::CHAR_DEF),
                    Drop,
                ]);
            }
            c.extend([
                LocalGet(0),
                lit!("unknown"),
                I32Const(17),
                I32Const(0),
                I32Const(1),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                call!(DTD, "defineElement", t::DEF),
                Drop,
            ]);
        }
        (DTD, "getElement") if d.starts_with("(I") => {
            get!("elements", t::VEC);
            c.extend([
                LocalGet(1),
                call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
            ]);
        }
        (DTD, "getElement") => {
            locals.extend([PAYLOAD, ValType::I32]);
            get!("elementHash", t::HASH);
            c.extend([
                LocalGet(1),
                call!(TABLE, "get", GET),
                LocalTee(2),
                RefIsNull,
                If(E),
            ]);
            get!("elements", t::VEC);
            c.extend([call!(VECTOR, "size", "()I"), LocalSet(3)]);
            new!(ELEMENT, t::ELEM_CTOR, 2, LocalGet(1), LocalGet(3));
            get!("elements", t::VEC);
            c.extend([LocalGet(2), call!(VECTOR, "addElement", ADD)]);
            get!("elementHash", t::HASH);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(TABLE, "put", PUT),
                Drop,
                End,
                LocalGet(2),
            ]);
        }
        (DTD, "getEntity") => {
            get!("entityHash", t::HASH);
            c.push(LocalGet(1));
            if d.starts_with("(I") {
                c.push(stat!(CLASS, "valueOf", BOX));
            }
            c.push(call!(TABLE, "get", GET));
        }
        (DTD, "defEntity") => {
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2), LocalGet(3)]);
            if d == t::CHAR_DEF {
                let chars = l.classes.load("[C")?;
                c.push(ArrayNewFixed {
                    array_type_index: chars,
                    array_size: 1,
                });
            } else {
                c.push(call!(STR, "toCharArray", CHARACTERS));
            }
            c.push(call!(DTD, "defineEntity", t::ENTITY_DEF));
        }
        (DTD, "defineEntity") => {
            locals.push(PAYLOAD);
            let chars = l.classes.load("[C")?;
            get!("entityHash", t::HASH);
            c.extend([
                LocalGet(1),
                call!(TABLE, "get", GET),
                LocalTee(4),
                RefIsNull,
                If(E),
            ]);
            new!(
                ENTITY,
                t::ENTITY_CTOR,
                4,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3)
            );
            get!("entityHash", t::HASH);
            c.extend([
                LocalGet(1),
                LocalGet(4),
                call!(TABLE, "put", PUT),
                Drop,
                LocalGet(2),
                I32Const(65537),
                I32Eq,
                LocalGet(2),
                I32Const(65547),
                I32Eq,
                I32Or,
                If(E),
                LocalGet(3),
                cast(chars),
                ArrayLen,
                I32Const(1),
                I32Eq,
                If(E),
            ]);
            get!("entityHash", t::HASH);
            c.extend([
                LocalGet(3),
                cast(chars),
                I32Const(0),
                ArrayGetU(chars),
                stat!(CLASS, "valueOf", BOX),
                LocalGet(4),
                call!(TABLE, "put", PUT),
                Drop,
                End,
                End,
                End,
                LocalGet(4),
            ]);
        }
        (DTD, "defineElement" | "defineAttributes") => {
            let id = l.classes.load(ELEMENT)?;
            let tmp = if k == "defineElement" { 9 } else { 3 };
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(DTD, "getElement", t::ELEM_BY_NAME),
                LocalSet(tmp),
            ]);
            for (i, (key, sig)) in t::ELEM_FIELDS.iter().enumerate() {
                if tmp == 3 && *key != "atts" {
                    continue;
                }
                c.extend([
                    LocalGet(tmp),
                    cast(id),
                    LocalGet(if tmp == 3 { 2 } else { i as u32 + 2 }),
                    store(id, slot(l, class, m, ELEMENT, key, sig)?),
                ]);
            }
            if tmp == 9 {
                c.push(LocalGet(9));
            }
        }
        (DTD, "defElement") => {
            let strings = l.classes.load("[Ljava/lang/String;")?;
            let bits = "java/util/BitSet";
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            for (src, dst) in [(6, 9), (7, 10)] {
                c.extend([
                    LocalGet(src),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(src),
                    cast(strings),
                    ArrayLen,
                    If(E),
                ]);
                new!(bits, "()V", dst);
                c.extend([
                    I32Const(0),
                    LocalSet(11),
                    Block(E),
                    Loop(E),
                    LocalGet(11),
                    LocalGet(src),
                    cast(strings),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(src),
                    cast(strings),
                    LocalGet(11),
                    ArrayGet(strings),
                    LocalTee(12),
                    call!(STR, "length", "()I"),
                    If(E),
                    LocalGet(dst),
                    LocalGet(0),
                    LocalGet(12),
                    call!(DTD, "getElement", t::ELEM_BY_NAME),
                    call!(ELEMENT, "getIndex", "()I"),
                    call!(bits, "set", "(I)V"),
                    End,
                    LocalGet(11),
                    I32Const(1),
                    I32Add,
                    LocalSet(11),
                    Br(0),
                    End,
                    End,
                    End,
                    End,
                ]);
            }
            c.extend((0..6).map(LocalGet));
            c.extend([
                LocalGet(9),
                LocalGet(10),
                LocalGet(8),
                call!(DTD, "defineElement", t::DEF),
            ]);
        }
        (DTD, "defAttributeList") => {
            let tokens = "java/util/StringTokenizer";
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([LocalGet(5), RefIsNull, I32Eqz, If(E)]);
            new!(VECTOR, "()V", 7);
            new!(
                tokens,
                "(Ljava/lang/String;Ljava/lang/String;)V",
                8,
                LocalGet(5),
                lit!("|")
            );
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(8),
                call!(tokens, "hasMoreTokens", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(7),
                LocalGet(8),
                call!(tokens, "nextToken", t::TO_STRING),
                call!(VECTOR, "addElement", ADD),
                Br(0),
                End,
                End,
                End,
            ]);
            new!(
                ATTR,
                t::ATTR_CTOR,
                8,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(7),
                LocalGet(6)
            );
            c.push(LocalGet(8));
        }
        (DTD, "defContentModel") => {
            locals.push(PAYLOAD);
            new!(
                MODEL,
                t::MODEL_CTOR,
                4,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3)
            );
            c.push(LocalGet(4));
        }
        (DTD, "readAttribute") => {
            locals.push(PAYLOAD);
            new!(
                ATTR,
                t::ATTR_CTOR,
                7,
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6)
            );
            c.push(LocalGet(7));
        }
        (DTD, "readNames") => {
            let id = l.classes.load("[Ljava/lang/String;")?;
            c.extend([LocalGet(1), l.new_array(id)]);
        }
        (DTD, "readVector") => {
            locals.push(PAYLOAD);
            new!(VECTOR, "()V", 1);
            c.push(LocalGet(1));
        }
        (DTD, "read") => {
            let input = "java/io/DataInputStream";
            c.extend([
                LocalGet(0),
                LocalGet(1),
                RefFunc(vf!(input, "readInt", "()I")),
                RefFunc(vf!(input, "readByte", "()B")),
                RefFunc(vf!(input, "readShort", "()S")),
                RefFunc(vf!(input, "readUTF", t::TO_STRING)),
                RefFunc(vf!(DTD, "defEntity", FROM_CHARS)),
                RefFunc(vf!(DTD, "getElement", t::ELEM_BY_NAME)),
                RefFunc(vf!(DTD, "defContentModel", DEF_MODEL)),
                RefFunc(vf!(DTD, "defElement", t::DEF_SHORT)),
                RefFunc(vf!(DTD, "readAttribute", t::ATTR_FACTORY)),
                RefFunc(vf!(DTD, "readNames", "(I)[Ljava/lang/String;")),
                RefFunc(vf!(DTD, "readVector", "()Ljava/util/Vector;")),
                RefFunc(vf!(VECTOR, "addElement", ADD)),
                Call(l.import(Import::SwingDtdRead)),
                I32Eqz,
                If(E),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IOException),
                lit!("bad bdtd"),
                &mut c,
            );
            c.push(End);
        }
        _ => bail!("unknown DTD method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
