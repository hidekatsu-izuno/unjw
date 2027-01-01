//! Keyboard bindings for default buttons and component popups.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION, STROKE},
    component::{ABSTRACT_BUTTON, POPUP_MENU},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
    root::FIND_ROOT,
};
const EVENT: &str = "java/beans/PropertyChangeEvent";
const DEFAULT: &str = "()Ljavax/swing/JButton;";
const MAP: &str = "javax/swing/plaf/ComponentInputMapUIResource";
const PUT: &str = "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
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
    macro_rules! utility {
        ($i:expr) => {
            stat!(UTILITIES, UI_METHODS[$i].0, UI_METHODS[$i].1)
        };
    }
    macro_rules! parent {
        () => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(BASIC, k, d), false)?.0),
            ])
        };
    }
    macro_rules! init{($o:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
let id=l.allocate(class,$o)?;let ctor=l.construct(class,&method($o,"<init>",$d),id,id)?.context("root pane dependency")?;
c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    macro_rules! stroke {
        ($key:expr,$mod:expr,$up:expr,$name:expr) => {
            c.extend([
                LocalGet(2),
                I32Const($key),
                I32Const($mod),
                I32Const($up),
                stat!(STROKE, "getKeyStroke", "(IIZ)Ljavax/swing/KeyStroke;"),
                lit(l, $name),
                call!(INPUT, "put", PUT),
            ])
        };
    }
    macro_rules! read {
        ($o:expr,$i:expr,$name:expr) => {
            field(
                l.classes.load($o)?,
                read_slot(l, class, m, $o, $name, "I")?,
                $i,
                &mut c,
            )
        };
    }
    match k {
        "createUI" if n == BASIC => {
            locals.push(PAYLOAD);
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: n.into(),
                        name: "rootPaneUI".into(),
                        descriptor: "Ljavax/swing/plaf/RootPaneUI;".into(),
                    },
                    true,
                    true,
                )?
                .index;
            c.extend([GlobalGet(idx), RefIsNull, If(E)]);
            init!(BASIC, 1, "()V");
            c.extend([LocalGet(1), GlobalSet(idx), End, GlobalGet(idx)]);
        }
        "createUI" => return super::super::panel_ui::bind(l, class, m),
        "installUI" | "uninstallUI" if n == sc::METAL => {
            parent!();
            if k == "installUI" {
                c.extend([
                    LocalGet(1),
                    call!(ROOT, "getWindowDecorationStyle", "()I"),
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call!(n, "refreshDecorations", sc::ROOT_ARG),
                    End,
                ]);
            } else {
                c.extend([LocalGet(1), stat!(LAF, "uninstallBorder", b::UI_ARG)]);
            }
        }
        "propertyChange" if n == sc::METAL => {
            parent!();
            c.extend([
                lit(l, "windowDecorationStyle"),
                LocalGet(1),
                call!(EVENT, "getPropertyName", b::PREFIX),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(EVENT, "getSource", "()Ljava/lang/Object;"),
                call!(n, "refreshDecorations", sc::ROOT_ARG),
                End,
            ]);
        }
        "refreshDecorations" => {
            locals.push(I);
            c.extend([
                LocalGet(1),
                stat!(LAF, "uninstallBorder", b::UI_ARG),
                LocalGet(1),
                call!(ROOT, "getWindowDecorationStyle", "()I"),
                LocalSet(2),
            ]);
            for (i, name) in [
                "frame",
                "plainDialog",
                "informationDialog",
                "errorDialog",
                "colorChooserDialog",
                "fileChooserDialog",
                "questionDialog",
                "warningDialog",
            ]
            .into_iter()
            .enumerate()
            {
                c.extend([
                    LocalGet(2),
                    I32Const(i as i32 + 1),
                    I32Eq,
                    If(E),
                    LocalGet(1),
                    lit(l, &format!("RootPane.{name}Border")),
                    stat!(
                        LAF,
                        "installBorder",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                    ),
                    End,
                ]);
            }
        }
        "installUI" | "uninstallUI" => {
            let prefix = if k == "installUI" {
                "install"
            } else {
                "uninstall"
            };
            for suffix in ["Defaults", "Components", "Listeners", "KeyboardActions"] {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, &format!("{prefix}{suffix}"), sc::ROOT_ARG),
                ]);
            }
        }
        "installDefaults" => c.extend([
            LocalGet(1),
            lit(l, "opaque"),
            I32Const(0),
            stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
            stat!(
                LAF,
                "installProperty",
                "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
            ),
        ]),
        "uninstallDefaults" | "installComponents" | "uninstallComponents" => {}
        "installListeners" | "uninstallListeners" => c.extend([
            LocalGet(1),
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
        ]),
        "installKeyboardActions" => {
            locals.extend([PAYLOAD; 2]);
            init!(MAP, 2, b::UI_ARG, LocalGet(1));
            c.extend([LocalGet(1), I32Const(2), LocalGet(2), utility!(2)]);
            c.extend([
                lit(l, "RootPane.ancestorInputMap"),
                stat!(MANAGER, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(2),
                RefIsNull,
                If(E),
            ]);
            init!("javax/swing/plaf/InputMapUIResource", 2, "()V");
            stroke!(121, 1, 0, "postPopup");
            stroke!(525, 0, 0, "postPopup");
            c.extend([End, LocalGet(1), I32Const(1), LocalGet(2), utility!(2)]);
            init!("javax/swing/plaf/ActionMapUIResource", 2, "()V");
            for (op, key) in ["press", "release", "postPopup"].into_iter().enumerate() {
                init!(
                    sc::ACTION,
                    3,
                    sc::ACTION_INIT,
                    lit(l, key),
                    I32Const(op as i32)
                );
                c.extend([
                    LocalGet(2),
                    lit(l, key),
                    LocalGet(3),
                    call!(
                        ACTION_MAP,
                        "put",
                        "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                    ),
                ]);
            }
            c.extend([
                LocalGet(1),
                LocalGet(2),
                utility!(3),
                LocalGet(0),
                LocalGet(1),
                call!(BASIC, "updateDefaultButtonBindings", sc::ROOT_ARG),
            ]);
        }
        "uninstallKeyboardActions" => c.extend([
            LocalGet(1),
            I32Const(2),
            RefNull(NULL_REF),
            utility!(2),
            LocalGet(1),
            RefNull(NULL_REF),
            utility!(3),
        ]),
        "updateDefaultButtonBindings" => {
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(1),
                I32Const(2),
                utility!(0),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(INPUT, "clear", "()V"),
                LocalGet(1),
                call!(ROOT, "getDefaultButton", DEFAULT),
                RefIsNull,
                If(E),
                Return,
                End,
                lit(l, "RootPane.defaultButtonWindowKeyBindings"),
                stat!(MANAGER, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(3),
                RefIsNull,
                If(E),
            ]);
            for md in [0, 2] {
                stroke!(10, md, 0, "press");
                stroke!(10, md, 1, "release");
            }
            c.extend([
                Else,
                LocalGet(2),
                LocalGet(3),
                stat!(
                    LAF,
                    "loadKeyBindings",
                    "(Ljavax/swing/InputMap;[Ljava/lang/Object;)V"
                ),
                End,
            ]);
        }
        "propertyChange" => {
            locals.push(PAYLOAD);
            c.extend([
                lit(l, "defaultButton"),
                LocalGet(1),
                call!(EVENT, "getPropertyName", b::PREFIX),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(EVENT, "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
                call!(BASIC, "updateDefaultButtonBindings", sc::ROOT_ARG),
                LocalGet(2),
                lit(l, "temporaryDefaultButton"),
                call!(
                    JC,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                RefIsNull,
                If(E),
                LocalGet(2),
                lit(l, "initialDefaultButton"),
                LocalGet(1),
                call!(EVENT, "getNewValue", "()Ljava/lang/Object;"),
                call!(
                    JC,
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                End,
                End,
            ]);
        }
        "<init>" => {
            let id = l.classes.load(ACTION)?;
            let ctor = l
                .construct(
                    class,
                    &method(ACTION, k, "(Ljava/lang/String;)V"),
                    id,
                    class,
                )?
                .context("root pane action")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(ctor),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, n, "op", "I")?),
            ]);
        }
        "actionPerformed" => {
            let keyboard = "java/awt/KeyboardFocusManager";
            let point = "java/awt/Point";
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I]);
            field(class, read_slot(l, class, m, n, "op", "I")?, 0, &mut c);
            c.extend([
                LocalTee(5),
                I32Eqz,
                If(E),
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
                call!(ROOT, "getDefaultButton", DEFAULT),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                stat!(UTILITIES, "getRootPane", FIND_ROOT),
                LocalGet(2),
                RefEq,
                If(E),
                LocalGet(3),
                I32Const(20),
                call!(ABSTRACT_BUTTON, "doClick", "(I)V"),
                End,
                End,
                Return,
                End,
            ]);
            c.extend([
                LocalGet(5),
                I32Const(2),
                I32Eq,
                If(E),
                stat!(
                    keyboard,
                    "getCurrentKeyboardFocusManager",
                    "()Ljava/awt/KeyboardFocusManager;"
                ),
                call!(keyboard, "getFocusOwner", "()Ljava/awt/Component;"),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(JC)?)),
                If(E),
                LocalGet(2),
                call!(JC, "getComponentPopupMenu", "()Ljavax/swing/JPopupMenu;"),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                RefNull(NULL_REF),
                call!(
                    JC,
                    "getPopupLocation",
                    "(Ljava/awt/event/MouseEvent;)Ljava/awt/Point;"
                ),
                LocalTee(4),
                RefIsNull,
                If(E),
                LocalGet(2),
                call!(JC, "getVisibleRect", "()Ljava/awt/Rectangle;"),
                LocalSet(4),
            ]);
            for (i, a, b) in [(6, "x", "width"), (7, "y", "height")] {
                read!(RECT, 4, a);
                read!(RECT, 4, b);
                c.extend([I32Const(2), I32DivS, I32Add, LocalSet(i)]);
            }
            c.push(Else);
            read!(point, 4, "x");
            c.push(LocalSet(6));
            read!(point, 4, "y");
            c.extend([
                LocalSet(7),
                End,
                LocalGet(3),
                LocalGet(2),
                LocalGet(6),
                LocalGet(7),
                call!(POPUP_MENU, "show", "(Ljava/awt/Component;II)V"),
                End,
                End,
                End,
            ]);
        }
        _ => bail!("Unexpected root pane method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
