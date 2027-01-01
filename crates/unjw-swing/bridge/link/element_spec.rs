//! Preserve array isolation and attribute snapshots across undo and redo.
use super::*;
use unjw_swing::api::{
    attributes::{ALL, ATTR, MUT, PARENT, SET},
    element_cursor::NODE,
    element_spec::{ABSTRACT, CHANGE, SPEC, STYLE},
    text::{ABSTRACT_ELEMENT, ELEMENT},
    undo::BASE_EDIT,
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let next = 1 + l.signature(d)?.params.len() as u32;
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$k,$d)?)])}}
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, ATTR | MUT | ELEMENT),
                )?
                .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    if n == SPEC {
        let array = l.classes.load("[C")?;
        macro_rules! copy_chars {
            () => {{
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalTee(next),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                    LocalGet(next),
                    cast(array),
                    ArrayLen,
                    l.new_array(array),
                    LocalTee(next + 1),
                    cast(array),
                    I32Const(0),
                    LocalGet(next),
                    cast(array),
                    I32Const(0),
                    LocalGet(next),
                    cast(array),
                    ArrayLen,
                    W::ArrayCopy {
                        array_type_index_dst: array,
                        array_type_index_src: array,
                    },
                    LocalGet(next + 1),
                    End,
                ]);
            }};
        }
        match k {
            "<init>" => {
                put!("attr", SET, LocalGet(1));
                put!("type", "S", LocalGet(2));
                put!("direction", "S", I32Const(6));
                if d.contains("[C") {
                    c.push(LocalGet(3));
                    copy_chars!();
                    c.push(LocalSet(next));
                    put!("data", "[C", LocalGet(next));
                    put!("offs", "I", LocalGet(4));
                }
                if next > 3 {
                    put!("len", "I", LocalGet(next - 1));
                }
            }
            "getArray" => {
                get!("data", "[C");
                copy_chars!();
            }
            "getAttributes" => get!("attr", SET),
            "getType" => get!("type", "S"),
            "getDirection" => get!("direction", "S"),
            "getLength" => get!("len", "I"),
            "getOffset" => get!("offs", "I"),
            "setType" => put!("type", "S", LocalGet(1)),
            "setDirection" => put!("direction", "S", LocalGet(1)),
            "toString" => {
                let concat = call!(
                    "java/lang/String",
                    "concat",
                    "(Ljava/lang/String;)Ljava/lang/String;"
                );
                for (key, start, labels) in [
                    ("type", 1, &["StartTag:", "EndTag:", "Content:"][..]),
                    (
                        "direction",
                        4,
                        &["JoinPrevious:", "JoinNext:", "Originate:", "Fracture:"][..],
                    ),
                ] {
                    for (i, label) in labels.iter().enumerate() {
                        get!(key, "S");
                        c.extend([
                            I32Const(start + i as i32),
                            I32Eq,
                            If(BlockType::Result(PAYLOAD)),
                            lit!(label),
                            Else,
                        ]);
                    }
                    c.push(lit!("??:"));
                    c.extend(labels.iter().map(|_| End));
                }
                c.extend([
                    concat.clone(),
                    LocalGet(0),
                    call!(SPEC, "getLength", "()I"),
                    Call(l.call(
                        class,
                        &method("java/lang/String", "valueOf", "(I)Ljava/lang/String;"),
                        false,
                    )?),
                    concat,
                ]);
            }
            _ => bail!("unknown element spec {m:?}"),
        }
    } else {
        let parent = method(BASE_EDIT, k, "()V");
        let target = if k == "<init>" {
            let base = l.classes.load(BASE_EDIT)?;
            l.construct(class, &parent, base, class)?
                .context("attribute edit constructor")?
        } else {
            l.special_call(class, &parent, false)?.0
        };
        c.extend([LocalGet(0), Call(target)]);
        if n == CHANGE {
            if k == "<init>" {
                put!("element", NODE, LocalGet(1));
                put!("newAttributes", SET, LocalGet(2));
                put!("isReplacing", "Z", LocalGet(3));
                put!(
                    "copy",
                    SET,
                    LocalGet(1),
                    call!(ELEMENT, "getAttributes", PARENT),
                    call!(ATTR, "copyAttributes", PARENT)
                );
            } else {
                locals.push(PAYLOAD);
                get!("element", NODE);
                c.extend([call!(ELEMENT, "getAttributes", PARENT), LocalSet(1)]);
                if k == "redo" {
                    get!("isReplacing", "Z");
                    c.push(If(BlockType::Empty));
                }
                c.extend([
                    LocalGet(1),
                    LocalGet(1),
                    call!(MUT, "removeAttributes", ALL),
                ]);
                if k == "redo" {
                    c.push(End);
                }
                c.push(LocalGet(1));
                get!(if k == "redo" { "newAttributes" } else { "copy" }, SET);
                c.push(call!(MUT, "addAttributes", ALL));
            }
        } else if k == "<init>" {
            put!("element", ABSTRACT, LocalGet(1));
            put!("newStyle", STYLE, LocalGet(2));
            put!(
                "oldStyle",
                SET,
                LocalGet(1),
                call!(ABSTRACT_ELEMENT, "getResolveParent", PARENT)
            );
        } else {
            get!("element", ABSTRACT);
            if k == "redo" {
                get!("newStyle", STYLE);
            } else {
                get!("oldStyle", SET);
            }
            c.push(call!(ABSTRACT_ELEMENT, "setResolveParent", ALL));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
