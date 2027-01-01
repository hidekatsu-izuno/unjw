use super::*;
const FIELD: &str = "javax/swing/JTextField";
const AREA: &str = "javax/swing/JTextArea";
const PANEL: &str = "javax/swing/JPanel";
const LABEL: &str = "javax/swing/JLabel";
const STRING_CTOR: &str = "(Ljava/lang/String;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! create{($t:expr,$sig:expr,$id:expr $(,$param:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$sig),ty,ty)?.context("HTML component view")?;
 c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($id),$($param,)*Call(ctor)]);
 }}}
    macro_rules! editable {
        ($id:expr) => {{
            let text = l.classes.load(TEXT_COMPONENT)?;
            c.extend([
                LocalGet($id),
                RefTestNonNull(HeapType::Concrete(text)),
                If(BlockType::Result(I)),
                LocalGet($id),
                call!(TEXT_COMPONENT, "isEditable", "()Z"),
                Else,
                I32Const(0),
                End,
            ]);
        }};
    }
    match (n, k) {
        (hv::EDITABLE, "isVisible") => get!("visible", "Z"),
        (hv::NOFRAMES, "isVisible") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalSet(1),
            ]);
            editable!(1);
        }
        (hv::EDITABLE, "setParent") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(VIEW, "getContainer", v::HOST),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                cast(class),
            ]);
            editable!(2);
            c.extend([
                store(class, slot(l, class, m, n, "visible", "Z")?),
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                direct!(tv::COMPONENT, k, v::SET_PARENT),
            ]);
        }
        (hv::EDITABLE, "paint") => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalSet(3),
            ]);
            editable!(3);
            c.push(LocalTee(4));
            get!("visible", "Z");
            c.extend([I32Ne, If(E)]);
            put!("visible", "Z", LocalGet(4));
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                I32Const(1),
                I32Const(1),
                call!(VIEW, "preferenceChanged", v::CHANGED),
                End,
                LocalGet(4),
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                direct!(tv::COMPONENT, k, tv::PAINT),
                Else,
                LocalGet(0),
                F32Const(0f32.into()),
                F32Const(0f32.into()),
                call!(VIEW, "setSize", "(FF)V"),
                End,
            ]);
        }
        (hv::HIDDEN, "getAlignment") => c.extend([
            F32Const(1f32.into()),
            F32Const(0.5f32.into()),
            LocalGet(1),
            I32Const(1),
            I32Eq,
            Select,
        ]),
        (hv::HIDDEN | hv::COMMENT | hv::INDEX, "createComponent") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            if n == hv::COMMENT {
                html!("COMMENT");
                c.push(LocalSet(3));
                create!(AREA, STRING_CTOR, 1, LocalGet(3));
            } else {
                if n == hv::HIDDEN {
                    c.extend([
                        LocalGet(0),
                        call!(VIEW, "getElement", v::GET_ELEMENT),
                        call!(ELEMENT, "getName", "()Ljava/lang/String;"),
                        LocalSet(3),
                    ]);
                } else {
                    c.extend([lit!(""), LocalSet(3)]);
                }
                create!(FIELD, STRING_CTOR, 1, LocalGet(3));
            }
            if n == hv::INDEX {
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(
                        FIELD,
                        "addActionListener",
                        "(Ljava/awt/event/ActionListener;)V"
                    ),
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                    LocalGet(0),
                    Call(
                        l.virtual_call(
                            class,
                            &method(
                                "javax/swing/text/Document",
                                "addDocumentListener",
                                "(Ljavax/swing/event/DocumentListener;)V",
                            ),
                            true,
                        )?
                        .0,
                    ),
                ]);
            }
            if n != hv::COMMENT {
                create!(PANEL, "()V", 2);
                c.extend([
                    LocalGet(2),
                    LocalGet(1),
                    call!(
                        "java/awt/Container",
                        "add",
                        "(Ljava/awt/Component;)Ljava/awt/Component;"
                    ),
                    Drop,
                    LocalGet(2),
                ]);
            } else {
                c.push(LocalGet(1));
            }
        }
        (hv::HIDDEN, "insertUpdate" | "removeUpdate" | "changedUpdate") => c.extend([
            LocalGet(0),
            RefNull(NULL_REF),
            I32Const(1),
            I32Const(1),
            call!(VIEW, "preferenceChanged", v::CHANGED),
        ]),
        (hv::OBJECT, "createComponent") => {
            locals.push(PAYLOAD);
            create!(LABEL, STRING_CTOR, 1, lit!("??"));
            c.push(LocalGet(1));
        }
        (hv::FORM, "createComponent") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            attr!(a::STYLE, "ModelAttribute", a::VALUE);
            c.push(LocalSet(4));
            macro_rules! model {
                ($t:expr,$setter:expr,$sig:expr) => {
                    c.extend([
                        LocalGet(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        LocalGet(4),
                        call!($t, $setter, $sig),
                        End,
                    ])
                };
            }
            macro_rules! size {
                ($t:expr,$setter:expr,$key:expr,$fallback:expr) => {{
                    c.extend([
                        LocalGet(1),
                        LocalGet(0),
                        call!(VIEW, "getElement", v::GET_ELEMENT),
                        call!(ELEMENT, "getAttributes", tv::ATTR),
                    ]);
                    key!(h::ATTRIBUTE, $key, h::ATTRIBUTE_TYPE);
                    c.extend([
                        I32Const($fallback),
                        stat!(h::HTML, "getIntegerAttributeValue", h::INTEGER),
                        call!($t, $setter, "(I)V"),
                    ]);
                }};
            }
            macro_rules! listen {
                ($t:expr) => {
                    c.extend([
                        LocalGet(1),
                        LocalGet(0),
                        call!(
                            $t,
                            "addActionListener",
                            "(Ljava/awt/event/ActionListener;)V"
                        ),
                    ])
                };
            }
            macro_rules! finish {
                () => {
                    c.extend([
                        LocalGet(1),
                        F32Const(1f32.into()),
                        call!("javax/swing/JComponent", "setAlignmentY", "(F)V"),
                        LocalGet(1),
                        Return,
                    ])
                };
            }

            html!("VALUE");
            c.push(LocalSet(2));
            html!("TYPE");
            c.push(LocalSet(3));
            c.extend([
                lit!("image"),
                LocalGet(3),
                call!(STR, "equalsIgnoreCase", "(Ljava/lang/String;)Z"),
                If(E),
            ]);
            // Resolve relative URLs with the same base and error handling as ImageView.
            create!(
                hv::IMG,
                tv::INIT_VIEW,
                1,
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT)
            );
            c.extend([
                LocalGet(1),
                call!(hv::IMG, "getImageURL", "()Ljava/net/URL;"),
                LocalTee(2),
                RefIsNull,
                If(E),
            ]);
            html!("SRC");
            c.push(LocalSet(2));
            create!("javax/swing/JButton", STRING_CTOR, 1, LocalGet(2));
            c.push(Else);
            create!("javax/swing/ImageIcon", "(Ljava/net/URL;)V", 3, LocalGet(2));
            create!(
                "javax/swing/JButton",
                "(Ljavax/swing/Icon;)V",
                1,
                LocalGet(3)
            );
            c.push(End);
            model!(
                "javax/swing/AbstractButton",
                "setModel",
                "(Ljavax/swing/ButtonModel;)V"
            );
            c.extend([LocalGet(4), RefIsNull, I32Eqz, If(E)]);
            create!(
                hv::form_mouse::LISTENER,
                hv::form_mouse::INIT,
                3,
                LocalGet(0)
            );
            c.extend([
                LocalGet(1),
                LocalGet(3),
                call!(
                    "java/awt/Component",
                    "addMouseListener",
                    "(Ljava/awt/event/MouseListener;)V"
                ),
                End,
            ]);
            finish!();
            c.push(End);
            for (kind, control, default) in [
                ("submit", "javax/swing/JButton", "Submit Query"),
                ("reset", "javax/swing/JButton", "Reset"),
                ("checkbox", "javax/swing/JCheckBox", ""),
                ("radio", "javax/swing/JRadioButton", ""),
                ("password", "javax/swing/JPasswordField", ""),
            ] {
                c.extend([
                    lit!(kind),
                    LocalGet(3),
                    call!(STR, "equalsIgnoreCase", "(Ljava/lang/String;)Z"),
                    If(E),
                    LocalGet(2),
                    RefIsNull,
                    If(E),
                    lit!(default),
                    LocalSet(2),
                    End,
                ]);
                if matches!(kind, "radio" | "checkbox") {
                    create!(control, "()V", 1);
                } else {
                    create!(control, STRING_CTOR, 1, LocalGet(2));
                }
                if kind == "password" {
                    model!(
                        TEXT_COMPONENT,
                        "setDocument",
                        "(Ljavax/swing/text/Document;)V"
                    );
                    size!(FIELD, "setColumns", "SIZE", 20);
                    listen!(FIELD);
                } else {
                    model!(
                        "javax/swing/AbstractButton",
                        "setModel",
                        "(Ljavax/swing/ButtonModel;)V"
                    );
                    if matches!(kind, "submit" | "reset") {
                        listen!("javax/swing/AbstractButton");
                    }
                }
                finish!();
                c.push(End);
            }
            c.extend([
                lit!("hidden"),
                LocalGet(3),
                call!(STR, "equalsIgnoreCase", "(Ljava/lang/String;)Z"),
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                call!(VIEW, "getElement", v::GET_ELEMENT),
                call!(ELEMENT, "getName", "()Ljava/lang/String;"),
                LocalSet(3),
            ]);
            for (kind, control) in [("textarea", AREA), ("select", "javax/swing/JComboBox")] {
                c.extend([
                    lit!(kind),
                    LocalGet(3),
                    call!(STR, "equals", a::BOOL),
                    If(E),
                ]);
                create!(control, "()V", 1);
                if kind == "textarea" {
                    model!(
                        TEXT_COMPONENT,
                        "setDocument",
                        "(Ljavax/swing/text/Document;)V"
                    );
                    size!(AREA, "setRows", "ROWS", 1);
                    size!(AREA, "setColumns", "COLS", 20);
                    c.extend([LocalGet(1), LocalSet(2)]);
                    create!(
                        "javax/swing/JScrollPane",
                        "(Ljava/awt/Component;II)V",
                        1,
                        LocalGet(2),
                        I32Const(22),
                        I32Const(32)
                    );
                } else {
                    model!(
                        "javax/swing/JComboBox",
                        "setModel",
                        "(Ljavax/swing/ComboBoxModel;)V"
                    );
                }
                finish!();
                c.push(End);
            }
            create!(FIELD, STRING_CTOR, 1, LocalGet(2));
            model!(
                TEXT_COMPONENT,
                "setDocument",
                "(Ljavax/swing/text/Document;)V"
            );
            size!(FIELD, "setColumns", "SIZE", 20);
            listen!(FIELD);
            finish!();
        }
        (hv::FORM, "imageSubmit") => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(n, "submitData", STRING_CTOR),
        ]),
        (hv::FORM | hv::INDEX, "actionPerformed") => {
            if n == hv::FORM {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(
                        "java/awt/event/ActionEvent",
                        "getActionCommand",
                        "()Ljava/lang/String;"
                    ),
                    call!(n, "submitData", STRING_CTOR),
                ]);
            }
        }
        (hv::FORM, "submitData") => {
            c.extend([
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                lit!("javax.swing.JEditorPane.postdata"),
                LocalGet(1),
                Call(
                    l.virtual_call(
                        class,
                        &method("javax/swing/text/Document", "putProperty", a::ADD),
                        true,
                    )?
                    .0,
                ),
            ]);
        }
        _ => bail!("unknown HTML component method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
