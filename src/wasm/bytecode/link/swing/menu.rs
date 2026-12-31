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
        }
        (MENUS, "getSelectedPath") => {
            let array = l.classes.load(MENU_PATH)?;
            locals.extend([PAYLOAD, ValType::I32]);
            size!();
            c.extend([
                l.new_array(array),
                LocalSet(1),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(1),
                cast(array),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(1),
                cast(array),
                LocalGet(2),
            ]);
            path!();
            c.extend([
                LocalGet(2),
                call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                ArraySet(array),
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(1),
            ]);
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
        (MENUS, "setSelectedPath") => {
            // Compare identities, deselect the old suffix from the leaf back,
            // then select the new suffix from the shared ancestor outwards.
            let array = l.classes.load(MENU_PATH)?;
            locals.extend([ValType::I32, ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                l.new_array(array),
                LocalSet(1),
                End,
            ]);
            size!();
            c.extend([
                LocalSet(3),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(3),
                I32GeU,
                BrIf(1),
                LocalGet(2),
                LocalGet(1),
                cast(array),
                ArrayLen,
                I32GeU,
                BrIf(1),
            ]);
            path!();
            c.extend([
                LocalGet(2),
                call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                LocalGet(1),
                cast(array),
                LocalGet(2),
                ArrayGet(array),
                RefEq,
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(2),
                I32LeU,
                BrIf(1),
            ]);
            path!();
            c.extend([
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalTee(3),
                call!(VECTOR, "remove", "(I)Ljava/lang/Object;"),
                I32Const(0),
                call!(MENU, "menuSelectionChanged", "(Z)V"),
                Br(0),
                End,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(1),
                cast(array),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(1),
                cast(array),
                LocalGet(2),
                ArrayGet(array),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
            ]);
            path!();
            c.extend([
                LocalGet(4),
                call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                LocalGet(4),
                I32Const(1),
                call!(MENU, "menuSelectionChanged", "(Z)V"),
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(0),
                call!(MENUS, "fireStateChanged", "()V"),
            ]);
        }
        (MENUS, _) => return listeners(l, class, m, c),
        _ => bail!("unknown menu operation {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
