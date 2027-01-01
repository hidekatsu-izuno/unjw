//! Synth dialogs share the option model and use a GridBagLayout for messages.
use super::*;
use spec::{BASIC, OWNER, SYNTH, synth::APPEND};
use unjw_swing::api::{
    button_ui as b,
    component::{LABEL, PANEL, SEPARATOR},
    panel_ui as p, synth as sy,
};
const BAG: &str = "java/awt/GridBagConstraints";
const DIM: &str = "java/awt/Dimension";
const BORDER: &str = "java/awt/BorderLayout";
const NAME: &str = "(Ljava/lang/String;)V";
const ADD: &str = "(Ljava/awt/Component;Ljava/lang/Object;)V";
const SIMPLE_ADD: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
const INTEGER: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I";
const PANEL_CTOR: &str = "(Ljava/awt/LayoutManager;)V";
const RTL: &str = "()Ljava/awt/ComponentOrientation;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! direct {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($v:expr) => {
            Call(l.string_literal(&$v.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! pane {
        () => {
            field(
                l.classes.load(BASIC)?,
                read_slot(l, class, m, BASIC, "optionPane", OWNER)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! style {
        () => {
            field(
                class,
                read_slot(l, class, m, SYNTH, "style", sy::STYLE_REF)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! context {
        () => {{
            c.push(LocalGet(0));
            pane!();
            c.extend([I32Const(1), direct!(SYNTH, "getContext", p::CONTEXT)]);
        }};
    }
    macro_rules! init{($o:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
let ty=l.allocate(class,$o)?;let ctor=l.construct(class,&method($o,"<init>",$d),ty,ty)?.context("option pane content")?;
c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    macro_rules! name {
        ($i:expr,$s:expr) => {
            c.extend([LocalGet($i), lit!($s), call!(AWT, "setName", NAME)])
        };
    }
    macro_rules! add {
        ($p:expr,$i:expr,$s:expr) => {
            c.extend([
                LocalGet($p),
                LocalGet($i),
                lit!($s),
                call!(CONT, "add", ADD),
            ])
        };
    }
    match k {
        "installDefaults" => {
            c.push(LocalGet(0));
            pane!();
            c.push(direct!(SYNTH, "refreshStyle", b::UI_ARG));
        }
        "installListeners" | "uninstallListeners" => {
            c.extend([LocalGet(0), direct!(BASIC, k, "()V")]);
            pane!();
            c.extend([
                LocalGet(0),
                call!(
                    AWT,
                    if k == "installListeners" {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    "(Ljava/beans/PropertyChangeListener;)V"
                ),
            ]);
        }
        "uninstallDefaults" => {
            style!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            style!();
            context!();
            c.extend([
                call!(
                    sy::STYLE,
                    "uninstallDefaults",
                    "(Ljavax/swing/plaf/synth/SynthContext;)V"
                ),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, slot(l, class, m, SYNTH, "style", sy::STYLE_REF)?),
                End,
            ]);
        }
        "refreshStyle" => {
            locals.extend([PAYLOAD; 2]);
            style!();
            c.extend([
                LocalSet(2),
                LocalGet(0),
                LocalGet(1),
                direct!(SYNTH, "updateStyle", b::UI_ARG),
            ]);
            style!();
            c.extend([LocalGet(2), RefEq, If(E), Return, End]);
            style!();
            context!();
            c.extend([
                lit!("OptionPane.minimumSize"),
                call!(
                    sy::STYLE,
                    "get",
                    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(3),
                RefIsNull,
                If(E),
            ]);
            init!(DIM, 3, "(II)V", I32Const(262), I32Const(90));
            let base = l.classes.load(BASIC)?;
            c.extend([
                End,
                LocalGet(0),
                cast(base),
                LocalGet(3),
                store(base, slot(l, class, m, BASIC, "minimumSize", spec::DIM)?),
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            for op in ["uninstallKeyboardActions", "installKeyboardActions"] {
                c.extend([LocalGet(0), call!(BASIC, op, "()V")]);
            }
            c.push(End);
        }
        "propertyChange" => {
            locals.push(PAYLOAD);
            c.extend([
                stat!(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(laf::SYNTH)?)),
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(
                    laf::SYNTH,
                    "shouldUpdateStyleOnEvent",
                    "(Ljava/beans/PropertyChangeEvent;)Z"
                ),
                If(E),
                LocalGet(0),
            ]);
            pane!();
            c.extend([direct!(SYNTH, "refreshStyle", b::UI_ARG), End, End]);
        }
        "getSizeButtonsToSameWidth" => {
            style!();
            context!();
            c.extend([
                lit!("OptionPane.sameSizeButtons"),
                I32Const(1),
                call!(
                    sy::STYLE,
                    "getBoolean",
                    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z"
                ),
            ]);
        }
        "createSeparator" => {
            locals.push(PAYLOAD);
            init!(SEPARATOR, 1, "(I)V", I32Const(0));
            name!(1, "OptionPane.separator");
            c.push(LocalGet(1));
        }
        "installComponents" => {
            locals.extend([PAYLOAD; 2]);
            pane!();
            c.extend([
                LocalTee(1),
                LocalGet(0),
                call!(BASIC, "createMessageArea", spec::CONTAINER),
                call!(CONT, "add", SIMPLE_ADD),
                Drop,
                LocalGet(0),
                call!(BASIC, "createSeparator", spec::CONTAINER),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(2),
                call!(CONT, "add", SIMPLE_ADD),
                Drop,
                LocalGet(1),
            ]);
            style!();
            context!();
            c.extend([
                lit!("OptionPane.separatorPadding"),
                I32Const(6),
                call!(sy::STYLE, "getInt", INTEGER),
                stat!(
                    "javax/swing/Box",
                    "createVerticalStrut",
                    "(I)Ljava/awt/Component;"
                ),
                call!(CONT, "add", SIMPLE_ADD),
                Drop,
                End,
                LocalGet(1),
                LocalGet(0),
                call!(BASIC, "createButtonArea", spec::CONTAINER),
                call!(CONT, "add", SIMPLE_ADD),
                Drop,
                LocalGet(1),
                LocalGet(1),
                call!(AWT, "getComponentOrientation", RTL),
                call!(
                    CONT,
                    "applyComponentOrientation",
                    "(Ljava/awt/ComponentOrientation;)V"
                ),
            ]);
        }
        "createMessageArea" => {
            locals.extend([PAYLOAD; 7]);
            for (layout, idx, key) in [
                (BORDER, 1, "OptionPane.messageArea"),
                ("java/awt/GridBagLayout", 2, "OptionPane.body"),
                (BORDER, 3, "OptionPane.realBody"),
            ] {
                init!(layout, 4, "()V");
                init!(PANEL, idx, PANEL_CTOR, LocalGet(4));
                name!(idx, key);
            }
            c.extend([
                LocalGet(0),
                call!(BASIC, "getIcon", "()Ljavax/swing/Icon;"),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            init!(PANEL, 4, "()V");
            name!(4, "OptionPane.separator");
            init!(DIM, 5, "(II)V", I32Const(15), I32Const(1));
            c.extend([
                LocalGet(4),
                LocalGet(5),
                call!(AWT, "setPreferredSize", "(Ljava/awt/Dimension;)V"),
            ]);
            add!(3, 4, "Before");
            c.push(End);
            add!(3, 2, "Center");
            init!(
                "java/awt/Insets",
                6,
                "(IIII)V",
                I32Const(0),
                I32Const(0),
                I32Const(3),
                I32Const(0)
            );
            style!();
            context!();
            c.extend([
                lit!("OptionPane.messageAnchor"),
                I32Const(10),
                call!(sy::STYLE, "getInt", INTEGER),
                LocalSet(8),
            ]);
            locals.push(INT);
            init!(
                BAG,
                7,
                "(IIIIDDIILjava/awt/Insets;II)V",
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(1),
                F64Const(0.0.into()),
                F64Const(0.0.into()),
                LocalGet(8),
                I32Const(0),
                LocalGet(6),
                I32Const(0),
                I32Const(0)
            );
            c.extend([
                LocalGet(0),
                LocalGet(2),
                LocalGet(7),
                LocalGet(0),
                call!(BASIC, "getMessage", "()Ljava/lang/Object;"),
                LocalGet(0),
                call!(BASIC, "getMaxCharactersPerLineCount", "()I"),
                I32Const(0),
                call!(BASIC, "addMessageComponents", APPEND),
            ]);
            add!(1, 3, "Center");
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BASIC, "addIcon", "(Ljava/awt/Container;)V"),
                LocalGet(1),
            ]);
        }
        "addMessageComponents" => {
            locals.extend([PAYLOAD, INT, PAYLOAD]);
            let bag = l.classes.load(BAG)?;
            macro_rules! put {
                ($k:expr,$d:expr,$v:expr) => {
                    c.extend([
                        LocalGet(2),
                        cast(bag),
                        $v,
                        store(bag, slot(l, class, m, BAG, $k, $d)?),
                    ])
                };
            }
            macro_rules! child {
                ($i:expr) => {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(2),
                        LocalGet($i),
                        LocalGet(4),
                        I32Const(1),
                        call!(BASIC, k, APPEND),
                    ])
                };
            }
            c.extend([
                LocalGet(3),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(AWT)?)),
                If(E),
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PANEL)?)),
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("javax/swing/JScrollPane")?,
                )),
                I32Or,
                If(E),
            ]);
            put!("fill", "I", I32Const(1));
            put!("weighty", "D", F64Const(1.0.into()));
            c.push(Else);
            put!("fill", "I", I32Const(2));
            c.push(End);
            put!("weightx", "D", F64Const(1.0.into()));
            c.extend([
                LocalGet(1),
                LocalGet(3),
                LocalGet(2),
                call!(CONT, "add", ADD),
            ]);
            put!("weightx", "D", F64Const(0.0.into()));
            put!("weighty", "D", F64Const(0.0.into()));
            put!("fill", "I", I32Const(0));
            field(bag, read_slot(l, class, m, BAG, "gridy", "I")?, 2, &mut c);
            c.extend([I32Const(1), I32Add, LocalSet(7)]);
            put!("gridy", "I", LocalGet(7));
            c.extend([
                LocalGet(5),
                I32Eqz,
                If(E),
                LocalGet(0),
                cast(class),
                I32Const(1),
                store(class, slot(l, class, m, BASIC, "hasCustomComponents", "Z")?),
                End,
                Return,
                End,
            ]);
            let objects = l.classes.load(ITEMS)?;
            let arr = l
                .classes
                .reference_array()
                .context("option message array")?;
            c.push(LocalGet(3));
            l.type_test(objects, &mut c);
            c.extend([
                If(E),
                Block(E),
                Loop(E),
                LocalGet(7),
                LocalGet(3),
                cast(arr),
                ArrayLen,
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                cast(arr),
                LocalGet(7),
                ArrayGet(arr),
                LocalGet(4),
                I32Const(0),
                call!(BASIC, k, APPEND),
                LocalGet(7),
                I32Const(1),
                I32Add,
                LocalSet(7),
                Br(0),
                End,
                End,
                Return,
                End,
                LocalGet(3),
            ]);
            let icon = l.classes.load("javax/swing/Icon")?;
            l.type_test(icon, &mut c);
            c.push(If(E));
            init!(LABEL, 6, "(Ljavax/swing/Icon;I)V", LocalGet(3), I32Const(0));
            name!(6, "OptionPane.label");
            child!(6);
            c.extend([Return, End]);
            init!(PANEL, 6, "()V");
            c.extend([
                LocalGet(0),
                LocalGet(6),
                LocalGet(3),
                call!("java/lang/Object", "toString", TEXT),
                LocalGet(4),
                call!(BASIC, "appendText", spec::BURST),
                Block(E),
                Loop(E),
                LocalGet(6),
                call!(CONT, "getComponentCount", "()I"),
                I32Eqz,
                BrIf(1),
                LocalGet(6),
                I32Const(0),
                call!(CONT, "getComponent", "(I)Ljava/awt/Component;"),
                LocalSet(8),
                LocalGet(6),
                I32Const(0),
                call!(CONT, "remove", "(I)V"),
            ]);
            child!(8);
            c.extend([Br(0), End, End]);
        }
        _ => return super::super::panel_ui::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
