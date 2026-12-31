//! Reuse the application's EventListenerList and JavaBeans veto support.
use super::*;
use crate::java::classfile::swing::{
    component::COMPONENT,
    component_events::{ANCESTOR, LISTENER_TYPE, LISTENERS, VETO},
    events::REGISTRY,
};
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn initialize<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    name: &str,
) -> Result<()> {
    let target = slot(l, class, m, &m.class, name, LISTENER_TYPE)?;
    let id = l.allocate(class, REGISTRY)?;
    let init = l
        .construct(class, &method(REGISTRY, "<init>", "()V"), id, id)?
        .context("Swing listener list")?;
    c.extend([
        LocalGet(0),
        cast(class),
        l.new_object(id),
        store(class, target),
    ]);
    field(class, target, 0, c);
    c.push(Call(init));
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let name = m.name.as_str();
    let mut locals = vec![];
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), false)?
                    .0,
            )
        };
    }
    if name == "getListeners" {
        nonnull(1, l, &mut c);
        locals.push(PAYLOAD);
        for (ty, getter) in [
            (ANCESTOR, "getAncestorListeners"),
            (
                "java/beans/VetoableChangeListener",
                "getVetoableChangeListeners",
            ),
            (
                "java/beans/PropertyChangeListener",
                "getPropertyChangeListeners",
            ),
        ] {
            let id = l.classes.load(ty)?;
            c.extend([
                LocalGet(1),
                Call(l.class_mirror(id).1),
                RefEq,
                If(EMPTY),
                LocalGet(0),
                invoke!(COMPONENT, getter, &format!("()[L{ty};")),
                LocalSet(2),
                End,
            ]);
        }
        c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
        field(
            class,
            slot(l, class, m, COMPONENT, "listenerList", LISTENER_TYPE)?,
            0,
            &mut c,
        );
        c.extend([
            LocalGet(1),
            invoke!(REGISTRY, name, LISTENERS),
            LocalSet(2),
            End,
            LocalGet(2),
            RefCastNonNull(HeapType::Abstract {
                shared: false,
                ty: wasm_encoder::AbstractHeapType::Array,
            }),
            ArrayLen,
            I32Eqz,
            If(EMPTY),
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method("java/awt/Component", name, LISTENERS), false)?
                    .0,
            ),
            Return,
            End,
            LocalGet(2),
        ]);
    } else if name.contains("Ancestor") {
        use crate::java::classfile::swing::component_events::{INIT, NOTIFIER, NOTIFIER_TYPE};
        let observer = slot(l, class, m, COMPONENT, "notifier", NOTIFIER_TYPE)?;
        let list = slot(l, class, m, COMPONENT, "ancestors", LISTENER_TYPE)?;
        let ty = l.classes.load(ANCESTOR)?;
        field(class, list, 0, &mut c);
        c.extend([RefIsNull, If(EMPTY)]);
        if name.starts_with("add") {
            initialize(l, class, m, &mut c, "ancestors")?;
            let id = l.allocate(class, NOTIFIER)?;
            let init = l
                .construct(class, &method(NOTIFIER, "<init>", INIT), id, id)?
                .context("ancestor notifier")?;
            c.extend([
                LocalGet(0),
                cast(class),
                l.new_object(id),
                store(class, observer),
            ]);
            field(class, observer, 0, &mut c);
            c.extend([LocalGet(0), Call(init)]);
        } else {
            if name.starts_with("get") {
                let array = l.classes.load("[Ljavax/swing/event/AncestorListener;")?;
                c.extend([I32Const(0), l.new_array(array)]);
            }
            c.push(Return);
        }
        c.push(End);
        field(class, list, 0, &mut c);
        c.push(Call(l.class_mirror(ty).1));
        if name.starts_with("get") {
            c.push(invoke!(REGISTRY, "getListeners", LISTENERS));
        } else {
            let op = if name.starts_with("add") {
                "add"
            } else {
                "remove"
            };
            c.extend([
                LocalGet(1),
                invoke!(
                    REGISTRY,
                    op,
                    "(Ljava/lang/Class;Ljava/util/EventListener;)V"
                ),
            ]);
            if op == "remove" {
                field(class, list, 0, &mut c);
                c.extend([
                    invoke!(REGISTRY, "getListenerCount", "()I"),
                    I32Eqz,
                    If(EMPTY),
                ]);
                field(class, observer, 0, &mut c);
                c.push(invoke!(NOTIFIER, "removeAllListeners", "()V"));
                for index in [list, observer] {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        RefNull(NULL_REF),
                        store(class, index),
                    ]);
                }
                c.push(End);
            }
        }
    } else {
        let support = slot(
            l,
            class,
            m,
            COMPONENT,
            "vetoSupport",
            "Ljava/beans/VetoableChangeSupport;",
        )?;
        field(class, support, 0, &mut c);
        c.extend([RefIsNull, If(EMPTY)]);
        if name.starts_with("add") {
            let id = l.allocate(class, VETO)?;
            let init = l
                .construct(
                    class,
                    &method(VETO, "<init>", "(Ljava/lang/Object;)V"),
                    id,
                    id,
                )?
                .context("veto support")?;
            c.extend([
                LocalGet(0),
                cast(class),
                l.new_object(id),
                store(class, support),
            ]);
            field(class, support, 0, &mut c);
            c.extend([LocalGet(0), Call(init)]);
        } else {
            if name.starts_with("get") {
                let array = l.classes.load("[Ljava/beans/VetoableChangeListener;")?;
                c.extend([I32Const(0), l.new_array(array)]);
            }
            c.push(Return);
        }
        c.push(End);
        field(class, support, 0, &mut c);
        c.extend((1..=l.signature(&m.descriptor)?.params.len() as u32).map(LocalGet));
        c.push(invoke!(VETO, name, &m.descriptor));
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
