//! The guest retains its UTF-16 snapshot and listener references. Editing,
//! line mapping and bounds checks run in the Rust PlainDocument model.
use super::*;
use unjw_swing::TextOperation;
use unjw_swing::api::text::*;
mod content;
mod dump;
mod elements;
mod field_input;
mod filter;
mod listeners;
mod locked_edit;
mod password;
mod plain;
mod segment;
mod state;
mod tabs;
mod undo;
mod widgets;
const EMPTY: BlockType = BlockType::Empty;
const STRING: &str = "java/lang/String";
const MAP: &str = "java/util/Dictionary";
type Op = W<'static>;

fn literal<R: Read + Seek>(l: &mut Linker<R>, text: &str) -> Op {
    Call(l.string_literal(&text.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn event_type<R: Read + Seek>(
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
pub(super) fn bad_location<R: Read + Seek>(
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
    if m.class == locked_event::WRAPPER {
        return locked_edit::bind(l, class, m);
    }
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    let mut c = vec![];
    if key != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    if unjw_swing::api::text::content::binding(&m.class) {
        return content::bind(l, class, m, c);
    }
    if filter::handles(&m.class, key) {
        return filter::bind(l, class, m, c);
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
        BASE_DOC
            if matches!(
                key,
                "<init>" | "getContent" | "getLength" | "getText" | "createPosition"
            ) =>
        {
            return content::document::bind(l, class, m, c);
        }
        ABSTRACT_ELEMENT | BASE_DOC if key == "dump" => return dump::bind(l, class, m, c),
        BRANCH | LEAF | ABSTRACT_ELEMENT => return elements::bind(l, class, m, c),
        BASE_DOC
            if matches!(
                key,
                "getDefaultRootElement"
                    | "getParagraphElement"
                    | "getStartPosition"
                    | "getEndPosition"
            ) =>
        {
            return elements::bind(l, class, m, c);
        }
        SEGMENT => return segment::bind(l, class, m, c),
        PASSWORD if matches!(key, "setText" | "getText" | "copy" | "cut" | "updateUI") => {
            return password::bind(l, class, m, c);
        }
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
        EVENT_IMPL if key == "addEdit" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(COMPOUND, key, ADD_EDIT), false)?
                        .0,
                ),
            ]);
        }
        EVENT_IMPL if key == "toString" => {
            field(
                class,
                read_slot(l, class, m, COMPOUND, "edits", EDITS)?,
                0,
                &mut c,
            );
            c.push(invoke!(
                "java/util/Vector",
                "toString",
                "()Ljava/lang/String;"
            ));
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
            c.extend([LocalGet(1), RefEq, If(EMPTY), LocalGet(2), Return, End, End]);
            // Also search edits supplied by document subclasses. Small events
            // return the first match. Large events index the latest change.
            locals.extend([PAYLOAD, ValType::I32, ValType::I32, PAYLOAD]);
            field(
                class,
                read_slot(l, class, m, COMPOUND, "edits", EDITS)?,
                0,
                &mut c,
            );
            let change = l.classes.load(ELEMENT_CHANGE)?;
            c.extend([
                LocalTee(3),
                invoke!("java/util/Vector", "size", "()I"),
                LocalSet(5),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(5),
                I32GeU,
                BrIf(1),
                LocalGet(3),
                LocalGet(4),
                invoke!("java/util/Vector", "elementAt", "(I)Ljava/lang/Object;"),
                LocalTee(2),
            ]);
            l.type_test(change, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(1),
                LocalGet(2),
                Call(
                    l.virtual_call(class, &method(ELEMENT_CHANGE, "getElement", GET_ROOT), true)?
                        .0,
                ),
                invoke!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                LocalGet(2),
                LocalSet(6),
                LocalGet(5),
                I32Const(12),
                I32LtS,
                BrIf(3),
                End,
                End,
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
                LocalGet(6),
            ]);
        }
        EVENT_IMPL => {
            if key == "<init>" {
                let parent = l.classes.load(COMPOUND)?;
                let init = l
                    .construct(class, &method(COMPOUND, "<init>", "()V"), parent, class)?
                    .context("compound edit")?;
                c.extend([LocalGet(0), Call(init)]);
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
        BASE_DOC if key.contains("Listener") => return listeners::bind(l, class, m, c),
        PLAIN if key != "<init>" => return plain::bind(l, class, m, c),
        BASE_DOC
            if matches!(
                key,
                "updatePlainLines" | "insertUpdate" | "removeUpdate" | "postRemoveUpdate"
            ) =>
        {
            return plain::bind(l, class, m, c);
        }
        PLAIN => {
            let base = l.classes.load(BASE_DOC)?;
            let init = l
                .construct(
                    class,
                    &method(BASE_DOC, "<init>", &m.descriptor),
                    base,
                    class,
                )?
                .context("plain document")?;
            c.push(LocalGet(0));
            if next == 2 {
                c.push(LocalGet(1));
            }
            c.extend([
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
                LocalGet(0),
                cast(class),
                LocalGet(0),
                invoke!(
                    PLAIN,
                    "createDefaultRoot",
                    unjw_swing::api::element_buffer::ROOT
                ),
                store(class, slot(l, class, m, BASE_DOC, "root", OBJ)?),
            ]);
        }
        BASE_DOC => {
            let units = slot(l, class, m, BASE_DOC, "units", "[C")?;
            let chars = l.classes.load("[C")?;

            match key {
                "getAsynchronousLoadPriority" | "setAsynchronousLoadPriority" => {
                    super::html_kit::priority(
                        l,
                        class,
                        key,
                        "load priority",
                        -1,
                        &mut locals,
                        &mut c,
                    )?;
                }
                "getProperty" => {
                    c.extend([
                        LocalGet(0),
                        invoke!(
                            BASE_DOC,
                            "getDocumentProperties",
                            unjw_swing::api::document_roots::GET_DICT
                        ),
                    ]);
                    c.extend([
                        LocalGet(1),
                        invoke!(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    ]);
                }
                "putProperty" => {
                    c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
                    c.extend([
                        LocalGet(0),
                        invoke!(
                            BASE_DOC,
                            "getDocumentProperties",
                            unjw_swing::api::document_roots::GET_DICT
                        ),
                    ]);
                    c.extend([
                        LocalGet(1),
                        invoke!(MAP, "remove", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                        Drop,
                        Else,
                    ]);
                    c.extend([
                        LocalGet(0),
                        invoke!(
                            BASE_DOC,
                            "getDocumentProperties",
                            unjw_swing::api::document_roots::GET_DICT
                        ),
                    ]);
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
                    plain::property_update(l, class, &mut c)?;
                }
                "fireInsertUpdate"
                | "fireRemoveUpdate"
                | "fireChangedUpdate"
                | "fireUndoableEditUpdate" => {
                    let undo = key == "fireUndoableEditUpdate";
                    if undo {
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            Call(l.call(
                                class,
                                &method(locked_event::WRAPPER, "wrap", locked_event::WRAP),
                                false,
                            )?),
                            LocalSet(1),
                        ]);
                    }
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
                    let flag = slot(l, class, m, BASE_DOC, "notifyingListeners", "Z")?;
                    let set_flag = |v| [LocalGet(0), cast(class), I32Const(v), store(class, flag)];
                    if !undo {
                        c.extend(set_flag(1));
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
                        ]);
                    }
                    l.classes.load(array)?;
                    let listeners = l
                        .classes
                        .reference_array()
                        .context("document listener array")?;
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
                    if !undo {
                        c.extend([Br(2), End, Unreachable, End]);
                        c.extend(set_flag(0));
                        c.extend([Throw(exceptions::TAG), End]);
                        c.extend(set_flag(0));
                    }
                }
                "handleElementSpecs" | "handleInsertString" | "handleRemove" | "unjwInsert"
                | "unjwRemove" => {
                    let replay = key.starts_with("unjw");
                    let record = !replay;
                    if record {
                        content::document::refresh(l, class, m, &mut c)?;
                    }
                    let (operation, message) = match key {
                        "handleElementSpecs" | "handleInsertString" | "unjwInsert" => {
                            (TextOperation::Insert, "Invalid insert")
                        }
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
                            I32Const(0),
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
                    bad_location(l, class, next + 2, message, next + 1, &mut c)?;
                    c.push(End);
                    let kind = l.classes.load(EVENT_KIND)?;
                    let index = event_type(l, class, m, if insert { "INSERT" } else { "REMOVE" })?;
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
                        listeners::count(l, class, m, true, &mut c)?;
                        c.extend([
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
                    // Record the application's own storage edit. Replays already
                    // changed the content through this edit in undo.rs.
                    let storage_edit = next + locals.len() as u32;
                    locals.push(PAYLOAD);
                    let event_lines = slot(l, class, m, EVENT_IMPL, "lines", OBJ)?;
                    let pending = slot(l, class, m, EVENT_IMPL, "pendingUnits", "[C")?;
                    c.extend([
                        Call(l.initialize(kind)),
                        l.new_object(event),
                        LocalTee(next + 2),
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(next + 1),
                        GlobalGet(index),
                        Call(ctor),
                    ]);
                    use unjw_swing::api::styled;
                    let ty = l.classes.load(styled::DOC)?;
                    let saved = next + locals.len() as u32;
                    locals.push(PAYLOAD);
                    // removeUpdate runs before the content changes. Keep the
                    // previous paragraph tree for the undo event.
                    if record {
                        c.extend([
                            LocalGet(0),
                            RefTestNonNull(HeapType::Concrete(ty)),
                            If(EMPTY),
                            LocalGet(0),
                            invoke!(styled::DOC, "snapshot", styled::SNAPSHOT),
                            LocalSet(saved),
                            End,
                        ]);
                    }
                    if record {
                        c.extend([
                            LocalGet(next + 2),
                            cast(event),
                            LocalGet(next),
                            store(event, pending),
                        ]);
                        if !insert {
                            c.extend([
                                LocalGet(0),
                                LocalGet(next + 2),
                                invoke!(BASE_DOC, "removeUpdate", REMOVE_UPDATE),
                            ]);
                        }
                        content::document::edit(l, class, m, insert, storage_edit, &mut c)?;
                    }
                    if record {
                        c.extend([
                            LocalGet(0),
                            RefTestNonNull(HeapType::Concrete(l.classes.load(PLAIN)?)),
                            If(EMPTY),
                            LocalGet(0),
                            cast(class),
                            LocalGet(next),
                            store(class, units),
                            Else,
                        ]);
                    }
                    let lines = elements::edited(l, class, m, next, insert, &mut locals, &mut c)?;
                    c.extend([
                        LocalGet(next + 2),
                        cast(event),
                        LocalGet(lines),
                        store(event, event_lines),
                    ]);
                    if record {
                        c.push(End);
                    }
                    if replay {
                        c.extend([
                            LocalGet(0),
                            RefTestNonNull(HeapType::Concrete(ty)),
                            If(EMPTY),
                            LocalGet(0),
                            LocalGet(3),
                            invoke!(styled::DOC, "swapRuns", styled::SWAP),
                            End,
                        ]);
                    }
                    if record {
                        if insert {
                            plain::layout(l, class, next, &mut c)?;
                        }
                        c.extend([LocalGet(0), LocalGet(next + 2)]);
                        if insert {
                            c.extend([
                                LocalGet(3),
                                invoke!(BASE_DOC, "insertUpdate", INSERT_UPDATE),
                            ]);
                        } else {
                            c.push(invoke!(BASE_DOC, "postRemoveUpdate", REMOVE_UPDATE));
                        }
                        c.extend([
                            LocalGet(next + 2),
                            cast(event),
                            RefNull(NULL_REF),
                            store(event, pending),
                        ]);
                    } else {
                        c.extend([LocalGet(0), invoke!(BASE_DOC, "refreshBidi", "()V")]);
                    }
                    if key == "handleElementSpecs" {
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            LocalGet(next + 1),
                            LocalGet(4),
                            LocalGet(next + 2),
                            invoke!(
                                styled::DOC,
                                "applyElementSpecs",
                                unjw_swing::api::element_buffer::INSERT
                            ),
                        ]);
                    }
                    c.extend([
                        LocalGet(next + 2),
                        invoke!(COMPOUND, "end", "()V"),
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
                            LocalGet(storage_edit),
                            RefIsNull,
                            I32Or,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(next + 2),
                            cast(event),
                            LocalGet(storage_edit),
                            store(
                                event,
                                slot(l, class, m, EVENT_IMPL, "contentEdit", EDIT_TYPE)?,
                            ),
                            LocalGet(next + 2),
                            cast(event),
                            LocalGet(next + 4),
                            store(event, change),
                            LocalGet(next + 2),
                            cast(event),
                            LocalGet(saved),
                            store(
                                event,
                                slot(l, class, m, EVENT_IMPL, "savedRuns", ELEMENT_ARRAY)?,
                            ),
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
                _ => bail!("unknown document operation {key}"),
            }
        }
        _ => bail!("unknown document class"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
