//! Listener factories, listener lifetimes and layout invalidation.
use super::*;
use unjw_swing::api::jlist::{
    BASIC as B, delegate as spec,
    input::events::{CTOR, OWNER},
};
const CHANGE: &str = "java/beans/PropertyChangeEvent";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let owner = m.class.as_str();
    match k {
        "getRowHeight"
        | "convertRowToY"
        | "convertYToRow"
        | "maybeUpdateLayoutState"
        | "updateLayoutState" => return super::layout::bind(l, class, m),
        "paint" | "paintCell" | "getBaseline" | "getBaselineResizeBehavior" => {
            return super::paint::bind(l, class, m);
        }
        _ => {}
    }
    let mut c = vec![];
    let mut locals = vec![];
    let basic = l.classes.load(B)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, MODEL_API | jl::SEL),
                )?
                .0,
            )
        };
    }
    macro_rules! get {
        ($id:expr,$name:expr,$d:expr) => {
            field(basic, read_slot(l, class, m, B, $name, $d)?, $id, &mut c)
        };
    }
    macro_rules! put {
        ($id:expr,$name:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet($id),
                cast(basic),
                $v,
                store(basic, slot(l, class, m, B, $name, $d)?),
            ])
        };
    }
    macro_rules! dirty {
        ($n:expr) => {{
            c.extend([LocalGet(2), cast(basic)]);
            get!(2, "updateLayoutStateNeeded", "I");
            c.extend([
                I32Const($n),
                I32Or,
                store(basic, slot(l, class, m, B, "updateLayoutStateNeeded", "I")?),
            ]);
        }};
    }
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    match k {
        "createUI" => {
            let id = l.allocate(class, B)?;
            let init = l
                .construct(class, &method(B, "<init>", "()V"), id, id)?
                .context("list UI")?;
            c.extend([l.new_object(id), LocalTee(0), Call(init), LocalGet(0)]);
        }
        "installModelListeners" | "uninstallModelListeners" => {
            let add = k == "installModelListeners";
            let prefix = if add { "add" } else { "remove" };
            locals.extend([PAYLOAD, PAYLOAD]);
            get!(0, "list", jl::LTYPE);
            c.push(LocalSet(1));
            for (handler, name, suffix, ty) in spec::OBSERVERS {
                let d = format!("L{ty};");
                if add {
                    c.extend([
                        LocalGet(0),
                        call!(B, &format!("create{suffix}"), &format!("(){d}")),
                        LocalSet(2),
                    ]);
                    put!(0, name, &d, LocalGet(2));
                }
                get!(0, name, &d);
                c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY), LocalGet(1)]);
                let target = match handler {
                    spec::DATA => {
                        c.push(call!(WIDGET, "getModel", READ_MODEL));
                        MODEL_API
                    }
                    spec::SELECT => {
                        c.push(call!(WIDGET, "getSelectionModel", jl::READ_SEL));
                        jl::SEL
                    }
                    _ => AWT,
                };
                c.extend([
                    LocalGet(2),
                    call!(target, &format!("{prefix}{suffix}"), &format!("({d})V")),
                    End,
                ]);
                if !add {
                    put!(0, name, &d, RefNull(NULL_REF));
                }
            }
        }
        "<init>" => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, owner, "this$0", OWNER)?),
            ]);
        }
        _ if owner == B => {
            let handler = spec::OBSERVERS
                .iter()
                .find(|s| k.strip_prefix("create") == Some(s.2))
                .context("list listener")?
                .0;
            let id = l.allocate(class, handler)?;
            let init = l
                .construct(class, &method(handler, "<init>", CTOR), id, id)?
                .context("list listener constructor")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                Call(init),
                LocalGet(1),
            ]);
        }
        _ => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            field(
                class,
                read_slot(l, class, m, owner, "this$0", OWNER)?,
                0,
                &mut c,
            );
            c.push(LocalSet(2));
            get!(2, "list", jl::LTYPE);
            c.extend([LocalTee(3), RefIsNull, If(EMPTY), Return, End]);
            match owner {
                spec::DATA => {
                    dirty!(1);
                    get!(2, "handler", jl::HANDLER_TYPE);
                    c.extend([LocalGet(1), call!(jl::HANDLER, k, &m.descriptor)]);
                }
                spec::SELECT => {
                    let event = "javax/swing/event/ListSelectionEvent";
                    c.extend([
                        LocalGet(2),
                        call!(B, "maybeUpdateLayoutState", "()V"),
                        LocalGet(3),
                        LocalGet(1),
                        call!(event, "getFirstIndex", "()I"),
                        LocalGet(1),
                        call!(event, "getLastIndex", "()I"),
                        call!(WIDGET, "getCellBounds", "(II)Ljava/awt/Rectangle;"),
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(3),
                        LocalGet(4),
                        call!(COMPONENT, "repaint", "(Ljava/awt/Rectangle;)V"),
                        End,
                    ]);
                }
                _ => {
                    c.extend([
                        LocalGet(1),
                        call!(CHANGE, "getPropertyName", "()Ljava/lang/String;"),
                        LocalSet(4),
                    ]);
                    for (i, key) in spec::DIRTY
                        .into_iter()
                        .chain([
                            "layoutOrientation",
                            "visibleRowCount",
                            "componentOrientation",
                            "border",
                        ])
                        .enumerate()
                    {
                        c.extend([
                            Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1),
                            LocalGet(4),
                            call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                            If(EMPTY),
                        ]);
                        dirty!(1 << i);
                        if i < 2 {
                            let (_, name, suffix, ty) = spec::OBSERVERS[i];
                            let d = format!("L{ty};");
                            get!(2, name, &d);
                            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                            for (getter, prefix) in
                                [("getOldValue", "remove"), ("getNewValue", "add")]
                            {
                                c.extend([
                                    LocalGet(1),
                                    call!(CHANGE, getter, "()Ljava/lang/Object;"),
                                    LocalTee(5),
                                    RefIsNull,
                                    I32Eqz,
                                    If(EMPTY),
                                    LocalGet(5),
                                ]);
                                get!(2, name, &d);
                                let target = if i == 0 { MODEL_API } else { jl::SEL };
                                c.extend([
                                    call!(target, &format!("{prefix}{suffix}"), &format!("({d})V")),
                                    End,
                                ]);
                            }
                            c.push(End);
                        }
                        if key == "componentOrientation" {
                            get!(2, "handler", jl::HANDLER_TYPE);
                            c.extend([LocalGet(1), call!(jl::HANDLER, k, &m.descriptor)]);
                        }
                        c.extend([
                            LocalGet(3),
                            call!(COMPONENT, "revalidate", "()V"),
                            LocalGet(3),
                            call!(AWT, "repaint", "()V"),
                            Return,
                            End,
                        ]);
                    }
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
