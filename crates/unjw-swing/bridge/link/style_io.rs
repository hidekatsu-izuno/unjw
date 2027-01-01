//! Registered keys use stable class-name labels, so deserialization can restore
//! the original in-process singleton, including application-defined keys.
use super::*;
use unjw_swing::api::{
    attributes as a,
    style_context::{CONTEXT, MAP},
    style_io as io,
};
const E: BlockType = BlockType::Empty;
const TABLE: &str = "java/util/Hashtable";
const HASH: &str = "java/util/HashMap";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const OUT: &str = "java/io/ObjectOutputStream";
const INPUT: &str = "java/io/ObjectInputStream";
const OBJ: &str = "java/lang/Object";
const ENUM: &str = "java/util/Enumeration";
const ITER: &str = "java/util/Iterator";
const SET: &str = "java/util/Set";
const STRING: &str = "()Ljava/lang/String;";
const CONCAT: &str = "(Ljava/lang/String;)Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    macro_rules! call {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $key, $sig),
                    matches!($owner, ENUM | a::ATTR | a::MUT | ITER | SET),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($key:expr,$sig:expr) => {
            Call(l.call(class, &method(CONTEXT, $key, $sig), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! global {
        ($owner:expr,$key:expr,$sig:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: $owner.into(),
                    name: $key.into(),
                    descriptor: $sig.into(),
                },
                true,
                k == "initializeStaticAttributes" && $owner == CONTEXT,
            )?
            .index
        };
    }
    macro_rules! new {($ty:expr,$sig:expr,$id:expr $(,$v:expr)*)=>{{
let ty=l.allocate(class,$ty)?;
let init=l.construct(class,&method($ty,"<init>",$sig),ty,ty)?.context("style serialization")?;
c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($id),$($v,)*Call(init)]);
}}}
    if !matches!(k, "initializeStaticAttributes" | "getStaticAttribute") {
        nonnull(0, l, &mut c);
    }
    if matches!(
        k,
        "registerStaticAttributeKey" | "getStaticAttribute" | "writeAttributeObject"
    ) {
        c.extend([
            GlobalGet(global!(CONTEXT, "freezeKeyMap", io::TABLE)),
            RefIsNull,
            If(E),
            stat!("initializeStaticAttributes", "()V"),
            End,
        ]);
    }
    match k {
        "initializeStaticAttributes" => {
            c.extend([
                GlobalGet(global!(CONTEXT, "freezeKeyMap", io::TABLE)),
                RefIsNull,
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            locals.push(PAYLOAD);
            for key in ["freezeKeyMap", "thawKeyMap"] {
                new!(TABLE, "()V", 0);
                c.extend([LocalGet(0), GlobalSet(global!(CONTEXT, key, io::TABLE))]);
            }
            let style = l.classes.load(a::STYLE)?;
            c.push(Call(l.initialize(style)));
            for &(name, _, _, _) in a::KEYS {
                c.extend([
                    GlobalGet(global!(a::STYLE, name, a::VALUE)),
                    stat!("registerStaticAttributeKey", io::REGISTER),
                ]);
            }
        }
        "getStaticAttributeKey" => {
            c.extend([
                LocalGet(0),
                call!(OBJ, "getClass", "()Ljava/lang/Class;"),
                call!("java/lang/Class", "getName", STRING),
                lit!("."),
                call!("java/lang/String", "concat", CONCAT),
                LocalGet(0),
                call!(OBJ, "toString", STRING),
                call!("java/lang/String", "concat", CONCAT),
            ]);
        }
        "registerStaticAttributeKey" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                stat!("getStaticAttributeKey", io::STATIC_KEY),
                LocalSet(1),
            ]);
            for (key, a, b) in [("freezeKeyMap", 0, 1), ("thawKeyMap", 1, 0)] {
                c.extend([
                    GlobalGet(global!(CONTEXT, key, io::TABLE)),
                    LocalGet(a),
                    LocalGet(b),
                    call!(TABLE, "put", PUT),
                    Drop,
                ]);
            }
        }
        "getStaticAttribute" => c.extend([
            LocalGet(0),
            RefIsNull,
            If(E),
            RefNull(NULL_REF),
            Return,
            End,
            GlobalGet(global!(CONTEXT, "thawKeyMap", io::TABLE)),
            LocalGet(0),
            call!(TABLE, "get", a::GET),
        ]),
        "readAttributes" => c.extend([
            LocalGet(1),
            LocalGet(2),
            stat!("readAttributeSet", io::READ),
        ]),
        "writeAttributes" => c.extend([
            LocalGet(1),
            LocalGet(2),
            stat!("writeAttributeSet", io::WRITE),
        ]),
        "readAttributeSet" => {
            locals.extend([ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(INPUT, "readInt", "()I"),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                I32Const(0),
                I32LeS,
                BrIf(1),
            ]);
            for i in 3..=4 {
                c.extend([
                    LocalGet(0),
                    call!(INPUT, "readObject", "()Ljava/lang/Object;"),
                    LocalTee(i),
                    stat!("getStaticAttribute", io::STATIC_KEY),
                    LocalTee(5),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(5),
                    LocalSet(i),
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                LocalGet(3),
                LocalGet(4),
                call!(a::MUT, "addAttribute", a::ADD),
                LocalGet(2),
                I32Const(1),
                I32Sub,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
        }
        "writeAttributeSet" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(a::ATTR, "getAttributeCount", "()I"),
                call!(OUT, "writeInt", "(I)V"),
                LocalGet(1),
                call!(a::ATTR, "getAttributeNames", a::NAMES),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
                LocalTee(3),
                I32Const(1),
                stat!("writeAttributeObject", io::OBJECT),
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                call!(a::ATTR, "getAttribute", a::GET),
                I32Const(0),
                stat!("writeAttributeObject", io::OBJECT),
                Br(0),
                End,
                End,
            ]);
        }
        "writeAttributeObject" => {
            let serial = l.classes.load("java/io/Serializable")?;
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            c.push(LocalGet(1));
            l.type_test(serial, &mut c);
            c.extend([
                LocalTee(5),
                LocalGet(2),
                I32And,
                If(E),
                LocalGet(1),
                LocalSet(3),
                Else,
                GlobalGet(global!(CONTEXT, "freezeKeyMap", io::TABLE)),
                LocalGet(1),
                call!(TABLE, "get", a::GET),
                LocalTee(3),
                RefIsNull,
                If(E),
                LocalGet(5),
                I32Eqz,
                If(E),
            ]);
            new!(
                "java/io/NotSerializableException",
                "(Ljava/lang/String;)V",
                4,
                LocalGet(1),
                call!(OBJ, "getClass", "()Ljava/lang/Class;"),
                call!("java/lang/Class", "getName", STRING),
                LocalGet(2),
                If(BlockType::Result(PAYLOAD)),
                lit!(" is not serializable as a key in an AttributeSet"),
                Else,
                lit!(" is not serializable as a value in an AttributeSet"),
                End,
                call!("java/lang/String", "concat", CONCAT)
            );
            c.extend([
                LocalGet(4),
                Throw(exceptions::TAG),
                End,
                LocalGet(1),
                LocalSet(3),
                End,
                End,
                LocalGet(0),
                LocalGet(3),
                call!(OUT, "writeObject", io::REGISTER),
            ]);
        }
        "toString" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            new!("java/lang/StringBuilder", "()V", 1);
            field(
                class,
                read_slot(l, class, m, CONTEXT, "pool", MAP)?,
                0,
                &mut c,
            );
            c.extend([
                call!(HASH, "keySet", "()Ljava/util/Set;"),
                call!(SET, "iterator", "()Ljava/util/Iterator;"),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                call!(ITER, "hasNext", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                LocalGet(2),
                call!(ITER, "next", "()Ljava/lang/Object;"),
                call!(
                    "java/lang/StringBuilder",
                    "append",
                    "(Ljava/lang/Object;)Ljava/lang/StringBuilder;"
                ),
                I32Const(10),
                call!(
                    "java/lang/StringBuilder",
                    "append",
                    "(C)Ljava/lang/StringBuilder;"
                ),
                Drop,
                Br(0),
                End,
                End,
                LocalGet(1),
                call!("java/lang/StringBuilder", "toString", STRING),
            ]);
        }
        _ => bail!("unknown style IO method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
