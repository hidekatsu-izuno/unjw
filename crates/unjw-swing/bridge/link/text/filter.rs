//! Dispatch application filters on the public edit path. The document's
//! stable bypass enters the normal event and undo machinery directly.
use super::*;
use unjw_swing::api::text::filter::*;

pub(super) fn handles(name: &str, key: &str) -> bool {
    binding_filter(name)
        || name == BASE_DOC
            && matches!(
                key,
                "remove"
                    | "insertString"
                    | "replace"
                    | "getDocumentFilter"
                    | "setDocumentFilter"
                    | "getFilterBypass"
            )
        || name == PLAIN && matches!(key, "insertString" | "filterNewlines")
}

use unjw_swing::api::text::filter::binding as binding_filter;

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    macro_rules! invoke {
        ($owner:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! skip_empty {
        ($text:expr) => {
            c.extend([
                LocalGet($text),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet($text),
                invoke!(STRING, "length", "()I"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
            ])
        };
    }
    match m.class.as_str() {
        FILTER | BYPASS if key == "<init>" => {}
        FILTER => {
            let desc = match key {
                "remove" => "(II)V",
                "replace" => REPLACE,
                _ => INSERT_TEXT,
            };
            c.extend((1..next).map(LocalGet));
            c.push(invoke!(BYPASS, key, desc));
        }
        DEFAULT_BYPASS => {
            if key == "<init>" {
                let doc = slot(l, class, m, DEFAULT_BYPASS, "document", DOC_DESC)?;
                c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, doc)]);
            } else {
                let doc = read_slot(l, class, m, DEFAULT_BYPASS, "document", DOC_DESC)?;
                field(class, doc, 0, &mut c);
                match key {
                    "getDocument" => {}
                    "insertString" => {
                        locals.push(PAYLOAD);
                        c.extend([
                            LocalTee(next),
                            RefTestNonNull(HeapType::Concrete(l.classes.load(PLAIN)?)),
                            If(EMPTY),
                            LocalGet(next),
                            LocalGet(2),
                            invoke!(PLAIN, "filterNewlines", NEWLINES),
                            LocalSet(2),
                            End,
                            LocalGet(next),
                            LocalGet(1),
                            LocalGet(2),
                            LocalGet(3),
                            invoke!(BASE_DOC, "handleInsertString", INSERT_TEXT),
                        ]);
                    }
                    _ => {
                        c.extend([
                            LocalGet(1),
                            LocalGet(2),
                            invoke!(BASE_DOC, "handleRemove", "(II)V"),
                        ]);
                        if key == "replace" {
                            c.extend([
                                LocalGet(0),
                                LocalGet(1),
                                LocalGet(3),
                                LocalGet(4),
                                invoke!(DEFAULT_BYPASS, "insertString", INSERT_TEXT),
                            ]);
                        }
                    }
                }
            }
        }
        PLAIN if key == "filterNewlines" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                LocalGet(0),
                literal(l, "filterNewlines"),
                invoke!(
                    BASE_DOC,
                    "getProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                invoke!("java/lang/Boolean", "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                LocalGet(1),
                I32Const(10),
                I32Const(32),
                invoke!(STRING, "replace", "(CC)Ljava/lang/String;"),
                Return,
                End,
                LocalGet(1),
            ]);
        }
        PLAIN => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(0),
                LocalGet(2),
                invoke!(PLAIN, "filterNewlines", NEWLINES),
                LocalGet(3),
                Call(
                    l.special_call(class, &method(BASE_DOC, key, INSERT_TEXT), false)?
                        .0,
                ),
            ]);
        }
        BASE_DOC if key == "getDocumentFilter" => {
            field(
                class,
                read_slot(l, class, m, BASE_DOC, "documentFilter", FILTER_DESC)?,
                0,
                &mut c,
            );
        }
        BASE_DOC if key == "setDocumentFilter" => {
            let index = slot(l, class, m, BASE_DOC, "documentFilter", FILTER_DESC)?;
            c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]);
        }
        BASE_DOC if key == "getFilterBypass" => {
            let index = slot(l, class, m, BASE_DOC, "filterBypass", BYPASS_DESC)?;
            let id = l.allocate(class, DEFAULT_BYPASS)?;
            let init = l
                .construct(
                    class,
                    &method(DEFAULT_BYPASS, "<init>", INIT_BYPASS),
                    id,
                    id,
                )?
                .context("document filter bypass")?;
            locals.push(PAYLOAD);
            field(class, index, 0, &mut c);
            c.extend([
                LocalTee(next),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(next),
                LocalGet(0),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(next),
                store(class, index),
                End,
                LocalGet(next),
            ]);
        }
        BASE_DOC => {
            locals.push(PAYLOAD);
            if key == "insertString" {
                skip_empty!(2);
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(BASE_DOC, "getLength", "()I"),
                    LocalTee(next + 1),
                    I32GtS,
                    If(EMPTY),
                ]);
                bad_location(l, class, next, "Invalid insert", next + 1, &mut c)?;
                c.push(End);
            } else if key == "replace" {
                c.extend([LocalGet(2), I32Eqz, If(EMPTY)]);
                skip_empty!(3);
                c.push(End);
            }
            c.extend([
                LocalGet(0),
                invoke!(BASE_DOC, "getDocumentFilter", GET_FILTER),
                LocalSet(next),
                LocalGet(0),
                invoke!(BASE_DOC, "writeLock", "()V"),
            ]);
            let mut end_slot = 0;
            if key == "replace" {
                // Only a nonempty replacement can pair removal and insertion.
                locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
                end_slot = slot(
                    l,
                    class,
                    m,
                    BASE_DOC,
                    "replacementEnd",
                    "Ljava/util/ArrayList;",
                )?;
                field(class, end_slot, 0, &mut c);
                let id = l.allocate(class, "java/util/ArrayList")?;
                let init = l
                    .construct(
                        class,
                        &method("java/util/ArrayList", "<init>", "()V"),
                        id,
                        id,
                    )?
                    .context("replace listeners")?;
                c.extend([
                    LocalSet(next + 1),
                    LocalGet(2),
                    I32Const(0),
                    I32GtS,
                    LocalGet(3),
                    RefIsNull,
                    I32Eqz,
                    I32And,
                    If(EMPTY),
                    LocalGet(3),
                    invoke!(STRING, "length", "()I"),
                    If(EMPTY),
                    l.new_object(id),
                    LocalTee(next + 2),
                    Call(init),
                    End,
                    End,
                    LocalGet(0),
                    cast(class),
                    LocalGet(next + 2),
                    store(class, end_slot),
                ]);
            }
            c.extend([
                Block(EMPTY),
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    EMPTY,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(next),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(next),
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(BASE_DOC, "getFilterBypass", GET_BYPASS),
                        false,
                    )?
                    .0,
                ),
            ]);
            c.extend((1..next).map(LocalGet));
            c.extend([invoke!(FILTER, key, &callback(&m.descriptor)), Else]);
            if key == "replace" {
                c.extend([
                    LocalGet(2),
                    I32Const(0),
                    I32GtS,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    invoke!(BASE_DOC, "remove", "(II)V"),
                    End,
                ]);
                c.extend([
                    LocalGet(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    invoke!(STRING, "length", "()I"),
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(3),
                    LocalGet(4),
                    invoke!(BASE_DOC, "insertString", INSERT_TEXT),
                    End,
                    End,
                ]);
            } else {
                c.extend((0..next).map(LocalGet));
                c.push(invoke!(
                    BASE_DOC,
                    if key == "remove" {
                        "handleRemove"
                    } else {
                        "handleInsertString"
                    },
                    &m.descriptor
                ));
            }
            // Both the normal and exceptional path release exactly one write lock.
            let unlock = invoke!(BASE_DOC, "writeUnlock", "()V");
            c.extend([End, Br(2), End, Unreachable, End]);
            if key == "replace" {
                use unjw_swing::api::accessible::ACCESS_TEXT;
                // Restore nested state before callbacks, even if the filter threw.
                c.extend([
                    LocalSet(next + 4),
                    End,
                    LocalGet(0),
                    cast(class),
                    LocalGet(next + 1),
                    store(class, end_slot),
                    Block(EMPTY),
                    Block(BlockType::Result(PAYLOAD)),
                    TryTable(
                        EMPTY,
                        std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                            tag: exceptions::TAG,
                            label: 0,
                        }]),
                    ),
                    LocalGet(next + 2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(next + 3),
                    LocalGet(next + 2),
                    invoke!("java/util/ArrayList", "size", "()I"),
                    I32GeU,
                    BrIf(1),
                    LocalGet(next + 2),
                    LocalGet(next + 3),
                    invoke!("java/util/ArrayList", "get", "(I)Ljava/lang/Object;"),
                    invoke!(ACCESS_TEXT, "flushRemoval", "()V"),
                    LocalGet(next + 3),
                    I32Const(1),
                    I32Add,
                    LocalSet(next + 3),
                    Br(0),
                    End,
                    End,
                    End,
                    Br(2),
                    End,
                    Unreachable,
                    End,
                    LocalSet(next + 4),
                    End,
                    LocalGet(0),
                    unlock,
                    LocalGet(next + 4),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(next + 4),
                    Throw(exceptions::TAG),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    unlock.clone(),
                    Throw(exceptions::TAG),
                    End,
                    LocalGet(0),
                    unlock,
                ]);
            }
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
