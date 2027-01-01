//! Desktop hierarchy and UI bindings. The runtime walks live guest containers.
mod actions;
mod icon;
use super::*;
use unjw_swing::api::{frame::desktop::*, laf as look, layers::LAYERS};
const COMP: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const PARENT: &str = "()Ljava/awt/Container;";
const BOX: &str = "java/lang/Integer";
const RECT: &str = "Ljava/awt/Rectangle;";
const BOUNDS: &str = "()Ljava/awt/Rectangle;";
const SET_BOUNDS: &str = "(Ljavax/swing/JComponent;IIII)V";
const DESKTOP: &str = "Ljavax/swing/JDesktopPane;";
const CHECK: &str = "setComponentOrderCheckingEnabled";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if desk::icon::binding(n) {
        return icon::bind(l, class, m);
    }
    if desk::actions::binding(n)
        || n == BASIC
            && (desk::actions::HOOKS.contains(&k) || matches!(k, "paint" | "perform" | "transform"))
        || n == SYNTH && matches!(k, "installDesktopManager" | "uninstallDesktopManager")
    {
        return actions::bind(l, class, m);
    }
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if !matches!(k, "componentKind" | "createUI") {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), false)?.0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {
        ($ty:expr,$id:expr) => {{
            let ty = l.allocate(class, $ty)?;
            let ctor = l
                .construct(class, &method($ty, "<init>", "()V"), ty, ty)?
                .context("desktop constructor")?;
            c.extend([l.new_object(ty), LocalTee($id), Call(ctor)]);
        }};
    }
    macro_rules! test {
        ($t:expr) => {{
            let ty = l.classes.load($t)?;
            l.type_test(ty, &mut c);
        }};
    }
    macro_rules! query {
        ($op:expr,$arg:expr) => {{
            c.extend([
                LocalGet(0),
                if $op == 3 {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                I32Const($op),
                $arg,
            ]);
            let arr = l.classes.load(ARRAY)?;
            if $op == 3 {
                get!("framesCache", ARRAY);
                c.push(cast(arr));
            } else {
                c.extend([I32Const(0), l.new_array(arr)]);
            }
            c.extend([
                RefFunc(vf!(CONT, "getComponentCount", "()I")),
                RefFunc(vf!(CONT, "getComponent", "(I)Ljava/awt/Component;")),
                RefFunc(l.call(class, &method(PANE, "componentKind", KIND), false)?),
                RefFunc(vf!(ICON, "getInternalFrame", GET)),
                RefFunc(vf!(FRAME, "getLayer", "()I")),
                Call(l.import(Import::SwingDesktopFrames)),
            ]);
        }};
    }
    match (n, k) {
        (HANDLER, "<init>") => put!("this$0", UI_TYPE, LocalGet(1)),
        (HANDLER, "propertyChange") => {
            c.extend([
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    "()Ljava/lang/String;"
                ),
                lit!("desktopManager"),
                RefEq,
                If(EMPTY),
            ]);
            get!("this$0", UI_TYPE);
            c.extend([call!(BASIC, "installDesktopManager", "()V"), End]);
        }
        (MANAGER, "<init>") => {}
        (_, "<init>") => {
            let parent = match n {
                PANE => LAYERS,
                BASIC => UI,
                SYNTH => BASIC,
                DEFAULT => MANAGER,
                _ => COMPONENT,
            };
            let ty = l.classes.load(parent)?;
            if let Some(init) = l.construct(class, &method(parent, k, "()V"), ty, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
            if n == PANE {
                put!("componentOrderCheckingEnabled", "Z", I32Const(1));
                c.extend([
                    LocalGet(0),
                    I32Const(1),
                    call!(COMPONENT, "setOpaque", "(Z)V"),
                    LocalGet(0),
                    I32Const(1),
                    call!(CONT, "setFocusCycleRoot", "(Z)V"),
                    LocalGet(0),
                    call!(PANE, "updateUI", "()V"),
                ]);
            } else if n == ICON {
                c.extend([
                    LocalGet(0),
                    I32Const(0),
                    call!(ICON, "setVisible", "(Z)V"),
                    LocalGet(0),
                    LocalGet(1),
                    call!(ICON, "setInternalFrame", ARG),
                    LocalGet(0),
                    call!(ICON, "updateUI", "()V"),
                ]);
            }
        }
        (PANE, "getUIClassID") => c.push(lit!("DesktopPaneUI")),
        (PANE, "getUI") if d == GET_UI => field(
            class,
            read_slot(
                l,
                class,
                m,
                COMPONENT,
                "ui",
                "Ljavax/swing/plaf/ComponentUI;",
            )?,
            0,
            &mut c,
        ),
        (PANE, "getUI") => c.extend([LocalGet(0), call!(PANE, k, GET_UI)]),
        (PANE, "setUI") => c.extend([
            LocalGet(0),
            LocalGet(1),
            direct!(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
        ]),
        (PANE, "updateUI") => c.extend([
            LocalGet(0),
            LocalGet(0),
            stat!(look::MANAGER, "getUI", look::GET_UI),
            call!(PANE, "setUI", SET_UI),
        ]),
        (PANE, "getDragMode") => get!("dragMode", "I"),
        (PANE, "getDesktopManager") => get!("desktopManager", MANAGER_TYPE),
        (PANE, "setDragMode" | "setDesktopManager") => {
            let drag = k == "setDragMode";
            let (prop, t) = if drag {
                ("dragMode", "I")
            } else {
                ("desktopManager", MANAGER_TYPE)
            };
            locals.push(if drag { ValType::I32 } else { PAYLOAD });
            get!(prop, t);
            c.push(LocalSet(2));
            put!(prop, t, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!(prop),
                LocalGet(2),
                LocalGet(1),
                call!(
                    COMPONENT,
                    "firePropertyChange",
                    if drag {
                        "(Ljava/lang/String;II)V"
                    } else {
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    }
                ),
            ]);
        }
        (PANE, "getSelectedFrame") => get!("selectedFrame", TYPE),
        (PANE, "setSelectedFrame") => put!("selectedFrame", TYPE, LocalGet(1)),
        (PANE, "componentKind") => {
            for (ty, id) in [(FRAME, 1), (ICON, 2), (CONT, 3)] {
                c.push(LocalGet(0));
                test!(ty);
                c.extend([If(EMPTY), I32Const(id), Return, End]);
            }
            c.push(I32Const(0));
        }
        (PANE, "getAllFrames") => query!(0, I32Const(0)),
        (PANE, "getAllFramesInLayer") => query!(1, LocalGet(1)),
        (PANE, "getNextFrame") if d == NEXT => {
            locals.push(PAYLOAD);
            get!("framesCache", ARRAY);
            c.extend([RefIsNull, If(EMPTY)]);
            query!(2, I32Const(0));
            c.push(LocalSet(3));
            put!("framesCache", ARRAY, LocalGet(3));
            c.push(End);
            query!(3, LocalGet(2));
        }
        (PANE, "getNextFrame") => c.extend([
            LocalGet(0),
            LocalGet(1),
            I32Const(1),
            direct!(PANE, k, NEXT),
        ]),
        (PANE, "selectFrame") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(0),
                call!(PANE, "getSelectedFrame", GET),
                LocalTee(2),
                LocalGet(1),
                direct!(PANE, "getNextFrame", NEXT),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(0),
                I32Const(0),
                call!(PANE, CHECK, "(Z)V"),
                LocalGet(1),
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(2),
                call!(FRAME, "moveToBack", "()V"),
                End,
                LocalGet(3),
                I32Const(1),
                call!(FRAME, "setSelected", "(Z)V"),
                LocalGet(0),
                I32Const(1),
                call!(PANE, CHECK, "(Z)V"),
                LocalGet(3),
            ]);
        }
        (PANE, CHECK) => put!("componentOrderCheckingEnabled", "Z", LocalGet(1)),
        (PANE, "addImpl" | "removeAll" | "remove" | "setComponentZOrder") => {
            c.push(LocalGet(0));
            for i in 1..=l.signature(d)?.params.len() {
                c.push(LocalGet(i as u32));
            }
            let base = if k == "setComponentZOrder" || d == MOVE {
                CONT
            } else {
                LAYERS
            };
            c.push(direct!(base, k, d));
            get!("componentOrderCheckingEnabled", "Z");
            c.push(If(EMPTY));
            put!("framesCache", ARRAY, RefNull(NULL_REF));
            c.push(End);
        }
        (BASIC | SYNTH, "createUI") => {
            locals.push(PAYLOAD);
            new!(n, 1);
            c.push(LocalGet(1));
        }
        (BASIC, "installUI") => {
            put!("desktop", DESKTOP, LocalGet(1));
            for op in [
                "installDefaults",
                "installDesktopManager",
                "installListeners",
                "installKeyboardActions",
            ] {
                c.extend([LocalGet(0), call!(BASIC, op, "()V")]);
            }
        }
        (BASIC, "uninstallUI") => {
            for op in [
                "uninstallKeyboardActions",
                "uninstallListeners",
                "uninstallDesktopManager",
                "uninstallDefaults",
            ] {
                c.extend([LocalGet(0), call!(BASIC, op, "()V")]);
            }
            put!("desktop", DESKTOP, RefNull(NULL_REF));
        }
        (BASIC, "installDefaults") => {
            locals.push(PAYLOAD);
            get!("desktop", DESKTOP);
            c.extend([
                call!(COMP, "getBackground", "()Ljava/awt/Color;"),
                LocalTee(1),
                RefIsNull,
                LocalGet(1),
            ]);
            test!("javax/swing/plaf/UIResource");
            c.extend([I32Or, If(EMPTY)]);
            get!("desktop", DESKTOP);
            c.extend([
                lit!("Desktop.background"),
                stat!(
                    look::MANAGER,
                    "getColor",
                    "(Ljava/lang/Object;)Ljava/awt/Color;"
                ),
                call!(COMP, "setBackground", "(Ljava/awt/Color;)V"),
                End,
            ]);
        }
        (BASIC, "uninstallDefaults") => {}
        (BASIC, "createPropertyChangeListener") => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, HANDLER)?;
            let ctor = l
                .construct(class, &method(HANDLER, "<init>", UI_CTOR), ty, ty)?
                .context("desktop listener")?;
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                Call(ctor),
                LocalGet(1),
            ]);
        }
        (BASIC, "installListeners" | "uninstallListeners") => {
            let install = k == "installListeners";
            if install {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "createPropertyChangeListener", CREATE_PCL),
                    LocalSet(1),
                ]);
                put!("pcl", PCL, LocalGet(1));
            }
            get!("desktop", DESKTOP);
            get!("pcl", PCL);
            c.push(call!(
                COMP,
                if install {
                    "addPropertyChangeListener"
                } else {
                    "removePropertyChangeListener"
                },
                "(Ljava/beans/PropertyChangeListener;)V"
            ));
            if !install {
                put!("pcl", PCL, RefNull(NULL_REF));
            }
        }
        (BASIC, "getPreferredSize") => c.push(RefNull(NULL_REF)),
        (BASIC, "getMinimumSize" | "getMaximumSize") => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, "java/awt/Dimension")?;
            let ctor = l
                .construct(
                    class,
                    &method("java/awt/Dimension", "<init>", "(II)V"),
                    ty,
                    ty,
                )?
                .context("desktop size")?;
            let v = if k == "getMinimumSize" { 0 } else { i32::MAX };
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                I32Const(v),
                I32Const(v),
                Call(ctor),
                LocalGet(2),
            ]);
        }
        (BASIC, "installDesktopManager") => {
            locals.push(PAYLOAD);
            get!("desktop", DESKTOP);
            c.extend([
                call!(PANE, "getDesktopManager", GET_MANAGER),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
            ]);
            new!(DEFAULT, 1);
            get!("desktop", DESKTOP);
            c.extend([
                LocalGet(1),
                call!(PANE, "setDesktopManager", SET_MANAGER),
                End,
            ]);
            put!("desktopManager", MANAGER_TYPE, LocalGet(1));
        }
        (BASIC, "uninstallDesktopManager") => {
            get!("desktop", DESKTOP);
            c.push(call!(PANE, "getDesktopManager", GET_MANAGER));
            test!("javax/swing/plaf/UIResource");
            c.push(If(EMPTY));
            get!("desktop", DESKTOP);
            c.extend([
                RefNull(NULL_REF),
                call!(PANE, "setDesktopManager", SET_MANAGER),
                End,
            ]);
            put!("desktopManager", MANAGER_TYPE, RefNull(NULL_REF));
        }
        (ICON, "getInternalFrame") => get!("internalFrame", TYPE),
        (ICON, "setInternalFrame") => put!("internalFrame", TYPE, LocalGet(1)),
        (ICON, "getUIClassID") => c.push(lit!("DesktopIconUI")),
        (ICON, "getDesktopPane") => {
            get!("internalFrame", TYPE);
            c.extend([RefIsNull, If(EMPTY), RefNull(NULL_REF), Return, End]);
            get!("internalFrame", TYPE);
            c.push(call!(FRAME, k, GET_PANE));
        }
        (FRAME, "getDesktopIcon") => get!("desktopIcon", ICON_TYPE),
        (FRAME, "setDesktopIcon") => {
            nonnull(1, l, &mut c);
            put!("desktopIcon", ICON_TYPE, LocalGet(1));
        }
        (FRAME, "getNormalBounds") => {
            get!("normalBounds", RECT);
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(COMP, "getBounds", BOUNDS),
                Return,
                End,
            ]);
            get!("normalBounds", RECT);
        }
        (FRAME, "setNormalBounds") => put!("normalBounds", RECT, LocalGet(1)),
        (FRAME, "getDesktopPane") => {
            locals.push(PAYLOAD);
            for icon in [false, true] {
                c.push(LocalGet(0));
                if icon {
                    c.push(call!(FRAME, "getDesktopIcon", GET_ICON));
                }
                c.extend([
                    LocalSet(1),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(1),
                    call!(COMP, "getParent", PARENT),
                    LocalTee(1),
                    RefIsNull,
                    BrIf(1),
                    LocalGet(1),
                ]);
                test!(PANE);
                c.extend([If(EMPTY), LocalGet(1), Return, End, Br(0), End, End]);
            }
            c.push(RefNull(NULL_REF));
        }
        (FRAME, "getLayer") => {
            c.extend([LocalGet(0), stat!(LAYERS, k, "(Ljavax/swing/JComponent;)I")])
        }
        (FRAME, "setLayer") if d == "(I)V" => c.extend([
            LocalGet(0),
            LocalGet(1),
            stat!(BOX, "valueOf", "(I)Ljava/lang/Integer;"),
            call!(FRAME, k, "(Ljava/lang/Integer;)V"),
        ]),
        (FRAME, "setLayer") => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), call!(COMP, "getParent", PARENT), LocalTee(2)]);
            test!(LAYERS);
            c.extend([
                If(EMPTY),
                LocalGet(2),
                LocalGet(0),
                LocalGet(1),
                call!(BOX, "intValue", "()I"),
                LocalGet(2),
                LocalGet(0),
                call!(LAYERS, "getPosition", KIND),
                call!(LAYERS, k, "(Ljava/awt/Component;II)V"),
                Else,
                LocalGet(0),
                LocalGet(1),
                call!(BOX, "intValue", "()I"),
                stat!(LAYERS, "putLayer", "(Ljavax/swing/JComponent;I)V"),
                End,
            ]);
        }
        (FRAME, "toFront" | "toBack") => c.extend([
            LocalGet(0),
            call!(
                FRAME,
                if k == "toFront" {
                    "moveToFront"
                } else {
                    "moveToBack"
                },
                "()V"
            ),
        ]),
        (FRAME, "moveToFront" | "moveToBack") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalSet(1),
                LocalGet(0),
                call!(FRAME, "isIcon", "()Z"),
                If(EMPTY),
                LocalGet(0),
                call!(FRAME, "getDesktopIcon", GET_ICON),
                LocalSet(1),
                End,
                LocalGet(1),
                call!(COMP, "getParent", PARENT),
                LocalTee(2),
            ]);
            test!(LAYERS);
            c.extend([
                If(EMPTY),
                LocalGet(2),
                LocalGet(1),
                call!(LAYERS, k, MOVE),
                End,
            ]);
        }
        (
            MANAGER,
            "getBoundsForIconOf" | "getPreviousBounds" | "setPreviousBounds" | "wasIcon"
            | "setWasIcon",
        ) => return placement::bind(l, class, m),
        (MANAGER, _) => return manager::bind(l, class, m),
        _ => bail!("unknown desktop method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
mod manager;
mod placement;
