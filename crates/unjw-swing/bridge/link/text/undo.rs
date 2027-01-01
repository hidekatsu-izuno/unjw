//! Keep Java callbacks and edit references in the guest. Rust chooses which
//! entries survive when the cursor branches or the history limit changes.
use super::*;
mod lock;
const VECTOR: &str = "java/util/Vector";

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
    if key == "toString" {
        let base = match name {
            HISTORY => COMPOUND,
            COMPOUND => BASE_EDIT,
            _ => "java/lang/Object",
        };
        c.extend([LocalGet(0), parent!(base)]);
        let parts: &[(&str, &str, &str)] = match name {
            BASE_EDIT => &[(" hasBeenDone: ", "undone", "Z"), (" alive: ", "dead", "Z")],
            COMPOUND => &[
                (" inProgress: ", "closed", "Z"),
                (" edits: ", "edits", EDITS),
            ],
            HISTORY => &[
                (" limit: ", "limit", "I"),
                (" indexOfNextAdd: ", "cursor", "I"),
            ],
            _ => &[
                (" updateLevel: ", "updateLevel", "I"),
                (" listeners: ", "listeners", EDITS),
                (" compoundEdit: ", "compoundEdit", COMPOUND_TYPE),
            ],
        };
        for &(label, prop, ty) in parts {
            c.extend([
                literal(l, label),
                call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            ]);
            get!(prop, ty);
            if ty == "Z" {
                c.push(I32Eqz);
            }
            let arg = if ty.starts_with('L') { OBJ } else { ty };
            c.extend([
                Call(l.call(
                    class,
                    &method(STRING, "valueOf", &format!("({arg})Ljava/lang/String;")),
                    false,
                )?),
                call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            ]);
        }
    } else if key.ends_with("PresentationName") {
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
            get!("edits", EDITS);
            c.extend([
                call!(VECTOR, "size", "()I"),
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
                Call(l.call(
                    class,
                    &method(STRING, "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;"),
                    false,
                )?),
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
                let id = l.allocate(class, VECTOR)?;
                let init = l
                    .construct(class, &method(VECTOR, "<init>", "()V"), id, id)?
                    .context("edit vector")?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(id), LocalTee(1), Call(init)]);
                set!("edits", EDITS, LocalGet(1));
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
            use unjw_swing::api::styled;
            // Direct calls on a document edit also require a write lock. The
            // manager's outer lock, when present, is reentrant.
            let unlock = call!(BASE_DOC, "writeUnlock", "()V");
            locals.push(PAYLOAD);
            get!("document", "Ljavax/swing/text/Document;");
            c.extend([
                LocalTee(1),
                call!(BASE_DOC, "writeLock", "()V"),
                Block(EMPTY),
            ]);
            exceptions::open_catch(&mut c);
            c.extend([LocalGet(0), parent!(COMPOUND)]);
            get!("change", "[C");
            c.extend([RefIsNull, If(EMPTY)]);
            // HTML paragraphs store AttributeUndoableEdits in the compound
            // edit. Only the styled run implementation needs a snapshot swap.
            get!("type", KIND_DESC);
            c.extend([
                GlobalGet(event_type(l, class, m, "CHANGE")?),
                RefEq,
                If(EMPTY),
            ]);
            get!("savedRuns", ELEMENT_ARRAY);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                LocalGet(0),
                call!(styled::DOC, "swapRuns", styled::SWAP),
                End,
                LocalGet(1),
                LocalGet(0),
                call!(BASE_DOC, "fireChangedUpdate", CALLBACK),
                End,
                Else,
            ]);
            get!("contentEdit", EDIT_TYPE);
            c.push(call!(EDIT, key, "()V"));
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
                    c.extend([
                        LocalGet(0),
                        call!(BASE_DOC, "unjwInsert", unjw_swing::api::styled::REINSERT),
                        Else,
                    ]);
                } else {
                    get!("length", "I");
                    c.extend([
                        LocalGet(0),
                        call!(BASE_DOC, "unjwRemove", unjw_swing::api::styled::DELETE),
                        End,
                    ]);
                }
            }
            c.extend([End, Br(2)]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalGet(1),
                unlock.clone(),
                Throw(TAG),
                End,
                LocalGet(1),
                unlock,
            ]);
        }
    } else {
        let manager = name == HISTORY;
        let cursor = slot(l, class, m, name, "cursor", "I")?;
        macro_rules! entries {
            () => {
                get!("edits", EDITS)
            };
        }
        macro_rules! size {
            () => {{
                entries!();
                c.push(call!(VECTOR, "size", "()I"));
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
                    c.push(LocalGet(0));
                    index!();
                    size!();
                    c.extend([I32Const(1), I32Sub, call!(HISTORY, "trimEdits", "(II)V")]);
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
                c.extend([
                    I32Const(1),
                    I32Sub,
                    call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                ]);
            }
            "setLimit" => {
                get!("closed", "Z");
                c.push(If(EMPTY));
                throw(Builtin::IllegalStateException, l, &mut c);
                c.push(End);
                set!("limit", "I", LocalGet(1));
                c.extend([LocalGet(0), call!(HISTORY, "trimForLimit", "()V")]);
            }
            "trimForLimit" => {
                locals.extend([ValType::I32; 3]);
                size!();
                c.push(LocalTee(1));
                index!();
                get!("limit", "I");
                c.extend([
                    Call(l.import(Import::SwingHistory)),
                    LocalSet(3),
                    LocalSet(2),
                    LocalGet(3),
                    LocalGet(1),
                    I32LtS,
                    LocalGet(2),
                    I32Const(0),
                    I32GtS,
                    I32Or,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(3),
                    LocalGet(1),
                    I32Const(1),
                    I32Sub,
                    call!(HISTORY, "trimEdits", "(II)V"),
                    LocalGet(0),
                    I32Const(0),
                    LocalGet(2),
                    I32Const(1),
                    I32Sub,
                    call!(HISTORY, "trimEdits", "(II)V"),
                    End,
                ]);
            }
            "trimEdits" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    I32GtS,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                    LocalSet(3),
                    Loop(EMPTY),
                ]);
                entries!();
                c.extend([
                    LocalGet(3),
                    call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                    call!(EDIT, "die", "()V"),
                ]);
                entries!();
                c.extend([
                    LocalGet(3),
                    call!(VECTOR, "removeElementAt", "(I)V"),
                    LocalGet(3),
                    I32Const(1),
                    I32Sub,
                    LocalTee(3),
                    LocalGet(1),
                    I32GeS,
                    BrIf(0),
                    End,
                ]);
                index!();
                c.extend([LocalGet(2), I32GtS, If(EMPTY), LocalGet(0), cast(class)]);
                index!();
                c.extend([
                    LocalGet(2),
                    I32Sub,
                    LocalGet(1),
                    I32Add,
                    I32Const(1),
                    I32Sub,
                    store(class, cursor),
                    Else,
                ]);
                index!();
                c.extend([LocalGet(1), I32GeS, If(EMPTY)]);
                set!("cursor", "I", LocalGet(1));
                c.extend([End, End]);
            }
            "discardAllEdits" => {
                locals.push(ValType::I32);
                c.extend([Block(EMPTY), Loop(EMPTY), LocalGet(1)]);
                size!();
                c.extend([I32GeU, BrIf(1)]);
                entries!();
                c.extend([
                    LocalGet(1),
                    call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                    call!(EDIT, "die", "()V"),
                    LocalGet(1),
                    I32Const(1),
                    I32Add,
                    LocalSet(1),
                    Br(0),
                    End,
                    End,
                ]);
                entries!();
                c.push(call!(VECTOR, "clear", "()V"));
                set!("cursor", "I", I32Const(0));
            }
            "addEdit" if manager => {
                locals.push(ValType::I32);
                c.push(LocalGet(0));
                index!();
                size!();
                c.extend([
                    I32Const(1),
                    I32Sub,
                    call!(HISTORY, "trimEdits", "(II)V"),
                    LocalGet(0),
                    LocalGet(1),
                    parent!(COMPOUND),
                    LocalSet(2),
                    LocalGet(0),
                    cast(class),
                ]);
                size!();
                c.extend([
                    store(class, cursor),
                    LocalGet(0),
                    call!(HISTORY, "trimForLimit", "()V"),
                    LocalGet(2),
                ]);
            }
            "addEdit" => {
                locals.push(PAYLOAD);
                get!("closed", "Z");
                c.extend([
                    If(EMPTY),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(0),
                    call!(COMPOUND, "lastEdit", GET_EDIT),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(1),
                    call!(EDIT, "addEdit", ADD_EDIT),
                    If(EMPTY),
                    I32Const(1),
                    Return,
                    End,
                    LocalGet(1),
                    LocalGet(2),
                    call!(EDIT, "replaceEdit", ADD_EDIT),
                    If(EMPTY),
                ]);
                entries!();
                size!();
                c.extend([
                    I32Const(1),
                    I32Sub,
                    call!(VECTOR, "removeElementAt", "(I)V"),
                    End,
                    End,
                ]);
                entries!();
                c.extend([
                    LocalGet(1),
                    call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                    I32Const(1),
                ]);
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
                    call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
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
                    c.push(End);
                    locals.push(PAYLOAD);
                    lock::apply(l, class, redo, &mut c)?;
                }
            }
            "undoTo" | "redoTo" => {
                let forward = key == "redoTo";
                locals.push(PAYLOAD);
                c.push(Loop(EMPTY));
                entries!();
                index!();
                if !forward {
                    c.extend([I32Const(1), I32Sub]);
                }
                c.extend([
                    call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                    LocalSet(2),
                    LocalGet(0),
                    cast(class),
                ]);
                index!();
                c.extend([
                    I32Const(if forward { 1 } else { -1 }),
                    I32Add,
                    store(class, cursor),
                    LocalGet(2),
                    call!(EDIT, if forward { "redo" } else { "undo" }, "()V"),
                    LocalGet(1),
                    LocalGet(2),
                    RefEq,
                    I32Eqz,
                    BrIf(0),
                    End,
                ]);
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
                c.extend([
                    call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                    call!(EDIT, key, &m.descriptor),
                ]);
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
