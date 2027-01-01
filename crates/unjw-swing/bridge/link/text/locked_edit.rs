use super::*;
use unjw_swing::api::text::locked_event as spec;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($ty:expr,$key:expr,$sig:expr) => {
            Call(l.virtual_call(class, &method($ty, $key, $sig), false)?.0)
        };
    }
    nonnull(0, l, &mut c);
    if k == "wrap" {
        locals.extend([PAYLOAD; 3]);
        let event = l.allocate(class, UNDO_EVENT)?;
        let ctor = l
            .construct(
                class,
                &method(UNDO_EVENT, "<init>", UNDO_INIT),
                event,
                event,
            )?
            .context("undoable edit event")?;
        // This static factory is the only allocation site for the wrapper.
        // Register it so both UndoableEdit and lock callbacks can dispatch.
        let ty = l.allocate(class, spec::WRAPPER)?;
        let wrapper = l
            .construct(class, &method(spec::WRAPPER, "<init>", spec::INIT), ty, ty)?
            .context("undoable document edit")?;
        c.extend([
            LocalGet(1),
            call!(UNDO_EVENT, "getEdit", GET_EDIT),
            LocalTee(2),
            RefTestNonNull(HeapType::Concrete(l.classes.load(EVENT_IMPL)?)),
            I32Eqz,
            If(EMPTY),
            LocalGet(1),
            Return,
            End,
            l.new_object(ty),
            LocalTee(3),
            LocalGet(0),
            LocalGet(2),
            Call(wrapper),
            l.new_object(event),
            LocalTee(4),
            LocalGet(1),
            call!(UNDO_EVENT, "getSource", "()Ljava/lang/Object;"),
            LocalGet(3),
            Call(ctor),
            LocalGet(4),
        ]);
    } else if k == "<init>" {
        let parent = l.classes.load(EVENT_IMPL)?;
        let init = l
            .construct(class, &method(EVENT_IMPL, k, EVENT_INIT), parent, class)?
            .context("document event")?;
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            call!(EVENT_IMPL, "getOffset", "()I"),
            LocalGet(2),
            call!(EVENT_IMPL, "getLength", "()I"),
            LocalGet(2),
            call!(
                EVENT_IMPL,
                "getType",
                "()Ljavax/swing/event/DocumentEvent$EventType;"
            ),
            Call(init),
            LocalGet(0),
            cast(class),
            LocalGet(2),
            store(
                class,
                slot(l, class, m, spec::WRAPPER, "dde", spec::SOURCE)?,
            ),
        ]);
    } else {
        field(
            class,
            read_slot(l, class, m, spec::WRAPPER, "dde", spec::SOURCE)?,
            0,
            &mut c,
        );
        if matches!(k, "lockEdit" | "unlockEdit") {
            c.extend([
                call!(EVENT_IMPL, "getDocument", GET_DOC),
                call!(
                    BASE_DOC,
                    if k == "lockEdit" {
                        "writeLock"
                    } else {
                        "writeUnlock"
                    },
                    "()V"
                ),
            ]);
        } else {
            if m.descriptor == ADD_EDIT {
                c.push(LocalGet(1));
            }
            c.push(call!(EVENT_IMPL, k, &m.descriptor));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
