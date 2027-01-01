//! Basic and Metal slider UI lifecycle. All component and model calls use
//! virtual dispatch, including the factories used by application subclasses.
use super::*;
use unjw_swing::{
    api::{
        button_ui as b,
        component::COMPONENT as JC,
        laf::{self, LAF, MANAGER},
        range_controls::{BOUNDED, READ_RANGE, SLIDER as S},
        slider_labels as labels, slider_ui as u,
        timer::TIMER,
        toolbar::SIZE,
    },
    slider_ui as geom,
};
mod events;
mod geometry;
mod keys;
mod label;
mod mouse;
mod paint;
mod synth;
const UI: &str = u::BASIC;
const AWT: &str = "java/awt/Component";
const RECT: &str = "java/awt/Rectangle";
const INS: &str = "java/awt/Insets";
const DIM: &str = "java/awt/Dimension";
const G: &str = "java/awt/Graphics";
const BOOL: &str = "java/lang/Boolean";
const STR: &str = "java/lang/String";
const INT: &str = "java/lang/Integer";
const ICON: &str = "javax/swing/Icon";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const GET_COLOR: &str = "(Ljava/lang/Object;)Ljava/awt/Color;";
const GET_ICON: &str = "(Ljava/lang/Object;)Ljavax/swing/Icon;";
const GET_INS: &str = "()Ljava/awt/Insets;";
const GET_ORIENT: &str = "()Ljava/awt/ComponentOrientation;";
const ORIENT: &str = "java/awt/ComponentOrientation";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
fn lit<R: Read + Seek>(l: &mut Linker<R>, key: &str) -> W<'static> {
    Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1)
}
fn global<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    name: &str,
    ty: &str,
    write: bool,
) -> Result<W<'static>> {
    let idx = l
        .field(
            class,
            m,
            &FieldRef {
                class: u::METAL.into(),
                name: name.into(),
                descriptor: ty.into(),
            },
            true,
            write,
        )?
        .index;
    Ok(if write {
        GlobalSet(idx)
    } else {
        GlobalGet(idx)
    })
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    if matches!(n, u::synth::UI | u::synth::TRACK_LISTENER) {
        return synth::bind(l, class, m);
    }
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let metal = n == u::METAL;
    let mut c = vec![];
    let mut locals = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    if n == u::TRACK && k != "<init>" {
        return mouse::bind(l, class, m, c);
    }
    if u::binding(n) {
        return events::bind(l, class, m, c);
    }
    if k.starts_with("paint") {
        return paint::bind(l, class, m, c);
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == BOUNDED)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! direct {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(
                l.classes.load(UI)?,
                read_slot(l, class, m, UI, $key, $d)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    macro_rules! init{($o:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
let ty=l.allocate(class,$o)?;let ctor=l.construct(class,&method($o,"<init>",$d),ty,ty)?.context("slider UI dependency")?;
c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    match k {
        "<init>" => {
            if metal {
                let base = l.classes.load(UI)?;
                let init = l
                    .construct(class, &method(UI, k, u::ARG), base, class)?
                    .context("metal slider parent")?;
                c.extend([LocalGet(0), RefNull(NULL_REF), Call(init)]);
                put!("TICK_BUFFER", "I", I32Const(4));
                put!("SLIDER_FILL", "Ljava/lang/String;", lit(l, u::FILL));
            } else {
                put!("leftToRightCache", "Z", I32Const(1));
            }
        }
        "createUI" => {
            locals.push(PAYLOAD);
            if metal {
                init!(n, 1, "()V");
            } else {
                init!(n, 1, u::ARG, LocalGet(0));
            }
            c.push(LocalGet(1));
        }
        "installUI" if metal => {
            locals.push(I);
            for (key, name, default) in [
                ("trackWidth", "Slider.trackWidth", 7),
                ("tickLength", "Slider.majorTickLength", 6),
            ] {
                c.extend([
                    lit(l, name),
                    stat!(MANAGER, "getInt", "(Ljava/lang/Object;)I"),
                    LocalTee(2),
                    I32Eqz,
                    If(E),
                    I32Const(default),
                    LocalSet(2),
                    End,
                    LocalGet(2),
                    global(l, class, m, key, "I", true)?,
                ]);
            }
            put!("safeLength", "I", LocalGet(2));
            for (key, name) in [
                ("horizThumbIcon", "Slider.horizontalThumbIcon"),
                ("vertThumbIcon", "Slider.verticalThumbIcon"),
            ] {
                c.extend([
                    lit(l, name),
                    stat!(MANAGER, "getIcon", GET_ICON),
                    global(l, class, m, key, "Ljavax/swing/Icon;", true)?,
                ]);
            }
            c.extend([LocalGet(0), LocalGet(1), direct!(UI, k, d)]);
            for (key, name) in [
                ("thumbColor", "Slider.thumb"),
                ("highlightColor", "Slider.highlight"),
                ("darkShadowColor", "Slider.darkShadow"),
            ] {
                c.extend([
                    lit(l, name),
                    stat!(MANAGER, "getColor", GET_COLOR),
                    global(l, class, m, key, u::COLOR, true)?,
                ]);
            }
            get!("scrollListener", u::SCROLL_REF);
            c.extend([
                I32Const(0),
                call!(u::SCROLL, "setScrollByBlock", "(Z)V"),
                LocalGet(0),
                call!(n, "prepareFilledSliderField", "()V"),
            ]);
        }
        "prepareFilledSliderField" => {
            locals.push(PAYLOAD);
            get!("slider", u::SLIDER);
            c.extend([
                lit(l, u::FILL),
                call!(JC, "getClientProperty", GET),
                LocalSet(1),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(I)),
                stat!(
                    laf::METAL,
                    "getCurrentTheme",
                    "()Ljavax/swing/plaf/metal/MetalTheme;"
                ),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("javax/swing/plaf/metal/OceanTheme")?,
                )),
                Else,
                LocalGet(1),
                call!(BOOL, "booleanValue", "()Z"),
                End,
                store(class, slot(l, class, m, n, "filledSlider", "Z")?),
            ]);
        }
        "installUI" => {
            locals.extend([PAYLOAD; 2]);
            put!("slider", u::SLIDER, LocalGet(1));
            put!("isDragging", "Z", I32Const(0));
            c.extend([
                LocalGet(1),
                LocalGet(1),
                call!(AWT, "isEnabled", "()Z"),
                call!(S, "setEnabled", "(Z)V"),
                LocalGet(1),
                lit(l, "opaque"),
                I32Const(1),
                stat!(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
                stat!(
                    LAF,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);
            for (key, factory, ty, _) in u::EVENTS {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(UI, factory, &format!("({}){ty}", u::SLIDER)),
                    LocalSet(2),
                ]);
                put!(key, ty, LocalGet(2));
            }
            for op in [
                "installDefaults",
                "installListeners",
                "installKeyboardActions",
            ] {
                c.extend([LocalGet(0), LocalGet(1), call!(UI, op, u::ARG)]);
            }
            get!("scrollListener", u::SCROLL_REF);
            c.push(LocalSet(3));
            init!(
                TIMER,
                2,
                "(ILjava/awt/event/ActionListener;)V",
                I32Const(100),
                LocalGet(3)
            );
            put!("scrollTimer", u::TIMER, LocalGet(2));
            c.extend([
                LocalGet(2),
                I32Const(300),
                call!(TIMER, "setInitialDelay", "(I)V"),
                LocalGet(1),
                call!(JC, "getInsets", GET_INS),
                LocalSet(2),
            ]);
            put!("insetCache", u::INSETS, LocalGet(2));
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                call!(AWT, "getComponentOrientation", GET_ORIENT),
                call!(ORIENT, "isLeftToRight", "()Z"),
                store(class, slot(l, class, m, n, "leftToRightCache", "Z")?),
            ]);
            for key in u::REGIONS {
                init!(RECT, 2, "()V");
                put!(key, u::RECT, LocalGet(2));
            }
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                call!(S, "getValue", "()I"),
                store(class, slot(l, class, m, n, "lastValue", "I")?),
                LocalGet(0),
                call!(UI, "calculateGeometry", "()V"),
            ]);
        }
        "uninstallUI" => {
            get!("slider", u::SLIDER);
            c.extend([LocalGet(1), RefEq, I32Eqz, If(E)]);
            let ty = "java/awt/IllegalComponentStateException";
            let id = l.allocate(class, ty)?;
            let init = l
                .construct(class, &method(ty, "<init>", "()V"), id, id)?
                .context("slider uninstall")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(2),
                Call(init),
                LocalGet(2),
                Throw(exceptions::TAG),
                End,
            ]);
            get!("scrollTimer", u::TIMER);
            c.push(call!(TIMER, "stop", "()V"));
            put!("scrollTimer", u::TIMER, RefNull(NULL_REF));
            for op in [
                "uninstallDefaults",
                "uninstallListeners",
                "uninstallKeyboardActions",
            ] {
                c.extend([LocalGet(0), LocalGet(1), call!(UI, op, u::ARG)]);
            }
            put!("insetCache", u::INSETS, RefNull(NULL_REF));
            put!("leftToRightCache", "Z", I32Const(1));
            for key in u::REGIONS {
                put!(key, u::RECT, RefNull(NULL_REF));
            }
            for (key, _, ty, _) in u::EVENTS {
                put!(key, ty, RefNull(NULL_REF));
            }
            put!("slider", u::SLIDER, RefNull(NULL_REF));
        }
        "installDefaults" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(1),lit(l,"Slider.border"),stat!(LAF,"installBorder","(Ljavax/swing/JComponent;Ljava/lang/String;)V"),LocalGet(1),lit(l,"Slider.background"),lit(l,"Slider.foreground"),lit(l,"Slider.font"),stat!(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")]);
            for key in ["highlight", "shadow", "focus"] {
                c.extend([
                    lit(l, &format!("Slider.{key}")),
                    stat!(MANAGER, "getColor", GET_COLOR),
                    LocalSet(2),
                ]);
                put!(&format!("{key}Color"), u::COLOR, LocalGet(2));
            }
            c.extend([
                lit(l, "Slider.focusInsets"),
                stat!(MANAGER, "get", GET),
                LocalTee(2),
                RefIsNull,
                If(E),
            ]);
            init!(
                "javax/swing/plaf/InsetsUIResource",
                2,
                "(IIII)V",
                I32Const(2),
                I32Const(2),
                I32Const(2),
                I32Const(2)
            );
            c.push(End);
            put!("focusInsets", u::INSETS, LocalGet(2));
        }
        "uninstallDefaults" => {
            c.extend([LocalGet(1), stat!(LAF, "uninstallBorder", b::UI_ARG)]);
            put!("focusInsets", u::INSETS, RefNull(NULL_REF));
        }
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            let prefix = if add { "add" } else { "remove" };
            for (i, kind, ty) in [
                (0, "Mouse", "(Ljava/awt/event/MouseListener;)V"),
                (0, "MouseMotion", "(Ljava/awt/event/MouseMotionListener;)V"),
                (3, "Focus", "(Ljava/awt/event/FocusListener;)V"),
                (2, "Component", "(Ljava/awt/event/ComponentListener;)V"),
                (
                    5,
                    "PropertyChange",
                    "(Ljava/beans/PropertyChangeListener;)V",
                ),
                (1, "Change", "(Ljavax/swing/event/ChangeListener;)V"),
            ] {
                c.push(LocalGet(1));
                if i == 1 {
                    c.push(call!(S, "getModel", READ_RANGE));
                }
                let (key, _, field_ty, _) = u::EVENTS[i];
                get!(key, field_ty);
                c.push(call!(
                    if i == 1 { BOUNDED } else { AWT },
                    &format!("{prefix}{kind}Listener"),
                    ty
                ));
            }
            if !add {
                put!("handler", u::HANDLER, RefNull(NULL_REF));
            }
        }
        _ if k.starts_with("create") => {
            let (_, _, _, ty) = u::EVENTS
                .iter()
                .copied()
                .find(|entry| entry.1 == k)
                .context("slider listener factory")?;
            locals.push(PAYLOAD);
            if metal {
                init!(u::METAL_PROP, 2, u::METAL_INIT, LocalGet(0));
            } else if ty == u::SHARED {
                get!("handler", u::HANDLER);
                c.extend([LocalTee(2), RefIsNull, If(E)]);
                init!(ty, 2, u::INIT, LocalGet(0));
                put!("handler", u::HANDLER, LocalGet(2));
                c.push(End);
            } else {
                init!(ty, 2, u::INIT, LocalGet(0));
            }
            c.push(LocalGet(2));
        }
        "getShadowColor" => get!("shadowColor", u::COLOR),
        "getFocusColor" => get!("focusColor", u::COLOR),
        "getHighlightColor" => get!("highlightColor", u::COLOR),
        "isDragging" => get!("isDragging", "Z"),
        "installKeyboardActions" | "uninstallKeyboardActions" => return keys::bind(l, class, m, c),
        _ if (k.starts_with("get") && k.ends_with("Label"))
            || matches!(
                k,
                "getLowestValue"
                    | "getHighestValue"
                    | "labelsHaveSameBaselines"
                    | "getBaseline"
                    | "getBaselineResizeBehavior"
            ) =>
        {
            return label::bind(l, class, m, c);
        }
        _ => return geometry::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
