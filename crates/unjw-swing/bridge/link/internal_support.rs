//! Keep queued application values on the guest heap across event dispatches.
use super::*;
use unjw_swing::api::{UTILITIES, internal_support as h, resources::COLOR};
const E: BlockType = BlockType::Empty;
const ARRAY: &str = "java/util/ArrayList";
const LIST: &str = "java/util/List";
const OBJ: &str = "java/lang/Object";
const GET: &str = "(I)Ljava/lang/Object;";
const ADD: &str = "(Ljava/lang/Object;)Z";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($t, $key, $sig), $t == LIST)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$sig:expr) => {
            field(class, read_slot(l, class, m, n, $key, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$sig:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $sig)?),
            ])
        };
    }
    match (n, k) {
        (h::ACC, "<init>") => {}
        (h::ACC, "flush") => {
            get!("arguments", h::LIST);
            put!("arguments", h::LIST, RefNull(NULL_REF));
        }
        (h::ACC, "run") => {
            c.extend([
                LocalGet(0),
                LocalGet(0),
                Call(
                    l.special_call(class, &method(n, "flush", h::FLUSH), false)?
                        .0,
                ),
                call!(n, "run", h::WITH_LIST),
            ]);
        }
        (h::ACC, "submit") => c.extend([
            LocalGet(0),
            Call(l.call(
                class,
                &method(UTILITIES, "invokeLater", "(Ljava/lang/Runnable;)V"),
                false,
            )?),
        ]),
        (h::ACC, "add") => {
            locals.extend([PAYLOAD, ValType::I32]);
            let id = l.allocate(class, ARRAY)?;
            get!("arguments", h::LIST);
            c.extend([
                LocalTee(2),
                RefIsNull,
                LocalTee(3),
                If(E),
                l.new_object(id),
                LocalTee(2),
                Call(
                    l.construct(class, &method(ARRAY, "<init>", "()V"), id, id)?
                        .context("queued arguments")?,
                ),
            ]);
            put!("arguments", h::LIST, LocalGet(2));
            c.push(End);
            // Varargs can have any reference component type (e.g. String[]).
            // Collections.addAll reads the VM's common reference array storage.
            c.extend([
                LocalGet(2),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        "java/util/Collections",
                        "addAll",
                        "(Ljava/util/Collection;[Ljava/lang/Object;)Z",
                    ),
                    false,
                )?),
                Drop,
                LocalGet(3),
                If(E),
                LocalGet(0),
                call!(n, "submit", "()V"),
                End,
            ]);
        }
        (h::PRINT, "<init>") => {
            let parent = l.classes.load(COLOR)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.construct(class, &method(COLOR, "<init>", "(I)V"), parent, class)?
                        .context("printing color")?,
                ),
            ]);
            put!("printColor", "Ljava/awt/Color;", LocalGet(2));
        }
        (h::PRINT, "getPrintColor") => {
            locals.push(PAYLOAD);
            get!("printColor", "Ljava/awt/Color;");
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                Else,
                LocalGet(1),
                End,
            ]);
        }
        (h::PRINT, "writeReplace") => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, COLOR)?;
            c.extend([
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                Call(
                    l.construct(
                        class,
                        &method(COLOR, "<init>", "(Ljava/awt/Color;)V"),
                        id,
                        id,
                    )?
                    .context("serialized color")?,
                ),
                LocalGet(1),
            ]);
        }
        (h::BAKED, "<init>") => {
            let parent = l.classes.load(ARRAY)?;
            c.extend([LocalGet(0), LocalGet(1)]);
            if d == h::WITH_LIST {
                locals.extend([ValType::I32, ValType::I32]);
                c.extend([call!(LIST, "size", "()I"), LocalTee(2)]);
            }
            c.push(Call(
                l.construct(class, &method(ARRAY, "<init>", "(I)V"), parent, class)?
                    .context("style list")?,
            ));
            if d == h::WITH_LIST {
                c.extend([
                    Block(E),
                    Loop(E),
                    LocalGet(3),
                    LocalGet(2),
                    I32GeS,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(3),
                    call!(LIST, "get", GET),
                    call!(ARRAY, "add", ADD),
                    Drop,
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                    LocalGet(0),
                    call!(n, "cacheHashCode", "()V"),
                ]);
            }
        }
        (h::BAKED, "hashCode") => get!("_hashCode", "I"),
        (h::BAKED, "cacheHashCode" | "equals") => {
            let equals = k == "equals";
            if equals {
                nonnull(1, l, &mut c);
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(class)),
                    I32Eqz,
                    If(E),
                ]);
                throw(Builtin::ClassCastException, l, &mut c);
                c.push(End);
            } else {
                locals.push(ValType::I32);
                put!("_hashCode", "I", I32Const(1));
            }
            locals.push(ValType::I32);
            c.extend([LocalGet(0), call!(ARRAY, "size", "()I"), LocalSet(2)]);
            if equals {
                c.extend([
                    LocalGet(1),
                    call!(ARRAY, "size", "()I"),
                    LocalGet(2),
                    I32Ne,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                ]);
            }
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(2),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                I32Const(1),
                I32Sub,
                LocalSet(2),
            ]);
            if !equals {
                get!("_hashCode", "I");
                c.extend([I32Const(31), I32Mul]);
            }
            c.extend([LocalGet(0), LocalGet(2), call!(ARRAY, "get", GET)]);
            if equals {
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(ARRAY, "get", GET),
                    call!(OBJ, "equals", ADD),
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                ]);
            } else {
                c.extend([call!(OBJ, "hashCode", "()I"), I32Add, LocalSet(1)]);
                put!("_hashCode", "I", LocalGet(1));
            }
            c.extend([Br(0), End, End]);
            if equals {
                c.push(I32Const(1));
            }
        }
        _ => bail!("unknown internal Swing operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
