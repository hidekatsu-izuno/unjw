//! AWT event adapters. Visibility transitions and subscriptions are managed
//! by the Rust AncestorNotifier, with the visibility boundary in the guest.
use super::*;
use crate::java::classfile::swing::{
    component::COMPONENT,
    component_events::{ANCESTOR, CHANGE, NOTIFIER},
    events::ANCESTOR as EVENT,
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const PROPERTY: &str = "java/beans/PropertyChangeEvent";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let root = slot(l, class, m, NOTIFIER, "root", "Ljavax/swing/JComponent;")?;
    let boundary = slot(
        l,
        class,
        m,
        NOTIFIER,
        "firstInvisibleAncestor",
        "Ljava/awt/Component;",
    )?;
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(l.virtual_call(class, &method($ty, $key, $desc), false)?.0)
        };
    }
    macro_rules! observe {
        () => {
            Call(
                l.special_call(class, &method(NOTIFIER, "observe", CHANGE), false)?
                    .0,
            )
        };
    }
    let name = m.name.as_str();
    match name {
        "<init>" | "removeAllListeners" => {
            if name == "<init>" {
                c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, root)]);
            }
            c.extend([LocalGet(0), I32Const(i32::from(name != "<init>"))]);
            field(class, root, 0, &mut c);
            c.extend([RefNull(NULL_REF), observe!()]);
        }
        "componentResized" => {}
        "componentMoved" | "componentShown" | "componentHidden" => {
            let op = match name {
                "componentMoved" => 4,
                "componentShown" => 2,
                _ => 3,
            };
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                I32Const(op),
                LocalGet(1),
                invoke!(
                    "java/awt/event/ComponentEvent",
                    "getComponent",
                    "()Ljava/awt/Component;"
                ),
                LocalTee(2),
                LocalGet(2),
                invoke!(AWT, "getParent", "()Ljava/awt/Container;"),
                observe!(),
            ]);
        }
        "propertyChange" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                invoke!(PROPERTY, "getPropertyName", "()Ljava/lang/String;"),
                LocalSet(2),
            ]);
            for key in ["ancestor", "parent"] {
                c.extend([
                    Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1),
                    LocalGet(2),
                    invoke!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                ]);
            }
            c.extend([
                I32Or,
                If(EMPTY),
                LocalGet(1),
                invoke!(PROPERTY, "getSource", "()Ljava/lang/Object;"),
                LocalSet(3),
                LocalGet(1),
                invoke!(PROPERTY, "getNewValue", "()Ljava/lang/Object;"),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                I32Const(5),
                LocalGet(3),
                LocalGet(1),
                invoke!(PROPERTY, "getOldValue", "()Ljava/lang/Object;"),
                observe!(),
                Else,
                LocalGet(0),
                I32Const(2),
                LocalGet(3),
                LocalGet(3),
                invoke!(AWT, "getParent", "()Ljava/awt/Container;"),
                observe!(),
                End,
                End,
            ]);
        }
        "observe" => {
            locals.extend([ValType::I32, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
            ]);
            field(class, boundary, 0, &mut c);
            for ty in ["java/awt/Window", COMPONENT] {
                let id = l.classes.load(ty)?;
                c.push(Call(l.class_mirror(id).1));
            }
            for (owner, key, desc) in [
                (AWT, "getParent", "()Ljava/awt/Container;"),
                (AWT, "isVisible", "()Z"),
                ("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                (
                    AWT,
                    "removeComponentListener",
                    "(Ljava/awt/event/ComponentListener;)V",
                ),
                (
                    AWT,
                    "addComponentListener",
                    "(Ljava/awt/event/ComponentListener;)V",
                ),
                (
                    AWT,
                    "removePropertyChangeListener",
                    "(Ljava/beans/PropertyChangeListener;)V",
                ),
                (
                    AWT,
                    "addPropertyChangeListener",
                    "(Ljava/beans/PropertyChangeListener;)V",
                ),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(owner, key, desc), false)?.0,
                ));
            }
            c.extend([
                Call(l.import(Import::SwingAncestor)),
                LocalSet(4),
                store(class, boundary),
                LocalGet(4),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
            ]);
            field(class, root, 0, &mut c);
            // EventListenerList allocates the snapshot through Array.newInstance.
            let length = l.call(
                class,
                &method(
                    "java/lang/reflect/Array",
                    "getLength",
                    "(Ljava/lang/Object;)I",
                ),
                false,
            )?;
            let get = l.call(
                class,
                &method(
                    "java/lang/reflect/Array",
                    "get",
                    "(Ljava/lang/Object;I)Ljava/lang/Object;",
                ),
                false,
            )?;
            let id = l.allocate(class, EVENT)?;
            let init = l
                .construct(
                    class,
                    &method(
                        EVENT,
                        "<init>",
                        "(Ljavax/swing/JComponent;ILjava/awt/Container;Ljava/awt/Container;)V",
                    ),
                    id,
                    id,
                )?
                .context("ancestor event")?;
            c.extend([
                invoke!(
                    COMPONENT,
                    "getAncestorListeners",
                    "()[Ljavax/swing/event/AncestorListener;"
                ),
                LocalSet(5),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(6),
                LocalGet(5),
                Call(length),
                I32GeU,
                BrIf(1),
                LocalGet(5),
                LocalGet(6),
                Call(get),
                LocalSet(7),
                l.new_object(id),
                LocalTee(8),
            ]);
            field(class, root, 0, &mut c);
            c.extend([LocalGet(4), LocalGet(2), LocalGet(3), Call(init)]);
            for (i, key) in ["ancestorAdded", "ancestorRemoved", "ancestorMoved"]
                .into_iter()
                .enumerate()
            {
                c.extend([
                    LocalGet(4),
                    I32Const(1 + i as i32),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(7),
                    LocalGet(8),
                    Call(
                        l.virtual_call(
                            class,
                            &method(ANCESTOR, key, "(Ljavax/swing/event/AncestorEvent;)V"),
                            true,
                        )?
                        .0,
                    ),
                    End,
                ]);
            }
            c.extend([
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
            ]);
        }
        _ => bail!("unknown ancestor callback {name}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
