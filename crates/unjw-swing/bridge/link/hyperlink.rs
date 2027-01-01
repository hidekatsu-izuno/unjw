//! A dispatch snapshots JComponent.listenerList before invoking application
//! callbacks, so changes during a callback only affect later notifications.
use super::*;
use unjw_swing::api::{
    component::COMPONENT, events::HYPER, hyperlink::LISTENER as HYPERLINK_LISTENER,
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    super::event_dispatch::bind(
        l,
        class,
        m,
        c,
        COMPONENT,
        HYPERLINK_LISTENER,
        HYPER,
        false,
        None,
    )
}
