#![allow(unused_macros)]
//! Basic and Metal tab delegates share the layout calculated by TabLayout.
//! Keep the protected fields on the guest object for subclasses.
use super::super::synth::ops as synth_ops;
use super::*;
use unjw_swing::api::tabbed::ui as spec;
const RECT: &str = "java/awt/Rectangle";
const INS: &str = "java/awt/Insets";
const FM: &str = "java/awt/FontMetrics";
const ICON: &str = "javax/swing/Icon";
const DIM: &str = "java/awt/Dimension";
const INT: BlockType = BlockType::Result(ValType::I32);
const OBJ: BlockType = BlockType::Result(PAYLOAD);
const BOUNDS: &str = "(Ljavax/swing/JTabbedPane;I)Ljava/awt/Rectangle;";
const RUNS: &str = "(Ljavax/swing/JTabbedPane;)I";
const HIT: &str = "(Ljavax/swing/JTabbedPane;II)I";
macro_rules! ops {
    ($l:ident,$class:ident,$m:ident,$n:ident,$c:ident) => {
        synth_ops!($l, $class, $m, $n, $c);
        macro_rules! pane {
            () => {
                field(
                    $l.classes.load(BASIC)?,
                    read_slot($l, $class, $m, BASIC, "tabPane", OWNER)?,
                    0,
                    &mut $c,
                )
            };
        }
        macro_rules! read {
            ($owner:expr,$idx:expr,$key:expr) => {
                field(
                    $l.classes.load($owner)?,
                    read_slot($l, $class, $m, $owner, $key, "I")?,
                    $idx,
                    &mut $c,
                )
            };
        }
        macro_rules! base {
            ($key:expr,$sig:expr) => {
                Call(
                    $l.special_call($class, &method(BASIC, $key, $sig), false)?
                        .0,
                )
            };
        }
        macro_rules! fetch {
            ($key:expr,$sig:expr) => {
                field(
                    $l.classes.load(BASIC)?,
                    read_slot($l, $class, $m, BASIC, $key, $sig)?,
                    0,
                    &mut $c,
                )
            };
        }
        macro_rules! set {
            ($key:expr,$sig:expr) => {
                store($class, slot($l, $class, $m, $n, $key, $sig)?)
            };
        }
        macro_rules! ctor {
            ($owner:expr,$sig:expr) => {{
                let ty = $l.classes.load($owner)?;
                Call(
                    $l.construct($class, &method($owner, "<init>", $sig), ty, ty)?
                        .context("tabbed pane dependency")?,
                )
            }};
        }
        macro_rules! icon {
            ($key:expr) => {
                Call($l.virtual_call($class, &method(ICON, $key, "()I"), true)?.0)
            };
        }
    };
}
mod arrays;
mod events;
mod layout;
mod measured;
mod metrics;
mod navigation;
mod paint;
mod theme;
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if k == "measureLayout" {
        return measured::bind(l, class, m);
    }
    if n == SYNTH && !matches!(k, "<init>" | "createUI") {
        return theme::bind(l, class, m);
    }
    if matches!(n, LAYOUT | spec::METAL_LAYOUT) {
        return layout::bind(l, class, m);
    }
    if spec::binding(n)
        || k.ends_with("Listener")
        || k.ends_with("Listeners")
        || k.ends_with("Components")
        || k.ends_with("Defaults")
        || k.ends_with("KeyboardActions")
        || matches!(
            k,
            "createScrollButton" | "syncSelection" | "mouseTarget" | "releaseTab"
        )
    {
        return events::bind(l, class, m);
    }
    if k.starts_with("paint")
        || matches!(
            k,
            "layoutLabel" | "update" | "getColorForGap" | "shouldFillGap"
        )
    {
        return paint::bind(l, class, m);
    }
    if k.starts_with("calculate")
        || k.contains("Insets")
        || k.starts_with("getBaseline")
        || k.starts_with("getTabLabelShift")
        || matches!(
            k,
            "getTabRunOverlay" | "getIconForTab" | "getTextViewForTab" | "getFontMetrics"
        )
    {
        return metrics::bind(l, class, m);
    }
    if matches!(
        k,
        "applyLayout" | "expandTabRunsArray" | "assureRectsCreated"
    ) {
        return arrays::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    match k {
        "<init>" if matches!(n, METAL | SYNTH) => {
            let parent = l.classes.load(BASIC)?;
            c.extend([
                LocalGet(0),
                Call(
                    l.construct(class, &method(BASIC, "<init>", "()V"), parent, class)?
                        .context("BasicTabbedPaneUI")?,
                ),
            ]);
            if n == METAL {
                put!("minTabWidth", "I", I32Const(40));
            }
        }
        "<init>" => {
            locals.push(PAYLOAD);
            for (key, sig, len) in [("tabRuns", "[I", 10), ("rects", spec::RECTS, 0)] {
                let arr = l.classes.load(sig)?;
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(len),
                    l.new_array(arr),
                    set!(key, sig),
                ]);
            }
            for key in ["selectedRun", "rollover", "focusIndex"] {
                put!(key, "I", I32Const(-1));
            }
            c.extend([LocalGet(0), cast(class)]);
            make!(RECT, 1);
            c.push(set!("calcRect", spec::RECT));
        }
        "createUI" => {
            locals.push(PAYLOAD);
            make!(n, 1);
        }
        "createLayoutManager" => {
            locals.push(PAYLOAD);
            let ml = l.classes.load(spec::METAL_LAYOUT)?;
            pane!();
            c.extend([
                call!(PANE, "getTabLayoutPolicy", "()I"),
                If(OBJ),
                LocalGet(0),
                base!(k, spec::MANAGER),
                Else,
                l.new_object(ml),
                LocalTee(1),
                LocalGet(0),
                ctor!(spec::METAL_LAYOUT, spec::METAL_INIT),
                LocalGet(1),
                End,
            ]);
        }
        "getMinimumSize" | "getMaximumSize" => c.push(RefNull(NULL_REF)),
        "getTabBounds" => {
            c.extend([LocalGet(2), LocalGet(0)]);
            pane!();
            c.extend([
                LocalGet(1),
                call!(BASIC, "getTabBounds", BOUNDS),
                call!(RECT, "setBounds", "(Ljava/awt/Rectangle;)V"),
                LocalGet(2),
            ]);
        }
        "getVisibleComponent" => get!("visibleComponent", CONTENT),
        "setVisibleComponent" => {
            locals.push(PAYLOAD);
            get!("visibleComponent", CONTENT);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                LocalGet(2),
                LocalGet(1),
                RefEq,
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(2),
                I32Const(0),
                call!(AWT, "setVisible", "(Z)V"),
                End,
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                I32Const(1),
                call!(AWT, "setVisible", "(Z)V"),
                End,
            ]);
            put!("visibleComponent", CONTENT, LocalGet(1));
        }
        "getRolloverTab" => get!("rollover", "I"),
        "setRolloverTab" => put!("rollover", "I", LocalGet(1)),
        "getFocusIndex" => get!("focusIndex", "I"),
        "getTabRunIndent" => c.push(I32Const(0)),
        "shouldRotateTabRuns" => c.push(I32Const(i32::from(n == BASIC))),
        "shouldPadTabRun" => {
            fetch!("runCount", "I");
            c.extend([I32Const(1), I32GtS]);
            if n == METAL {
                c.push(LocalGet(2));
                fetch!("runCount", "I");
                c.extend([I32Const(1), I32Sub, I32LtS, I32And]);
            }
        }
        _ => return navigation::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
