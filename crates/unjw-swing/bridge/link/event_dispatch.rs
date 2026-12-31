//! Dispatch a snapshot from EventListenerList. Some sources pass an event
//! to the fire method, others create one only when listeners are present.
use super::*;
use unjw_swing::api::{
    component_events::{LISTENER_TYPE, LISTENERS},
    events::REGISTRY,
};
const EMPTY: BlockType = BlockType::Empty;
#[allow(clippy::too_many_arguments)]
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
    source: &str,
    listener: &str,
    ty: &str,
    create_event: bool,
    cache: Option<&str>,
) -> Result<Body> {
    let mut locals = vec![];
    let key = m.name.as_str();
    let sig = format!("(L{ty};)V");
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    let id = l.classes.load(listener)?;
    field(
        class,
        slot(l, class, m, source, "listenerList", LISTENER_TYPE)?,
        0,
        &mut c,
    );
    c.push(Call(l.class_mirror(id).1));
    if key.starts_with("get") || key.starts_with("fire") {
        c.push(call!(REGISTRY, "getListeners", LISTENERS));
        if let Some(suffix) = key.strip_prefix("fire") {
            let send = format!("{}{}", suffix[..1].to_ascii_lowercase(), &suffix[1..]);
            if create_event {
                locals.push(PAYLOAD);
                c.extend([
                    LocalTee(2),
                    Call(l.call(
                        class,
                        &method(
                            "java/lang/reflect/Array",
                            "getLength",
                            "(Ljava/lang/Object;)I",
                        ),
                        false,
                    )?),
                    I32Eqz,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                ]);
                locals.push(PAYLOAD);
                let id = l.allocate(class, ty)?;
                let init = l
                    .construct(
                        class,
                        &method(ty, "<init>", "(Ljava/lang/Object;)V"),
                        id,
                        id,
                    )?
                    .context("Swing listener event")?;
                let cache = cache
                    .map(|name| slot(l, class, m, &m.class, name, &format!("L{ty};")))
                    .transpose()?;
                if let Some(index) = cache {
                    field(class, index, 0, &mut c);
                    c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
                }
                c.extend([l.new_object(id), LocalTee(1), LocalGet(0), Call(init)]);
                if let Some(index) = cache {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        store(class, index),
                        End,
                    ]);
                }
            }
            let reflect = "java/lang/reflect/Array";
            c.extend([
                LocalGet(1),
                RefFunc(l.call(
                    class,
                    &method(reflect, "getLength", "(Ljava/lang/Object;)I"),
                    false,
                )?),
                RefFunc(l.call(
                    class,
                    &method(reflect, "get", "(Ljava/lang/Object;I)Ljava/lang/Object;"),
                    false,
                )?),
                RefFunc(
                    l.virtual_call(class, &method(listener, &send, &sig), true)?
                        .0,
                ),
            ]);
            if m.class == unjw_swing::api::combo::BOX && key == "firePopupMenuWillBecomeVisible" {
                let index = slot(l, class, m, &m.class, "preparingPopup", "Z")?;
                c.extend([
                    LocalGet(0),
                    I32Const(index as i32),
                    Call(l.import(Import::SwingComboOpening)),
                ]);
            } else {
                c.push(Call(l.import(Import::SwingMenuDispatch)));
            }
        }
    } else {
        let op = if key.starts_with("add") {
            "add"
        } else {
            "remove"
        };
        c.extend([
            LocalGet(1),
            call!(
                REGISTRY,
                op,
                "(Ljava/lang/Class;Ljava/util/EventListener;)V"
            ),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
