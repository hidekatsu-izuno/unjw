//! Keep the previous displayed text while observers are attached. A removal
//! during replace is paired with the following insert at the same offset.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    accessible::text_ops as ops,
    action::FIRE,
    text::{BASE_DOC, DOC_EVENT},
};
const CTX: &str = "javax/accessibility/AccessibleContext";
const OBJECT: &str = "Ljava/lang/Object;";
const LIST: &str = "java/util/ArrayList";
const LIST_REF: &str = "Ljava/util/ArrayList;";
const DELTA: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
const STR: &str = "Ljava/lang/String;";
const CARET: &str = "javax/swing/event/CaretEvent";

fn lit<R: Read + Seek>(l: &mut Linker<R>, value: &str) -> W<'static> {
    Call(
        l.string_literal(&value.encode_utf16().collect::<Vec<_>>())
            .1,
    )
}
pub(crate) fn notify<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    for (i, (key, d)) in [
        ("context", "Ljavax/accessibility/AccessibleContext;"),
        ("before", OBJECT),
        ("after", OBJECT),
    ]
    .into_iter()
    .enumerate()
    {
        let idx = slot(l, class, m, ops::NOTIFY, key, d)?;
        if m.name == "<init>" {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(i as u32 + 1),
                store(class, idx),
            ]);
        } else {
            field(class, idx, 0, &mut c);
            if i == 0 {
                c.push(lit(l, "AccessibleText"));
            }
        }
    }
    if m.name == "run" {
        c.push(Call(
            l.virtual_call(class, &method(CTX, "firePropertyChange", FIRE), false)?
                .0,
        ));
    }
    c.push(End);
    Ok(Body::new(vec![], c))
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
    next: u32,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![PAYLOAD];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($o, $k, $d), matches!($o, DOC | DOC_EVENT))?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(
                class,
                read_slot(l, class, m, ACCESS_TEXT, $key, $d)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, ACCESS_TEXT, $key, $d)?),
            ])
        };
    }
    macro_rules! fire {
        () => {
            call!(CTX, "firePropertyChange", FIRE)
        };
    }
    macro_rules! box_int {
        () => {
            stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;")
        };
    }
    macro_rules! snapshot {
        () => {
            c.extend([LocalGet(0), call!(ACCESS_TEXT, "snapshot", "()V")])
        };
    }
    macro_rules! flush {
        () => {
            c.extend([LocalGet(0), call!(ACCESS_TEXT, "flushRemoval", "()V")])
        };
    }
    match k {
        "trackDocument" => {
            get!("textListeners", LIST_REF);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            snapshot!();
            c.extend([
                End,
                LocalGet(1),
                LocalGet(0),
                call!(
                    DOC,
                    "addDocumentListener",
                    "(Ljavax/swing/event/DocumentListener;)V"
                ),
            ]);
        }
        "snapshot" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                I32Const(0),
                LocalGet(0),
                call!(ACCESS_TEXT, "getCharCount", "()I"),
                call!(ACCESS_TEXT, "getTextRange", "(II)Ljava/lang/String;"),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                lit(l, ""),
                LocalSet(2),
                End,
            ]);
            put!("previousText", STR, LocalGet(2));
        }
        "addPropertyChangeListener" | "removePropertyChangeListener" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(BASE_CONTEXT, k, &m.descriptor), false)?
                        .0,
                ),
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            get!("textListeners", LIST_REF);
            c.extend([LocalTee(3), RefIsNull]);
            if k == "addPropertyChangeListener" {
                let id = l.allocate(class, LIST)?;
                let init = l
                    .construct(class, &method(LIST, "<init>", "()V"), id, id)?
                    .context("accessible text listeners")?;
                c.extend([If(EMPTY), l.new_object(id), LocalTee(3), Call(init)]);
                put!("textListeners", LIST_REF, LocalGet(3));
                snapshot!();
                c.extend([
                    End,
                    LocalGet(3),
                    LocalGet(1),
                    call!(LIST, "add", "(Ljava/lang/Object;)Z"),
                    W::Drop,
                ]);
            } else {
                c.extend([
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(1),
                    call!(LIST, "remove", "(Ljava/lang/Object;)Z"),
                    LocalGet(3),
                    call!(LIST, "isEmpty", "()Z"),
                    I32And,
                    If(EMPTY),
                ]);
                put!("textListeners", LIST_REF, RefNull(NULL_REF));
                put!("previousText", STR, RefNull(NULL_REF));
                c.extend([End, End]);
            }
        }
        "caretUpdate" => {
            locals.push(ValType::I32);
            c.extend([LocalGet(1), call!(CARET, "getDot", "()I"), LocalTee(3)]);
            get!("caretPos", "I");
            c.extend([I32Ne, If(EMPTY), LocalGet(0), lit(l, "AccessibleCaret")]);
            get!("caretPos", "I");
            c.extend([box_int!(), LocalGet(3), box_int!(), fire!()]);
            put!("caretPos", "I", LocalGet(3));
            c.extend([
                End,
                LocalGet(1),
                call!(CARET, "getMark", "()I"),
                LocalGet(3),
                I32Ne,
                If(EMPTY),
                LocalGet(0),
                lit(l, "AccessibleSelection"),
                RefNull(NULL_REF),
                LocalGet(0),
                call!(ACCESS_TEXT, "getSelectedText", READ),
                fire!(),
                End,
            ]);
        }
        "textChanged" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, ops::NOTIFY)?;
            let init = l
                .construct(class, &method(ops::NOTIFY, "<init>", ops::INIT), id, id)?
                .context("accessible text notification")?;
            c.extend([
                stat!(UTILITIES, "isEventDispatchThread", "()Z"),
                If(EMPTY),
                LocalGet(0),
                lit(l, "AccessibleText"),
                LocalGet(1),
                LocalGet(2),
                fire!(),
                Else,
                l.new_object(id),
                LocalTee(4),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                Call(init),
                LocalGet(4),
                stat!(UTILITIES, "invokeLater", "(Ljava/lang/Runnable;)V"),
                End,
            ]);
        }
        "flushRemoval" => {
            locals.push(PAYLOAD);
            get!("pendingRemoval", ops::SEQ);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY)]);
            put!("pendingRemoval", ops::SEQ, RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                LocalGet(2),
                RefNull(NULL_REF),
                call!(ACCESS_TEXT, "textChanged", DELTA),
                End,
            ]);
        }
        "changedUpdate" => c.extend([
            LocalGet(0),
            RefNull(NULL_REF),
            LocalGet(1),
            call!(DOC_EVENT, "getOffset", "()I"),
            box_int!(),
            call!(ACCESS_TEXT, "textChanged", DELTA),
        ]),
        "insertUpdate" | "removeUpdate" => {
            let insert = k == "insertUpdate";
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
            ]);
            get!("previousText", STR);
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                call!(DOC_EVENT, "getDocument", GET_DOC),
                LocalTee(4),
                LocalGet(next),
                call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                RefEq,
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(3),
                call!(STRING, "length", "()I"),
                LocalGet(1),
                call!(DOC_EVENT, "getLength", "()I"),
                LocalTee(6),
                if insert { I32Add } else { I32Sub },
                LocalGet(4),
                call!(DOC, "getLength", "()I"),
                I32Ne,
                If(EMPTY),
            ]);
            snapshot!();
            c.extend([
                Return,
                End,
                LocalGet(1),
                call!(DOC_EVENT, "getOffset", "()I"),
                LocalTee(5),
                LocalGet(6),
                I32Add,
                LocalSet(6),
            ]);
            let id = l.allocate(class, SEQUENCE)?;
            let init = l
                .construct(
                    class,
                    &method(SEQUENCE, "<init>", "(IILjava/lang/String;)V"),
                    id,
                    id,
                )?
                .context("accessible text delta")?;
            if insert {
                snapshot!();
                get!("previousText", STR);
                c.push(LocalSet(3));
                get!("pendingRemoval", ops::SEQ);
                c.extend([LocalTee(8), RefIsNull, I32Eqz, If(EMPTY)]);
                field(
                    id,
                    read_slot(l, class, m, SEQUENCE, "startIndex", "I")?,
                    8,
                    &mut c,
                );
                c.extend([LocalGet(5), I32Ne, If(EMPTY)]);
                flush!();
                c.extend([RefNull(NULL_REF), LocalSet(8), End, End]);
            } else {
                flush!();
            }
            c.extend([
                l.new_object(id),
                LocalTee(7),
                LocalGet(5),
                LocalGet(6),
                LocalGet(3),
                LocalGet(5),
                LocalGet(6),
                call!(STRING, "substring", "(II)Ljava/lang/String;"),
                Call(init),
            ]);
            if insert {
                put!("pendingRemoval", ops::SEQ, RefNull(NULL_REF));
                c.extend([
                    LocalGet(0),
                    LocalGet(8),
                    LocalGet(7),
                    call!(ACCESS_TEXT, "textChanged", DELTA),
                ]);
            } else {
                put!("pendingRemoval", ops::SEQ, LocalGet(7));
                snapshot!();
                let base = l.classes.load(BASE_DOC)?;
                c.extend([
                    LocalGet(4),
                    RefTestNonNull(HeapType::Concrete(base)),
                    If(EMPTY),
                ]);
                field(
                    base,
                    read_slot(l, class, m, BASE_DOC, "replacementEnd", LIST_REF)?,
                    4,
                    &mut c,
                );
                c.extend([
                    LocalTee(8),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(8),
                    LocalGet(0),
                    call!(LIST, "add", "(Ljava/lang/Object;)Z"),
                    W::Drop,
                    Return,
                    End,
                    End,
                ]);
                flush!();
            }
        }
        _ => bail!("unknown accessible text event {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
