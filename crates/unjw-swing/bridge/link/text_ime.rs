//! Composition ranges use Document positions so edits before a marked range
//! move both endpoints. Requests return committed text without the marked span.
use super::*;
use unjw_swing::api::{
    attributes as a,
    component::COMPONENT,
    text::{CREATE_POS, DOC, GET_DOC, INSERT_TEXT, POSITION, READ, TEXT_COMPONENT as TEXT},
    text_ime::*,
};
const EVENT_IM: &str = "java/awt/event/InputMethodEvent";
const HIT: &str = "java/awt/font/TextHitInfo";
const AS: &str = "java/text/AttributedString";
const ITER: &str = "java/text/CharacterIterator";
const GET_ITER: &str = "()Ljava/text/AttributedCharacterIterator;";
const STR: &str = "java/lang/String";
const S: &str = "Ljava/lang/String;";
const STRING: &str = "()Ljava/lang/String;";
const LISTEN: &str = "(Ljavax/swing/event/DocumentListener;)V";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$sig:expr) => {
            field(class, read_slot(l, class, m, n, $key, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put {($key:expr,$sig:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$key,$sig)?)])}}
    macro_rules! call {
        ($owner:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $name, $sig),
                    matches!($owner, DOC | POSITION | ITER),
                )?
                .0,
            )
        };
    }
    macro_rules! owner {
        () => {
            get!("owner", OWNER)
        };
    }
    macro_rules! doc {
        () => {{
            owner!();
            c.push(call!(TEXT, "getDocument", GET_DOC));
        }};
    }
    macro_rules! alloc {($owner:expr,$desc:expr,$id:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$owner)?;
        let init=l.construct(class,&method($owner,"<init>",$desc),ty,ty)?.context("input method state")?;
        c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($id),$($v,)*Call(init)]);
    }}}
    macro_rules! attr_iter {
        ($text:expr,$obj:expr) => {{
            alloc!(AS, "(Ljava/lang/String;)V", $obj, LocalGet($text));
            c.extend([LocalGet($obj), call!(AS, "getIterator", GET_ITER)]);
        }};
    }
    macro_rules! parent {
        () => {
            Call(
                l.special_call(class, &method(COMPONENT, k, &m.descriptor), false)?
                    .0,
            )
        };
    }
    match (n, k) {
        (TEXT, "dispatchCommittedText") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I]);
            committed(l, class, &mut c)?;
        }
        (TEXT, "getInputMethodRequests") => {
            let ty = l.allocate(class, HANDLER)?;
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("imeHandler", HANDLER_REF);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                l.new_object(ty),
                LocalTee(1),
                cast(ty),
                LocalGet(0),
                store(ty, slot(l, class, m, HANDLER, "owner", OWNER)?),
            ]);
            put!("imeHandler", HANDLER_REF, LocalGet(1));
            c.extend([
                LocalGet(0),
                call!(TEXT, "getDocument", GET_DOC),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(DOC, "addDocumentListener", LISTEN),
                End,
                End,
                LocalGet(1),
            ]);
        }
        (TEXT, "imeDocumentChanged") => {
            locals.push(PAYLOAD);
            get!("imeHandler", HANDLER_REF);
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(3),
                call!(DOC, "removeDocumentListener", LISTEN),
                End,
                LocalGet(3),
                call!(HANDLER, "resetComposition", "()V"),
                LocalGet(2),
                LocalGet(3),
                call!(DOC, "addDocumentListener", LISTEN),
            ]);
        }
        (TEXT, "addInputMethodListener") => c.extend([LocalGet(0), LocalGet(1), parent!()]),
        (TEXT, "saveComposedText" | "restoreComposedText") => {
            let save = k == "saveComposedText";
            get!("imeHandler", HANDLER_REF);
            c.extend([RefIsNull, If(E)]);
            if save {
                c.push(I32Const(0));
            }
            c.extend([Return, End]);
            get!("imeHandler", HANDLER_REF);
            if save {
                c.extend([LocalGet(1), call!(HANDLER, "save", "(I)Z")]);
            } else {
                c.push(call!(HANDLER, "restore", "()V"));
            }
        }
        (TEXT, "processInputMethodEvent") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                parent!(),
                LocalGet(1),
                call!(EVENT_IM, "isConsumed", "()Z"),
                If(E),
                Return,
                End,
                LocalGet(0),
                call!(TEXT, "isEditable", "()Z"),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(0),
                call!(TEXT, "getInputMethodRequests", GET_REQUESTS),
                LocalSet(2),
                LocalGet(1),
                call!(EVENT_IM, "getID", "()I"),
                I32Const(1100),
                I32Eq,
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(HANDLER, "replaceInputMethodText", PROCESS),
                End,
                LocalGet(2),
                LocalGet(1),
                call!(HANDLER, "moveInputMethodCaret", PROCESS),
                LocalGet(1),
                call!(EVENT_IM, "consume", "()V"),
            ]);
        }
        (_, "changedUpdate" | "insertUpdate" | "removeUpdate" | "resetComposition") => {
            for name in ["lastStart", "lastEnd"] {
                put!(name, POSITION_REF, RefNull(NULL_REF));
            }
            if k == "resetComposition" {
                for name in ["start", "end"] {
                    put!(name, POSITION_REF, RefNull(NULL_REF));
                }
                put!("attributes", a::SET, RefNull(NULL_REF));
                put!("composed", S, RefNull(NULL_REF));
            }
        }
        (_, "startOffset" | "endOffset") => {
            locals.push(PAYLOAD);
            get!(
                if k == "startOffset" { "start" } else { "end" },
                POSITION_REF
            );
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(1),
                call!(POSITION, "getOffset", "()I"),
                End,
            ]);
        }
        (_, "getCommittedTextLength") => {
            doc!();
            c.extend([
                call!(DOC, "getLength", "()I"),
                LocalGet(0),
                call!(HANDLER, "endOffset", "()I"),
                I32Sub,
                LocalGet(0),
                call!(HANDLER, "startOffset", "()I"),
                I32Add,
            ]);
        }
        (_, "getInsertPositionOffset") => {
            locals.extend([I, I, I]);
            owner!();
            c.extend([
                call!(TEXT, "getCaretPosition", "()I"),
                LocalTee(1),
                LocalGet(0),
                call!(HANDLER, "startOffset", "()I"),
                LocalTee(2),
                I32LtS,
                If(E),
                LocalGet(1),
                Return,
                End,
                LocalGet(0),
                call!(HANDLER, "endOffset", "()I"),
                LocalTee(3),
                LocalGet(1),
                I32GtS,
                If(E),
                LocalGet(2),
                Return,
                End,
                LocalGet(1),
                LocalGet(3),
                I32Sub,
                LocalGet(2),
                I32Add,
            ]);
        }
        (_, "getSelectedText") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            owner!();
            c.extend([
                call!(TEXT, "getSelectedText", STRING),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            attr_iter!(2, 3);
        }
        (_, "getCommittedText") => {
            locals.extend([PAYLOAD, PAYLOAD, I, I]);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                I32GtU,
                LocalGet(2),
                LocalGet(0),
                call!(HANDLER, "getCommittedTextLength", "()I"),
                I32GtU,
                I32Or,
                If(E),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                Call(
                    l.string_literal(&"Invalid range".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                &mut c,
            );
            c.extend([
                End,
                LocalGet(0),
                call!(HANDLER, "startOffset", "()I"),
                LocalSet(6),
                LocalGet(0),
                call!(HANDLER, "endOffset", "()I"),
                LocalSet(7),
            ]);
            owner!();
            c.extend([I32Const(0), LocalGet(6), call!(TEXT, "getText", READ)]);
            owner!();
            c.push(LocalGet(7));
            doc!();
            c.extend([
                call!(DOC, "getLength", "()I"),
                LocalGet(7),
                I32Sub,
                call!(TEXT, "getText", READ),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                LocalGet(1),
                LocalGet(2),
                call!(STR, "substring", READ),
                LocalSet(4),
            ]);
            attr_iter!(4, 5);
        }
        (_, "cancelLatestCommittedText") => {
            locals.extend([I, I, PAYLOAD, PAYLOAD]);
            get!("lastStart", POSITION_REF);
            c.extend([RefIsNull, If(E), RefNull(NULL_REF), Return, End]);
            get!("lastStart", POSITION_REF);
            c.extend([call!(POSITION, "getOffset", "()I"), LocalSet(2)]);
            get!("lastEnd", POSITION_REF);
            c.extend([
                call!(POSITION, "getOffset", "()I"),
                LocalGet(2),
                I32Sub,
                LocalTee(3),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            doc!();
            c.extend([
                LocalGet(2),
                LocalGet(3),
                call!(DOC, "getText", READ),
                LocalSet(4),
            ]);
            doc!();
            c.extend([LocalGet(2), LocalGet(3), call!(DOC, "remove", "(II)V")]);
            attr_iter!(4, 5);
        }
        (_, "save") => {
            locals.extend([I, I]);
            get!("start", POSITION_REF);
            c.extend([
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                call!(HANDLER, "startOffset", "()I"),
                LocalTee(2),
                LocalGet(1),
                I32GtS,
                LocalGet(0),
                call!(HANDLER, "endOffset", "()I"),
                LocalTee(3),
                LocalGet(1),
                I32LtS,
                I32Or,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            doc!();
            c.extend([
                LocalGet(2),
                LocalGet(3),
                LocalGet(2),
                I32Sub,
                call!(DOC, "remove", "(II)V"),
                I32Const(1),
            ]);
        }
        (_, "restore") => {
            locals.extend([I, PAYLOAD]);
            owner!();
            c.extend([call!(TEXT, "getCaretPosition", "()I"), LocalSet(1)]);
            doc!();
            c.push(LocalGet(1));
            get!("composed", S);
            get!("attributes", a::SET);
            c.push(call!(DOC, "insertString", INSERT_TEXT));
            doc!();
            c.push(LocalSet(2));
            put!(
                "start",
                POSITION_REF,
                LocalGet(2),
                LocalGet(1),
                call!(DOC, "createPosition", CREATE_POS)
            );
            get!("composed", S);
            c.extend([
                call!(STR, "length", "()I"),
                LocalGet(1),
                I32Add,
                LocalSet(1),
            ]);
            put!(
                "end",
                POSITION_REF,
                LocalGet(2),
                LocalGet(1),
                call!(DOC, "createPosition", CREATE_POS)
            );
        }
        (_, "replaceInputMethodText") => {
            const SB: &str = "java/lang/StringBuilder";
            locals.extend([
                PAYLOAD, PAYLOAD, I, I, I, PAYLOAD, PAYLOAD, PAYLOAD, I, PAYLOAD,
            ]);
            doc!();
            c.push(LocalSet(2));
            get!("start", POSITION_REF);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(0),
                call!(HANDLER, "startOffset", "()I"),
                LocalTee(4),
                LocalGet(0),
                call!(HANDLER, "endOffset", "()I"),
                LocalGet(4),
                I32Sub,
                call!(DOC, "remove", "(II)V"),
                End,
                LocalGet(0),
                call!(HANDLER, "resetComposition", "()V"),
                LocalGet(1),
                call!(EVENT_IM, "getText", GET_ITER),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(EVENT_IM, "getCommittedCharacterCount", "()I"),
                LocalSet(5),
            ]);
            alloc!(SB, "()V", 7);
            c.extend([
                LocalGet(3),
                call!(ITER, "first", "()C"),
                Drop,
                Block(E),
                Loop(E),
                LocalGet(3),
                call!(ITER, "getIndex", "()I"),
                LocalGet(3),
                call!(ITER, "getEndIndex", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(7),
                LocalGet(3),
                call!(ITER, "current", "()C"),
                call!(SB, "append", "(C)Ljava/lang/StringBuilder;"),
                Drop,
                LocalGet(3),
                call!(ITER, "next", "()C"),
                Drop,
                Br(0),
                End,
                End,
                LocalGet(7),
                call!(SB, "toString", STRING),
                LocalSet(8),
            ]);
            owner!();
            c.extend([
                call!(TEXT, "getCaretPosition", "()I"),
                LocalSet(4),
                LocalGet(5),
                If(E),
            ]);
            owner!();
            c.extend([
                LocalGet(8),
                I32Const(0),
                LocalGet(5),
                call!(STR, "substring", READ),
                call!(TEXT, "dispatchCommittedText", "(Ljava/lang/String;)V"),
                End,
            ]);
            owner!();
            c.extend([
                call!(TEXT, "getCaretPosition", "()I"),
                LocalSet(6),
                LocalGet(8),
                call!(STR, "length", "()I"),
                LocalGet(5),
                I32GtS,
                If(E),
            ]);
            owner!();
            c.extend([
                RefNull(NULL_REF),
                call!(TEXT, "replaceSelection", "(Ljava/lang/String;)V"),
            ]);
            put!(
                "composed",
                S,
                LocalGet(8),
                LocalGet(5),
                call!(STR, "substring", "(I)Ljava/lang/String;")
            );
            alloc!(a::SIMPLE, "()V", 9);
            c.extend([
                LocalGet(3),
                call!(ITER, "getBeginIndex", "()I"),
                LocalGet(5),
                I32Add,
                LocalSet(10),
            ]);
            alloc!(
                AS,
                "(Ljava/text/AttributedCharacterIterator;II)V",
                11,
                LocalGet(3),
                LocalGet(10),
                LocalGet(3),
                call!(ITER, "getEndIndex", "()I")
            );
            let style = l.classes.load(a::STYLE)?;
            let key = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: a::STYLE.into(),
                        name: "ComposedTextAttribute".into(),
                        descriptor: a::VALUE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                Call(l.initialize(style)),
                LocalGet(9),
                GlobalGet(key),
                LocalGet(11),
                call!(a::SIMPLE, "addAttribute", a::ADD),
            ]);
            put!("attributes", a::SET, LocalGet(9));
            c.extend([
                LocalGet(0),
                call!(HANDLER, "restore", "()V"),
                End,
                LocalGet(4),
                LocalGet(6),
                I32Ne,
                If(E),
            ]);
            put!(
                "lastStart",
                POSITION_REF,
                LocalGet(2),
                LocalGet(4),
                call!(DOC, "createPosition", CREATE_POS)
            );
            put!(
                "lastEnd",
                POSITION_REF,
                LocalGet(2),
                LocalGet(6),
                call!(DOC, "createPosition", CREATE_POS)
            );
            c.push(End);
        }
        (_, "moveInputMethodCaret") => {
            locals.push(PAYLOAD);
            get!("start", POSITION_REF);
            c.extend([RefIsNull, If(E), Return, End]);
            owner!();
            c.extend([
                LocalGet(0),
                call!(HANDLER, "startOffset", "()I"),
                LocalGet(1),
                call!(EVENT_IM, "getCaret", "()Ljava/awt/font/TextHitInfo;"),
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(2),
                call!(HIT, "getInsertionIndex", "()I"),
                End,
                I32Add,
                call!(TEXT, "setCaretPosition", "(I)V"),
            ]);
        }
        (_, "getLocationOffset" | "getTextLocation") => {
            let point = "java/awt/Point";
            let rect = "java/awt/Rectangle";
            let p = l.classes.load(point)?;
            let x = read_slot(l, class, m, point, "x", "I")?;
            let y = read_slot(l, class, m, point, "y", "I")?;
            if k == "getLocationOffset" {
                locals.extend([PAYLOAD, I]);
                get!("start", POSITION_REF);
                c.extend([RefIsNull, If(E), RefNull(NULL_REF), Return, End]);
                owner!();
                c.extend([
                    call!(TEXT, "getLocationOnScreen", "()Ljava/awt/Point;"),
                    LocalTee(3),
                    LocalGet(1),
                ]);
                field(p, x, 3, &mut c);
                c.extend([I32Sub, LocalGet(2)]);
                field(p, y, 3, &mut c);
                c.extend([I32Sub, call!(point, "setLocation", "(II)V")]);
                owner!();
                c.extend([
                    LocalGet(3),
                    call!(TEXT, "viewToModel", "(Ljava/awt/Point;)I"),
                    LocalTee(4),
                    LocalGet(0),
                    call!(HANDLER, "startOffset", "()I"),
                    I32LtS,
                    LocalGet(4),
                    LocalGet(0),
                    call!(HANDLER, "endOffset", "()I"),
                    I32GtS,
                    I32Or,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(4),
                    LocalGet(0),
                    call!(HANDLER, "startOffset", "()I"),
                    I32Sub,
                    Call(l.call(
                        class,
                        &method(HIT, "leading", "(I)Ljava/awt/font/TextHitInfo;"),
                        false,
                    )?),
                ]);
            } else {
                locals.extend([PAYLOAD, PAYLOAD]);
                owner!();
                c.extend([
                    call!(TEXT, "getUI", "()Ljavax/swing/plaf/TextUI;"),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                owner!();
                owner!();
                c.extend([
                    call!(TEXT, "getCaretPosition", "()I"),
                    call!(TEXT, "modelToView", "(I)Ljava/awt/Rectangle;"),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                owner!();
                c.extend([
                    call!(TEXT, "getLocationOnScreen", "()Ljava/awt/Point;"),
                    LocalSet(3),
                    LocalGet(2),
                ]);
                field(p, x, 3, &mut c);
                field(p, y, 3, &mut c);
                c.extend([
                    call!(rect, "translate", "(II)V"),
                    LocalGet(2),
                    Return,
                    End,
                    End,
                ]);
                alloc!(rect, "()V", 2);
                c.push(LocalGet(2));
            }
        }
        _ => bail!("unknown input method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

// Passive clients expect KEY_TYPED for each committed UTF-16 unit. A
// component overriding processInputMethodEvent instead receives a single
// action for the entire commit through its current Keymap.
fn committed<R: Read + Seek>(l: &mut Linker<R>, class: u32, c: &mut Vec<W<'static>>) -> Result<()> {
    use unjw_swing::api::{ACTION_API, text_actions::PERFORM, text_keys::MAP};
    macro_rules! invoke {
        ($ty:expr,$name:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($ty, $name, $sig),
                    matches!($ty, MAP | ACTION_API),
                )?
                .0,
            )
        };
    }
    c.push(Block(E));
    for ty in l.classes.java_types() {
        if ty != class
            && l.classes.is_subclass(ty, class)
            && l.classes.file(ty).is_some_and(|file| {
                file.methods
                    .iter()
                    .any(|m| m.name == "processInputMethodEvent" && m.descriptor == PROCESS)
            })
        {
            c.extend([LocalGet(0), RefTestNonNull(HeapType::Concrete(ty)), BrIf(0)]);
        }
    }
    let key = "java/awt/event/KeyEvent";
    let id = l.allocate(class, key)?;
    let init = l
        .construct(
            class,
            &method(key, "<init>", "(Ljava/awt/Component;IJIIC)V"),
            id,
            id,
        )?
        .context("committed key event")?;
    c.extend([
        Block(E),
        Loop(E),
        LocalGet(6),
        LocalGet(1),
        invoke!(STR, "length", "()I"),
        I32GeS,
        BrIf(1),
        l.new_object(id),
        LocalTee(2),
        LocalGet(0),
        I32Const(400),
        Call(l.call(
            class,
            &method("java/awt/EventQueue", "getMostRecentEventTime", "()J"),
            false,
        )?),
        I32Const(0),
        I32Const(0),
        LocalGet(1),
        LocalGet(6),
        invoke!(STR, "charAt", "(I)C"),
        Call(init),
        LocalGet(0),
        LocalGet(2),
        invoke!(TEXT, "processKeyEvent", "(Ljava/awt/event/KeyEvent;)V"),
        LocalGet(6),
        I32Const(1),
        I32Add,
        LocalSet(6),
        Br(0),
        End,
        End,
        Return,
        End,
        LocalGet(0),
        invoke!(TEXT, "getKeymap", "()Ljavax/swing/text/Keymap;"),
        LocalTee(2),
        RefIsNull,
        If(E),
        Return,
        End,
        LocalGet(1),
        invoke!(STR, "length", "()I"),
        I32Const(1),
        I32Eq,
        If(E),
        LocalGet(2),
        LocalGet(1),
        I32Const(0),
        invoke!(STR, "charAt", "(I)C"),
        Call(l.call(
            class,
            &method(
                "javax/swing/KeyStroke",
                "getKeyStroke",
                "(C)Ljavax/swing/KeyStroke;",
            ),
            false,
        )?),
        invoke!(
            MAP,
            "getAction",
            "(Ljavax/swing/KeyStroke;)Ljavax/swing/Action;"
        ),
        LocalSet(3),
        End,
        LocalGet(3),
        RefIsNull,
        If(E),
        LocalGet(2),
        invoke!(MAP, "getDefaultAction", "()Ljavax/swing/Action;"),
        LocalSet(3),
        End,
        LocalGet(3),
        RefIsNull,
        If(E),
        Return,
        End,
    ]);
    super::action_event::create(l, class, c, 0, 4, 5, [LocalGet(1)])?;
    c.extend([
        LocalGet(3),
        LocalGet(4),
        invoke!(ACTION_API, "actionPerformed", PERFORM),
    ]);
    Ok(())
}
