//! Guest TextAction callbacks and the shared command set of DefaultEditorKit.
use super::*;
use unjw_swing::api::{
    ACTION_API,
    action::ACTION as ABSTRACT_ACTION,
    editor_kit::ACTIONS,
    text::{DOC, GET_DOC, INPUT, TEXT_COMPONENT as TEXT},
    text_actions::{
        ARRAY, AUGMENT, COMMANDS, FIELD_ACTION, FOCUSED, INIT, PERFORM, PRIVATE_INIT, TARGET,
        TEXT_ACTION, exported,
    },
    transfer::HANDLER as TRANSFER,
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const EVT: &str = "java/awt/event/ActionEvent";
const STR: &str = "java/lang/String";
const ORIENT: &str = "java/awt/ComponentOrientation";
const TABLE: &str = "java/util/Hashtable";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn actions<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    _m: &MethodRef,
) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    c.extend([
        Call(l.call(
            class,
            &method(TEXT_ACTION, "defaultActions", ACTIONS),
            false,
        )?),
        End,
    ]);
    Ok(Body::new(vec![], c))
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let owner = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if !matches!(key, "augmentList" | "defaultActions") {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($o, $k, $d),
                    matches!($o, ACTION_API | DOC | "java/util/Enumeration"),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! alloc{($o:expr,$i:expr,$d:expr $(,$arg:expr)*)=>{{let id=l.allocate(class,$o)?;let init=l.construct(class,&method($o,"<init>",$d),id,id)?.context("text command")?;c.extend([l.new_object(id),LocalTee($i),$($arg,)*Call(init)]);}};}
    macro_rules! guard {
        ($x:expr) => {
            c.extend([$x, If(E), Return, End])
        };
    }
    match (owner, key) {
        (TEXT_ACTION, "defaultActions") => {
            let actions = l.classes.load(ARRAY)?;
            let cache = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: TEXT_ACTION.into(),
                        name: "commands".into(),
                        descriptor: ARRAY.into(),
                    },
                    true,
                    true,
                )?
                .index;
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                GlobalGet(cache),
                RefIsNull,
                If(E),
                I32Const(COMMANDS.len() as i32),
                l.new_array(actions),
                LocalSet(0),
            ]);
            for (i, &(name, label)) in COMMANDS.iter().enumerate() {
                let ty = format!("javax/swing/text/DefaultEditorKit${name}");
                if exported(name) {
                    alloc!(&ty, 1, "()V");
                } else {
                    alloc!(&ty, 1, PRIVATE_INIT, lit(l, label), I32Const(i as i32));
                }
                c.extend([
                    LocalGet(0),
                    cast(actions),
                    I32Const(i as i32),
                    LocalGet(1),
                    ArraySet(actions),
                ]);
            }
            c.extend([
                LocalGet(0),
                GlobalSet(cache),
                End,
                GlobalGet(cache),
                Call(l.object_clone()),
            ]);
        }
        (TEXT, "getActions") => {
            use unjw_swing::api::{
                editor_kit::{GET_KIT, KIT, PANE},
                highlighter::GET_TEXT_UI,
                laf::TEXT_DELEGATE,
            };
            locals.push(PAYLOAD);
            // A user-supplied TextUI can provide its own editor kit. Headless
            // components without a UI use their pane's installed kit or the
            // shared plain-text commands.
            c.extend([
                LocalGet(0),
                call!(TEXT, "getUI", GET_TEXT_UI),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(0),
                call!(
                    TEXT_DELEGATE,
                    "getEditorKit",
                    "(Ljavax/swing/text/JTextComponent;)Ljavax/swing/text/EditorKit;"
                ),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(KIT, "getActions", ACTIONS),
                Return,
                End,
                End,
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                If(E),
                LocalGet(0),
                call!(PANE, "getEditorKit", GET_KIT),
                call!(KIT, "getActions", ACTIONS),
                Return,
                End,
                stat!(TEXT_ACTION, "defaultActions", ACTIONS),
            ]);
        }
        (INPUT, "getActions") => {
            let array = l.classes.load(ARRAY)?;
            locals.push(PAYLOAD);
            alloc!(FIELD_ACTION, 1, "()V");
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(TEXT, "getActions", ACTIONS), false)?
                        .0,
                ),
                LocalGet(1),
                ArrayNewFixed {
                    array_type_index: array,
                    array_size: 1,
                },
                stat!(TEXT_ACTION, "augmentList", AUGMENT),
            ]);
        }
        (TEXT_ACTION, "augmentList") => {
            locals.extend([PAYLOAD, I, PAYLOAD, PAYLOAD, PAYLOAD]);
            let array = l.classes.load(ARRAY)?;
            let refs = l.classes.reference_array().context("text actions")?;
            alloc!(TABLE, 2, "()V");
            for src in [0, 1] {
                nonnull(src, l, &mut c);
                c.extend([
                    I32Const(0),
                    LocalSet(3),
                    Block(E),
                    Loop(E),
                    LocalGet(3),
                    LocalGet(src),
                    cast(refs),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(src),
                    cast(refs),
                    LocalGet(3),
                    ArrayGet(refs),
                    LocalTee(4),
                    lit(l, "Name"),
                    call!(
                        ACTION_API,
                        "getValue",
                        "(Ljava/lang/String;)Ljava/lang/Object;"
                    ),
                    LocalTee(5),
                    RefIsNull,
                    If(E),
                    lit(l, ""),
                    LocalSet(5),
                    End,
                    LocalGet(2),
                    LocalGet(5),
                    LocalGet(4),
                    call!(
                        TABLE,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    Drop,
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
            }
            c.extend([
                LocalGet(2),
                call!(TABLE, "size", "()I"),
                l.new_array(array),
                LocalSet(6),
                LocalGet(2),
                call!(TABLE, "elements", "()Ljava/util/Enumeration;"),
                LocalSet(5),
                I32Const(0),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(5),
                call!("java/util/Enumeration", "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(6),
                cast(array),
                LocalGet(3),
                LocalGet(5),
                call!(
                    "java/util/Enumeration",
                    "nextElement",
                    "()Ljava/lang/Object;"
                ),
                ArraySet(array),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(6),
            ]);
        }
        (TEXT_ACTION, "getFocusedComponent") => {
            let manager = "java/awt/KeyboardFocusManager";
            locals.push(PAYLOAD);
            c.extend([
                stat!(
                    manager,
                    "getCurrentKeyboardFocusManager",
                    "()Ljava/awt/KeyboardFocusManager;"
                ),
                call!(manager, "getFocusOwner", "()Ljava/awt/Component;"),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(TEXT)?)),
                If(E),
                LocalGet(1),
                Return,
                End,
                RefNull(NULL_REF),
            ]);
        }
        (TEXT_ACTION, "getTextComponent") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(EVT, "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(TEXT)?)),
                If(E),
                LocalGet(2),
                Return,
                End,
                End,
                LocalGet(0),
                call!(TEXT_ACTION, "getFocusedComponent", FOCUSED),
            ]);
        }
        (_, "<init>") => {
            let base = if owner == TEXT_ACTION {
                ABSTRACT_ACTION
            } else {
                TEXT_ACTION
            };
            let id = l.classes.load(base)?;
            let init = l
                .construct(class, &method(base, key, INIT), id, class)?
                .context("text action super")?;
            let short = owner.rsplit('$').next().unwrap();
            c.extend([
                LocalGet(0),
                if owner == FIELD_ACTION {
                    lit(l, "notify-field-accept")
                } else if exported(short) {
                    lit(l, COMMANDS.iter().find(|(n, _)| *n == short).unwrap().1)
                } else {
                    LocalGet(1)
                },
                Call(init),
            ]);
            if m.descriptor == PRIVATE_INIT {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    store(class, slot(l, class, m, owner, "index", "I")?),
                ]);
            }
        }
        (TEXT, "cut" | "copy" | "paste") => {
            locals.push(PAYLOAD);
            if key != "copy" {
                for k in ["isEditable", "isEnabled"] {
                    c.extend([LocalGet(0), call!(TEXT, k, "()Z")]);
                    guard!(I32Eqz);
                }
            }
            alloc!(
                EVT,
                1,
                "(Ljava/lang/Object;ILjava/lang/String;)V",
                LocalGet(0),
                I32Const(1001),
                lit(l, key)
            );
            let getter = match key {
                "cut" => "getCutAction",
                "copy" => "getCopyAction",
                _ => "getPasteAction",
            };
            c.extend([
                stat!(TRANSFER, getter, "()Ljavax/swing/Action;"),
                LocalGet(1),
                call!(ACTION_API, "actionPerformed", PERFORM),
            ]);
        }
        (_, "actionPerformed") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(TEXT_ACTION, "getTextComponent", TARGET),
                LocalTee(2),
            ]);
            guard!(RefIsNull);
            let short = owner.rsplit('$').next().unwrap();
            let delete = short.starts_with("Delete");
            if delete || short.starts_with("Insert") || short == "DefaultKeyTypedAction" {
                c.extend([LocalGet(2), call!(TEXT, "isEditable", "()Z")]);
                guard!(I32Eqz);
                if !delete {
                    c.extend([LocalGet(2), call!(TEXT, "isEnabled", "()Z")]);
                    guard!(I32Eqz);
                }
            }
            match short {
                "InsertTabAction" | "InsertBreakAction" => c.extend([
                    LocalGet(2),
                    lit(
                        l,
                        if short == "InsertTabAction" {
                            "\t"
                        } else {
                            "\n"
                        },
                    ),
                    call!(TEXT, "replaceSelection", INIT),
                ]),
                "InsertContentAction" | "DefaultKeyTypedAction" => {
                    locals.extend([PAYLOAD, I, I]);
                    c.push(LocalGet(1));
                    guard!(RefIsNull);
                    c.extend([
                        LocalGet(1),
                        call!(EVT, "getActionCommand", "()Ljava/lang/String;"),
                        LocalTee(3),
                    ]);
                    guard!(RefIsNull);
                    if short == "DefaultKeyTypedAction" {
                        c.extend([LocalGet(3), call!(STR, "length", "()I")]);
                        guard!(I32Eqz);
                        c.extend([
                            LocalGet(3),
                            I32Const(0),
                            call!(STR, "charAt", "(I)C"),
                            LocalSet(4),
                            LocalGet(1),
                            call!(EVT, "getModifiers", "()I"),
                            LocalTee(5),
                            I32Const(4),
                            I32And,
                            I32Eqz,
                            LocalGet(5),
                            I32Const(2),
                            I32And,
                            I32Eqz,
                            LocalGet(5),
                            I32Const(8),
                            I32And,
                            I32Eqz,
                            I32Eq,
                            LocalGet(5),
                            I32Const(32),
                            I32And,
                            I32Eqz,
                            I32Eqz,
                            I32Or,
                            I32And,
                            If(E),
                            LocalGet(4),
                            I32Const(32),
                            I32LtS,
                            LocalGet(4),
                            I32Const(127),
                            I32Eq,
                            I32Or,
                            If(E),
                            Return,
                            End,
                            Else,
                            LocalGet(4),
                            I32Const(0x200c),
                            I32Sub,
                            I32Const(1),
                            I32GtU,
                            If(E),
                            Return,
                            End,
                            End,
                        ]);
                    }
                    c.extend([
                        LocalGet(2),
                        LocalGet(3),
                        call!(TEXT, "replaceSelection", INIT),
                    ]);
                }
                "ReadOnlyAction" | "WritableAction" => c.extend([
                    LocalGet(2),
                    I32Const(i32::from(short == "WritableAction")),
                    call!(TEXT, "setEditable", "(Z)V"),
                ]),
                "CutAction" | "CopyAction" | "PasteAction" => c.extend([
                    LocalGet(2),
                    call!(
                        TEXT,
                        match short {
                            "CutAction" => "cut",
                            "CopyAction" => "copy",
                            _ => "paste",
                        },
                        "()V"
                    ),
                ]),
                "NotifyAction" => c.extend([
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(INPUT)?)),
                    If(E),
                    LocalGet(2),
                    call!(INPUT, "postActionEvent", "()V"),
                    End,
                ]),
                "ToggleComponentOrientationAction" => {
                    let mut global = |name: &str| -> Result<u32> {
                        Ok(l.field(
                            class,
                            m,
                            &FieldRef {
                                class: ORIENT.into(),
                                name: name.into(),
                                descriptor: "Ljava/awt/ComponentOrientation;".into(),
                            },
                            true,
                            false,
                        )?
                        .index)
                    };
                    let left = global("LEFT_TO_RIGHT")?;
                    let right = global("RIGHT_TO_LEFT")?;
                    let id = l.classes.load(ORIENT)?;
                    c.extend([
                        Call(l.initialize(id)),
                        LocalGet(2),
                        LocalGet(2),
                        call!(
                            TEXT,
                            "getComponentOrientation",
                            "()Ljava/awt/ComponentOrientation;"
                        ),
                        GlobalGet(right),
                        RefEq,
                        If(BlockType::Result(PAYLOAD)),
                        GlobalGet(left),
                        Else,
                        GlobalGet(right),
                        End,
                        call!(
                            TEXT,
                            "setComponentOrientation",
                            "(Ljava/awt/ComponentOrientation;)V"
                        ),
                        LocalGet(2),
                        call!(TEXT, "repaint", "()V"),
                    ]);
                }
                "BeepAction" | "DumpModelAction" => {}
                _ => {
                    locals.extend([I, I]);
                    let chars = l.classes.load("[C")?;
                    c.extend([
                        LocalGet(2),
                        call!(TEXT, "getText", "()Ljava/lang/String;"),
                        call!(STR, "toCharArray", "()[C"),
                        cast(chars),
                    ]);
                    field(
                        class,
                        read_slot(l, class, m, owner, "index", "I")?,
                        0,
                        &mut c,
                    );
                    for k in ["getDot", "getMark"] {
                        c.extend([
                            LocalGet(2),
                            call!(TEXT, "getCaret", "()Ljavax/swing/text/Caret;"),
                            Call(
                                l.virtual_call(
                                    class,
                                    &method("javax/swing/text/Caret", k, "()I"),
                                    true,
                                )?
                                .0,
                            ),
                        ]);
                    }
                    c.extend([
                        Call(l.import(Import::SwingTextAction)),
                        LocalSet(4),
                        LocalSet(3),
                    ]);
                    if delete {
                        c.extend([
                            LocalGet(4),
                            LocalGet(3),
                            I32GtS,
                            If(E),
                            LocalGet(2),
                            call!(TEXT, "getDocument", GET_DOC),
                            LocalGet(3),
                            LocalGet(4),
                            LocalGet(3),
                            I32Sub,
                            call!(DOC, "remove", "(II)V"),
                            End,
                        ]);
                    } else if short.starts_with("Select") {
                        c.extend([
                            LocalGet(2),
                            LocalGet(3),
                            call!(TEXT, "setCaretPosition", "(I)V"),
                            LocalGet(2),
                            LocalGet(4),
                            call!(TEXT, "moveCaretPosition", "(I)V"),
                        ]);
                    } else {
                        c.extend([
                            LocalGet(4),
                            If(E),
                            LocalGet(2),
                            LocalGet(3),
                            call!(TEXT, "moveCaretPosition", "(I)V"),
                            Else,
                            LocalGet(2),
                            LocalGet(3),
                            call!(TEXT, "setCaretPosition", "(I)V"),
                            End,
                        ]);
                    }
                }
            }
        }
        _ => bail!("unexpected text action {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
