//! Use the protected listenerList for both the document API and subclass edits.
use super::*;
use unjw_swing::api::events::REGISTRY;
const LIST: &str = "Ljavax/swing/event/EventListenerList;";
pub(super) fn initialize<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    tmp: u32,
    c: &mut Vec<Op>,
) -> Result<()> {
    let id = l.allocate(class, REGISTRY)?;
    let init = l
        .construct(class, &method(REGISTRY, "<init>", "()V"), id, id)?
        .context("document listeners")?;
    c.extend([
        Call(l.initialize(id)),
        l.new_object(id),
        LocalTee(tmp),
        Call(init),
        LocalGet(0),
        cast(class),
        LocalGet(tmp),
        store(class, slot(l, class, m, BASE_DOC, "listenerList", LIST)?),
    ]);
    Ok(())
}
fn registry<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<Op>,
) -> Result<()> {
    field(
        class,
        read_slot(l, class, m, BASE_DOC, "listenerList", LIST)?,
        0,
        c,
    );
    Ok(())
}
pub(super) fn count<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    undo: bool,
    c: &mut Vec<Op>,
) -> Result<()> {
    registry(l, class, m, c)?;
    let sig = if undo {
        let ty = l.classes.load(UNDO_LISTENER)?;
        c.push(Call(l.class_mirror(ty).1));
        "(Ljava/lang/Class;)I"
    } else {
        "()I"
    };
    c.push(Call(
        l.virtual_call(class, &method(REGISTRY, "getListenerCount", sig), false)?
            .0,
    ));
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    registry(l, class, m, &mut c)?;
    if m.name == "getListeners" {
        c.push(LocalGet(1));
    } else {
        let ty = l.classes.load(if m.name.contains("Undoable") {
            UNDO_LISTENER
        } else {
            DOC_LISTENER
        })?;
        c.push(Call(l.class_mirror(ty).1));
    }
    let (k, d) = if m.name.starts_with("get") {
        (
            "getListeners",
            "(Ljava/lang/Class;)[Ljava/util/EventListener;",
        )
    } else {
        c.push(LocalGet(1));
        (
            if m.name.starts_with("add") {
                "add"
            } else {
                "remove"
            },
            "(Ljava/lang/Class;Ljava/util/EventListener;)V",
        )
    };
    c.extend([
        Call(l.virtual_call(class, &method(REGISTRY, k, d), false)?.0),
        End,
    ]);
    Ok(Body::new([], c))
}
