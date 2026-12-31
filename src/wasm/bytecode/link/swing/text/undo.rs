//! Keep Java callbacks and edit references in the guest. Rust chooses which
//! entries survive when the cursor branches or the history limit changes.
use super::*;

fn fail<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    redo: bool,
    tmp: u32,
    c: &mut Vec<Op>,
) -> Result<()> {
    let ty = if redo { NO_REDO } else { NO_UNDO };
    let id = l.allocate(class, ty)?;
    let init = l
        .construct(class, &method(ty, "<init>", "()V"), id, id)?
        .context("undo exception")?;
    c.extend([
        l.new_object(id),
        LocalTee(tmp),
        Call(init),
        LocalGet(tmp),
        Throw(TAG),
    ]);
    Ok(())
}

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let redo = matches!(key, "redo" | "canRedo" | "editToBeRedone");
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    macro_rules! call {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), $owner == EDIT)?
                    .0,
            )
        };
    }
    macro_rules! parent {
        ($owner:expr) => {
            Call(
                l.special_call(class, &method($owner, key, &m.descriptor), false)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, slot(l, class, m, name, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! set {
        ($key:expr,$ty:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, slot(l, class, m, name, $key, $ty)?),
            ])
        };
    }
    if key.ends_with("PresentationName") {
        const STR: &str = "()Ljava/lang/String;";
        let redo = key == "getRedoPresentationName";
        let ui = l.call(
            class,
            &method(
                "javax/swing/UIManager",
                "getString",
                "(Ljava/lang/Object;)Ljava/lang/String;",
            ),
            false,
        )?;
        if name == HISTORY && key == "getUndoOrRedoPresentationName" {
            get!("cursor", "I");
            get!("history", EDIT_ARRAY);
            c.extend([
                cast(l.classes.load(EDIT_ARRAY)?),
                ArrayLen,
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                call!(HISTORY, "getUndoPresentationName", STR),
                Return,
                End,
                LocalGet(0),
                call!(HISTORY, "getRedoPresentationName", STR),
            ]);
        } else if name == HISTORY {
            get!("closed", "Z");
            c.extend([
                If(EMPTY),
                LocalGet(0),
                parent!(COMPOUND),
                Return,
                End,
                LocalGet(0),
                call!(HISTORY, if redo { "canRedo" } else { "canUndo" }, "()Z"),
                If(EMPTY),
                LocalGet(0),
                call!(
                    HISTORY,
                    if redo {
                        "editToBeRedone"
                    } else {
                        "editToBeUndone"
                    },
                    GET_EDIT
                ),
                call!(EDIT, key, STR),
                Return,
                End,
                literal(
                    l,
                    if redo {
                        "AbstractUndoableEdit.redoText"
                    } else {
                        "AbstractUndoableEdit.undoText"
                    },
                ),
                Call(ui),
            ]);
        } else if name == COMPOUND {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(COMPOUND, "lastEdit", GET_EDIT),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                parent!(BASE_EDIT),
                Return,
                End,
                LocalGet(1),
                call!(EDIT, key, STR),
            ]);
        } else if key == "getPresentationName" {
            if name == EVENT_IMPL {
                for (kind, prop) in [
                    ("INSERT", "AbstractDocument.additionText"),
                    ("REMOVE", "AbstractDocument.deletionText"),
                ] {
                    get!("type", KIND_DESC);
                    c.extend([
                        GlobalGet(event_type(l, class, m, kind)?),
                        RefEq,
                        If(EMPTY),
                        literal(l, prop),
                        Call(ui),
                        Return,
                        End,
                    ]);
                }
                c.extend([literal(l, "AbstractDocument.styleChangeText"), Call(ui)]);
            } else {
                c.push(literal(l, ""));
            }
        } else {
            locals.extend([PAYLOAD, PAYLOAD]);
            let prop = match (name == EVENT_IMPL, redo) {
                (true, true) => "AbstractDocument.redoText",
                (true, false) => "AbstractDocument.undoText",
                (false, true) => "AbstractUndoableEdit.redoText",
                (false, false) => "AbstractUndoableEdit.undoText",
            };
            c.extend([
                literal(l, prop),
                Call(ui),
                LocalSet(1),
                LocalGet(0),
                call!(BASE_EDIT, "getPresentationName", STR),
                LocalTee(2),
                call!(STRING, "length", "()I"),
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
                LocalGet(1),
                literal(l, " "),
                call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                LocalGet(2),
                call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            ]);
        }
    } else if key == "<init>" {
        let base = match name {
            UNDO_EVENT => "java/util/EventObject",
            NO_UNDO | NO_REDO => "java/lang/RuntimeException",
            COMPOUND => BASE_EDIT,
            HISTORY => COMPOUND,
            _ => "java/lang/Object",
        };
        if name != BASE_EDIT {
            let id = l.classes.load(base)?;
            let desc = if name == UNDO_EVENT {
                "(Ljava/lang/Object;)V"
            } else {
                "()V"
            };
            let init = l
                .construct(class, &method(base, key, desc), id, class)?
                .context("edit parent")?;
            c.push(LocalGet(0));
            if name == UNDO_EVENT {
                c.push(LocalGet(1));
            }
            c.push(Call(init));
        }
        match name {
            UNDO_EVENT => set!("edit", EDIT_TYPE, LocalGet(2)),
            COMPOUND => {
                let array = l.classes.load(EDIT_ARRAY)?;
                let history = slot(l, class, m, name, "history", EDIT_ARRAY)?;
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(0),
                    l.new_array(array),
                    store(class, history),
                ]);
                set!("limit", "I", I32Const(-1));
            }
            HISTORY => set!("limit", "I", I32Const(100)),
            _ => {}
        }
    } else if name == UNDO_EVENT {
        get!("edit", EDIT_TYPE);
    } else if name == BASE_EDIT {
        match key {
            "canUndo" | "canRedo" => {
                get!("dead", "Z");
                c.push(I32Eqz);
                get!("undone", "Z");
                if !redo {
                    c.push(I32Eqz);
                }
                c.push(I32And);
            }
            "undo" | "redo" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(BASE_EDIT, if redo { "canRedo" } else { "canUndo" }, "()Z"),
                    I32Eqz,
                    If(EMPTY),
                ]);
                fail(l, class, redo, next, &mut c)?;
                c.push(End);
                set!("undone", "Z", I32Const(i32::from(!redo)));
            }
            "isSignificant" => c.push(I32Const(1)),
            "die" => set!("dead", "Z", I32Const(1)),
            "addEdit" | "replaceEdit" => c.push(I32Const(0)),
            _ => bail!("unknown base edit {key}"),
        }
    } else if name == EVENT_IMPL {
        if key == "isSignificant" {
            c.push(I32Const(1));
        } else {
            c.extend([LocalGet(0), parent!(COMPOUND)]);
            get!("change", "[C");
            c.extend([RefIsNull, If(EMPTY), Return, End]);
            let insert = event_type(l, class, m, "INSERT")?;
            get!("type", KIND_DESC);
            c.extend([GlobalGet(insert), RefEq]);
            if !redo {
                c.push(I32Eqz);
            }
            c.push(If(EMPTY));
            for adding in [true, false] {
                get!("document", "Ljavax/swing/text/Document;");
                get!("offset", "I");
                if adding {
                    get!("change", "[C");
                    c.extend([call!(BASE_DOC, "unjwInsert", "(I[C)V"), Else]);
                } else {
                    get!("length", "I");
                    c.extend([call!(BASE_DOC, "unjwRemove", "(II)V"), End]);
                }
            }
        }
    } else {
        let manager = name == HISTORY;
        let array = l.classes.load(EDIT_ARRAY)?;
        let history = slot(l, class, m, name, "history", EDIT_ARRAY)?;
        let cursor = slot(l, class, m, name, "cursor", "I")?;
        macro_rules! entries {
            () => {{
                field(class, history, 0, &mut c);
                c.push(cast(array));
            }};
        }
        macro_rules! size {
            () => {{
                entries!();
                c.push(ArrayLen);
            }};
        }
        macro_rules! index {
            () => {
                field(class, cursor, 0, &mut c)
            };
        }
        // In-progress managers move one significant edit at a time. Once
        // ended they behave as one compound edit.
        if manager
            && matches!(
                key,
                "canUndo" | "canRedo" | "undo" | "redo" | "die" | "isSignificant"
            )
        {
            if matches!(key, "die" | "isSignificant") {
                c.extend([LocalGet(0), parent!(COMPOUND), Return]);
            } else {
                get!("closed", "Z");
                c.extend([If(EMPTY), LocalGet(0), parent!(COMPOUND), Return, End]);
            }
        }
        match key {
            "getLimit" => get!("limit", "I"),
            "isInProgress" => {
                get!("closed", "Z");
                c.push(I32Eqz);
            }
            "end" => {
                set!("closed", "Z", I32Const(1));
                if manager {
                    // A closed manager drops redo entries.
                    locals.extend([PAYLOAD, ValType::I32]);
                    entries!();
                    c.push(LocalSet(1));
                    index!();
                    c.push(LocalSet(2));
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(2),
                        l.new_array(array),
                        store(class, history),
                    ]);
                    entries!();
                    c.extend([
                        I32Const(0),
                        LocalGet(1),
                        cast(array),
                        I32Const(0),
                        LocalGet(2),
                        W::ArrayCopy {
                            array_type_index_dst: array,
                            array_type_index_src: array,
                        },
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(2),
                        LocalGet(1),
                        cast(array),
                        ArrayLen,
                        I32GeU,
                        BrIf(1),
                        LocalGet(1),
                        cast(array),
                        LocalGet(2),
                        ArrayGet(array),
                        call!(EDIT, "die", "()V"),
                        LocalGet(2),
                        I32Const(1),
                        I32Add,
                        LocalSet(2),
                        Br(0),
                        End,
                        End,
                    ]);
                }
            }
            "undoableEditHappened" => c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(UNDO_EVENT, "getEdit", GET_EDIT),
                call!(HISTORY, "addEdit", ADD_EDIT),
                Drop,
            ]),
            "lastEdit" => {
                size!();
                c.extend([I32Eqz, If(EMPTY), RefNull(NULL_REF), Return, End]);
                entries!();
                size!();
                c.extend([I32Const(1), I32Sub, ArrayGet(array)]);
            }
            "addEdit" | "setLimit" | "discardAllEdits" => {
                let add = key == "addEdit";
                if add {
                    get!("closed", "Z");
                    c.extend([If(EMPTY), I32Const(0), Return, End]);
                    // A previous edit can absorb the incoming edit, or the
                    // incoming edit can replace it without killing it.
                    index!();
                    size!();
                    c.extend([
                        I32Eq,
                        If(EMPTY),
                        LocalGet(0),
                        call!(COMPOUND, "lastEdit", GET_EDIT),
                        LocalTee(next),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(next),
                        LocalGet(1),
                        call!(EDIT, "addEdit", ADD_EDIT),
                        If(EMPTY),
                        I32Const(1),
                        Return,
                        End,
                        LocalGet(1),
                        LocalGet(next),
                        call!(EDIT, "replaceEdit", ADD_EDIT),
                        If(EMPTY),
                    ]);
                    entries!();
                    index!();
                    c.extend([
                        I32Const(1),
                        I32Sub,
                        LocalGet(1),
                        ArraySet(array),
                        I32Const(1),
                        Return,
                        End,
                        End,
                        End,
                    ]);
                } else if key == "setLimit" {
                    get!("closed", "Z");
                    c.push(If(EMPTY));
                    throw(Builtin::IllegalStateException, l, &mut c);
                    c.push(End);
                    set!("limit", "I", LocalGet(1));
                }
                locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
                entries!();
                index!();
                get!("limit", "I");
                if add {
                    c.extend([
                        I32Const(1),
                        l.new_array(array),
                        LocalTee(next),
                        cast(array),
                        I32Const(0),
                        LocalGet(1),
                        ArraySet(array),
                        LocalGet(next),
                        cast(array),
                    ]);
                } else {
                    c.push(RefNull(HeapType::Concrete(array)));
                }
                c.extend([
                    I32Const(i32::from(key == "discardAllEdits")),
                    Call(l.import(Import::SwingHistory)),
                    LocalSet(next),
                    LocalSet(next + 1),
                    LocalSet(next + 2),
                ]);
                set!("history", EDIT_ARRAY, LocalGet(next + 2));
                set!("cursor", "I", LocalGet(next + 1));
                c.extend([
                    I32Const(0),
                    LocalSet(next + 1),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(next + 1),
                    LocalGet(next),
                    cast(array),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(next),
                    cast(array),
                    LocalGet(next + 1),
                    ArrayGet(array),
                    call!(EDIT, "die", "()V"),
                    LocalGet(next + 1),
                    I32Const(1),
                    I32Add,
                    LocalSet(next + 1),
                    Br(0),
                    End,
                    End,
                ]);
                if add {
                    c.push(I32Const(1));
                }
            }
            "undoOrRedo" | "canUndoOrRedo" => {
                let check = key == "canUndoOrRedo";
                index!();
                size!();
                c.extend([
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    call!(
                        HISTORY,
                        if check { "canUndo" } else { "undo" },
                        &m.descriptor
                    ),
                    Return,
                    End,
                    LocalGet(0),
                    call!(
                        HISTORY,
                        if check { "canRedo" } else { "redo" },
                        &m.descriptor
                    ),
                ]);
            }
            "editToBeUndone" | "editToBeRedone" => {
                locals.extend([ValType::I32, PAYLOAD]);
                index!();
                c.extend([LocalSet(1), Block(EMPTY), Loop(EMPTY), LocalGet(1)]);
                if redo {
                    size!();
                    c.push(I32GeU);
                } else {
                    c.push(I32Eqz);
                }
                c.push(BrIf(1));
                entries!();
                c.push(LocalGet(1));
                if !redo {
                    c.extend([I32Const(1), I32Sub]);
                }
                c.extend([
                    ArrayGet(array),
                    LocalTee(2),
                    call!(EDIT, "isSignificant", "()Z"),
                    If(EMPTY),
                    LocalGet(2),
                    Return,
                    End,
                    LocalGet(1),
                    I32Const(if redo { 1 } else { -1 }),
                    I32Add,
                    LocalSet(1),
                    Br(0),
                    End,
                    End,
                    RefNull(NULL_REF),
                ]);
            }
            "canUndo" | "canRedo" | "undo" | "redo" if manager => {
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    call!(
                        HISTORY,
                        if redo {
                            "editToBeRedone"
                        } else {
                            "editToBeUndone"
                        },
                        GET_EDIT
                    ),
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                ]);
                if key.starts_with("can") {
                    c.extend([
                        I32Const(0),
                        Return,
                        End,
                        LocalGet(1),
                        call!(EDIT, key, "()Z"),
                    ]);
                } else {
                    fail(l, class, redo, 2, &mut c)?;
                    c.extend([End, Loop(EMPTY)]);
                    entries!();
                    index!();
                    if !redo {
                        c.extend([I32Const(1), I32Sub]);
                    }
                    c.extend([ArrayGet(array), LocalSet(2), LocalGet(0), cast(class)]);
                    index!();
                    c.extend([
                        I32Const(if redo { 1 } else { -1 }),
                        I32Add,
                        store(class, cursor),
                        LocalGet(2),
                        call!(EDIT, key, "()V"),
                        LocalGet(1),
                        LocalGet(2),
                        RefEq,
                        I32Eqz,
                        BrIf(0),
                        End,
                    ]);
                }
            }
            "canUndo" | "canRedo" => {
                get!("closed", "Z");
                c.extend([LocalGet(0), parent!(BASE_EDIT), I32And]);
            }
            "die" | "isSignificant" if manager => {}
            "undo" | "redo" | "die" | "isSignificant" => {
                let check = key == "isSignificant";
                if !check && key != "die" {
                    c.extend([LocalGet(0), parent!(BASE_EDIT)]);
                }
                locals.push(ValType::I32);
                if !redo {
                    size!();
                    c.push(LocalSet(1));
                }
                c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(1)]);
                if redo {
                    size!();
                    c.push(I32GeU);
                } else {
                    c.push(I32Eqz);
                }
                c.push(BrIf(1));
                entries!();
                c.push(LocalGet(1));
                if !redo {
                    c.extend([I32Const(1), I32Sub]);
                }
                c.extend([ArrayGet(array), call!(EDIT, key, &m.descriptor)]);
                if check {
                    c.extend([If(EMPTY), I32Const(1), Return, End]);
                }
                c.extend([
                    LocalGet(1),
                    I32Const(if redo { 1 } else { -1 }),
                    I32Add,
                    LocalSet(1),
                    Br(0),
                    End,
                    End,
                ]);
                if check {
                    c.push(I32Const(0));
                }
                if key == "die" {
                    c.extend([LocalGet(0), parent!(BASE_EDIT)]);
                }
            }
            _ => bail!("unknown history operation {key}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
