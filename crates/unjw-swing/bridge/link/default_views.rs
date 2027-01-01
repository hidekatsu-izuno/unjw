//! Overlay the application defaults on the theme without resolving LazyValues.
//! Mutations through entries and iterators always go to the live owner.
use super::*;
use unjw_swing::api::{
    default_views as v,
    defaults::{LAYERS, PUT, TABLES},
    laf::DEFAULTS,
    lazy_defaults::LOOKUP,
};
const HASH: &str = "java/util/HashMap";
const RAW: &str = "java/util/Hashtable";
const MAP: &str = "java/util/Map";
const SET: &str = "java/util/Set";
const ITER: &str = "java/util/Iterator";
const ENTRY: &str = "java/util/Map$Entry";
const SIMPLE: &str = "java/util/AbstractMap$SimpleEntry";
const STR: &str = "java/lang/String";
const E: BlockType = BlockType::Empty;
const R: BlockType = BlockType::Result(PAYLOAD);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, MAP | SET | ITER | ENTRY | "java/util/Enumeration"),
                )?
                .0,
            )
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! owner {
        () => {
            get!("owner", v::OWNER)
        };
    }
    macro_rules! set_owner {
        ($id:expr,$ty:expr,$var:expr) => {{
            c.extend([LocalGet($var), cast($id)]);
            if n == LAYERS {
                c.push(LocalGet(0));
            } else {
                owner!();
            }
            c.push(store($id, slot(l, class, m, $ty, "owner", v::OWNER)?));
        }};
    }
    macro_rules! kind {
        ($key:expr) => {{
            let id = l.classes.load(v::KIND)?;
            let global = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: v::KIND.into(),
                        name: $key.into(),
                        descriptor: v::KIND_REF.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(global)]);
        }};
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match (n, k) {
        (DEFAULTS, "copyDefaultsTo") => {
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                call!(
                    DEFAULTS,
                    "resourceValues",
                    unjw_swing::api::lazy_defaults::VALUES
                ),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(2),
                call!(MAP, "putAll", "(Ljava/util/Map;)V"),
                End,
            ]);
            c.extend([
                LocalGet(0),
                direct!(RAW, "entrySet", v::ENTRIES),
                call!(SET, "iterator", v::WALK),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                call!(ITER, "hasNext", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                LocalGet(2),
                call!(ITER, "next", v::NEXT),
                LocalTee(3),
                call!(ENTRY, "getKey", v::NEXT),
                LocalGet(3),
                call!(ENTRY, "getValue", v::NEXT),
                call!(MAP, "put", PUT),
                Drop,
                Br(0),
                End,
                End,
            ]);
        }
        (LAYERS, "snapshot") => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            let hash = l.allocate(class, HASH)?;
            let arr = l.classes.load(TABLES)?;
            let init = l
                .construct(class, &method(HASH, "<init>", "()V"), hash, hash)?
                .context("defaults snapshot")?;
            c.extend([l.new_object(hash), LocalTee(1), Call(init)]);
            get!("tables", TABLES);
            c.extend([
                LocalTee(2),
                cast(arr),
                ArrayLen,
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                cast(arr),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalTee(3),
                ArrayGet(arr),
                LocalTee(4),
                RefIsNull,
                BrIf(0),
                LocalGet(4),
                LocalGet(1),
                call!(DEFAULTS, "copyDefaultsTo", v::COPY),
                Br(0),
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                direct!(DEFAULTS, "copyDefaultsTo", v::COPY),
                LocalGet(1),
            ]);
        }
        (LAYERS, "containsKey") => {
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
            let arr = l.classes.load(TABLES)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(RAW, k, d),
                If(E),
                I32Const(1),
                Return,
                End,
            ]);
            get!("tables", TABLES);
            c.extend([
                LocalTee(2),
                cast(arr),
                ArrayLen,
                LocalSet(3),
                LocalGet(0),
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(DEFAULTS, "lookupBundle", LOOKUP),
                RefIsNull,
                I32Eqz,
                If(E),
                I32Const(1),
                Return,
                End,
                Loop(E),
                LocalGet(3),
                I32Eqz,
                BrIf(2),
                LocalGet(2),
                cast(arr),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalTee(3),
                ArrayGet(arr),
                LocalTee(4),
                RefIsNull,
                BrIf(0),
                End,
                LocalGet(4),
                LocalGet(1),
                call!(DEFAULTS, k, d),
                I32Eqz,
                BrIf(0),
                I32Const(1),
                Return,
                End,
                End,
                I32Const(0),
            ]);
        }
        (LAYERS, "views" | "entrySet") => {
            locals.push(PAYLOAD);
            let ty = if k == "views" { v::MAP } else { v::SET };
            let id = l.allocate(class, ty)?;
            if k == "views" {
                get!("views", v::MAP_REF);
                c.extend([LocalTee(1), RefIsNull, If(E)]);
            }
            c.extend([l.new_object(id), LocalSet(1)]);
            set_owner!(id, ty, 1);
            if k == "views" {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, slot(l, class, m, n, "views", v::MAP_REF)?),
                    End,
                ]);
            }
            c.push(LocalGet(1));
        }
        (LAYERS, "keySet" | "values") => c.extend([
            LocalGet(0),
            direct!(LAYERS, "views", v::SNAP),
            call!(MAP, k, d),
        ]),
        (LAYERS | v::SET, "size") => {
            if n == LAYERS {
                c.push(LocalGet(0));
            } else {
                owner!();
            }
            c.extend([call!(LAYERS, "snapshot", v::SNAP), call!(MAP, k, d)]);
        }
        (LAYERS, "isEmpty") => c.extend([LocalGet(0), call!(LAYERS, "size", "()I"), I32Eqz]),
        (LAYERS, "keys" | "elements") => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, v::ENUMERATOR)?;
            c.extend([l.new_object(id), LocalTee(1), cast(id)]);
            kind!(if k == "keys" { "KEYS" } else { "ELEMENTS" });
            c.extend([
                store(id, slot(l, class, m, v::ENUMERATOR, "type", v::KIND_REF)?),
                LocalGet(1),
                cast(id),
                LocalGet(0),
                call!(LAYERS, "entrySet", v::ENTRIES),
                call!(SET, "iterator", v::WALK),
                store(
                    id,
                    slot(l, class, m, v::ENUMERATOR, "entries", v::ITER_REF)?,
                ),
                LocalGet(1),
            ]);
        }
        (LAYERS, "toString") => {
            locals.extend([PAYLOAD; 3]);
            let concat = call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
            let string = Call(l.call(
                class,
                &method(STR, "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;"),
                false,
            )?);
            c.extend([
                lit!("{"),
                LocalSet(1),
                LocalGet(0),
                call!(LAYERS, "keys", v::ENUM),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                call!("java/util/Enumeration", "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(R),
                lit!(", "),
                Else,
                lit!(""),
                End,
                concat.clone(),
                LocalGet(2),
                call!("java/util/Enumeration", "nextElement", v::NEXT),
                LocalTee(3),
                string.clone(),
                concat.clone(),
                lit!("="),
                concat.clone(),
                LocalGet(0),
                LocalGet(3),
                call!(LAYERS, "get", v::SET_VAL),
                string,
                concat.clone(),
                LocalSet(1),
                Br(0),
                End,
                End,
                LocalGet(1),
                lit!("}"),
                concat,
            ]);
        }
        (v::MAP, _) | (v::SET, "clear") => {
            owner!();
            if k == "containsKey" {
                c.push(LocalGet(1));
            }
            c.push(call!(LAYERS, k, d));
        }
        (v::SET, "iterator") => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, v::ITER)?;
            c.extend([l.new_object(id), LocalSet(1)]);
            set_owner!(id, v::ITER, 1);
            c.extend([LocalGet(1), cast(id)]);
            owner!();
            c.extend([
                call!(LAYERS, "snapshot", v::SNAP),
                call!(MAP, "entrySet", v::ENTRIES),
                call!(SET, "iterator", v::WALK),
                store(id, slot(l, class, m, v::ITER, "entries", v::ITER_REF)?),
                LocalGet(1),
            ]);
        }
        (v::ITER, "next") => {
            locals.extend([PAYLOAD; 2]);
            let id = l.allocate(class, v::ENTRY)?;
            let parent = l.classes.load(SIMPLE)?;
            let init = l
                .construct(
                    class,
                    &method(SIMPLE, "<init>", "(Ljava/util/Map$Entry;)V"),
                    parent,
                    id,
                )?
                .context("layered default entry")?;
            get!("entries", v::ITER_REF);
            c.extend([
                call!(ITER, k, d),
                LocalSet(1),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                call!(ENTRY, "getKey", v::NEXT),
                store(class, slot(l, class, m, n, "current", v::OBJ)?),
                l.new_object(id),
                LocalTee(2),
                LocalGet(1),
                Call(init),
            ]);
            set_owner!(id, v::ENTRY, 2);
            c.push(LocalGet(2));
        }
        (v::ITER, "remove") => {
            get!("current", v::OBJ);
            c.extend([RefIsNull, If(E)]);
            throw(Builtin::IllegalStateException, l, &mut c);
            c.push(End);
            owner!();
            get!("current", v::OBJ);
            c.extend([
                call!(LAYERS, "remove", v::SET_VAL),
                Drop,
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, slot(l, class, m, n, "current", v::OBJ)?),
            ]);
        }
        (v::ENTRY, "setValue") => {
            nonnull(1, l, &mut c);
            owner!();
            c.extend([
                LocalGet(0),
                call!(SIMPLE, "getKey", v::NEXT),
                LocalGet(1),
                call!(DEFAULTS, "put", PUT),
                Drop,
                LocalGet(0),
                LocalGet(1),
                direct!(SIMPLE, k, d),
            ]);
        }
        (v::ITER, "hasNext") | (v::ENUMERATOR, "hasMoreElements") => {
            get!("entries", v::ITER_REF);
            c.push(call!(ITER, "hasNext", "()Z"));
        }
        (v::ENUMERATOR, "nextElement") => {
            locals.push(PAYLOAD);
            get!("entries", v::ITER_REF);
            c.extend([call!(ITER, "next", v::NEXT), LocalSet(1)]);
            get!("type", v::KIND_REF);
            kind!("KEYS");
            c.extend([
                RefEq,
                If(R),
                LocalGet(1),
                call!(ENTRY, "getKey", v::NEXT),
                Else,
                LocalGet(1),
                call!(ENTRY, "getValue", v::NEXT),
                End,
            ]);
        }
        _ => bail!("unexpected layered defaults method {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
