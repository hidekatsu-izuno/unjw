//! Materialize resource defaults per locale. Keep lazy entries in UIDefaults
//! out of this map so enumerating keys does not instantiate them.
use super::*;
use unjw_swing::api::{
    defaults::{GET, PUT},
    laf::DEFAULTS,
    lazy_defaults as defs,
};
const E: BlockType = BlockType::Empty;
const HASH: &str = "java/util/HashMap";
const CACHE: &str = "Ljava/util/HashMap;";
const VEC: &str = "java/util/Vector";
const ENUM: &str = "java/util/Enumeration";
const ITER: &str = "java/util/Iterator";
const SET: &str = "java/util/Set";
const MAP: &str = "java/util/Map";
const BUNDLE: &str = "java/util/ResourceBundle";
const STR: &str = "java/lang/String";
const NEXT: &str = "()Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$sig:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $sig),
                matches!($t, ENUM | ITER | SET | MAP),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$sig:expr) => {
            Call(vf!($t, $k, $sig))
        };
    }
    macro_rules! get {
        ($k:expr,$sig:expr) => {
            field(
                class,
                read_slot(l, class, m, DEFAULTS, $k, $sig)?,
                0,
                &mut c,
            )
        };
    }
    match m.name.as_str() {
        "lookupBundle" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(STR)?)),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                LocalGet(2),
                call!(DEFAULTS, "resourceValues", defs::VALUES),
                LocalTee(3),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(3),
                LocalGet(1),
                call!(HASH, "get", GET),
            ]);
        }
        "resourceValues" => {
            // bundles, locale cache, values, index, bundle, enumeration, key
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ]);
            let hash = l.allocate(class, HASH)?;
            let init = l
                .construct(class, &method(HASH, "<init>", "()V"), hash, hash)?
                .context("resource defaults")?;
            get!("resourceBundles", defs::BUNDLES);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                RefIsNull,
                If(E),
                LocalGet(0),
                call!(DEFAULTS, "getDefaultLocale", "()Ljava/util/Locale;"),
                LocalTee(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                End,
            ]);
            get!("resourceCache", CACHE);
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(E),
                l.new_object(hash),
                LocalTee(3),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(3),
                store(class, slot(l, class, m, DEFAULTS, "resourceCache", CACHE)?),
                Else,
                LocalGet(3),
                LocalGet(1),
                call!(HASH, "get", GET),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                Return,
                End,
                End,
                l.new_object(hash),
                LocalTee(4),
                Call(init),
                LocalGet(2),
                call!(VEC, "size", "()I"),
                LocalSet(5),
                Block(E),
                Loop(E),
                LocalGet(5),
                I32Eqz,
                BrIf(1),
            ]);
            exceptions::open_catch(&mut c);
            c.extend([
                LocalGet(2),
                LocalGet(5),
                I32Const(1),
                I32Sub,
                LocalTee(5),
                call!(VEC, "elementAt", "(I)Ljava/lang/Object;"),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        BUNDLE,
                        "getBundle",
                        "(Ljava/lang/String;Ljava/util/Locale;)Ljava/util/ResourceBundle;",
                    ),
                    false,
                )?),
                LocalTee(6),
                call!(BUNDLE, "getKeys", "()Ljava/util/Enumeration;"),
                LocalSet(7),
                Block(E),
                Loop(E),
                LocalGet(7),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(4),
                LocalGet(7),
                call!(ENUM, "nextElement", NEXT),
                LocalTee(8),
                call!(HASH, "get", GET),
                RefIsNull,
                I32Eqz,
                BrIf(0),
                LocalGet(4),
                LocalGet(8),
                LocalGet(6),
                LocalGet(8),
                call!(
                    BUNDLE,
                    "getObject",
                    "(Ljava/lang/String;)Ljava/lang/Object;"
                ),
                call!(HASH, "put", PUT),
                Drop,
                Br(0),
                End,
                End,
                Br(2),
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(6),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("java/util/MissingResourceException")?,
                )),
                BrIf(0),
                LocalGet(6),
                Throw(exceptions::TAG),
                End,
                End,
                LocalGet(4),
                LocalGet(4),
                call!(HASH, "keySet", "()Ljava/util/Set;"),
                call!(SET, "iterator", "()Ljava/util/Iterator;"),
                RefFunc(vf!(ITER, "hasNext", "()Z")),
                RefFunc(vf!(ITER, "next", NEXT)),
                RefFunc(vf!(HASH, "get", GET)),
                RefFunc(vf!(HASH, "put", PUT)),
                RefFunc(vf!(STR, "toCharArray", "()[C")),
                RefFunc(l.call(
                    class,
                    &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                RefFunc(vf!("java/lang/Object", "toString", "()Ljava/lang/String;")),
                Call(l.import(Import::SwingBundleAliases)),
                LocalGet(3),
                LocalGet(1),
                LocalGet(4),
                call!(HASH, "put", PUT),
                Drop,
                LocalGet(4),
            ]);
        }
        _ => bail!("unexpected resource operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
