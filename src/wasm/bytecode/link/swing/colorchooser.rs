mod panels;
use super::*;
use crate::java::classfile::swing::{
    colorchooser::{COLOR_TYPE, MODEL as COLOR_MODEL},
    events::REGISTRY,
    spinner::REG_TYPE,
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if m.class != COLOR_MODEL {
        return panels::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let index = slot(l, class, m, COLOR_MODEL, "selectedColor", COLOR_TYPE)?;
    nonnull(0, l, &mut c);
    match m.name.as_str() {
        "<init>" => {
            let list = slot(l, class, m, COLOR_MODEL, "listenerList", REG_TYPE)?;
            let id = l.allocate(class, REGISTRY)?;
            let init = l
                .construct(class, &method(REGISTRY, "<init>", "()V"), id, id)?
                .context("color selection listeners")?;
            let obj = if m.descriptor == "()V" { 1 } else { 2 };
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(obj),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(obj),
                store(class, list),
                LocalGet(0),
                cast(class),
            ]);
            if obj == 1 {
                let color = l.classes.load("java/awt/Color")?;
                let white = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: "java/awt/Color".into(),
                            name: "white".into(),
                            descriptor: COLOR_TYPE.into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                c.extend([Call(l.initialize(color)), GlobalGet(white)]);
            } else {
                c.push(LocalGet(1));
            }
            c.push(store(class, index));
        }
        "getSelectedColor" => field(class, index, 0, &mut c),
        "setSelectedColor" => {
            c.extend([LocalGet(1), RefIsNull, If(BlockType::Empty), Return, End]);
            field(class, index, 0, &mut c);
            c.extend([
                LocalGet(1),
                Call(
                    l.virtual_call(
                        class,
                        &method("java/awt/Color", "equals", "(Ljava/lang/Object;)Z"),
                        false,
                    )?
                    .0,
                ),
                I32Eqz,
                If(BlockType::Empty),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, index),
                LocalGet(0),
                Call(
                    l.virtual_call(
                        class,
                        &method(COLOR_MODEL, "fireStateChanged", "()V"),
                        false,
                    )?
                    .0,
                ),
                End,
            ]);
        }
        _ => return spinner::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
