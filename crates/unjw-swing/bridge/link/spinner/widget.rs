use super::*;
use unjw_swing::api::{
    component::{COMPONENT, PANEL},
    formatter::*,
    text::TEXT_COMPONENT,
};
const ADD: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
const CONTAINER: &str = "java/awt/Container";

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let mut locals = vec![];
    macro_rules! index {
        ($k:expr,$ty:expr) => {
            slot(l, class, m, owner, $k, $ty)?
        };
    }
    macro_rules! get {
        ($k:expr,$ty:expr) => {
            field(class, index!($k, $ty), 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$ty:expr,$v:expr) => {
            c.extend([LocalGet(0), cast(class), $v, store(class, index!($k, $ty))])
        };
    }
    macro_rules! function {
        ($ty:expr,$key:expr,$desc:expr) => {
            l.virtual_call(class, &method($ty, $key, $desc), $ty == MODEL_API)?
                .0
        };
    }
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(function!($ty, $key, $desc))
        };
    }
    macro_rules! callbacks {($(($ty:expr,$key:expr,$desc:expr)),+ $(,)?)=>{$(c.push(RefFunc(function!($ty,$key,$desc)));)+};}
    macro_rules! parent {
        ($ty:expr,$desc:expr) => {{
            let id = l.classes.load($ty)?;
            Call(
                l.construct(class, &method($ty, "<init>", $desc), id, class)?
                    .context("spinner superclass")?,
            )
        }};
    }
    macro_rules! allocate {($ty:expr,$desc:expr,$local:expr,$($arg:expr),*)=>{{
        let id=l.allocate(class,$ty)?;
        let init=l.construct(class,&method($ty,"<init>",$desc),id,id)?.context("spinner child")?;
        c.extend([l.new_object(id),LocalTee($local),$($arg,)*Call(init)]);
    }};}
    match (owner, key) {
        (unjw_swing::api::spinner_editor::DISABLED, k) => match k {
            "getValue" => c.push(RefNull(NULL_REF)),
            "isEnabled" => c.push(I32Const(0)),
            "<init>"
            | "putValue"
            | "setEnabled"
            | "actionPerformed"
            | "addPropertyChangeListener"
            | "removePropertyChangeListener" => {}
            _ => bail!("unexpected disabled spinner action {m:?}"),
        },
        (WIDGET, "<init>") if desc == "()V" => {
            locals.push(PAYLOAD);
            allocate!(SPINNER_NUMBER, "()V", 1,);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                parent!(WIDGET, "(Ljavax/swing/SpinnerModel;)V"),
            ]);
        }
        (WIDGET, "<init>") => {
            c.extend([
                LocalGet(0),
                parent!(COMPONENT, "()V"),
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::NullPointerException),
                literal(l, "model cannot be null"),
                &mut c,
            );
            c.push(End);
            locals.extend([PAYLOAD, PAYLOAD]);
            allocate!(REGISTRY, "()V", 2,);
            put!("listenerList", REG_TYPE, LocalGet(2));
            allocate!(MODEL_RELAY, WIDGET_ARG, 3, LocalGet(0));
            put!("relay", RELAY_TYPE, LocalGet(3));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                invoke!(WIDGET, "setModel", "(Ljavax/swing/SpinnerModel;)V"),
                LocalGet(0),
                I32Const(1),
                invoke!(COMPONENT, "setOpaque", "(Z)V"),
                LocalGet(0),
                invoke!(WIDGET, "updateUI", "()V"),
            ]);
        }
        (WIDGET, "getModel") => get!("model", MODEL_TYPE),
        (WIDGET, "getEditor") => get!("editor", INPUT_TYPE),
        (WIDGET, "getValue" | "getNextValue" | "getPreviousValue" | "setValue") => {
            c.extend([LocalGet(0), invoke!(WIDGET, "getModel", READ_MODEL)]);
            if key == "setValue" {
                c.push(LocalGet(1));
            }
            c.push(invoke!(MODEL_API, key, desc));
        }
        (WIDGET, "setModel") => {
            c.extend([LocalGet(1), RefIsNull]);
            reject(l, "null model", &mut c);
            c.push(LocalGet(0));
            get!("model", MODEL_TYPE);
            locals.push(PAYLOAD);
            c.extend([LocalTee(2), LocalGet(1)]);
            get!("relay", RELAY_TYPE);
            get!("custom", "Z");
            c.extend([
                I32Const(index!("model", MODEL_TYPE) as i32),
                I32Const(index!("custom", "Z") as i32),
            ]);
            callbacks!(
                ("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                (MODEL_API, "removeChangeListener", CHANGE_DESC),
                (MODEL_API, "addChangeListener", CHANGE_DESC),
                (WIDGET, "createEditor", MAKE_EDITOR),
                (WIDGET, "setEditor", WRITE_EDITOR)
            );
            c.push(Call(l.import(Import::SwingWidgetModel)));
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                literal(l, "model"),
                LocalGet(2),
            ]);
            get!("model", MODEL_TYPE);
            c.extend([
                invoke!(
                    "java/awt/Component",
                    "firePropertyChange",
                    unjw_swing::api::action::FIRE
                ),
                LocalGet(0),
                invoke!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                invoke!(COMPONENT, "repaint", "()V"),
                End,
            ]);
        }
        (WIDGET, "setEditor") => {
            c.extend([LocalGet(1), RefIsNull]);
            reject(l, "null editor", &mut c);
            c.push(LocalGet(0));
            get!("editor", INPUT_TYPE);
            locals.push(PAYLOAD);
            c.extend([LocalTee(2), LocalGet(1)]);
            get!("editor", INPUT_TYPE);
            c.extend([
                RefTestNonNull(HeapType::Concrete(l.classes.load(DEFAULT_EDITOR)?)),
                I32Const(index!("editor", INPUT_TYPE) as i32),
                I32Const(index!("custom", "Z") as i32),
            ]);
            callbacks!(
                ("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                (DEFAULT_EDITOR, "dismiss", WIDGET_ARG)
            );
            c.push(Call(l.import(Import::SwingWidgetEditor)));
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                literal(l, "editor"),
                LocalGet(2),
            ]);
            get!("editor", INPUT_TYPE);
            c.extend([
                invoke!(
                    "java/awt/Component",
                    "firePropertyChange",
                    unjw_swing::api::action::FIRE
                ),
                LocalGet(0),
                invoke!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                invoke!(COMPONENT, "repaint", "()V"),
                End,
            ]);
        }
        (WIDGET, "createEditor") => {
            locals.push(PAYLOAD);
            for (model, editor) in [
                (SPINNER_DATE, DATE_EDITOR),
                (SPINNER_LIST, LIST_EDITOR),
                (SPINNER_NUMBER, NUMBER_EDITOR),
            ] {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(model)?)),
                    If(EMPTY),
                ]);
                allocate!(editor, WIDGET_ARG, 2, LocalGet(0));
                c.extend([LocalGet(2), Return, End])
            }
            allocate!(DEFAULT_EDITOR, WIDGET_ARG, 2, LocalGet(0));
            c.push(LocalGet(2));
        }
        (WIDGET, "commitEdit") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                invoke!(WIDGET, "getEditor", READ_EDITOR),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(DEFAULT_EDITOR)?)),
                If(EMPTY),
                LocalGet(1),
                invoke!(DEFAULT_EDITOR, "commitEdit", "()V"),
                End,
            ]);
        }
        (WIDGET, "getUIClassID") => c.push(literal(l, "SpinnerUI")),
        (WIDGET, "getUI") => {
            let index = slot(
                l,
                class,
                m,
                COMPONENT,
                "ui",
                "Ljavax/swing/plaf/ComponentUI;",
            )?;
            field(class, index, 0, &mut c);
        }
        (WIDGET, "setUI") => c.extend([
            LocalGet(0),
            LocalGet(1),
            invoke!(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
        ]),
        (WIDGET, "updateUI") => {
            let laf = "javax/swing/UIManager";
            c.extend([
                LocalGet(0),
                LocalGet(0),
                Call(l.call(
                    class,
                    &method(
                        laf,
                        "getUI",
                        "(Ljavax/swing/JComponent;)Ljavax/swing/plaf/ComponentUI;",
                    ),
                    false,
                )?),
                invoke!(WIDGET, "setUI", "(Ljavax/swing/plaf/SpinnerUI;)V"),
            ]);
        }
        (MODEL_RELAY, "<init>") => put!("spinner", SPINNER_TYPE, LocalGet(1)),
        (MODEL_RELAY, "stateChanged") => {
            get!("spinner", SPINNER_TYPE);
            c.push(invoke!(WIDGET, "fireStateChanged", "()V"));
        }
        (DEFAULT_EDITOR, "<init>") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                parent!(PANEL, "(Ljava/awt/LayoutManager;)V"),
            ]);

            allocate!(FORMATTED, "()V", 2,);
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                literal(l, "Spinner.formattedTextField"),
                invoke!("java/awt/Component", "setName", "(Ljava/lang/String;)V"),
                LocalGet(2),
                LocalGet(1),
                invoke!(WIDGET, "getValue", "()Ljava/lang/Object;"),
                invoke!(FORMATTED, "setValue", "(Ljava/lang/Object;)V"),
                LocalGet(2),
                I32Const(0),
                invoke!(TEXT_COMPONENT, "setEditable", "(Z)V"),
                LocalGet(2),
                I32Const(1),
                invoke!(COMPONENT, "setInheritsPopupMenu", "(Z)V"),
                LocalGet(0),
                LocalGet(2),
                invoke!(CONTAINER, "add", ADD),
                W::Drop,
                LocalGet(1),
                LocalGet(0),
                invoke!(WIDGET, "addChangeListener", CHANGE_DESC),
            ]);
            super::super::spinner_editor::install(l, class, m, &mut c)?;
        }
        (DEFAULT_EDITOR, "getTextField") => c.extend([
            LocalGet(0),
            I32Const(0),
            invoke!(CONTAINER, "getComponent", "(I)Ljava/awt/Component;"),
        ]),
        (DEFAULT_EDITOR, "getSpinner") => {
            let widget = l.classes.load(WIDGET)?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalSet(1),
                Loop(EMPTY),
                LocalGet(1),
                invoke!("java/awt/Component", "getParent", "()Ljava/awt/Container;"),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(widget)),
                I32Eqz,
                BrIf(0),
                End,
                LocalGet(1),
            ]);
        }
        (DEFAULT_EDITOR, "dismiss") => c.extend([
            LocalGet(1),
            LocalGet(0),
            invoke!(WIDGET, "removeChangeListener", CHANGE_DESC),
        ]),
        (DEFAULT_EDITOR, "stateChanged") => c.extend([
            LocalGet(0),
            invoke!(DEFAULT_EDITOR, "getTextField", GET_INPUT),
            LocalGet(1),
            invoke!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
            invoke!(WIDGET, "getValue", "()Ljava/lang/Object;"),
            invoke!(FORMATTED, "setValue", "(Ljava/lang/Object;)V"),
        ]),
        (DEFAULT_EDITOR, "commitEdit") => c.extend([
            LocalGet(0),
            invoke!(DEFAULT_EDITOR, "getTextField", GET_INPUT),
            invoke!(FORMATTED, "commitEdit", "()V"),
        ]),
        (DEFAULT_EDITOR, _) | (NUMBER_EDITOR, "setComponentOrientation") => {
            return super::super::spinner_editor::bind(l, class, m, c);
        }
        (LIST_EDITOR | NUMBER_EDITOR | DATE_EDITOR, "<init>") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                parent!(DEFAULT_EDITOR, WIDGET_ARG),
            ]);
            let (model, message) = match owner {
                LIST_EDITOR => (SPINNER_LIST, "model not a SpinnerListModel"),
                NUMBER_EDITOR => (SPINNER_NUMBER, "model not a SpinnerNumberModel"),
                _ => (SPINNER_DATE, "model not a SpinnerDateModel"),
            };
            c.extend([
                LocalGet(1),
                invoke!(WIDGET, "getModel", READ_MODEL),
                RefTestNonNull(HeapType::Concrete(l.classes.load(model)?)),
                I32Eqz,
            ]);
            reject(l, message, &mut c);
            c.extend([
                LocalGet(0),
                invoke!(DEFAULT_EDITOR, "getTextField", GET_INPUT),
                I32Const(1),
                invoke!(TEXT_COMPONENT, "setEditable", "(Z)V"),
            ]);
            if owner != LIST_EDITOR {
                let num = owner == NUMBER_EDITOR;
                if num {
                    c.extend([
                        LocalGet(0),
                        invoke!(DEFAULT_EDITOR, "getTextField", GET_INPUT),
                        I32Const(4),
                        invoke!("javax/swing/JTextField", "setHorizontalAlignment", "(I)V"),
                    ]);
                }
                let base = if desc == PATTERN_ARG { 3 } else { 2 };
                locals.extend([PAYLOAD; 3]);
                if desc == PATTERN_ARG {
                    allocate!(
                        if num {
                            "java/text/DecimalFormat"
                        } else {
                            "java/text/SimpleDateFormat"
                        },
                        "(Ljava/lang/String;)V",
                        base,
                        LocalGet(2)
                    );
                } else {
                    let factory = if num {
                        method(
                            "java/text/NumberFormat",
                            "getNumberInstance",
                            "()Ljava/text/NumberFormat;",
                        )
                    } else {
                        c.extend([I32Const(3), I32Const(3)]);
                        method(
                            "java/text/DateFormat",
                            "getDateTimeInstance",
                            "(II)Ljava/text/DateFormat;",
                        )
                    };
                    c.extend([Call(l.call(class, &factory, false)?), LocalSet(base)]);
                }
                allocate!(
                    if num { EDIT_NUMBER } else { EDIT_DATE },
                    EDIT_FMT_ARG,
                    base + 1,
                    LocalGet(1),
                    invoke!(WIDGET, "getModel", READ_MODEL),
                    LocalGet(base)
                );
                allocate!(DEFAULT_FACTORY, SET_FORMAT, base + 2, LocalGet(base + 1));
                c.extend([
                    LocalGet(0),
                    invoke!(DEFAULT_EDITOR, "getTextField", GET_INPUT),
                    LocalGet(base + 2),
                    invoke!(FORMATTED, "setFormatterFactory", SET_FACTORY),
                ]);
            }
        }
        (NUMBER_EDITOR | DATE_EDITOR, "getFormat") => c.extend([
            LocalGet(0),
            invoke!(DEFAULT_EDITOR, "getTextField", GET_INPUT),
            invoke!(FORMATTED, "getFormatter", GET_FORMAT),
            invoke!(INTERNATIONAL, "getFormat", READ_FORMAT),
        ]),
        (EDIT_NUMBER | EDIT_DATE, "<init>") => {
            let (ty, arg) = if owner == EDIT_NUMBER {
                (NUMERIC, NUMERIC_ARG)
            } else {
                (CALENDAR_FMT, DATE_ARG)
            };
            c.extend([LocalGet(0), LocalGet(2), parent!(ty, arg)]);
            put!("model", MODEL_TYPE, LocalGet(1));
        }
        (EDIT_NUMBER, "getValueClass") => {
            locals.push(PAYLOAD);
            let inherited = l
                .special_call(
                    class,
                    &method(DEFAULT_FORMAT, "getValueClass", READ_CLASS),
                    false,
                )?
                .0;
            c.extend([
                LocalGet(0),
                Call(inherited),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
            ]);
            get!("model", MODEL_TYPE);
            c.extend([
                invoke!(MODEL_API, "getValue", "()Ljava/lang/Object;"),
                invoke!("java/lang/Object", "getClass", READ_CLASS),
                Else,
            ]);
            c.extend([LocalGet(1), End]);
        }
        (EDIT_NUMBER | EDIT_DATE, _) => {
            get!("model", MODEL_TYPE);
            if key.starts_with("set") {
                c.push(LocalGet(1));
            }
            if owner == EDIT_DATE {
                let key = key.replace("Minimum", "Start").replace("Maximum", "End");
                c.push(invoke!(SPINNER_DATE, &key, desc));
            } else {
                c.push(invoke!(SPINNER_NUMBER, key, desc));
            }
        }
        (LIST_EDITOR | NUMBER_EDITOR | DATE_EDITOR, "getModel") => c.extend([
            LocalGet(0),
            invoke!(DEFAULT_EDITOR, "getSpinner", READ_WIDGET),
            invoke!(WIDGET, "getModel", READ_MODEL),
        ]),
        _ => bail!("unexpected spinner operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
