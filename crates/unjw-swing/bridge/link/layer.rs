//! JLayer keeps its view behind the glass pane. UI painting re-enters the
//! layer once to paint the children, including when an application overrides it.
mod events;
use super::*;
use unjw_swing::api::{
    component::{COMPONENT, PANEL},
    laf as look,
    layer::{INIT, SUPPORT, *},
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const BEANS: &str = "java/beans/PropertyChangeSupport";
const ADD: &str = "(Ljava/awt/Component;Ljava/lang/Object;I)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if k == "getAccessibleContext" {
        return super::accessible::bind(l, class, m);
    }
    if n == CONTROLLER
        || matches!(
            k,
            "<clinit>" | "eventDispatched" | "addNotify" | "removeNotify" | "setLayerEventMask"
        )
    {
        return events::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let next = l.signature(d)?.params.len() as u32 + 1;
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == SCROLL)?.0)
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new{($ty:expr,$id:expr,$sig:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$ty)?;
        let ctor=l.construct(class,&method($ty,"<init>",$sig),ty,ty)?.context("layer dependency")?;
        c.extend([l.new_object(ty),LocalTee($id),$($v,)*Call(ctor)]);
    }};}
    macro_rules! args {
        ($start:expr,$end:expr) => {
            for id in $start..$end {
                c.push(LocalGet(id));
            }
        };
    }
    match (n, k) {
        (_, "<init>") => {
            let base = match n {
                GLASS => PANEL,
                UI => look::UI,
                _ => COMPONENT,
            };
            let ty = l.classes.load(base)?;
            if let Some(init) = l.construct(class, &method(base, k, "()V"), ty, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
            if n == GLASS {
                c.extend([
                    LocalGet(0),
                    I32Const(0),
                    call!(COMPONENT, "setOpaque", "(Z)V"),
                ]);
            } else if n == UI {
                locals.push(PAYLOAD);
                new!(BEANS, 1, "(Ljava/lang/Object;)V", LocalGet(0));
                put!("propertyChangeSupport", SUPPORT, LocalGet(1));
            } else {
                if d != INIT {
                    locals.push(PAYLOAD);
                    new!(UI, next, "()V");
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    call!(LAYER, "createGlassPane", GET_GLASS),
                    call!(LAYER, "setGlassPane", SET_GLASS),
                    LocalGet(0),
                    if d == "()V" {
                        RefNull(NULL_REF)
                    } else {
                        LocalGet(1)
                    },
                    call!(LAYER, "setView", SET_VIEW),
                    LocalGet(0),
                    LocalGet(if d == INIT { 2 } else { next }),
                    call!(LAYER, "setUI", SET_UI),
                ]);
            }
        }
        (LAYER, "getView") => get!("view", T_VIEW),
        (LAYER, "getGlassPane") => get!("glassPane", T_GLASS),
        (LAYER, "getUI") => get!("layerUI", T_UI),
        (LAYER, "getLayerEventMask") => get!("eventMask", "J"),
        (LAYER, "setUI") => {
            put!("layerUI", T_UI, LocalGet(1));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
            ]);
        }
        (LAYER, "createGlassPane") => {
            locals.push(PAYLOAD);
            new!(GLASS, 1, "()V");
            c.push(LocalGet(1));
        }
        (LAYER, "setView" | "setGlassPane") => {
            let glass = k == "setGlassPane";
            let (key, ty) = if glass {
                ("glassPane", T_GLASS)
            } else {
                ("view", T_VIEW)
            };
            locals.extend([PAYLOAD, ValType::I32]);
            get!(key, ty);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY)]);
            if glass {
                c.extend([LocalGet(2), call!(AWT, "isVisible", "()Z"), LocalSet(3)]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(2),
                direct!(CONT, "remove", SET_VIEW),
                End,
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
            ]);
            if glass {
                c.extend([LocalGet(1), LocalGet(3), call!(AWT, "setVisible", "(Z)V")]);
            }
            c.extend([LocalGet(0), LocalGet(1), RefNull(NULL_REF)]);
            if glass {
                c.push(I32Const(0));
            } else {
                c.extend([LocalGet(0), call!(CONT, "getComponentCount", "()I")]);
            }
            c.extend([direct!(CONT, "addImpl", ADD), End]);
            put!(key, ty, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!(key),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", FIRE),
                LocalGet(0),
                call!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                call!(AWT, "repaint", "()V"),
            ]);
        }
        (LAYER, "getBorder" | "setBorder") => {
            get!("view", T_VIEW);
            let ty = l.classes.load(COMPONENT)?;
            l.type_test(ty, &mut c);
            c.push(If(EMPTY));
            get!("view", T_VIEW);
            args!(1, next);
            c.extend([call!(COMPONENT, k, d), Return, End]);
            if k == "getBorder" {
                c.push(RefNull(NULL_REF));
            }
        }
        (LAYER, "addImpl") => exceptions::throw_new_with_message(
            l.exception(Builtin::UnsupportedOperationException),
            lit!(
                "Adding components to JLayer is not supported, use setView() or setGlassPane() instead"
            ),
            &mut c,
        ),
        (LAYER, "setLayout") => {
            c.extend([LocalGet(1), RefIsNull, I32Eqz, If(EMPTY)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                lit!("JLayer.setLayout() not supported"),
                &mut c,
            );
            c.push(End);
        }
        (LAYER, "remove" | "removeAll") => {
            let all = k == "removeAll";
            if !all {
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(EMPTY)]);
            }
            for (key, ty, set, desc) in [
                ("view", T_VIEW, "setView", SET_VIEW),
                ("glassPane", T_GLASS, "setGlassPane", SET_GLASS),
            ] {
                get!(key, ty);
                if all {
                    c.extend([RefIsNull, I32Eqz]);
                } else {
                    c.extend([LocalGet(1), RefEq]);
                }
                c.extend([
                    If(EMPTY),
                    LocalGet(0),
                    RefNull(NULL_REF),
                    call!(LAYER, set, desc),
                ]);
                if !all {
                    c.push(Return);
                }
                c.push(End);
            }
            if !all {
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    direct!(CONT, "remove", SET_VIEW),
                ]);
            }
        }
        (LAYER, "isPaintingOrigin") => c.push(I32Const(1)),
        (LAYER, "isOptimizedDrawingEnabled") => c.push(I32Const(0)),
        (LAYER, "paintComponent" | "paintBorder") => {}
        (LAYER, "paint" | "paintImmediately" | "imageUpdate") => {
            let paint = k == "paint";
            let image = k == "imageUpdate";
            let guard = if paint {
                "isPaintCalling"
            } else if image {
                "isImageUpdateCalling"
            } else {
                "isPaintImmediatelyCalling"
            };
            if image {
                locals.push(ValType::I32);
            }
            get!(guard, "Z");
            c.push(I32Eqz);
            if !paint {
                get!("layerUI", T_UI);
                c.extend([RefIsNull, I32Eqz, I32And]);
            }
            c.push(If(EMPTY));
            put!(guard, "Z", I32Const(1));
            c.extend([
                Block(EMPTY),
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    EMPTY,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
            ]);
            if paint {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    direct!(COMPONENT, "paintComponent", GRAPHICS),
                ]);
            } else {
                get!("layerUI", T_UI);
                args!(1, next);
                c.extend([
                    LocalGet(0),
                    call!(UI, k, if image { UI_IMAGE } else { UI_IMMEDIATE }),
                ]);
                if image {
                    c.push(LocalSet(next));
                }
            }
            c.extend([Br(2), End, Unreachable, End]);
            put!(guard, "Z", I32Const(0));
            c.extend([Throw(exceptions::TAG), End]);
            put!(guard, "Z", I32Const(0));
            if image {
                c.push(LocalGet(next));
            }
            c.extend([Return, End]);
            args!(0, next);
            c.push(direct!(if image { AWT } else { COMPONENT }, k, d));
        }
        (LAYER, "propertyChange" | "updateUI" | "doLayout") => {
            get!("layerUI", T_UI);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!("layerUI", T_UI);
            if k == "propertyChange" {
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(UI, "applyPropertyChange", CHANGE),
                ]);
            } else {
                c.extend([LocalGet(0), call!(UI, k, ONE)]);
            }
            c.push(End);
        }
        (LAYER, _) if k.contains("Scrollable") => {
            get!("view", T_VIEW);
            let ty = l.classes.load(SCROLL)?;
            l.type_test(ty, &mut c);
            c.push(If(EMPTY));
            get!("view", T_VIEW);
            args!(1, next);
            c.extend([call!(SCROLL, k, d), Return, End]);
            match k {
                "getPreferredScrollableViewportSize" => {
                    c.extend([LocalGet(0), call!(AWT, "getPreferredSize", d)])
                }
                "getScrollableUnitIncrement" => c.push(I32Const(1)),
                "getScrollableBlockIncrement" => {
                    nonnull(1, l, &mut c);
                    let r = "java/awt/Rectangle";
                    let ty = l.classes.load(r)?;
                    for key in ["height", "width"] {
                        field(ty, read_slot(l, class, m, r, key, "I")?, 1, &mut c);
                    }
                    c.extend([LocalGet(2), I32Const(1), I32Eq, Select]);
                }
                _ => c.push(I32Const(0)),
            }
        }
        (UI, "paint") => c.extend([
            LocalGet(2),
            LocalGet(1),
            call!(COMPONENT, "paint", GRAPHICS),
        ]),
        (UI, "installUI" | "uninstallUI") => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(
                UI,
                if k == "installUI" {
                    "addPropertyChangeListener"
                } else {
                    "removePropertyChangeListener"
                },
                PCL
            ),
        ]),
        (
            UI,
            "addPropertyChangeListener"
            | "removePropertyChangeListener"
            | "getPropertyChangeListeners"
            | "firePropertyChange",
        ) => {
            get!("propertyChangeSupport", SUPPORT);
            args!(1, next);
            c.push(call!(BEANS, k, d));
        }
        (UI, "updateUI" | "applyPropertyChange") => {}
        (UI, _) if k.starts_with("process") => {}
        (UI, "doLayout") => {
            locals.push(PAYLOAD);
            for (get, d) in [("getView", GET_VIEW), ("getGlassPane", GET_GLASS)] {
                c.extend([
                    LocalGet(1),
                    call!(LAYER, get, d),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(1),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(1),
                    call!(AWT, "getHeight", "()I"),
                    call!(AWT, "setBounds", "(IIII)V"),
                    End,
                ]);
            }
        }
        (
            UI,
            "getPreferredSize"
            | "getMinimumSize"
            | "getMaximumSize"
            | "getBaseline"
            | "getBaselineResizeBehavior",
        ) => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(LAYER, "getView", GET_VIEW),
                LocalTee(next),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(next),
            ]);
            args!(2, next);
            c.extend([
                call!(AWT, k, &d.replacen("Ljavax/swing/JComponent;", "", 1)),
                Return,
                End,
            ]);
            args!(0, next);
            c.push(direct!(look::UI, k, d));
        }
        (UI, "paintImmediately" | "imageUpdate") => {
            c.push(LocalGet(next - 1));
            args!(1, next - 1);
            c.push(call!(
                LAYER,
                k,
                if k == "imageUpdate" { IMAGE } else { "(IIII)V" }
            ));
        }
        (GLASS, "contains") => {
            locals.extend([ValType::I32, PAYLOAD]);
            c.extend([
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(0),
                call!(CONT, "getComponentCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(0),
                LocalGet(3),
                call!(CONT, "getComponent", "(I)Ljava/awt/Component;"),
                LocalTee(4),
                call!(AWT, "isVisible", "()Z"),
                If(EMPTY),
                LocalGet(4),
                LocalGet(1),
                LocalGet(4),
                call!(AWT, "getX", "()I"),
                I32Sub,
                LocalGet(2),
                LocalGet(4),
                call!(AWT, "getY", "()I"),
                I32Sub,
                call!(AWT, "contains", "(II)Z"),
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                End,
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
            c.extend([LocalGet(0), call!(AWT, "isCursorSet", "()Z")]);
            for suffix in ["Mouse", "MouseMotion", "MouseWheel"] {
                let array = format!("[Ljava/awt/event/{suffix}Listener;");
                let ty = l.classes.load(&array)?;
                c.extend([
                    LocalGet(0),
                    call!(AWT, &format!("get{suffix}Listeners"), &format!("(){array}")),
                    cast(ty),
                    ArrayLen,
                    I32Or,
                ]);
            }
            c.extend([
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                direct!(COMPONENT, k, d),
            ]);
        }
        _ => bail!("unknown JLayer operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
