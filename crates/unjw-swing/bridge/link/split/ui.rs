#![allow(unused_macros)]
//! Extension points for split pane delegates and the divider.
use super::super::synth::ops as synth_ops;
use super::*;
use unjw_swing::api::split::ui as sp;
const I: ValType = ValType::I32;
const INT: BlockType = BlockType::Result(I);
const OBJ: BlockType = BlockType::Result(PAYLOAD);
const INS: &str = "java/awt/Insets";
const INSETS: &str = "()Ljava/awt/Insets;";
const G: &str = "java/awt/Graphics";
const BUTTON: &str = "javax/swing/JButton";
const MOUSE: &str = "java/awt/event/MouseEvent";
const LOCATION: &str = "(Ljavax/swing/JSplitPane;)I";
macro_rules! ops {
    ($l:ident,$class:ident,$m:ident,$n:ident,$c:ident) => {
        synth_ops!($l, $class, $m, $n, $c);
        macro_rules! read {
            ($owner:expr,$i:expr,$key:expr,$d:expr) => {
                field(
                    $l.classes.load($owner)?,
                    read_slot($l, $class, $m, $owner, $key, $d)?,
                    $i,
                    &mut $c,
                )
            };
        }
        macro_rules! set {
            ($key:expr,$d:expr) => {
                store($class, slot($l, $class, $m, $n, $key, $d)?)
            };
        }
        macro_rules! base {
            ($owner:expr,$key:expr,$d:expr) => {
                Call($l.special_call($class, &method($owner, $key, $d), false)?.0)
            };
        }
        macro_rules! ctor {
            ($owner:expr,$d:expr,$target:expr) => {{
                let parent = $l.classes.load($owner)?;
                Call(
                    $l.construct($class, &method($owner, "<init>", $d), parent, $target)?
                        .context("split pane dependency")?,
                )
            }};
        }
        macro_rules! pane {
            () => {
                get!("splitPane", PANE_TYPE)
            };
        }
        macro_rules! object {
            ($owner:expr,$i:expr,$key:expr) => {
                read!($owner, $i, $key, "I")
            };
        }
    };
}
mod divider;
mod drag;
mod layout;
mod listeners;
mod theme;
pub(super) fn handles(m: &MethodRef) -> bool {
    let k = m.name.as_str();
    let n = m.class.as_str();
    match n {
        DIVIDER => !matches!(
            k,
            "<init>"
                | "getBasicSplitPaneUI"
                | "getDividerSize"
                | "setDividerSize"
                | "getBorder"
                | "setBorder"
                | "getPreferredSize"
                | "getMinimumSize"
        ),
        LAYOUT => {
            !matches!(
                k,
                "addLayoutComponent"
                    | "removeLayoutComponent"
                    | "layoutContainer"
                    | "minimumLayoutSize"
                    | "preferredLayoutSize"
            ) || m.descriptor == ADD
        }
        SYNTH | METAL => k != "createDefaultDivider",
        BASIC => !matches!(
            k,
            "installUI"
                | "uninstallUI"
                | "installDefaults"
                | "uninstallDefaults"
                | "getSplitPane"
                | "getDivider"
                | "createDefaultDivider"
                | "resetToPreferredSizes"
                | "setDividerLocation"
                | "getDividerLocation"
                | "getMinimumDividerLocation"
                | "getMaximumDividerLocation"
                | "getMinimumSize"
                | "getMaximumSize"
                | "getPreferredSize"
        ),
        _ => sp::binding(n),
    }
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if matches!(n, LAYOUT | sp::VERTICAL) {
        return layout::bind(l, class, m);
    }
    if matches!(n, sp::MOUSE | sp::DRAG | sp::DRAG_V)
        || matches!(
            k,
            "mouseEvent"
                | "startDragging"
                | "dragDividerTo"
                | "finishDraggingTo"
                | "prepareForDragging"
        )
    {
        return drag::bind(l, class, m);
    }
    if matches!(
        n,
        DIVIDER | sp::CTX | sp::TOGGLE | sp::BUTTONS | sp::METAL_BUTTONS
    ) {
        return divider::bind(l, class, m);
    }
    if n == SYNTH && k != "createUI" {
        return theme::bind(l, class, m);
    }
    if sp::binding(n)
        || k.ends_with("Listener")
        || k.ends_with("Listeners")
        || k.ends_with("KeyboardActions")
        || matches!(k, "applyProperty" | "focusChanged" | "keyPressed")
    {
        return listeners::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    match k {
        "createUI" => {
            locals.push(PAYLOAD);
            make!(n, 1);
        }
        "getOrientation" => get!("orientation", "I"),
        "setOrientation" => put!("orientation", "I", LocalGet(1)),
        "isContinuousLayout" => get!("continuousLayout", "Z"),
        "setContinuousLayout" => put!("continuousLayout", "Z", LocalGet(1)),
        "getLastDragLocation" => get!("lastDragLocation", "I"),
        "setLastDragLocation" => put!("lastDragLocation", "I", LocalGet(1)),
        "getDividerBorderSize" => c.push(I32Const(1)),
        "getInsets" => c.push(RefNull(NULL_REF)),
        "createDefaultNonContinuousLayoutDivider" => {
            locals.push(PAYLOAD);
            make!("java/awt/Canvas", 1);
        }
        "getNonContinuousLayoutDivider" => get!("nonContinuousLayoutDivider", COMPONENT_TYPE),
        "setNonContinuousLayoutDivider" if d == PUT => c.extend([
            LocalGet(0),
            LocalGet(1),
            I32Const(1),
            call!(BASIC, k, sp::SET_GHOST),
        ]),
        "setNonContinuousLayoutDivider" => {
            locals.push(PAYLOAD);
            put!("rememberPaneSizes", "Z", LocalGet(2));
            get!("nonContinuousLayoutDivider", COMPONENT_TYPE);
            c.extend([
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
            ]);
            pane!();
            c.extend([RefEq, If(EMPTY)]);
            pane!();
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            pane!();
            c.extend([LocalGet(3), call!(CONT, "remove", PUT), End, End, End]);
            put!("nonContinuousLayoutDivider", COMPONENT_TYPE, LocalGet(1));
        }
        "syncDefaults" => {
            for (key, d, method_name) in [
                ("orientation", "I", "getOrientation"),
                ("continuousLayout", "Z", "isContinuousLayout"),
                ("dividerSize", "I", "getDividerSize"),
            ] {
                c.extend([LocalGet(0), cast(class)]);
                pane!();
                c.extend([call!(PANE, method_name, &format!("(){d}")), set!(key, d)]);
            }
        }
        "resetLayoutManager" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, LAYOUT)?;
            c.extend([l.new_object(ty), LocalTee(1), LocalGet(0)]);
            get!("orientation", "I");
            c.extend([I32Eqz, ctor!(LAYOUT, sp::AXIS_INIT, ty)]);
            put!("layoutManager", sp::MANAGER, LocalGet(1));
            pane!();
            c.extend([
                LocalGet(1),
                call!(CONT, "setLayout", SET_LAYOUT),
                LocalGet(1),
                call!(LAYOUT, "updateComponents", "()V"),
            ]);
        }
        "paint" => {
            get!("painted", "Z");
            c.extend([I32Eqz, If(EMPTY)]);
            pane!();
            c.extend([
                call!(PANE, "getDividerLocation", "()I"),
                I32Const(0),
                I32LtS,
                If(EMPTY),
            ]);
            pane!();
            c.push(LocalGet(0));
            pane!();
            c.extend([
                call!(BASIC, "getDividerLocation", LOCATION),
                call!(PANE, "setDividerLocation", "(I)V"),
                End,
                End,
            ]);
            put!("painted", "Z", I32Const(1));
        }
        "finishedPaintingChildren" => {
            pane!();
            c.extend([LocalGet(1), RefEq]);
            get!("lastDragLocation", "I");
            c.extend([I32Const(-1), I32Ne, I32And]);
            get!("continuousLayout", "Z");
            c.extend([I32Eqz, I32And]);
            get!("draggingHW", "Z");
            c.extend([
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(2),
                lit!("SplitPaneDivider.draggingColor"),
                static_call!(
                    laf::MANAGER,
                    "getColor",
                    "(Ljava/lang/Object;)Ljava/awt/Color;"
                ),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
            ]);
            get!("orientation", "I");
            c.push(If(EMPTY));
            for horizontal in [true, false] {
                if !horizontal {
                    c.push(Else);
                }
                c.push(LocalGet(2));
                for x in [true, false] {
                    if horizontal == x {
                        get!("lastDragLocation", "I");
                    } else {
                        c.push(I32Const(0));
                    }
                }
                for x in [true, false] {
                    if horizontal == x {
                        get!("dividerSize", "I");
                    } else {
                        c.extend([
                            LocalGet(1),
                            call!(AWT, if x { "getWidth" } else { "getHeight" }, "()I"),
                        ]);
                    }
                    c.extend([I32Const(1), I32Sub]);
                }
                c.push(call!(G, "fillRect", "(IIII)V"));
            }
            c.extend([End, End]);
        }
        _ => bail!("unsupported split delegate {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
