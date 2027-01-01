//! Soft entries in most-recently-used order. A lookup miss reserves an entry,
//! including when the caller has not supplied its image yet.
use super::*;
const LIST: &str = "java/util/LinkedList";
const SOFT: &str = "java/lang/ref/SoftReference";
const OBJECT: &str = "()Ljava/lang/Object;";
const AT: &str = "(I)Ljava/lang/Object;";
const ONE: &str = "(Ljava/lang/Object;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    match k {
        "<init>" if n == cp::ENTRY => {
            for (i, key, d) in [
                (1, "config", cp::CONFIG),
                (2, "w", "I"),
                (3, "h", "I"),
                (4, "args", cp::ARGS),
            ] {
                put!(key, d, LocalGet(i));
            }
        }
        "equals" => {
            for (i, key) in [(2, "w"), (3, "h")] {
                get!(key, "I");
                c.extend([LocalGet(i), I32Ne, If(EMPTY), I32Const(0), Return, End]);
            }
            get!("config", cp::CONFIG);
            c.extend([
                LocalGet(1),
                static_call!(
                    "java/util/Objects",
                    "equals",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Z"
                ),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
            ]);
            get!("args", cp::ARGS);
            c.extend([
                LocalGet(4),
                static_call!(
                    "java/util/Arrays",
                    "equals",
                    "([Ljava/lang/Object;[Ljava/lang/Object;)Z"
                ),
            ]);
        }
        "<init>" => {
            locals.push(PAYLOAD);
            put!("maxCount", "I", LocalGet(1));
            make!(LIST, 2);
            c.push(Drop);
            put!("entries", cp::LIST, LocalGet(2));
        }
        "setMaxCount" => put!("maxCount", "I", LocalGet(1)),
        "flush" => {
            get!("entries", cp::LIST);
            c.push(call!(LIST, "clear", "()V"));
        }
        "getImage" | "setImage" => {
            let ty = l.classes.load(cp::ENTRY)?;
            c.extend([
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                Call(
                    l.special_call(class, &method(n, "getEntry", cp::FIND), false)?
                        .0,
                ),
                cast(ty),
            ]);
            if k == "setImage" {
                c.extend([
                    LocalGet(6),
                    store(ty, slot(l, class, m, cp::ENTRY, "image", cp::IMAGE)?),
                ]);
            } else {
                locals.push(PAYLOAD);
                c.push(LocalSet(6));
                field(
                    ty,
                    read_slot(l, class, m, cp::ENTRY, "image", cp::IMAGE)?,
                    6,
                    &mut c,
                );
            }
        }
        "getEntry" => {
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD]);
            let ty = l.allocate(class, cp::ENTRY)?;
            let ctor = l
                .construct(class, &method(cp::ENTRY, "<init>", cp::NEW_ENTRY), ty, ty)?
                .context("image cache entry")?;
            let soft = l.allocate(class, SOFT)?;
            let wrap = l
                .construct(class, &method(SOFT, "<init>", ONE), soft, soft)?
                .context("image cache reference")?;
            get!("entries", cp::LIST);
            c.extend([
                LocalSet(5),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(6),
                LocalGet(5),
                call!(LIST, "size", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(5),
                LocalGet(6),
                call!(LIST, "get", AT),
                LocalTee(7),
                call!(SOFT, "get", OBJECT),
                LocalTee(8),
                RefIsNull,
                If(EMPTY),
                LocalGet(5),
                LocalGet(6),
                call!(LIST, "remove", AT),
                Drop,
                Br(1),
                End,
            ]);
            c.extend([
                LocalGet(8),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                call!(cp::ENTRY, "equals", cp::SAME),
                If(EMPTY),
                LocalGet(5),
                LocalGet(6),
                call!(LIST, "remove", AT),
                Drop,
                LocalGet(5),
                LocalGet(7),
                call!(LIST, "addFirst", ONE),
                LocalGet(8),
                Return,
                End,
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
            ]);
            c.extend([
                l.new_object(ty),
                LocalTee(8),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                Call(ctor),
                LocalGet(5),
                call!(LIST, "size", "()I"),
            ]);
            get!("maxCount", "I");
            c.extend([
                I32GeS,
                If(EMPTY),
                LocalGet(5),
                call!(LIST, "removeLast", OBJECT),
                Drop,
                End,
                l.new_object(soft),
                LocalTee(7),
                LocalGet(8),
                Call(wrap),
                LocalGet(5),
                LocalGet(7),
                call!(LIST, "addFirst", ONE),
                LocalGet(8),
            ]);
        }
        _ => bail!("unsupported image cache {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
