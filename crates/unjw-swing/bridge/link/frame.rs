//! Headless internal-frame state and AWT events.
mod desktop;
mod focus;
mod internal;
mod nested;
mod window;
use super::*;
use unjw_swing::api::frame::desktop as desk;
use unjw_swing::api::{component::COMPONENT, events::REGISTRY, frame::*};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/AWTEvent";
const TEXT_TYPE: &str = "Ljava/lang/String;";
const REG: &str = "Ljavax/swing/event/EventListenerList;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    if unjw_swing::api::frame::internal::binding(name) {
        return internal::bind(l, class, m);
    }
    if unjw_swing::api::frame::window::handles(name, key) {
        return window::bind(l, class, m);
    }
    if name == FRAME && FOCUS_METHODS.iter().any(|&(k, _)| k == key) {
        return focus::bind(l, class, m);
    }
    if name == desk::NESTED
        || name == desk::PANE
            && matches!(
                key,
                "addNotify" | "removeNotify" | "paramString" | "updateNestedSelection"
            )
    {
        return nested::bind(l, class, m);
    }
    if desk::binding(name) || (name == FRAME && desk::FRAME_METHODS.iter().any(|&(k, _)| key == k))
    {
        return desktop::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == OBSERVER)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, slot(l, class, m, name, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, name, $k, $d)?),
            ])
        };
    }
    macro_rules! fire {
        ($n:expr) => {
            c.extend([
                LocalGet(0),
                I32Const(FIRST + $n),
                call!(FRAME, "fireInternalFrameEvent", "(I)V"),
            ])
        };
    }
    macro_rules! literal {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! changed {
        ($prop:expr,$old:expr,$new:expr) => {
            c.extend([
                LocalGet(0),
                literal!($prop),
                $old,
                $new,
                call!(FRAME, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ])
        };
    }
    nonnull(0, l, &mut c);
    match (name, key) {
        (ADAPTER, _) => {}
        (EVENT_CLASS, "<init>") => {
            let base = l.classes.load(AWT)?;
            let init = l
                .construct(
                    class,
                    &method(AWT, key, "(Ljava/lang/Object;I)V"),
                    base,
                    class,
                )?
                .context("AWT event")?;
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2), Call(init)]);
        }
        (EVENT_CLASS, "getInternalFrame") => {
            locals.push(PAYLOAD);
            let frame = l.classes.load(FRAME)?;
            c.extend([
                LocalGet(0),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(frame)),
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
                RefNull(NULL_REF),
            ]);
        }
        (EVENT_CLASS, "paramString") => {
            locals.push(ValType::I32);
            c.extend([LocalGet(0), call!(AWT, "getID", "()I"), LocalSet(1)]);
            for (i, (label, _)) in KINDS.iter().enumerate() {
                c.extend([
                    LocalGet(1),
                    I32Const(FIRST + i as i32),
                    I32Eq,
                    If(EMPTY),
                    literal!(label),
                    Return,
                    End,
                ]);
            }
            c.push(literal!("unknown type"));
        }
        (FRAME, "<init>") => {
            let base = l.classes.load(COMPONENT)?;
            let init = l
                .construct(class, &method(COMPONENT, key, "()V"), base, class)?
                .context("component")?;
            c.extend([LocalGet(0), Call(init)]);
            let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
            put!("close", "I", I32Const(2));
            put!(
                "title",
                TEXT_TYPE,
                if next == 1 { literal!("") } else { LocalGet(1) }
            );
            for i in 2..next {
                put!(&flag_field(FLAGS[i as usize - 2]), "Z", LocalGet(i));
            }
            let reg = l.allocate(class, REGISTRY)?;
            locals.push(PAYLOAD);
            let ctor = l
                .construct(class, &method(REGISTRY, key, "()V"), reg, reg)?
                .context("frame listeners")?;
            c.extend([l.new_object(reg), LocalTee(next), Call(ctor)]);
            put!("listeners", REG, LocalGet(next));
            // Keep AWT's traversal bookkeeping in sync with the immutable
            // root status of an internal frame.
            c.extend([
                LocalGet(0),
                I32Const(1),
                Call(
                    l.special_call(
                        class,
                        &method("java/awt/Container", "setFocusCycleRoot", "(Z)V"),
                        false,
                    )?
                    .0,
                ),
                LocalGet(0),
                LocalGet(0),
                call!(FRAME, "createRootPane", "()Ljavax/swing/JRootPane;"),
                call!(FRAME, "setRootPane", "(Ljavax/swing/JRootPane;)V"),
                LocalGet(0),
                I32Const(0),
                call!(FRAME, "setVisible", "(Z)V"),
                LocalGet(0),
                I32Const(1),
                call!(FRAME, "setRootPaneCheckingEnabled", "(Z)V"),
            ]);
            // The desktop icon installs its UI inside its constructor. Its
            // delegate must see the frame's root pane and visibility state.
            let icon = l.allocate(class, desk::ICON)?;
            let ctor = l
                .construct(class, &method(desk::ICON, "<init>", desk::ARG), icon, icon)?
                .context("desktop icon")?;
            c.extend([l.new_object(icon), LocalTee(next), LocalGet(0), Call(ctor)]);
            put!("desktopIcon", desk::ICON_TYPE, LocalGet(next));
            c.extend([LocalGet(0), call!(FRAME, "updateUI", "()V")]);
        }
        (FRAME, "getUIClassID") => c.push(literal!("InternalFrameUI")),
        (FRAME, "getTitle") => get!("title", TEXT_TYPE),
        (FRAME, "setTitle") => {
            locals.push(PAYLOAD);
            get!("title", TEXT_TYPE);
            c.push(LocalSet(2));
            put!("title", TEXT_TYPE, LocalGet(1));
            c.extend([
                LocalGet(0),
                literal!("title"),
                LocalGet(2),
                LocalGet(1),
                call!(
                    FRAME,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        (FRAME, "getDefaultCloseOperation") => get!("close", "I"),
        (FRAME, "setDefaultCloseOperation") => put!("close", "I", LocalGet(1)),
        (
            FRAME,
            "addInternalFrameListener"
            | "removeInternalFrameListener"
            | "getInternalFrameListeners",
        ) => {
            let ty = l.classes.load(OBSERVER)?;
            get!("listeners", REG);
            c.push(Call(l.class_mirror(ty).1));
            if key.starts_with("get") {
                c.push(call!(
                    REGISTRY,
                    "getListeners",
                    "(Ljava/lang/Class;)[Ljava/util/EventListener;"
                ));
            } else {
                c.extend([
                    LocalGet(1),
                    call!(
                        REGISTRY,
                        if key.starts_with("add") {
                            "add"
                        } else {
                            "remove"
                        },
                        "(Ljava/lang/Class;Ljava/util/EventListener;)V"
                    ),
                ]);
            }
        }
        (FRAME, "fireInternalFrameEvent") => {
            let array = l.classes.load("[Ljava/lang/Object;")?;
            let event = l.allocate(class, EVENT_CLASS)?;
            let init = l
                .construct(
                    class,
                    &method(EVENT_CLASS, "<init>", INIT_EVENT),
                    event,
                    event,
                )?
                .context("internal frame event")?;
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD]);
            get!("listeners", REG);
            c.extend([
                call!(REGISTRY, "getListenerList", "()[Ljava/lang/Object;"),
                LocalTee(2),
                cast(array),
                ArrayLen,
                LocalSet(3),
                LocalGet(3),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                l.new_object(event),
                LocalTee(4),
                LocalGet(0),
                LocalGet(1),
                Call(init),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                cast(array),
                LocalGet(3),
                I32Const(2),
                I32Sub,
                LocalTee(3),
                I32Const(1),
                I32Add,
                ArrayGet(array),
                LocalSet(5),
            ]);
            for (i, (_, callback)) in KINDS.iter().enumerate() {
                c.extend([
                    LocalGet(1),
                    I32Const(FIRST + i as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(5),
                    LocalGet(4),
                    call!(OBSERVER, callback, CALLBACK),
                    Br(1),
                    End,
                ]);
            }
            c.extend([End, End]);
        }
        (FRAME, "doDefaultCloseAction") => {
            fire!(1);
            get!("close", "I");
            c.extend([
                I32Const(2),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                call!(FRAME, "dispose", "()V"),
                End,
            ]);
        }
        (FRAME, "dispose") => {
            get!("isClosed", "Z");
            c.extend([If(EMPTY), Return, End]);
            put!("isClosed", "Z", I32Const(1));
            changed!("closed", I32Const(0), I32Const(1));
            fire!(2);
            c.extend([
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/MenuSelectionManager",
                        "defaultManager",
                        "()Ljavax/swing/MenuSelectionManager;",
                    ),
                    false,
                )?),
                call!(
                    "javax/swing/MenuSelectionManager",
                    "clearSelectedPath",
                    "()V"
                ),
            ]);
        }
        (FRAME, "setClosed") => {
            get!("isClosed", "Z");
            c.extend([
                LocalGet(1),
                I32Eq,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                If(EMPTY),
            ]);
            fire!(1);
            c.extend([LocalGet(0), call!(FRAME, "dispose", "()V"), Else]);
            put!("isClosed", "Z", I32Const(0));
            changed!("closed", I32Const(1), I32Const(0));
            c.push(End);
        }
        (FRAME, "setIcon") => {
            get!("isIcon", "Z");
            c.extend([LocalGet(1), I32Eq, If(EMPTY), Return, End]);
            put!("isIcon", "Z", LocalGet(1));
            c.extend([
                LocalGet(0),
                literal!("icon"),
                LocalGet(1),
                I32Eqz,
                LocalGet(1),
                call!(FRAME, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ]);
            c.extend([LocalGet(1), If(EMPTY)]);
            fire!(3);
            c.push(Else);
            fire!(4);
            c.push(End);
        }
        (FRAME, "setMaximum") => {
            get!("isMaximum", "Z");
            c.extend([LocalGet(1), I32Eq, If(EMPTY), Return, End]);
            put!("isMaximum", "Z", LocalGet(1));
            c.extend([
                LocalGet(0),
                literal!("maximum"),
                LocalGet(1),
                I32Eqz,
                LocalGet(1),
                call!(FRAME, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ]);
        }
        (FRAME, "setSelected") => {
            // Selection requires a showing desktop. Deselection is possible offscreen.
            c.extend([LocalGet(1), If(EMPTY)]);
            get!("isSelected", "Z");
            c.extend([
                If(EMPTY),
                LocalGet(0),
                call!(FRAME, "restoreSubcomponentFocus", "()V"),
                Return,
                End,
            ]);
            get!("isIcon", "Z");
            c.push(If(BlockType::Result(PAYLOAD)));
            get!("desktopIcon", desk::ICON_TYPE);
            c.extend([
                Else,
                LocalGet(0),
                End,
                call!("java/awt/Component", "isShowing", "()Z"),
                If(EMPTY),
                LocalGet(0),
                call!(FRAME, "restoreSubcomponentFocus", "()V"),
            ]);
            put!("isSelected", "Z", I32Const(1));
            c.extend([
                LocalGet(0),
                literal!("selected"),
                I32Const(0),
                I32Const(1),
                call!(FRAME, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ]);
            fire!(5);
            c.extend([End, Return, End]);
            get!("isSelected", "Z");
            c.push(If(EMPTY));
            put!("isSelected", "Z", I32Const(0));
            c.extend([
                LocalGet(0),
                literal!("selected"),
                I32Const(1),
                I32Const(0),
                call!(FRAME, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
            ]);
            fire!(6);
            c.push(End);
        }
        (FRAME, _) => {
            if let Some(k) = key.strip_prefix("is") {
                get!(&flag_field(k), "Z");
                if k == "Resizable" {
                    get!("isMaximum", "Z");
                    c.extend([I32Eqz, I32And]);
                }
            } else if let Some(k) = key.strip_prefix("set") {
                let prop = flag_field(k);
                locals.push(ValType::I32);
                get!(&prop, "Z");
                c.push(LocalSet(2));
                put!(&prop, "Z", LocalGet(1));
                changed!(&prop, LocalGet(2), LocalGet(1));
            } else {
                bail!("unknown frame method {key}");
            }
        }
        _ => bail!("unknown internal frame operation"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
