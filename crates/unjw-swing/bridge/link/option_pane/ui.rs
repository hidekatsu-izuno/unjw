//! Basic option pane composition. The option pane, controls and listeners
//! stay in the application heap, so UI and component overrides remain live.
use super::*;
use spec::{AWT_COMP, BASIC, BUTTON, COMP, DELEGATE, OBSERVER, OWNER, SYNTH};
use unjw_swing::api::{
    UTILITIES,
    action::ACTION,
    combo::BOX,
    component::{LABEL, PANEL, PUSH},
    jlist::WIDGET,
    maps::{ACTION_MAP, UI_METHODS},
    root,
    text::INPUT,
};
const ADD: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
const OBJECT: &str = "java/lang/Object";
const READ: &str = "()Ljava/lang/Object;";
const VALUES: &str = "()[Ljava/lang/Object;";
const DIMENSION: &str = "java/awt/Dimension";
const LAYOUT: &str = "(Ljava/awt/LayoutManager;)V";
const LISTEN: &str = "(Ljava/beans/PropertyChangeListener;)V";
const BUILDER: &str = "(Ljava/awt/Container;Ljava/lang/Object;)V";
const SET_NAME: &str = "(Ljava/lang/String;)V";
const ICON: &str = "javax/swing/Icon";
const GET_ICON: &str = "()Ljavax/swing/Icon;";
const SIZE: &str = "()Ljava/awt/Dimension;";
// Options, selection values and nested messages can be covariant arrays
// such as String[]. Only arrays created here have the exact Object[] type.
fn item_array<R: Read + Seek>(l: &mut Linker<R>) -> Result<u32> {
    l.classes.load(ITEMS)?;
    l.classes
        .reference_array()
        .context("option pane item array")
}

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if key != "createUI" {
        nonnull(0, l, &mut c);
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("option pane UI dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }}}
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    macro_rules! pane {
        () => {
            get!("optionPane", OWNER)
        };
    }
    macro_rules! input {
        () => {
            get!("inputComponent", COMP)
        };
    }
    macro_rules! read {
        ($k:expr,$d:expr) => {{
            pane!();
            c.push(call!(PANE, $k, $d));
        }};
    }
    macro_rules! ui {
        ($k:expr,$d:expr) => {
            c.extend([LocalGet(0), call!(BASIC, $k, $d)])
        };
    }
    macro_rules! value {
        ($i:expr,$name:expr,$d:expr) => {
            field(
                l.classes.load(BASIC)?,
                read_slot(l, class, m, BASIC, $name, $d)?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! instance {
        ($t:expr) => {
            RefTestNonNull(HeapType::Concrete(l.classes.load($t)?))
        };
    }
    macro_rules! add {
        ($i:expr,$j:expr) => {
            c.extend([LocalGet($i), LocalGet($j), call!(CONT, "add", ADD), Drop])
        };
    }
    macro_rules! name {
        ($i:expr,$s:expr) => {
            c.extend([LocalGet($i), lit!($s), call!(AWT, "setName", SET_NAME)])
        };
    }
    macro_rules! resource {
        ($kind:expr,$key:expr,$d:expr) => {
            c.extend([lit!($key), stat!(laf::MANAGER, $kind, $d)])
        };
    }
    macro_rules! iter {
        ($i:expr,$array:expr,$ty:expr) => {
            c.extend([
                Block(E),
                Loop(E),
                LocalGet($i),
                LocalGet($array),
                cast($ty),
                ArrayLen,
                I32GeU,
                BrIf(1),
            ])
        };
    }
    macro_rules! next {
        ($i:expr) => {
            c.extend([
                LocalGet($i),
                I32Const(1),
                I32Add,
                LocalSet($i),
                Br(0),
                End,
                End,
            ])
        };
    }
    match key {
        "<init>" if owner == spec::CLOSE_ACTION => {
            let id = l.classes.load(ACTION)?;
            let ctor = l
                .construct(class, &method(ACTION, "<init>", SET_NAME), id, class)?
                .context("close action")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
        }
        "actionPerformed" if owner == spec::CLOSE_ACTION => {
            c.extend([
                LocalGet(1),
                call!("java/util/EventObject", "getSource", READ),
                I32Const(-1),
                stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                call!(PANE, "setValue", "(Ljava/lang/Object;)V"),
            ]);
        }
        "<init>" if matches!(owner, BASIC | SYNTH) => {}
        "<init>" => {
            put!("this$0", DELEGATE, LocalGet(1));
            if owner == BUTTON {
                put!("buttonIndex", "I", LocalGet(2));
            }
        }
        "createUI" => {
            locals.push(PAYLOAD);
            init!(owner, "()V", 1);
            c.push(LocalGet(1));
        }
        "installUI" => {
            put!("optionPane", OWNER, LocalGet(1));
            ui!("installDefaults", "()V");
            c.push(LocalGet(1));
            ui!("createLayoutManager", "()Ljava/awt/LayoutManager;");
            c.push(call!(CONT, "setLayout", LAYOUT));
            for k in [
                "installComponents",
                "installListeners",
                "installKeyboardActions",
            ] {
                ui!(k, "()V");
            }
        }
        "uninstallUI" => {
            ui!("uninstallComponents", "()V");
            c.extend([
                LocalGet(1),
                RefNull(NULL_REF),
                call!(CONT, "setLayout", LAYOUT),
            ]);
            for k in [
                "uninstallKeyboardActions",
                "uninstallListeners",
                "uninstallDefaults",
            ] {
                ui!(k, "()V");
            }
            put!("optionPane", OWNER, RefNull(NULL_REF));
        }
        "installDefaults" => {
            pane!();
            c.extend([lit!("OptionPane.background"),lit!("OptionPane.foreground"),lit!("OptionPane.font"),stat!(laf::LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")]);
            pane!();
            c.extend([
                lit!("OptionPane.border"),
                stat!(
                    laf::LAF,
                    "installBorder",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                ),
            ]);
            pane!();
            c.extend([
                lit!("opaque"),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                stat!(
                    laf::LAF,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);
            c.extend([LocalGet(0), cast(class)]);
            resource!(
                "getDimension",
                "OptionPane.minimumSize",
                "(Ljava/lang/Object;)Ljava/awt/Dimension;"
            );
            c.push(store(
                class,
                slot(l, class, m, BASIC, "minimumSize", spec::DIM)?,
            ));
        }
        "uninstallDefaults" => {
            pane!();
            c.push(stat!(
                laf::LAF,
                "uninstallBorder",
                "(Ljavax/swing/JComponent;)V"
            ));
        }
        "createLayoutManager" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            pane!();
            c.push(LocalSet(1));
            init!(
                "javax/swing/BoxLayout",
                "(Ljava/awt/Container;I)V",
                2,
                LocalGet(1),
                I32Const(1)
            );
            c.push(LocalGet(2));
        }
        "getMinimumOptionPaneSize" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("minimumSize", spec::DIM);
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            init!(DIMENSION, "(II)V", 2, I32Const(262), I32Const(90));
            c.push(Else);
            init!(DIMENSION, "(Ljava/awt/Dimension;)V", 2, LocalGet(1));
            c.extend([End, LocalGet(2)]);
        }
        "getPreferredSize" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            pane!();
            c.extend([
                LocalGet(1),
                RefEq,
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            ui!("getMinimumOptionPaneSize", SIZE);
            c.extend([
                LocalSet(2),
                LocalGet(1),
                call!(CONT, "getLayout", "()Ljava/awt/LayoutManager;"),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                LocalGet(1),
                Call(
                    l.virtual_call(
                        class,
                        &method(
                            "java/awt/LayoutManager",
                            "preferredLayoutSize",
                            "(Ljava/awt/Container;)Ljava/awt/Dimension;",
                        ),
                        true,
                    )?
                    .0,
                ),
                LocalSet(3),
            ]);
            let dim = l.classes.load(DIMENSION)?;
            for k in ["width", "height"] {
                let i = slot(l, class, m, DIMENSION, k, "I")?;
                field(dim, i, 2, &mut c);
                field(dim, i, 3, &mut c);
                c.extend([I32LtS, If(E), LocalGet(2), cast(dim)]);
                field(dim, i, 3, &mut c);
                c.extend([store(dim, i), End]);
            }
            c.extend([End, LocalGet(2)]);
        }
        "createPropertyChangeListener" => {
            locals.push(PAYLOAD);
            init!(OBSERVER, spec::OBSERVE, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "installListeners" | "uninstallListeners" => {
            let install = key == "installListeners";
            locals.push(PAYLOAD);
            if install {
                ui!(
                    "createPropertyChangeListener",
                    "()Ljava/beans/PropertyChangeListener;"
                );
                c.push(LocalSet(1));
                put!("propertyChangeListener", spec::LISTENER, LocalGet(1));
            }
            get!("propertyChangeListener", spec::LISTENER);
            c.extend([LocalTee(1), RefIsNull, I32Eqz, If(E)]);
            pane!();
            c.extend([
                LocalGet(1),
                call!(
                    AWT,
                    if install {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    LISTEN
                ),
                End,
            ]);
            if !install {
                put!("propertyChangeListener", spec::LISTENER, RefNull(NULL_REF));
            }
        }
        "propertyChange" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("this$0", DELEGATE);
            c.push(LocalSet(2));
            value!(2, "optionPane", OWNER);
            c.extend([
                LocalTee(3),
                LocalGet(1),
                call!("java/util/EventObject", "getSource", READ),
                RefEq,
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!("java/beans/PropertyChangeEvent", "getPropertyName", TEXT),
                LocalSet(4),
                I32Const(0),
            ]);
            for (_, k, _) in PROPERTIES {
                if !matches!(k, "value" | "inputValue") {
                    c.extend([LocalGet(4), lit!(k), RefEq, I32Or]);
                }
            }
            c.extend([
                If(E),
                LocalGet(2),
                call!(BASIC, "uninstallComponents", "()V"),
                LocalGet(2),
                call!(BASIC, "installComponents", "()V"),
                LocalGet(3),
                call!(AWT, "validate", "()V"),
                End,
            ]);
        }
        "installKeyboardActions" | "uninstallKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            pane!();
            c.push(LocalSet(1));
            if key == "installKeyboardActions" {
                resource!(
                    "get",
                    "OptionPane.windowBindings",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                );
                c.extend([LocalTee(2),RefIsNull,If(E),lit!("ESCAPE"),lit!("close"),ArrayNewFixed {array_type_index:l.classes.load(ITEMS)?,array_size:2},LocalSet(2),End,
                    LocalGet(1),LocalGet(2),stat!(laf::LAF,"makeComponentInputMap","(Ljavax/swing/JComponent;[Ljava/lang/Object;)Ljavax/swing/ComponentInputMap;"),LocalSet(2)]);
                init!("javax/swing/plaf/ActionMapUIResource", "()V", 3);
                locals.push(PAYLOAD);
                init!(spec::CLOSE_ACTION, SET_NAME, 4, lit!("close"));
                c.extend([
                    LocalGet(3),
                    lit!("close"),
                    LocalGet(4),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            c.extend([
                LocalGet(1),
                I32Const(2),
                LocalGet(2),
                stat!(UTILITIES, UI_METHODS[2].0, UI_METHODS[2].1),
                LocalGet(1),
                LocalGet(3),
                stat!(UTILITIES, UI_METHODS[3].0, UI_METHODS[3].1),
            ]);
        }
        "installComponents" => {
            locals.push(PAYLOAD);
            for k in ["createMessageArea", "createSeparator", "createButtonArea"] {
                ui!(k, spec::CONTAINER);
                c.extend([LocalTee(1), RefIsNull, I32Eqz, If(E)]);
                pane!();
                c.extend([LocalGet(1), call!(CONT, "add", ADD), Drop, End]);
            }
        }
        "uninstallComponents" => {
            put!("hasCustomComponents", "Z", I32Const(0));
            put!("initialFocusComponent", AWT_COMP, RefNull(NULL_REF));
            put!("inputComponent", COMP, RefNull(NULL_REF));
            pane!();
            c.push(call!(CONT, "removeAll", "()V"));
        }
        "containsCustomComponents" => get!("hasCustomComponents", "Z"),
        "createSeparator" => c.push(RefNull(NULL_REF)),
        "getMaxCharactersPerLineCount" => read!("getMaxCharactersPerLineCount", "()I"),
        "getSizeButtonsToSameWidth" => c.push(I32Const(1)),
        "getIcon" => {
            locals.push(PAYLOAD);
            read!("getIcon", GET_ICON);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
            ]);
            read!("getMessageType", "()I");
            c.extend([
                call!(BASIC, "getIconForType", "(I)Ljavax/swing/Icon;"),
                Else,
                LocalGet(1),
                End,
            ]);
        }
        "getIconForType" => {
            for (n, k) in ["error", "information", "warning", "question"]
                .iter()
                .enumerate()
            {
                c.extend([LocalGet(1), I32Const(n as i32), I32Eq, If(E)]);
                resource!(
                    "getIcon",
                    &format!("OptionPane.{k}Icon"),
                    "(Ljava/lang/Object;)Ljavax/swing/Icon;"
                );
                c.extend([Return, End]);
            }
            c.push(RefNull(NULL_REF));
        }
        "addIcon" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            ui!("getIcon", GET_ICON);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(E)]);
            init!(LABEL, "(Ljavax/swing/Icon;I)V", 3, LocalGet(2), I32Const(0));
            name!(3, "OptionPane.iconLabel");
            add!(1, 3);
            c.push(End);
        }
        "createMessageArea" => {
            locals.push(PAYLOAD);
            init!(PANEL, "()V", 1);
            name!(1, "OptionPane.messageArea");
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BASIC, "addIcon", "(Ljava/awt/Container;)V"),
                LocalGet(0),
                LocalGet(1),
            ]);
            ui!("getMessage", READ);
            c.extend([call!(BASIC, "appendMessage", BUILDER), LocalGet(1)]);
        }
        "appendMessage" => {
            locals.extend([PAYLOAD, INT]);
            let arr = item_array(l)?;
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                instance!(AWT),
                If(E),
            ]);
            put!("hasCustomComponents", "Z", I32Const(1));
            add!(1, 2);
            c.extend([Return, End, LocalGet(2)]);
            let objects = l.classes.load(ITEMS)?;
            l.type_test(objects, &mut c);
            c.push(If(E));
            iter!(4, 2, arr);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                cast(arr),
                LocalGet(4),
                ArrayGet(arr),
                call!(BASIC, "appendMessage", BUILDER),
            ]);
            next!(4);
            c.extend([Return, End, LocalGet(2)]);
            let icon = l.classes.load(ICON)?;
            l.type_test(icon, &mut c);
            c.push(If(E));
            init!(LABEL, "(Ljavax/swing/Icon;I)V", 3, LocalGet(2), I32Const(0));
            c.push(Else);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(OBJECT, "toString", TEXT),
            ]);
            ui!("getMaxCharactersPerLineCount", "()I");
            c.extend([call!(BASIC, "appendText", spec::BURST), Return]);
            c.push(End);
            name!(3, "OptionPane.label");
            add!(1, 3);
        }
        "getMessage" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            let arr = item_array(l)?;
            put!("inputComponent", COMP, RefNull(NULL_REF));
            read!("getMessage", READ);
            c.push(LocalSet(1));
            read!("getWantsInput", "()Z");
            c.extend([I32Eqz, If(E), LocalGet(1), Return, End]);
            read!("getSelectionValues", VALUES);
            c.push(LocalSet(2));
            read!("getInitialSelectionValue", READ);
            c.push(LocalSet(3));
            c.extend([LocalGet(2), RefIsNull, If(E)]);
            init!(INPUT, "(I)V", 4, I32Const(20));
            name!(4, "OptionPane.textField");
            init!(spec::events::INPUT_HANDLER, spec::OBSERVE, 5, LocalGet(0));
            c.extend([
                LocalGet(4),
                LocalGet(5),
                call!(
                    INPUT,
                    "addActionListener",
                    "(Ljava/awt/event/ActionListener;)V"
                ),
            ]);
            c.extend([
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(3),
                call!(OBJECT, "toString", TEXT),
                call!(INPUT, "setText", SET_NAME),
                LocalGet(4),
                call!(INPUT, "selectAll", "()V"),
                End,
                LocalGet(4),
                LocalSet(5),
                Else,
                LocalGet(2),
                cast(arr),
                ArrayLen,
                I32Const(20),
                I32LtU,
                If(E),
            ]);
            init!(BOX, "([Ljava/lang/Object;)V", 4, LocalGet(2));
            name!(4, "OptionPane.comboBox");
            c.extend([
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(3),
                call!(BOX, "setSelectedItem", "(Ljava/lang/Object;)V"),
                End,
                LocalGet(4),
                LocalSet(5),
                Else,
            ]);
            init!(WIDGET, "([Ljava/lang/Object;)V", 4, LocalGet(2));
            name!(4, "OptionPane.list");
            init!(spec::events::INPUT_HANDLER, spec::OBSERVE, 5, LocalGet(0));
            c.extend([
                LocalGet(4),
                LocalGet(5),
                call!(AWT, "addMouseListener", "(Ljava/awt/event/MouseListener;)V"),
            ]);
            c.extend([
                LocalGet(4),
                I32Const(10),
                call!(WIDGET, "setVisibleRowCount", "(I)V"),
                LocalGet(4),
                I32Const(0),
                call!(WIDGET, "setSelectionMode", "(I)V"),
                LocalGet(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(3),
                I32Const(1),
                call!(WIDGET, "setSelectedValue", "(Ljava/lang/Object;Z)V"),
                End,
            ]);
            init!(
                "javax/swing/JScrollPane",
                "(Ljava/awt/Component;)V",
                5,
                LocalGet(4)
            );
            name!(5, "OptionPane.scrollPane");
            c.extend([End, End]);
            put!("inputComponent", COMP, LocalGet(4));
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(5),
                ArrayNewFixed {
                    array_type_index: l.classes.load(ITEMS)?,
                    array_size: 1,
                },
                Else,
                LocalGet(1),
                LocalGet(5),
                ArrayNewFixed {
                    array_type_index: l.classes.load(ITEMS)?,
                    array_size: 2,
                },
                End,
            ]);
        }
        "resetInputValue" => {
            locals.push(PAYLOAD);
            input!();
            c.extend([LocalTee(1), RefIsNull, If(E), Return, End]);
            pane!();
            c.extend([
                LocalGet(1),
                instance!(INPUT),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                call!(INPUT, "getText", TEXT),
                Else,
                LocalGet(1),
                instance!(BOX),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                call!(BOX, "getSelectedItem", READ),
                Else,
                LocalGet(1),
                call!(WIDGET, "getSelectedValue", READ),
                End,
                End,
                call!(PANE, "setInputValue", "(Ljava/lang/Object;)V"),
            ]);
        }
        "selectInitialValue" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            input!();
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                call!(COMPONENT, "requestFocus", "()V"),
                Return,
                End,
            ]);
            get!("initialFocusComponent", AWT_COMP);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(AWT, "requestFocus", "()V"),
                LocalGet(2),
                instance!(PUSH),
                If(E),
                LocalGet(2),
                stat!(UTILITIES, "getRootPane", root::FIND_ROOT),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                LocalGet(2),
                call!(root::ROOT, "setDefaultButton", "(Ljavax/swing/JButton;)V"),
                End,
                End,
            ]);
        }
        "getInitialValueIndex" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            let arr = item_array(l)?;
            pane!();
            c.extend([RefIsNull, If(E), I32Const(-1), Return, End]);
            read!("getInitialValue", READ);
            c.push(LocalSet(1));
            read!("getOptions", VALUES);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                cast(arr),
                ArrayLen,
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                cast(arr),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalTee(3),
                ArrayGet(arr),
                LocalGet(1),
                call!(OBJECT, "equals", "(Ljava/lang/Object;)Z"),
                If(E),
                LocalGet(3),
                Return,
                End,
                Br(0),
                End,
                End,
                End,
                I32Const(-1),
            ]);
        }
        "getButtons" => {
            locals.extend([PAYLOAD, INT]);
            let arr = l.classes.load(ITEMS)?;
            pane!();
            c.extend([RefIsNull, If(E), RefNull(NULL_REF), Return, End]);
            read!("getOptions", VALUES);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                Return,
                End,
            ]);
            read!("getOptionType", "()I");
            c.push(LocalSet(2));
            for &(n, buttons) in spec::CHOICES {
                c.extend([LocalGet(2), I32Const(n), I32Eq, If(E)]);
                for &(name, default) in buttons {
                    resource!(
                        "getString",
                        &format!("OptionPane.{name}ButtonText"),
                        "(Ljava/lang/Object;)Ljava/lang/String;"
                    );
                    c.extend([
                        LocalTee(1),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        lit!(default),
                        Else,
                        LocalGet(1),
                        End,
                    ]);
                }
                c.extend([
                    ArrayNewFixed {
                        array_type_index: arr,
                        array_size: buttons.len() as u32,
                    },
                    Return,
                    End,
                ]);
            }
            c.push(RefNull(NULL_REF));
        }
        "createButtonArea" => {
            locals.push(PAYLOAD);
            init!(PANEL, "()V", 1);
            name!(1, "OptionPane.buttonArea");
            locals.push(PAYLOAD);
            init!(spec::layout::TYPE, "(ZI)V", 2, I32Const(1), I32Const(6));
            c.extend([LocalGet(1), LocalGet(2), call!(CONT, "setLayout", LAYOUT)]);
            c.extend([LocalGet(0), LocalGet(1)]);
            ui!("getButtons", VALUES);
            ui!("getInitialValueIndex", "()I");
            c.extend([
                call!(
                    BASIC,
                    "addButtonComponents",
                    "(Ljava/awt/Container;[Ljava/lang/Object;I)V"
                ),
                LocalGet(1),
            ]);
        }
        "addButtonComponents" => {
            locals.extend([INT, PAYLOAD, PAYLOAD, PAYLOAD, INT]);
            ui!("getSizeButtonsToSameWidth", "()Z");
            c.push(LocalSet(8));
            let arr = item_array(l)?;
            c.extend([LocalGet(2), RefIsNull, If(E), Return, End]);
            iter!(4, 2, arr);
            c.extend([
                LocalGet(2),
                cast(arr),
                LocalGet(4),
                ArrayGet(arr),
                LocalTee(5),
                instance!(AWT),
                If(E),
                LocalGet(5),
                LocalSet(6),
            ]);
            put!("hasCustomComponents", "Z", I32Const(1));
            c.extend([I32Const(0), LocalSet(8), Else, LocalGet(5)]);
            let icon = l.classes.load(ICON)?;
            l.type_test(icon, &mut c);
            c.push(If(E));
            init!(PUSH, "(Ljavax/swing/Icon;)V", 6, LocalGet(5));
            c.push(Else);
            init!(
                PUSH,
                SET_NAME,
                6,
                LocalGet(5),
                call!(OBJECT, "toString", TEXT)
            );
            c.push(End);
            name!(6, "OptionPane.button");
            c.extend([
                LocalGet(0),
                LocalGet(4),
                call!(BASIC, "createButtonActionListener", spec::ACTION),
                LocalTee(7),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(6),
                LocalGet(7),
                call!(
                    PUSH,
                    "addActionListener",
                    "(Ljava/awt/event/ActionListener;)V"
                ),
                End,
                End,
            ]);
            add!(1, 6);
            c.extend([LocalGet(4), LocalGet(3), I32Eq, If(E)]);
            put!("initialFocusComponent", AWT_COMP, LocalGet(6));
            c.push(End);
            next!(4);
            c.extend([
                LocalGet(1),
                call!(CONT, "getLayout", "()Ljava/awt/LayoutManager;"),
                LocalGet(8),
                call!(spec::layout::TYPE, "setSyncAllWidths", "(Z)V"),
            ]);
        }
        "createButtonActionListener" => {
            locals.push(PAYLOAD);
            init!(BUTTON, spec::CLICK, 2, LocalGet(0), LocalGet(1));
            c.push(LocalGet(2));
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT]);
            let arr = item_array(l)?;
            get!("this$0", DELEGATE);
            c.push(LocalSet(2));
            value!(2, "optionPane", OWNER);
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(3),
                call!(PANE, "getOptionType", "()I"),
                LocalGet(3),
                call!(PANE, "getOptions", VALUES),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
            ]);
            get!("buttonIndex", "I");
            c.extend([
                Call(l.import(Import::SwingOptionPaneButton)),
                LocalSet(5),
                If(E),
            ]);
            value!(2, "inputComponent", COMP);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                call!(BASIC, "resetInputValue", "()V"),
                End,
                End,
                LocalGet(3),
                LocalGet(4),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(5),
                stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                Else,
                LocalGet(4),
                cast(arr),
                LocalGet(5),
                ArrayGet(arr),
                End,
                call!(PANE, "setValue", "(Ljava/lang/Object;)V"),
            ]);
        }
        _ => bail!("unexpected option pane UI method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
