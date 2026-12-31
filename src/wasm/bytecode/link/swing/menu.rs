use super::*;
use crate::java::classfile::swing::column::PROPS;
use crate::java::classfile::swing::menu::*;
const EMPTY: BlockType = BlockType::Empty;
const VECTOR: &str = "java/util/Vector";
const QUEUE: &str = "java/awt/EventQueue";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    if key != "defaultManager" {
        nonnull(0, l, &mut c);
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, slot(l, class, m, name, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, slot(l, class, m, name, $key, $ty)?),
            ])
        };
    }
    macro_rules! call {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), $owner == MENU)?
                    .0,
            )
        };
    }
    macro_rules! path {
        () => {
            get!("selection", "Ljava/util/Vector;")
        };
    }
    macro_rules! size {
        () => {{
            path!();
            c.push(call!(VECTOR, "size", "()I"));
        }};
    }
    macro_rules! construct {
        ($owner:expr,$desc:expr) => {{
            let base = l.classes.load($owner)?;
            Call(
                l.construct(class, &method($owner, "<init>", $desc), base, class)?
                    .context("menu event parent")?,
            )
        }};
    }
    match (name, key) {
        (INPUT_ADAPTER, _) => c.extend([
            LocalGet(0),
            construct!("java/awt/event/MouseAdapter", "()V"),
        ]),
        (POST_EDT, "run") => {
            get!("target", "Ljava/lang/Object;");
            get!("event", PROP_EVENT);
            c.push(call!(SUPPORT_EDT, "firePropertyChange", FIRE_PROP));
        }
        (SUPPORT_EDT, "<init>") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                construct!(PROPS, "(Ljava/lang/Object;)V"),
            ]);
            if m.descriptor.ends_with("Z)V") {
                put!("notifyOnEDT", "Z", LocalGet(2));
            }
        }
        (SUPPORT_EDT, "isNotifyOnEDT") => get!("notifyOnEDT", "Z"),
        (SUPPORT_EDT, "firePropertyChange") => {
            nonnull(1, l, &mut c);
            let task = l.allocate(class, POST_EDT)?;
            locals.push(PAYLOAD);
            get!("notifyOnEDT", "Z");
            c.extend([
                If(EMPTY),
                Call(l.call(class, &method(QUEUE, "isDispatchThread", "()Z"), false)?),
                I32Eqz,
                If(EMPTY),
                l.new_object(task),
                LocalSet(2),
            ]);
            for (arg, prop, ty) in [
                (0, "target", "Ljava/lang/Object;"),
                (1, "event", PROP_EVENT),
            ] {
                c.extend([
                    LocalGet(2),
                    cast(task),
                    LocalGet(arg),
                    store(task, slot(l, class, m, POST_EDT, prop, ty)?),
                ]);
            }
            c.extend([
                LocalGet(2),
                Call(l.call(
                    class,
                    &method(QUEUE, "invokeLater", "(Ljava/lang/Runnable;)V"),
                    false,
                )?),
                Return,
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(PROPS, key, FIRE_PROP), false)?
                        .0,
                ),
            ]);
        }
        (KEY | MOUSE, "<init>") => {
            let (owner, desc, n) = if name == KEY {
                (KEY_BASE, "(Ljava/awt/Component;IJIIC)V", 6)
            } else if m.descriptor.contains("IJIIIIIIZ") {
                (MOUSE_BASE, "(Ljava/awt/Component;IJIIIIIIZI)V", 10)
            } else {
                (MOUSE_BASE, "(Ljava/awt/Component;IJIIIIZ)V", 8)
            };
            c.extend((0..=n).map(LocalGet));
            if n == 10 {
                c.push(I32Const(0));
            }
            c.push(construct!(owner, desc));
            put!("path", MENU_PATH, LocalGet(n + 1));
            put!("manager", MENU_MANAGER, LocalGet(n + 2));
        }
        (KEY | MOUSE, "getPath") => get!("path", MENU_PATH),
        (KEY | MOUSE, "getMenuSelectionManager") => get!("manager", MENU_MANAGER),
        (MENUS, "defaultManager") => {
            let global = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: name.into(),
                        name: "instance".into(),
                        descriptor: MENU_MANAGER.into(),
                    },
                    true,
                    true,
                )?
                .index;
            let id = l.allocate(class, name)?;
            let init = l
                .construct(class, &method(name, "<init>", "()V"), id, id)?
                .context("default manager")?;
            locals.push(PAYLOAD);
            c.extend([
                GlobalGet(global),
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(0),
                Call(init),
                LocalGet(0),
                GlobalSet(global),
                End,
                GlobalGet(global),
            ]);
        }
        (MENUS, "<init>") => {
            let id = l.allocate(class, VECTOR)?;
            let init = l
                .construct(class, &method(VECTOR, key, "()V"), id, id)?
                .context("menu path")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(1), Call(init)]);
            put!("selection", "Ljava/util/Vector;", LocalGet(1));
            let registry = crate::java::classfile::swing::events::REGISTRY;
            let id = l.allocate(class, registry)?;
            let init = l
                .construct(class, &method(registry, "<init>", "()V"), id, id)?
                .context("selection listeners")?;
            c.extend([l.new_object(id), LocalTee(1), Call(init)]);
            put!(
                "listenerList",
                crate::java::classfile::swing::component_events::LISTENER_TYPE,
                LocalGet(1)
            );
        }
        (MENUS, "clearSelectedPath") => {
            size!();
            c.extend([
                If(EMPTY),
                LocalGet(0),
                RefNull(NULL_REF),
                call!(MENUS, "setSelectedPath", SET_MENU),
                End,
            ]);
        }
        (MENUS, "getSelectedPath" | "setSelectedPath") => {
            let set = key == "setSelectedPath";
            let array = l.classes.load(MENU_PATH)?;
            c.push(LocalGet(0));
            path!();
            c.extend([
                if set { LocalGet(1) } else { RefNull(NULL_REF) },
                I32Const(0),
                l.new_array(array),
                cast(array),
                I32Const(i32::from(set)),
            ]);
            for (ty, name, sig) in [
                (VECTOR, "size", "()I"),
                (VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                (VECTOR, "remove", "(I)Ljava/lang/Object;"),
                (VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                (MENU, "menuSelectionChanged", "(Z)V"),
                (MENUS, "fireStateChanged", "()V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, name, sig), ty == MENU)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingMenuPath)));
            if set {
                c.push(Drop);
            }
        }
        (MENUS, "processKeyEvent" | "isComponentPartOfCurrentMenu") => {
            let query = key != "processKeyEvent";
            let array = l.classes.load(MENU_PATH)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(0),
                call!(MENUS, "getSelectedPath", GET_MENU),
                I32Const(0),
                l.new_array(array),
                cast(array),
                I32Const(i32::from(query)),
            ]);
            for (ty, name, sig) in [
                (MENU, "getComponent", "()Ljava/awt/Component;"),
                (MENU, "getSubElements", GET_MENU),
                ("java/awt/Component", "isShowing", "()Z"),
                ("java/awt/Component", "isEnabled", "()Z"),
                (
                    MENU,
                    "processKeyEvent",
                    "(Ljava/awt/event/KeyEvent;[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V",
                ),
                (KEY_BASE, "isConsumed", "()Z"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(ty, name, sig), ty == MENU)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingMenuRoute)));
            if !query {
                c.push(Drop);
            }
        }
        (MENUS, "componentForPoint" | "processMouseEvent") => {
            let event = key == "processMouseEvent";
            let tmp = if event { 2 } else { 3 };
            locals.push(PAYLOAD);
            let array = l.classes.load("[Ljava/lang/Object;")?;
            let path = l.classes.load(MENU_PATH)?;
            c.extend([I32Const(5), l.new_array(array), LocalSet(tmp)]);
            for i in 0..5 {
                c.extend([LocalGet(tmp), cast(array), I32Const(i)]);
                match i {
                    0 => c.push(LocalGet(0)),
                    1 => c.push(if event {
                        LocalGet(1)
                    } else {
                        RefNull(NULL_REF)
                    }),
                    2 | 3 if event => {
                        let (k, d) = if i == 2 {
                            ("getComponent", "()Ljava/awt/Component;")
                        } else {
                            ("getPoint", "()Ljava/awt/Point;")
                        };
                        c.extend([LocalGet(1), call!(MOUSE_BASE, k, d)]);
                    }
                    2 | 3 => c.push(LocalGet(i as u32 - 1)),
                    _ => c.extend([I32Const(0), l.new_array(path)]),
                }
                c.push(ArraySet(array));
            }
            c.extend([LocalGet(tmp), cast(array)]);
            for k in ["getID", "getModifiers"] {
                if event {
                    c.extend([LocalGet(1), call!(MOUSE_BASE, k, "()I")]);
                } else {
                    c.push(I32Const(0));
                }
            }
            for k in ["x", "y"] {
                c.push(I32Const(slot(l, class, m, "java/awt/Point", k, "I")? as i32));
            }
            let util = crate::java::classfile::swing::UTILITIES;
            for (ty, k, d) in [
                (MENUS, "getSelectedPath", GET_MENU),
                (MENU, "getSubElements", GET_MENU),
                (MENU, "getComponent", "()Ljava/awt/Component;"),
                ("java/awt/Component", "isShowing", "()Z"),
                (MENUS, "menuDimensions", "(Ljava/awt/Component;)J"),
                (
                    util,
                    "convertPointToScreen",
                    "(Ljava/awt/Point;Ljava/awt/Component;)V",
                ),
                (
                    util,
                    "convertPointFromScreen",
                    "(Ljava/awt/Point;Ljava/awt/Component;)V",
                ),
                (MENUS, "dispatchMouse", DISPATCH_MOUSE),
                (MOUSE_BASE, "consume", "()V"),
            ] {
                let callback = method(ty, k, d);
                let h = if ty == util {
                    l.call(class, &callback, false)?
                } else if matches!(k, "menuDimensions" | "dispatchMouse") {
                    l.special_call(class, &callback, false)?.0
                } else {
                    l.virtual_call(class, &callback, ty == MENU)?.0
                };
                c.push(RefFunc(h));
            }
            c.push(Call(l.import(Import::SwingMenuMouse)));
            if event {
                c.push(Drop);
            }
        }
        (MENUS, "menuDimensions") => {
            let component = crate::java::classfile::swing::component::COMPONENT;
            let rect = "java/awt/Rectangle";
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(component)?)),
                If(BlockType::Result(ValType::I64)),
                LocalGet(1),
                call!(component, "getWidth", "()I"),
                I64ExtendI32U,
                I64Const(32),
                I64Shl,
                LocalGet(1),
                call!(component, "getHeight", "()I"),
                I64ExtendI32U,
                I64Or,
                Else,
                LocalGet(1),
                call!("java/awt/Component", "getBounds", "()Ljava/awt/Rectangle;"),
                LocalSet(2),
            ]);
            field(
                l.classes.load(rect)?,
                slot(l, class, m, rect, "width", "I")?,
                2,
                &mut c,
            );
            c.extend([I64ExtendI32U, I64Const(32), I64Shl]);
            field(
                l.classes.load(rect)?,
                slot(l, class, m, rect, "height", "I")?,
                2,
                &mut c,
            );
            c.extend([I64ExtendI32U, I64Or, End]);
        }
        (MENUS, "dispatchMouse") => {
            let id = l.allocate(class, MOUSE_BASE)?;
            let init = l
                .construct(
                    class,
                    &method(MOUSE_BASE, "<init>", "(Ljava/awt/Component;IJIIIIIIZI)V"),
                    id,
                    id,
                )?
                .context("menu mouse event")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(8),
                LocalGet(3),
                LocalGet(4),
                LocalGet(1),
                call!(MOUSE_BASE, "getWhen", "()J"),
                LocalGet(1),
                call!(MOUSE_BASE, "getModifiers", "()I"),
                LocalGet(6),
                LocalGet(7),
            ]);
            for k in ["getXOnScreen", "getYOnScreen", "getClickCount"] {
                c.extend([LocalGet(1), call!(MOUSE_BASE, k, "()I")]);
            }
            c.extend([LocalGet(1),call!(MOUSE_BASE,"isPopupTrigger","()Z"),I32Const(0),Call(init),LocalGet(2),LocalGet(8),LocalGet(5),LocalGet(0),call!(MENU,"processMouseEvent","(Ljava/awt/event/MouseEvent;[Ljavax/swing/MenuElement;Ljavax/swing/MenuSelectionManager;)V")]);
        }
        (MENUS, _) => return super::menu_item::bind(l, class, m, c),
        _ => bail!("unknown menu operation {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn component_event<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    use crate::java::classfile::swing::component::{COMPONENT, MENU_ITEM};
    let mut c = vec![];
    nonnull(0, l, &mut c);
    if m.name == "processKeyEvent" {
        c.extend([
            Call(l.call(
                class,
                &method(
                    MENUS,
                    "defaultManager",
                    "()Ljavax/swing/MenuSelectionManager;",
                ),
                false,
            )?),
            LocalGet(1),
            Call(
                l.virtual_call(class, &method(MENUS, &m.name, &m.descriptor), false)?
                    .0,
            ),
            LocalGet(1),
            Call(
                l.virtual_call(class, &method(KEY_BASE, "isConsumed", "()Z"), false)?
                    .0,
            ),
            If(EMPTY),
            Return,
            End,
        ]);
    }
    let base = if m.class == SUBMENU {
        MENU_ITEM
    } else {
        COMPONENT
    };
    c.extend([
        LocalGet(0),
        LocalGet(1),
        Call(
            l.special_call(class, &method(base, &m.name, &m.descriptor), false)?
                .0,
        ),
        End,
    ]);
    Ok(Body::new(vec![], c))
}
