//! The guest retains its UTF-16 snapshot and listener references. Editing,
//! line mapping and bounds checks run in the Rust PlainDocument model.
use super::*;
use crate::java::classfile::swing::text::*;
use unjw_swing::TextOperation;
mod elements;
mod field_input;
mod segment;
mod state;
mod tabs;
mod undo;
mod widgets;
const EMPTY: BlockType = BlockType::Empty;
const STRING: &str = "java/lang/String";
const MAP: &str = "java/util/HashMap";
type Op = W<'static>;

fn literal<R: Read + Seek>(l: &mut Linker<R>, text: &str) -> Op {
    Call(l.string_literal(&text.encode_utf16().collect::<Vec<_>>()).1)
}
fn event_type<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    key: &str,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: EVENT_KIND.into(),
            name: key.into(),
            descriptor: KIND_DESC.into(),
        },
        true,
        m.name == "<clinit>",
    )?
    .index)
}
fn bad_location<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    temp: u32,
    message: &str,
    index: u32,
    c: &mut Vec<Op>,
) -> Result<()> {
    let id = l.allocate(class, BAD)?;
    let ctor = l
        .construct(
            class,
            &method(BAD, "<init>", "(Ljava/lang/String;I)V"),
            id,
            id,
        )?
        .context("bad location")?;
    c.extend([
        l.new_object(id),
        LocalTee(temp),
        literal(l, message),
        LocalGet(index),
        Call(ctor),
        LocalGet(temp),
        Throw(TAG),
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    let mut c = vec![];
    if key != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $key, $desc),
                    matches!($owner, UNDO_LISTENER | DOC_LISTENER | "java/lang/Runnable"),
                )?
                .0,
            )
        };
    }
    match m.class.as_str() {
        TAB_STOP | TAB_SET => return tabs::bind(l, class, m, c),
        SUPPORT if key == "toString" => return undo::bind(l, class, m, c),
        SUPPORT | STATE_EDIT => return state::bind(l, class, m, c),
        BASE_EDIT | COMPOUND | HISTORY | NO_UNDO | NO_REDO | UNDO_EVENT => {
            return undo::bind(l, class, m, c);
        }
        EVENT_IMPL
            if key.ends_with("PresentationName")
                || matches!(key, "undo" | "redo" | "isSignificant") =>
        {
            return undo::bind(l, class, m, c);
        }
        MARK | BRANCH | LEAF | ABSTRACT_ELEMENT => return elements::bind(l, class, m, c),
        BASE_DOC
            if matches!(
                key,
                "getDefaultRootElement"
                    | "getParagraphElement"
                    | "createPosition"
                    | "getStartPosition"
                    | "getEndPosition"
            ) =>
        {
            return elements::bind(l, class, m, c);
        }
        SEGMENT => return segment::bind(l, class, m, c),
        TEXT_COMPONENT | AREA | INPUT | PASSWORD => return widgets::bind(l, class, m, c),
        BAD => {
            let offset = slot(l, class, m, BAD, "offs", "I")?;
            if key == "<init>" {
                let base = l.classes.load("java/lang/Exception")?;
                let init = l
                    .construct(
                        class,
                        &method("java/lang/Exception", "<init>", "(Ljava/lang/String;)V"),
                        base,
                        class,
                    )?
                    .context("exception")?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(init),
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    store(class, offset),
                ]);
            } else {
                field(class, offset, 0, &mut c);
            }
        }
        EVENT_KIND => {
            let name = slot(l, class, m, EVENT_KIND, "name", "Ljava/lang/String;")?;
            if key == "<clinit>" {
                l.allocate(class, EVENT_KIND)?;
                locals.push(PAYLOAD);
                for kind in ["INSERT", "REMOVE", "CHANGE"] {
                    let index = event_type(l, class, m, kind)?;
                    c.extend([
                        l.new_object(class),
                        LocalTee(0),
                        cast(class),
                        literal(l, kind),
                        store(class, name),
                        LocalGet(0),
                        GlobalSet(index),
                    ]);
                }
            } else {
                field(class, name, 0, &mut c);
            }
        }
        LINE_CHANGE => {
            let (prop, ty) = match key {
                "getElement" => ("element", "Ljavax/swing/text/Element;"),
                "getIndex" => ("index", "I"),
                "getChildrenRemoved" => ("removed", ELEMENT_ARRAY),
                _ => ("added", ELEMENT_ARRAY),
            };
            field(class, slot(l, class, m, LINE_CHANGE, prop, ty)?, 0, &mut c);
        }
        EVENT_IMPL if key == "getChange" => {
            let id = l.classes.load(LINE_CHANGE)?;
            locals.push(PAYLOAD);
            field(
                class,
                slot(l, class, m, EVENT_IMPL, "lines", OBJ)?,
                0,
                &mut c,
            );
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY)]);
            field(
                id,
                slot(
                    l,
                    class,
                    m,
                    LINE_CHANGE,
                    "element",
                    "Ljavax/swing/text/Element;",
                )?,
                2,
                &mut c,
            );
            c.extend([
                LocalGet(1),
                RefEq,
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
                End,
                RefNull(NULL_REF),
            ]);
        }
        EVENT_IMPL => {
            if key == "<init>" {
                let parent = l.classes.load(COMPOUND)?;
                let init = l
                    .construct(class, &method(COMPOUND, "<init>", "()V"), parent, class)?
                    .context("compound edit")?;
                c.extend([
                    LocalGet(0),
                    Call(init),
                    LocalGet(0),
                    invoke!(COMPOUND, "end", "()V"),
                ]);
            }
            for (i, (name, ty, getter)) in [
                ("document", "Ljavax/swing/text/Document;", "getDocument"),
                ("offset", "I", "getOffset"),
                ("length", "I", "getLength"),
                ("type", KIND_DESC, "getType"),
            ]
            .into_iter()
            .enumerate()
            {
                let idx = slot(l, class, m, EVENT_IMPL, name, ty)?;
                if key == "<init>" {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(i as u32 + 1),
                        store(class, idx),
                    ]);
                } else if key == getter {
                    field(class, idx, 0, &mut c);
                }
            }
        }
        PLAIN => {
            let base = l.classes.load(BASE_DOC)?;
            let init = l
                .construct(class, &method(BASE_DOC, "<init>", "()V"), base, class)?
                .context("plain document")?;
            c.extend([
                LocalGet(0),
                Call(init),
                LocalGet(0),
                literal(l, "tabSize"),
                I32Const(8),
                Call(l.call(
                    class,
                    &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                    false,
                )?),
                invoke!(
                    BASE_DOC,
                    "putProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        BASE_DOC => {
            let units = slot(l, class, m, BASE_DOC, "units", "[C")?;
            let chars = l.classes.load("[C")?;
            let props = slot(l, class, m, BASE_DOC, "properties", "Ljava/util/HashMap;")?;
            match key {
                "<init>" => {
                    let id = l.allocate(class, MAP)?;
                    let init = l
                        .construct(class, &method(MAP, "<init>", "()V"), id, id)?
                        .context("document properties")?;
                    locals.push(PAYLOAD);
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        I32Const(0),
                        l.new_array(chars),
                        store(class, units),
                        l.new_object(id),
                        LocalTee(1),
                        Call(init),
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        store(class, props),
                    ]);
                }
                "getLength" => {
                    field(class, units, 0, &mut c);
                    c.extend([cast(chars), ArrayLen]);
                }
                "getProperty" => {
                    field(class, props, 0, &mut c);
                    c.extend([
                        LocalGet(1),
                        invoke!(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    ]);
                }
                "putProperty" => {
                    c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
                    field(class, props, 0, &mut c);
                    c.extend([
                        LocalGet(1),
                        invoke!(MAP, "remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                        Drop,
                        Else,
                    ]);
                    field(class, props, 0, &mut c);
                    c.extend([
                        LocalGet(1),
                        LocalGet(2),
                        invoke!(
                            MAP,
                            "put",
                            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                        ),
                        Drop,
                        End,
                    ]);
                }
                "render" => c.extend([LocalGet(1), invoke!("java/lang/Runnable", "run", "()V")]),
                "replace" => c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    invoke!(BASE_DOC, "remove", "(II)V"),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(3),
                    LocalGet(4),
                    invoke!(BASE_DOC, "insertString", INSERT_TEXT),
                ]),
                "fireInsertUpdate"
                | "fireRemoveUpdate"
                | "fireChangedUpdate"
                | "fireUndoableEditUpdate" => {
                    let undo = key == "fireUndoableEditUpdate";
                    let (listener, array, getter, desc) = if undo {
                        (
                            UNDO_LISTENER,
                            UNDO_ARRAY,
                            "getUndoableEditListeners",
                            UNDO_CALLBACK,
                        )
                    } else {
                        (DOC_LISTENER, DOC_ARRAY, "getDocumentListeners", CALLBACK)
                    };
                    let callback = match key {
                        "fireUndoableEditUpdate" => "undoableEditHappened",
                        "fireInsertUpdate" => "insertUpdate",
                        "fireRemoveUpdate" => "removeUpdate",
                        _ => "changedUpdate",
                    };
                    let listeners = l.classes.load(array)?;
                    locals.extend([PAYLOAD, ValType::I32]);
                    c.extend([
                        LocalGet(0),
                        invoke!(BASE_DOC, getter, &format!("(){array}")),
                        LocalSet(2),
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(3),
                        LocalGet(2),
                        cast(listeners),
                        ArrayLen,
                        I32GeU,
                        BrIf(1),
                        LocalGet(2),
                        cast(listeners),
                        LocalGet(3),
                        ArrayGet(listeners),
                        LocalGet(1),
                        invoke!(listener, callback, desc),
                        LocalGet(3),
                        I32Const(1),
                        I32Add,
                        LocalSet(3),
                        Br(0),
                        End,
                        End,
                    ]);
                }
                "getText" | "insertString" | "remove" | "unjwInsert" | "unjwRemove" => {
                    let replay = key.starts_with("unjw");
                    let record = !replay && key != "getText";
                    let (operation, message) = match key {
                        "getText" => (TextOperation::Read, "Invalid location"),
                        "insertString" | "unjwInsert" => (TextOperation::Insert, "Invalid insert"),
                        _ => (TextOperation::Remove, "Invalid remove"),
                    };
                    locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
                    let insert = operation == TextOperation::Insert;
                    if insert {
                        c.extend([LocalGet(2), RefIsNull, If(EMPTY), Return, End]);
                    }
                    field(class, units, 0, &mut c);
                    c.extend([cast(chars), I32Const(operation as i32), LocalGet(1)]);
                    if replay && insert {
                        c.extend([I32Const(0), LocalGet(2), cast(chars), I32Const(0)]);
                    } else if insert {
                        c.extend([
                            I32Const(0),
                            LocalGet(2),
                            invoke!(STRING, "toCharArray", "()[C"),
                            cast(chars),
                            LocalGet(0),
                            literal(l, "filterNewlines"),
                            invoke!(
                                BASE_DOC,
                                "getProperty",
                                "(Ljava/lang/Object;)Ljava/lang/Object;"
                            ),
                            LocalTee(next),
                            RefIsNull,
                            If(BlockType::Result(ValType::I32)),
                            I32Const(0),
                            Else,
                            LocalGet(next),
                            I32Const(1),
                            Call(l.call(
                                class,
                                &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                                false,
                            )?),
                            invoke!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                            End,
                        ]);
                    } else {
                        c.extend([LocalGet(2), RefNull(HeapType::Concrete(chars)), I32Const(0)]);
                    }
                    c.push(Call(l.import(Import::SwingText)));
                    locals.push(ValType::I32);
                    c.extend([
                        LocalSet(next + 3),
                        LocalSet(next + 1),
                        LocalSet(next),
                        LocalGet(next + 3),
                        If(EMPTY),
                    ]);
                    if key == "getText" {
                        c.extend([LocalGet(2), I32Const(0), I32LtS, If(EMPTY)]);
                        bad_location(
                            l,
                            class,
                            next + 2,
                            "Length must be positive",
                            next + 1,
                            &mut c,
                        )?;
                        c.push(End);
                    }
                    bad_location(l, class, next + 2, message, next + 1, &mut c)?;
                    c.push(End);
                    if key == "getText" {
                        if next == 3 {
                            c.extend([
                                LocalGet(next),
                                Call(l.call(
                                    class,
                                    &method(STRING, "valueOf", "([C)Ljava/lang/String;"),
                                    false,
                                )?),
                            ]);
                        } else {
                            nonnull(3, l, &mut c);
                            let segment = l.classes.load(SEGMENT)?;
                            for (name, ty, value) in [
                                ("array", "[C", LocalGet(next)),
                                ("offset", "I", I32Const(0)),
                                ("count", "I", LocalGet(2)),
                            ] {
                                let index = slot(l, class, m, SEGMENT, name, ty)?;
                                c.extend([
                                    LocalGet(3),
                                    cast(segment),
                                    value,
                                    store(segment, index),
                                ]);
                            }
                        }
                    } else {
                        let kind = l.classes.load(EVENT_KIND)?;
                        let index =
                            event_type(l, class, m, if insert { "INSERT" } else { "REMOVE" })?;
                        let event = l.allocate(class, EVENT_IMPL)?;
                        let ctor = l
                            .construct(
                                class,
                                &method(EVENT_IMPL, "<init>", EVENT_INIT),
                                event,
                                event,
                            )?
                            .context("document event")?;
                        let fire = if insert {
                            "fireInsertUpdate"
                        } else {
                            "fireRemoveUpdate"
                        };
                        c.extend([LocalGet(next + 1), I32Eqz, If(EMPTY), Return, End]);
                        if record {
                            locals.push(PAYLOAD);
                            let head = slot(l, class, m, BASE_DOC, "undoListeners", OBJ)?;
                            field(class, head, 0, &mut c);
                            c.extend([
                                RefIsNull,
                                I32Eqz,
                                If(EMPTY),
                                LocalGet(next + 1),
                                l.new_array(chars),
                                LocalTee(next + 4),
                                cast(chars),
                                I32Const(0),
                            ]);
                            if insert {
                                c.push(LocalGet(next));
                            } else {
                                field(class, units, 0, &mut c);
                            }
                            c.extend([
                                cast(chars),
                                LocalGet(1),
                                LocalGet(next + 1),
                                W::ArrayCopy {
                                    array_type_index_dst: chars,
                                    array_type_index_src: chars,
                                },
                                End,
                            ]);
                        }
                        if !record {
                            locals.push(PAYLOAD);
                        }
                        let lines =
                            elements::edited(l, class, m, next, insert, &mut locals, &mut c)?;
                        let event_lines = slot(l, class, m, EVENT_IMPL, "lines", OBJ)?;
                        c.extend([
                            Call(l.initialize(kind)),
                            l.new_object(event),
                            LocalTee(next + 2),
                            LocalGet(0),
                            LocalGet(1),
                            LocalGet(next + 1),
                            GlobalGet(index),
                            Call(ctor),
                            LocalGet(next + 2),
                            cast(event),
                            LocalGet(lines),
                            store(event, event_lines),
                            LocalGet(0),
                            LocalGet(next + 2),
                            invoke!(BASE_DOC, fire, CALLBACK),
                        ]);
                        if record {
                            let change = slot(l, class, m, EVENT_IMPL, "change", "[C")?;
                            let id = l.allocate(class, UNDO_EVENT)?;
                            let init = l
                                .construct(class, &method(UNDO_EVENT, "<init>", UNDO_INIT), id, id)?
                                .context("undo event")?;
                            c.extend([
                                LocalGet(next + 4),
                                RefIsNull,
                                I32Eqz,
                                If(EMPTY),
                                LocalGet(next + 2),
                                cast(event),
                                LocalGet(next + 4),
                                store(event, change),
                                l.new_object(id),
                                LocalTee(next),
                                LocalGet(0),
                                LocalGet(next + 2),
                                Call(init),
                                LocalGet(0),
                                LocalGet(next),
                                invoke!(BASE_DOC, "fireUndoableEditUpdate", UNDO_CALLBACK),
                                End,
                            ]);
                        }
                    }
                }
                _ => bail!("unknown document operation {key}"),
            }
        }
        _ => bail!("unknown document class"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
