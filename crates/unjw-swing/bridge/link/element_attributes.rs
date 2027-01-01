//! The document owns the writer and allows nested writes by the same thread.
//! Elements expose inherited attributes but only change local ones.
use super::*;
use unjw_swing::api::{
    attributes::{ADD, ALL, ATTR, PARENT, SET, STYLE, VALUE},
    element_attributes::CTX,
    element_attributes::{CHILD, ERROR, THREAD, WRITER},
    style_context::{CONTEXT, CONTRACT, OPS, edit},
    text::content::document::CONTEXT_TYPE,
    text::{ABSTRACT_ELEMENT, BASE_DOC, BRANCH, ELEMENT, GET_LINE, GET_ROOT, LEAF, OBJ},
};
const E: BlockType = BlockType::Empty;
const OBJECT: &str = "java/lang/Object";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let temp = 1 + l.signature(d)?.params.len() as u32;
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put{($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,owner,$key,$ty)?)])}}
    macro_rules! call {
        ($t:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $name, $sig),
                    matches!($t, CONTRACT | ATTR | ELEMENT | "java/lang/Runnable"),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$name:expr,$sig:expr) => {
            Call(l.call(class, &method($t, $name, $sig), false)?)
        };
    }
    macro_rules! current {
        () => {
            stat!("java/lang/Thread", "currentThread", WRITER)
        };
    }
    macro_rules! context {
        () => {
            stat!(
                CONTEXT,
                "getDefaultStyleContext",
                "()Ljavax/swing/text/StyleContext;"
            )
        };
    }
    macro_rules! error {
        ($s:expr) => {{
            let id = l.allocate(class, ERROR)?;
            let init = l
                .construct(
                    class,
                    &method(ERROR, "<init>", "(Ljava/lang/String;)V"),
                    id,
                    id,
                )?
                .context("document state error")?;
            let index = temp + locals.len() as u32;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(index),
                Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1),
                Call(init),
                LocalGet(index),
                Throw(exceptions::TAG),
            ]);
        }};
    }
    macro_rules! change {
        ($key:expr,$n:expr) => {{
            c.extend([LocalGet(0), cast(class)]);
            get!($key, "I");
            c.extend([
                I32Const($n),
                I32Add,
                store(class, slot(l, class, m, owner, $key, "I")?),
            ]);
        }};
    }
    if owner == ERROR {
        let id = l.classes.load("java/lang/Error")?;
        let init = l
            .construct(class, &method("java/lang/Error", "<init>", d), id, class)?
            .context("Error constructor")?;
        c.extend([LocalGet(0), LocalGet(1), Call(init)]);
    } else if owner == BASE_DOC {
        match k {
            "getAttributeContext" => {
                get!("attributeContext", CONTEXT_TYPE);
                c.extend([RefIsNull, If(E), context!(), Return, End]);
                get!("attributeContext", CONTEXT_TYPE);
            }
            "getCurrentWriter" => get!("writer", THREAD),
            "render" => {
                let unlock = call!(BASE_DOC, "readUnlock", "()V");
                c.extend([
                    LocalGet(0),
                    call!(BASE_DOC, "readLock", "()V"),
                    Block(E),
                    Block(BlockType::Result(PAYLOAD)),
                    TryTable(
                        E,
                        std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                            tag: exceptions::TAG,
                            label: 0,
                        }]),
                    ),
                    LocalGet(1),
                    call!("java/lang/Runnable", "run", "()V"),
                    Br(2),
                    End,
                    Unreachable,
                    End,
                    LocalGet(0),
                    unlock.clone(),
                    Throw(exceptions::TAG),
                    End,
                    LocalGet(0),
                    unlock,
                ]);
            }
            "readLock" | "writeLock" => {
                let write = k == "writeLock";
                c.extend([Block(E), Loop(E)]);
                get!("writer", THREAD);
                c.extend([RefIsNull]);
                if write {
                    get!("readers", "I");
                    c.extend([I32Eqz, I32And]);
                }
                c.push(BrIf(1));
                get!("writer", THREAD);
                c.extend([current!(), RefEq, If(E)]);
                if write {
                    get!("notifyingListeners", "Z");
                    c.push(If(E));
                    let message = l
                        .string_literal(
                            &"Attempt to mutate in notification"
                                .encode_utf16()
                                .collect::<Vec<_>>(),
                        )
                        .1;
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::IllegalStateException),
                        Call(message),
                        &mut c,
                    );
                    c.push(End);
                    change!("writers", 1);
                }
                c.extend([
                    Return,
                    End,
                    LocalGet(0),
                    call!(OBJECT, "wait", "()V"),
                    Br(0),
                    End,
                    End,
                ]);
                if write {
                    put!("writer", THREAD, current!());
                    put!("writers", "I", I32Const(1));
                } else {
                    change!("readers", 1);
                }
            }
            "readUnlock" => {
                get!("writer", THREAD);
                c.extend([current!(), RefEq, If(E), Return, End]);
                get!("readers", "I");
                c.extend([I32Const(0), I32LeS, If(E)]);
                error!("document lock failure");
                c.push(End);
                change!("readers", -1);
                c.extend([LocalGet(0), call!(OBJECT, "notify", "()V")]);
            }
            "writeUnlock" => {
                change!("writers", -1);
                get!("writers", "I");
                c.extend([I32Const(0), I32LeS, If(E)]);
                put!("writer", THREAD, RefNull(NULL_REF));
                put!("writers", "I", I32Const(0));
                c.extend([LocalGet(0), call!(OBJECT, "notifyAll", "()V"), End]);
            }
            _ => bail!("unhandled document lock {m:?}"),
        }
    } else {
        match k {
            "getAttributes" => c.push(LocalGet(0)),
            "getChildAt" => c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(ABSTRACT_ELEMENT, "getElement", GET_LINE),
            ]),
            "getParent" => c.extend([
                LocalGet(0),
                call!(ABSTRACT_ELEMENT, "getParentElement", GET_ROOT),
            ]),
            "getChildCount" => c.extend([
                LocalGet(0),
                call!(ABSTRACT_ELEMENT, "getElementCount", "()I"),
            ]),
            "getIndex" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    call!(ABSTRACT_ELEMENT, "getChildCount", "()I"),
                    LocalSet(2),
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(2),
                    I32Const(1),
                    I32Sub,
                    LocalTee(2),
                    call!(ABSTRACT_ELEMENT, "getChildAt", CHILD),
                    LocalGet(1),
                    RefEq,
                    If(E),
                    LocalGet(2),
                    Return,
                    End,
                    Br(0),
                    End,
                    End,
                    I32Const(-1),
                ]);
            }
            "getAllowsChildren" => c.push(I32Const(i32::from(owner == BRANCH))),
            "children" if owner == LEAF => c.push(RefNull(NULL_REF)),
            "children" => {
                locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
                let v = "java/util/Vector";
                let id = l.allocate(class, v)?;
                let init = l
                    .construct(class, &method(v, "<init>", "()V"), id, id)?
                    .context("child vector")?;
                c.extend([
                    LocalGet(0),
                    call!(BRANCH, "getElementCount", "()I"),
                    LocalTee(2),
                    I32Eqz,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    l.new_object(id),
                    LocalTee(1),
                    Call(init),
                    Loop(E),
                    LocalGet(1),
                    LocalGet(0),
                    LocalGet(3),
                    call!(BRANCH, "getElement", GET_LINE),
                    call!(v, "addElement", "(Ljava/lang/Object;)V"),
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalTee(3),
                    LocalGet(2),
                    I32LtS,
                    BrIf(0),
                    End,
                    LocalGet(1),
                    call!(v, "elements", d),
                ]);
            }
            _ => {
                let mutation = k == "setResolveParent" || OPS.contains(&(k, d));
                if mutation {
                    get!("document", OBJ);
                    c.extend([
                        call!(BASE_DOC, "getCurrentWriter", WRITER),
                        current!(),
                        RefEq,
                        I32Eqz,
                        If(E),
                    ]);
                    error!("Illegal cast to MutableAttributeSet");
                    c.push(End);
                }
                let context = temp + locals.len() as u32;
                locals.push(PAYLOAD);
                get!("document", OBJ);
                c.extend([
                    call!(BASE_DOC, "getAttributeContext", CTX),
                    LocalSet(context),
                ]);
                get!("attributes", SET);
                c.extend([RefIsNull, If(E)]);
                put!(
                    "attributes",
                    SET,
                    LocalGet(context),
                    call!(CONTRACT, "getEmptySet", PARENT)
                );
                c.push(End);
                if mutation {
                    c.extend([LocalGet(0), cast(class)]);
                    let clear = k == "removeAttributes" && d == ALL;
                    if clear {
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            RefEq,
                            If(BlockType::Result(PAYLOAD)),
                            LocalGet(context),
                            call!(CONTRACT, "getEmptySet", PARENT),
                            Else,
                        ]);
                    }
                    c.push(LocalGet(context));
                    get!("attributes", SET);
                    if k == "setResolveParent" {
                        let id = l.classes.load(STYLE)?;
                        let index = l
                            .field(
                                class,
                                m,
                                &FieldRef {
                                    class: STYLE.into(),
                                    name: "ResolveAttribute".into(),
                                    descriptor: VALUE.into(),
                                },
                                true,
                                false,
                            )?
                            .index;
                        let tmp = temp + locals.len() as u32;
                        locals.extend([PAYLOAD, PAYLOAD]);
                        c.extend([
                            LocalSet(tmp),
                            LocalSet(tmp + 1),
                            Call(l.initialize(id)),
                            LocalGet(1),
                            RefIsNull,
                            If(BlockType::Result(PAYLOAD)),
                            LocalGet(tmp + 1),
                            LocalGet(tmp),
                            GlobalGet(index),
                            call!(CONTRACT, "removeAttribute", &edit("(Ljava/lang/Object;)V")),
                            Else,
                            LocalGet(tmp + 1),
                            LocalGet(tmp),
                            GlobalGet(index),
                            LocalGet(1),
                            call!(CONTRACT, "addAttribute", &edit(ADD)),
                            End,
                        ]);
                    } else {
                        c.extend((1..temp).map(LocalGet));
                        c.push(call!(CONTRACT, k, &edit(d)));
                    }
                    if clear {
                        c.push(End);
                    }
                    c.push(store(class, slot(l, class, m, owner, "attributes", SET)?));
                } else {
                    get!("attributes", SET);
                    c.extend((1..temp).map(LocalGet));
                    c.push(call!(ATTR, k, d));
                    if matches!(k, "getAttribute" | "getResolveParent") {
                        let temp = temp + locals.len() as u32;
                        locals.push(PAYLOAD);
                        c.extend([LocalTee(temp), RefIsNull, If(E)]);
                        get!("parent", OBJ);
                        c.extend([
                            LocalTee(temp),
                            RefIsNull,
                            I32Eqz,
                            If(E),
                            LocalGet(temp),
                            call!(ELEMENT, "getAttributes", PARENT),
                            LocalSet(temp),
                        ]);
                        if k == "getAttribute" {
                            c.extend([
                                LocalGet(temp),
                                RefIsNull,
                                I32Eqz,
                                If(E),
                                LocalGet(temp),
                                LocalGet(1),
                                call!(ATTR, k, d),
                                LocalSet(temp),
                                End,
                            ]);
                        }
                        c.extend([End, End, LocalGet(temp)]);
                    }
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
