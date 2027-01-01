//! Text components delegate edits through Document, allowing applications to
//! replace the document or override insertString and remove.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    super::super::properties::mark(l, class, m, &mut c)?;
    let name = m.class.as_str();
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), $owner == DOC)?
                    .0,
            )
        };
    }
    macro_rules! doc {
        () => {
            c.extend([LocalGet(0), invoke!(TEXT_COMPONENT, "getDocument", GET_DOC)])
        };
    }
    // The filter owns the whole replacement and may veto or change either
    // half. Keep ordinary Document edits separate for caret adjustment.
    macro_rules! filtered_replace {
        ($doc:expr, $start:expr, $($length:expr),+) => {{
            c.extend([
                LocalGet($doc),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BASE_DOC)?)),
                If(EMPTY),
                LocalGet($doc),
                invoke!(BASE_DOC, "getDocumentFilter", unjw_swing::api::text::filter::GET_FILTER),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet($doc),
                $start,
                $($length,)+
                LocalGet(1),
                RefNull(NULL_REF),
                invoke!(BASE_DOC, "replace", REPLACE),
                Return,
                End,
                End,
            ]);
        }};
    }
    macro_rules! reject {
        () => {{
            c.push(If(EMPTY));
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
        }};
    }
    if key.starts_with("getScrollable")
        || key == "getPreferredScrollableViewportSize"
        || (matches!(name, INPUT | AREA)
            && matches!(
                key,
                "addActionListener"
                    | "removeActionListener"
                    | "getActionListeners"
                    | "setActionCommand"
                    | "postActionEvent"
                    | "fireActionPerformed"
                    | "getColumnWidth"
                    | "getRowHeight"
                    | "getPreferredSize"
                    | "setFont"
                    | "scrollRectToVisible"
                    | "isValidateRoot"
                    | "createDefaultModel"
                    | "setDocument"
            ))
    {
        return super::field_input::bind(l, class, m, c);
    }
    match key {
        "paramString" => {
            let parent = if name == PASSWORD {
                INPUT
            } else {
                TEXT_COMPONENT
            };
            let concat = invoke!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(parent, key, &m.descriptor), false)?
                        .0,
                ),
            ]);
            let props: &[(&str, &str, &str)] = match name {
                PASSWORD => &[("echoChar", "echo", "C")],
                INPUT => &[
                    ("columns", "Columns", "I"),
                    ("columnWidth", "columnWidth", "I"),
                    ("command", "command", "Ljava/lang/String;"),
                    ("horizontalAlignment", "alignment", "I"),
                ],
                _ => &[
                    ("columns", "Columns", "I"),
                    ("columWidth", "columnWidth", "I"),
                    ("rows", "Rows", "I"),
                    ("rowHeight", "rowHeight", "I"),
                    ("word", "WrapStyleWord", "Z"),
                    ("wrap", "LineWrap", "Z"),
                ],
            };
            for &(label, prop, ty) in props {
                c.extend([literal(l, &format!(",{label}=")), concat.clone()]);
                field(class, read_slot(l, class, m, name, prop, ty)?, 0, &mut c);
                match prop {
                    "alignment" => {
                        locals.push(ValType::I32);
                        c.extend([LocalSet(2), literal(l, "")]);
                        for (value, word) in [
                            (2, "LEFT"),
                            (0, "CENTER"),
                            (4, "RIGHT"),
                            (10, "LEADING"),
                            (11, "TRAILING"),
                        ] {
                            c.extend([
                                literal(l, word),
                                LocalGet(2),
                                I32Const(value),
                                I32Ne,
                                TypedSelect(PAYLOAD),
                            ]);
                        }
                    }
                    "command" => {
                        locals.push(PAYLOAD);
                        c.extend([
                            LocalTee(1),
                            RefIsNull,
                            If(BlockType::Result(PAYLOAD)),
                            literal(l, ""),
                            Else,
                            LocalGet(1),
                            End,
                        ]);
                    }
                    _ => c.push(Call(l.call(
                        class,
                        &method(STRING, "valueOf", &format!("({ty})Ljava/lang/String;")),
                        false,
                    )?)),
                }
                c.push(concat.clone());
            }
        }
        "<init>" if name == TEXT_COMPONENT => {
            let parent = "javax/swing/JComponent";
            let id = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, "<init>", "()V"), id, class)?
                .context("text component")?;
            let editable = slot(l, class, m, name, "editable", "Z")?;
            c.extend([
                LocalGet(0),
                Call(init),
                LocalGet(0),
                cast(class),
                I32Const(1),
                store(class, editable),
                LocalGet(0),
                invoke!(TEXT_COMPONENT, "initCaret", "()V"),
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(TEXT_COMPONENT, "initHighlighter", "()V"),
                        false,
                    )?
                    .0,
                ),
                // Install both map wrappers so typed events can reach the
                // default editor action before the first explicit UI update.
                LocalGet(0),
                LocalGet(0),
                invoke!(TEXT_COMPONENT, "getKeymap", "()Ljavax/swing/text/Keymap;"),
                invoke!(TEXT_COMPONENT, "setKeymap", "(Ljavax/swing/text/Keymap;)V"),
            ]);
        }
        "<init>" => {
            let parent = if name == PASSWORD {
                INPUT
            } else {
                TEXT_COMPONENT
            };
            let id = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, "<init>", "()V"), id, class)?
                .context("text input")?;
            c.extend([LocalGet(0), Call(init)]);
            let has_doc = m.descriptor.contains("Ljavax/swing/text/Document;");
            let text = m.descriptor.contains("Ljava/lang/String;");
            let id = l.allocate(class, PLAIN)?;
            let init = l
                .construct(class, &method(PLAIN, "<init>", "()V"), id, id)?
                .context("default document")?;
            locals.push(PAYLOAD);
            if name == INPUT {
                let range = "javax/swing/DefaultBoundedRangeModel";
                let id = l.allocate(class, range)?;
                let ctor = l
                    .construct(class, &method(range, "<init>", "()V"), id, id)?
                    .context("field visibility")?;
                let index = slot(
                    l,
                    class,
                    m,
                    INPUT,
                    "visibility",
                    "Ljavax/swing/BoundedRangeModel;",
                )?;
                let align = slot(l, class, m, INPUT, "alignment", "I")?;
                c.extend([
                    l.new_object(id),
                    LocalTee(next),
                    Call(ctor),
                    LocalGet(0),
                    cast(class),
                    LocalGet(next),
                    store(class, index),
                    LocalGet(0),
                    cast(class),
                    I32Const(10),
                    store(class, align),
                ]);
            } else if name == PASSWORD {
                let echo = slot(l, class, m, PASSWORD, "echo", "C")?;
                let ui = "javax/swing/UIManager";
                let synth = l.classes.load("javax/swing/plaf/synth/SynthLookAndFeel")?;
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(42),
                    I32Const(0x2022),
                    Call(l.call(
                        class,
                        &method(ui, "getLookAndFeel", "()Ljavax/swing/LookAndFeel;"),
                        false,
                    )?),
                    RefTestNonNull(HeapType::Concrete(synth)),
                    Select,
                    store(class, echo),
                ]);
            }
            if has_doc {
                c.extend([LocalGet(1), LocalTee(next), RefIsNull, If(EMPTY)]);
            }
            if matches!(name, INPUT | AREA) {
                c.extend([
                    LocalGet(0),
                    invoke!(name, "createDefaultModel", GET_DOC),
                    LocalSet(next),
                ]);
            } else {
                c.extend([l.new_object(id), LocalTee(next), Call(init)]);
            }
            if has_doc {
                c.push(End);
            }
            c.extend([
                LocalGet(0),
                LocalGet(next),
                invoke!(TEXT_COMPONENT, "setDocument", SET_DOC),
            ]);
            if text {
                let arg = if has_doc { 2 } else { 1 };
                c.extend([
                    LocalGet(arg),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(arg),
                    invoke!(TEXT_COMPONENT, "setText", "(Ljava/lang/String;)V"),
                    End,
                ]);
            }
            if m.descriptor.ends_with("I)V") {
                if name == AREA {
                    c.extend([
                        LocalGet(0),
                        LocalGet(next - 2),
                        invoke!(AREA, "setRows", "(I)V"),
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(next - 1),
                    invoke!(
                        if name == AREA { AREA } else { INPUT },
                        "setColumns",
                        "(I)V"
                    ),
                ]);
            }
        }
        "getTabSize" => {
            locals.push(PAYLOAD);
            doc!();
            c.extend([
                literal(l, "tabSize"),
                invoke!(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(next),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(8),
                Else,
                LocalGet(next),
                invoke!("java/lang/Integer", "intValue", "()I"),
                End,
            ]);
        }
        "setTabSize" => {
            locals.push(ValType::I32);
            c.extend([
                LocalGet(0),
                invoke!(AREA, "getTabSize", "()I"),
                LocalSet(next),
            ]);
            let tab = slot(l, class, m, AREA, "tabSize", "Ljava/lang/Integer;")?;
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                    false,
                )?),
                store(class, tab),
            ]);
            doc!();
            c.push(literal(l, "tabSize"));
            field(class, tab, 0, &mut c);
            c.push(invoke!(
                DOC,
                "putProperty",
                "(Ljava/lang/Object;Ljava/lang/Object;)V"
            ));
            c.extend([
                LocalGet(0),
                literal(l, "tabSize"),
                LocalGet(next),
                LocalGet(1),
                invoke!(AREA, "firePropertyChange", "(Ljava/lang/String;II)V"),
            ]);
        }
        "getHorizontalVisibility" | "getScrollOffset" | "setScrollOffset" => {
            let index = slot(
                l,
                class,
                m,
                INPUT,
                "visibility",
                "Ljavax/swing/BoundedRangeModel;",
            )?;
            field(class, index, 0, &mut c);
            if key.ends_with("Offset") {
                if next == 2 {
                    c.push(LocalGet(1));
                }
                c.push(Call(
                    l.virtual_call(
                        class,
                        &method(
                            "javax/swing/BoundedRangeModel",
                            if next == 2 { "setValue" } else { "getValue" },
                            &m.descriptor,
                        ),
                        true,
                    )?
                    .0,
                ));
            }
        }
        "getHorizontalAlignment"
        | "setHorizontalAlignment"
        | "getEchoChar"
        | "setEchoChar"
        | "echoCharIsSet"
        | "getLineWrap"
        | "setLineWrap"
        | "getWrapStyleWord"
        | "setWrapStyleWord" => {
            let (prop, ty) = match name {
                PASSWORD => ("echo", "C"),
                INPUT => ("alignment", "I"),
                _ => (&key[3..], "Z"),
            };
            let index = slot(l, class, m, name, prop, ty)?;
            if next == 1 {
                field(class, index, 0, &mut c);
                if key == "echoCharIsSet" {
                    c.extend([I32Eqz, I32Eqz]);
                }
            } else {
                if name == PASSWORD {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        I32Const(1),
                        store(class, slot(l, class, m, PASSWORD, "echoSet", "Z")?),
                    ]);
                }
                if name == INPUT {
                    c.extend([
                        I32Const(1),
                        LocalGet(1),
                        Call(l.import(Import::SwingPlacement)),
                        I32Eqz,
                        If(EMPTY),
                    ]);
                    exceptions::throw_new_with_message(
                        l.exception(Builtin::IllegalArgumentException),
                        literal(l, "horizontalAlignment"),
                        &mut c,
                    );
                    c.push(End);
                }
                if name == AREA {
                    locals.push(ValType::I32);
                    field(class, index, 0, &mut c);
                    c.push(LocalSet(next));
                }
                c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]);
                if name == AREA {
                    c.extend([
                        LocalGet(0),
                        literal(
                            l,
                            if key == "setLineWrap" {
                                "lineWrap"
                            } else {
                                "wrapStyleWord"
                            },
                        ),
                        LocalGet(next),
                        LocalGet(1),
                        invoke!(AREA, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
                    ]);
                }
            }
        }
        "getUIClassID" => c.push(literal(
            l,
            match name {
                AREA => "TextAreaUI",
                PASSWORD => "PasswordFieldUI",
                _ => "TextFieldUI",
            },
        )),
        "getDocument" | "setDocument" => {
            let index = slot(
                l,
                class,
                m,
                TEXT_COMPONENT,
                "document",
                "Ljavax/swing/text/Document;",
            )?;
            if next == 1 {
                field(class, index, 0, &mut c);
            } else {
                nonnull(1, l, &mut c);
                locals.push(PAYLOAD);
                field(class, index, 0, &mut c);
                c.push(LocalSet(next));
                let area = l.classes.load(AREA)?;
                let tab = slot(l, area, m, AREA, "tabSize", "Ljava/lang/Integer;")?;
                c.extend([
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(area)),
                    If(EMPTY),
                ]);
                field(area, tab, 0, &mut c);
                c.extend([
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    literal(l, "tabSize"),
                ]);
                field(area, tab, 0, &mut c);
                c.extend([
                    invoke!(
                        DOC,
                        "putProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    End,
                    End,
                ]);
                let input = l.classes.load(INPUT)?;
                c.extend([
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(input)),
                    If(EMPTY),
                    LocalGet(1),
                    literal(l, "filterNewlines"),
                    I32Const(1),
                    Call(l.call(
                        class,
                        &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                        false,
                    )?),
                    invoke!(
                        DOC,
                        "putProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    End,
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, index),
                ]);
                c.extend([
                    LocalGet(0),
                    LocalGet(next),
                    LocalGet(1),
                    invoke!(
                        TEXT_COMPONENT,
                        "caretDocumentChanged",
                        unjw_swing::api::caret::DOC_CHANGE
                    ),
                    LocalGet(0),
                    LocalGet(next),
                    LocalGet(1),
                    invoke!(
                        TEXT_COMPONENT,
                        "imeDocumentChanged",
                        unjw_swing::api::text_ime::DOC_CHANGE
                    ),
                    LocalGet(0),
                    literal(l, "document"),
                    LocalGet(next),
                    LocalGet(1),
                    invoke!(
                        TEXT_COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
                use unjw_swing::api::{accessible::ACCESS_TEXT, component::COMPONENT};
                locals.push(PAYLOAD);
                let jc = l.classes.load(COMPONENT)?;
                field(
                    jc,
                    read_slot(
                        l,
                        class,
                        m,
                        COMPONENT,
                        "accessibleContext",
                        "Ljavax/accessibility/AccessibleContext;",
                    )?,
                    0,
                    &mut c,
                );
                c.extend([
                    LocalTee(next + 1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(ACCESS_TEXT)?)),
                    If(EMPTY),
                    LocalGet(next + 1),
                    LocalGet(1),
                    invoke!(ACCESS_TEXT, "trackDocument", SET_DOC),
                    End,
                ]);
            }
        }
        "setEditable" | "isEditable" | "getRows" | "getColumns" | "setRows" | "setColumns" => {
            let (prop, ty) = if key.ends_with("Editable") {
                ("editable", "Z")
            } else {
                (&key[3..], "I")
            };
            let index = slot(l, class, m, name, prop, ty)?;
            if next == 1 {
                field(class, index, 0, &mut c);
            } else {
                if ty == "I" {
                    c.extend([LocalGet(1), I32Const(0), I32LtS]);
                    reject!();
                }
                if ty == "Z" {
                    locals.push(ValType::I32);
                    field(class, index, 0, &mut c);
                    c.push(LocalSet(next));
                }
                c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]);
                if ty == "Z" {
                    c.extend([
                        LocalGet(0),
                        literal(l, "editable"),
                        LocalGet(next),
                        LocalGet(1),
                        invoke!(
                            TEXT_COMPONENT,
                            "firePropertyChange",
                            "(Ljava/lang/String;ZZ)V"
                        ),
                    ]);
                }
            }
        }
        "setSelectionStart" | "setSelectionEnd" | "selectAll" => {
            c.push(LocalGet(0));
            match key {
                "setSelectionStart" => c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    invoke!(TEXT_COMPONENT, "getSelectionEnd", "()I"),
                ]),
                "setSelectionEnd" => c.extend([
                    LocalGet(0),
                    invoke!(TEXT_COMPONENT, "getSelectionStart", "()I"),
                    LocalGet(1),
                ]),
                _ => {
                    c.push(I32Const(0));
                    doc!();
                    c.push(invoke!(DOC, "getLength", "()I"));
                }
            }
            c.push(invoke!(TEXT_COMPONENT, "select", "(II)V"));
        }
        "setCaretPosition" | "moveCaretPosition" | "select" | "getCaretPosition"
        | "getSelectionStart" | "getSelectionEnd" | "getSelectedText" | "replaceSelection" => {
            use unjw_swing::CaretOperation;
            let op = match key {
                "setCaretPosition" => CaretOperation::Set,
                "moveCaretPosition" => CaretOperation::Move,
                "select" => CaretOperation::Select,
                _ => CaretOperation::Read,
            };
            use unjw_swing::api::caret::{API, GET};
            let start = next + 2;
            let end = next + 3;
            locals.extend([ValType::I32; 4]);
            c.push(I32Const(op as i32));
            doc!();
            c.push(invoke!(DOC, "getLength", "()I"));
            for read in ["getMark", "getDot"] {
                c.extend([
                    LocalGet(0),
                    invoke!(TEXT_COMPONENT, "getCaret", GET),
                    Call(l.virtual_call(class, &method(API, read, "()I"), true)?.0),
                ]);
            }
            c.extend([
                if matches!(op, CaretOperation::Read) {
                    I32Const(0)
                } else {
                    LocalGet(1)
                },
                if key == "select" {
                    LocalGet(2)
                } else {
                    I32Const(0)
                },
                Call(l.import(Import::SwingCaret)),
            ]);
            reject!();
            c.extend([
                LocalSet(end),
                LocalSet(start),
                LocalSet(next + 1),
                LocalSet(next),
            ]);
            match key {
                "setCaretPosition" | "moveCaretPosition" => {
                    let write = if key == "setCaretPosition" {
                        "setDot"
                    } else {
                        "moveDot"
                    };
                    c.extend([
                        LocalGet(0),
                        invoke!(TEXT_COMPONENT, "getCaret", GET),
                        LocalGet(1),
                        Call(l.virtual_call(class, &method(API, write, "(I)V"), true)?.0),
                    ]);
                }
                "select" => {
                    c.extend([
                        LocalGet(0),
                        LocalGet(start),
                        invoke!(TEXT_COMPONENT, "setCaretPosition", "(I)V"),
                        LocalGet(0),
                        LocalGet(end),
                        invoke!(TEXT_COMPONENT, "moveCaretPosition", "(I)V"),
                    ]);
                }
                "getSelectionStart" => c.push(LocalGet(start)),
                "getSelectionEnd" => c.push(LocalGet(end)),
                "getCaretPosition" => c.push(LocalGet(next + 1)),
                "getSelectedText" => {
                    c.extend([
                        LocalGet(start),
                        LocalGet(end),
                        I32Eq,
                        If(EMPTY),
                        RefNull(NULL_REF),
                        Return,
                        End,
                    ]);
                    doc!();
                    c.extend([
                        LocalGet(start),
                        LocalGet(end),
                        LocalGet(start),
                        I32Sub,
                        invoke!(DOC, "getText", READ),
                    ]);
                }
                "replaceSelection" => {
                    locals.push(PAYLOAD);
                    doc!();
                    c.push(LocalSet(next + 4));
                    filtered_replace!(
                        next + 4,
                        LocalGet(start),
                        LocalGet(end),
                        LocalGet(start),
                        I32Sub
                    );
                    c.push(LocalGet(next + 4));
                    c.extend([
                        LocalGet(start),
                        LocalGet(end),
                        LocalGet(start),
                        I32Sub,
                        invoke!(DOC, "remove", "(II)V"),
                    ]);
                    // Off the event thread a removal clamps both endpoints before insertion.
                    c.extend([
                        LocalGet(0),
                        invoke!(TEXT_COMPONENT, "getCaretPosition", "()I"),
                        Drop,
                    ]);
                    doc!();
                    c.extend([
                        LocalGet(start),
                        LocalGet(1),
                        RefNull(NULL_REF),
                        invoke!(DOC, "insertString", INSERT_TEXT),
                    ]);
                }
                _ => {}
            }
        }
        "getText" => {
            doc!();
            if next == 1 {
                c.push(I32Const(0));
                doc!();
                c.push(invoke!(DOC, "getLength", "()I"));
            } else {
                c.extend([LocalGet(1), LocalGet(2)]);
            }
            c.push(invoke!(DOC, "getText", READ));
        }
        "getPassword" => {
            // Avoid retaining the password in a guest String.
            let id = l.allocate(class, SEGMENT)?;
            let init = l
                .construct(class, &method(SEGMENT, "<init>", "()V"), id, id)?
                .context("password segment")?;
            let array = slot(l, class, m, SEGMENT, "array", "[C")?;
            let offset = slot(l, class, m, SEGMENT, "offset", "I")?;
            let chars = l.classes.load("[C")?;
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
            c.extend([l.new_object(id), LocalTee(1), Call(init)]);
            doc!();
            c.push(I32Const(0));
            doc!();
            c.extend([
                invoke!(DOC, "getLength", "()I"),
                LocalTee(2),
                LocalGet(1),
                invoke!(DOC, "getText", "(IILjavax/swing/text/Segment;)V"),
                LocalGet(2),
                l.new_array(chars),
                LocalTee(3),
                cast(chars),
                I32Const(0),
            ]);
            field(id, array, 1, &mut c);
            c.push(cast(chars));
            field(id, offset, 1, &mut c);
            c.extend([
                LocalGet(2),
                W::ArrayCopy {
                    array_type_index_dst: chars,
                    array_type_index_src: chars,
                },
                LocalGet(3),
            ]);
        }
        "setText" | "replaceRange" | "append" | "insert" => {
            locals.extend([PAYLOAD, ValType::I32]);
            doc!();
            c.extend([
                LocalTee(next),
                invoke!(DOC, "getLength", "()I"),
                LocalSet(next + 1),
            ]);
            if key == "replaceRange" {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    I32GtS,
                    LocalGet(3),
                    LocalGet(next + 1),
                    I32GtU,
                    I32Or,
                    LocalGet(2),
                    I32Const(0),
                    I32LtS,
                    I32Or,
                ]);
                reject!();
                filtered_replace!(next, LocalGet(2), LocalGet(3), LocalGet(2), I32Sub);
                c.extend([
                    LocalGet(next),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(2),
                    I32Sub,
                    invoke!(DOC, "remove", "(II)V"),
                    LocalGet(0),
                    invoke!(TEXT_COMPONENT, "getCaretPosition", "()I"),
                    Drop,
                ]);
            } else if key == "setText" {
                filtered_replace!(next, I32Const(0), LocalGet(next + 1));
                c.extend([
                    LocalGet(next),
                    I32Const(0),
                    LocalGet(next + 1),
                    invoke!(DOC, "remove", "(II)V"),
                    LocalGet(0),
                    invoke!(TEXT_COMPONENT, "getCaretPosition", "()I"),
                    Drop,
                ]);
            } else if key == "insert" {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(1),
                    invoke!(STRING, "length", "()I"),
                    I32Eqz,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                    LocalGet(next + 1),
                    I32GtU,
                ]);
                reject!();
            }
            c.extend([
                LocalGet(next),
                match key {
                    "setText" => I32Const(0),
                    "append" => LocalGet(next + 1),
                    _ => LocalGet(2),
                },
                LocalGet(1),
                RefNull(NULL_REF),
                invoke!(DOC, "insertString", INSERT_TEXT),
            ]);
        }
        "getLineCount" | "getLineOfOffset" | "getLineStartOffset" | "getLineEndOffset" => {
            let op = match key {
                "getLineCount" => TextOperation::LineCount,
                "getLineOfOffset" => TextOperation::LineOfOffset,
                "getLineStartOffset" => TextOperation::LineStart,
                _ => TextOperation::LineEnd,
            };
            locals.extend([ValType::I32, ValType::I32, PAYLOAD]);
            let chars = l.classes.load("[C")?;
            c.extend([
                LocalGet(0),
                invoke!(TEXT_COMPONENT, "getText", "()Ljava/lang/String;"),
                invoke!(STRING, "toCharArray", "()[C"),
                cast(chars),
                I32Const(op as i32),
                if next == 1 { I32Const(0) } else { LocalGet(1) },
                I32Const(0),
                RefNull(HeapType::Concrete(chars)),
                I32Const(0),
                Call(l.import(Import::SwingText)),
                LocalSet(next),
                LocalSet(next + 1),
                Drop,
                LocalGet(next),
                If(EMPTY),
            ]);
            if matches!(op, TextOperation::LineStart | TextOperation::LineEnd) {
                c.extend([LocalGet(1), I32Const(0), I32LtS, If(EMPTY)]);
                bad_location(l, class, next + 2, "Negative line", next + 1, &mut c)?;
                c.push(End);
            }
            bad_location(
                l,
                class,
                next + 2,
                if op == TextOperation::LineOfOffset {
                    "Can't translate offset to line"
                } else {
                    "No such line"
                },
                next + 1,
                &mut c,
            )?;
            c.extend([End, LocalGet(next + 1)]);
        }
        _ => bail!("unknown text widget operation"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
