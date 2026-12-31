use super::*;
use crate::java::classfile::swing::editor::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    if m.class == UNSUPPORTED {
        let base = l.classes.load("java/lang/Exception")?;
        let init = l
            .construct(
                class,
                &method("java/lang/Exception", "<init>", &m.descriptor),
                base,
                class,
            )?
            .context("look and feel exception")?;
        c.extend([LocalGet(0), LocalGet(1), Call(init)]);
    } else {
        match m.name.as_str() {
            "<init>" => super::component_events::initialize(l, class, m, &mut c, "listenerList")?,
            "isCellEditable" | "shouldSelectCell" => c.push(I32Const(1)),
            "stopCellEditing" | "cancelCellEditing" => {
                let stop = m.name == "stopCellEditing";
                let notify = if stop {
                    "fireEditingStopped"
                } else {
                    "fireEditingCanceled"
                };
                c.extend([
                    LocalGet(0),
                    Call(
                        l.virtual_call(class, &method(EDITOR_BASE, notify, "()V"), false)?
                            .0,
                    ),
                ]);
                if stop {
                    c.push(I32Const(1));
                }
            }
            _ => {
                return super::event_dispatch::bind(
                    l,
                    class,
                    m,
                    c,
                    EDITOR_BASE,
                    "javax/swing/event/CellEditorListener",
                    "javax/swing/event/ChangeEvent",
                    true,
                    Some("changeEvent"),
                );
            }
        }
    }
    c.push(End);
    Ok(Body::new(vec![], c))
}
