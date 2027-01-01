//! Scroll bar delegates own the arrow buttons, repeat timer and listener
//! registrations. The public model remains the sole source of value changes.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    component::COMPONENT,
    laf::{LAF, MANAGER},
    range_controls::{BOUNDED, READ_RANGE, SCROLL as BAR},
    scrollbar_ui as u,
    spinner_ui::ARROW,
    timer::TIMER,
};
const AWT: &str = "java/awt/Component";
const CON: &str = "java/awt/Container";
const DIM: &str = "java/awt/Dimension";
const RECT: &str = "java/awt/Rectangle";
const EVENT: &str = "java/awt/event/MouseEvent";
const CHANGE: &str = "(Ljavax/swing/event/ChangeListener;)V";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const INT: BlockType = BlockType::Result(I);
const ORIENT: &str = "java/awt/ComponentOrientation";
const LAYOUT: &str = "(Ljava/awt/LayoutManager;)V";
const TARGET: &str = "(Ljava/awt/Component;)V";
macro_rules! ops {
    ($l:ident,$class:ident,$m:ident,$c:ident,$receiver:expr) => {
        #[allow(unused_macros)]
        macro_rules! call {
            ($t:expr,$k:expr,$d:expr) => {
                Call(
                    $l.virtual_call($class, &method($t, $k, $d), matches!($t, BOUNDED))?
                        .0,
                )
            };
        }
        #[allow(unused_macros)]
        macro_rules! stat {
            ($t:expr,$k:expr,$d:expr) => {
                Call($l.call($class, &method($t, $k, $d), false)?)
            };
        }
        #[allow(unused_macros)]
        macro_rules! lit {
            ($s:expr) => {
                Call($l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
            };
        }
        #[allow(unused_macros)]
        macro_rules! get {
            ($k:expr,$d:expr) => {
                field(
                    $l.classes.load(u::BASIC)?,
                    read_slot($l, $class, $m, u::BASIC, $k, $d)?,
                    $receiver,
                    &mut $c,
                )
            };
        }
        #[allow(unused_macros)]
        macro_rules! bar {
            () => {
                get!("scrollbar", u::SCROLL)
            };
        }
        #[allow(unused_macros)]
        macro_rules! ctor {
            ($t:expr,$d:expr,$id:expr) => {
                Call(
                    $l.construct($class, &method($t, "<init>", $d), $id, $id)?
                        .context("scroll bar dependency")?,
                )
            };
        }
        #[allow(unused_macros)]
        macro_rules! set {
            ($k:expr,$d:expr,$v:expr) => {
                $c.extend([
                    LocalGet($receiver),
                    cast($l.classes.load(u::BASIC)?),
                    $v,
                    store(
                        $l.classes.load(u::BASIC)?,
                        slot($l, $class, $m, u::BASIC, $k, $d)?,
                    ),
                ])
            };
        }
    };
}
mod keys;
mod layout;
mod listeners;
mod metal;
mod paint;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    if n == u::ACTIONS {
        return keys::bind(l, class, m, c);
    }
    if (n == u::BUTTON && k == "paint")
        || (n == u::METAL && matches!(k, "paintThumb" | "paintTrack"))
    {
        return metal::bind(l, class, m, c);
    }
    if n == u::BUTTON {
        return paint::button(l, class, m, c);
    }
    if u::binding(n) || matches!(k, "installListeners" | "uninstallListeners" | "syncButtons") {
        return listeners::bind(l, class, m, c);
    }
    if k.starts_with("paint") {
        return paint::bind(l, class, m, c);
    }
    if k.ends_with("KeyboardActions") {
        return keys::bind(l, class, m, c);
    }
    let base = l.classes.load(u::BASIC)?;
    ops!(l, class, m, c, 0);
    macro_rules! start {
        () => {
            c.extend([LocalGet(0), cast(base)])
        };
    }
    macro_rules! finish {
        ($key:expr,$ty:expr) => {
            c.push(store(base, slot(l, class, m, u::BASIC, $key, $ty)?))
        };
    }
    macro_rules! metal {
        ($key:expr,$ty:expr) => {
            field(
                class,
                read_slot(l, class, m, u::METAL, $key, $ty)?,
                0,
                &mut c,
            )
        };
    }
    match k {
        "<init>" => {
            if n == u::METAL {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(1),
                    store(class, slot(l, class, m, n, "isFreeStanding", "Z")?),
                ]);
            }
        }
        "createUI" => {
            let id = l.allocate(class, n)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(1),
                ctor!(n, "()V", id),
                LocalGet(1),
            ]);
        }
        "installUI" | "uninstallUI" => {
            set!("scrollbar", u::SCROLL, LocalGet(1));
            let install = k == "installUI";
            if install {
                let rect = l.allocate(class, RECT)?;
                for key in ["thumbRect", "trackRect"] {
                    set!(key, u::RECT, l.new_object(rect));
                }
            }
            for hook in if install {
                [
                    "installDefaults",
                    "installComponents",
                    "installListeners",
                    "installKeyboardActions",
                ]
            } else {
                [
                    "uninstallListeners",
                    "uninstallDefaults",
                    "uninstallComponents",
                    "uninstallKeyboardActions",
                ]
            } {
                c.extend([LocalGet(0), call!(u::BASIC, hook, "()V")]);
            }
            if !install {
                for (key, ty) in [
                    ("thumbRect", u::RECT),
                    ("scrollbar", u::SCROLL),
                    ("incrButton", u::ARROW),
                    ("decrButton", u::ARROW),
                ] {
                    set!(key, ty, RefNull(NULL_REF));
                }
            }
        }
        "installDefaults" if n == u::METAL => {
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(u::BASIC, k, d), false)?.0),
                LocalGet(0),
                cast(class),
            ]);
            get!("scrollBarWidth", "I");
            c.push(store(class, slot(l, class, m, n, "scrollBarWidth", "I")?));
        }
        "installDefaults" => {
            locals.extend([I, PAYLOAD]);
            for (key, prop) in [
                ("scrollBarWidth", "ScrollBar.width"),
                ("incrGap", "ScrollBar.incrementButtonGap"),
                ("decrGap", "ScrollBar.decrementButtonGap"),
            ] {
                c.extend([
                    lit!(prop),
                    stat!(MANAGER, "getInt", "(Ljava/lang/Object;)I"),
                    LocalSet(1),
                ]);
                if key == "scrollBarWidth" {
                    c.extend([
                        LocalGet(1),
                        I32Const(0),
                        I32LeS,
                        If(E),
                        I32Const(16),
                        LocalSet(1),
                        End,
                    ]);
                }
                set!(key, "I", LocalGet(1));
            }
            for (key, size) in [("minimumThumbSize", 8), ("maximumThumbSize", 4096)] {
                let id = l.allocate(class, DIM)?;
                c.extend([
                    lit!(format!("ScrollBar.{key}")),
                    stat!(MANAGER, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    l.new_object(id),
                    LocalTee(2),
                    I32Const(size),
                    I32Const(size),
                    ctor!(DIM, "(II)V", id),
                    End,
                ]);
                set!(key, u::DIM, LocalGet(2));
            }
            start!();
            c.extend([
                lit!("ScrollBar.allowsAbsolutePositioning"),
                stat!(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
            ]);
            finish!("supportsAbsolutePositioning", "Z");
            set!("trackHighlight", "I", I32Const(0));
            let resource = l.classes.load("javax/swing/plaf/UIResource")?;
            bar!();
            c.extend([
                call!(CON, "getLayout", "()Ljava/awt/LayoutManager;"),
                LocalTee(2),
                RefIsNull,
                Call(l.class_mirror(resource).1),
                LocalGet(2),
                call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                I32Or,
                If(E),
            ]);
            bar!();
            c.extend([
                LocalGet(0),
                call!(CON, "setLayout", LAYOUT),
                End,
                LocalGet(0),
                call!(u::BASIC, "configureScrollBarColors", "()V"),
            ]);
            bar!();
            c.extend([
                lit!("ScrollBar.border"),
                stat!(
                    LAF,
                    "installBorder",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                ),
            ]);
            bar!();
            c.extend([
                lit!("opaque"),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                stat!(
                    LAF,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "uninstallDefaults" => {
            bar!();
            c.extend([
                call!(CON, "getLayout", "()Ljava/awt/LayoutManager;"),
                LocalGet(0),
                RefEq,
                If(E),
            ]);
            bar!();
            c.extend([RefNull(NULL_REF), call!(CON, "setLayout", LAYOUT), End]);
            bar!();
            c.push(stat!(LAF, "uninstallBorder", u::INSTALL));
        }
        "configureScrollBarColors" => {
            bar!();
            c.extend([
                lit!("ScrollBar.background"),
                lit!("ScrollBar.foreground"),
                stat!(
                    LAF,
                    "installColors",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;)V"
                ),
            ]);
            for &(key, prop) in u::COLORS {
                start!();
                c.extend([
                    lit!(prop),
                    stat!(MANAGER, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;"),
                ]);
                finish!(key, u::COLOR);
            }
        }
        "installComponents" => {
            for (key, method_name, up, east, west) in [
                ("incrButton", "createIncreaseButton", 5, 3, 7),
                ("decrButton", "createDecreaseButton", 1, 7, 3),
            ] {
                start!();
                c.push(LocalGet(0));
                bar!();
                c.extend([
                    call!(BAR, "getOrientation", "()I"),
                    If(INT),
                    I32Const(up),
                    Else,
                    I32Const(east),
                    I32Const(west),
                ]);
                bar!();
                c.extend([
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!(ORIENT, "isLeftToRight", "()Z"),
                    Select,
                    End,
                    call!(u::BASIC, method_name, u::CREATE),
                ]);
                finish!(key, u::ARROW);
            }
            for key in ["incrButton", "decrButton"] {
                bar!();
                get!(key, u::ARROW);
                c.extend([
                    call!(CON, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
                    Drop,
                ]);
            }
        }
        "uninstallComponents" => {
            for key in ["incrButton", "decrButton"] {
                bar!();
                get!(key, u::ARROW);
                c.push(call!(CON, "remove", TARGET));
            }
        }
        "createIncreaseButton" | "createDecreaseButton" => {
            let id = l.allocate(class, if n == u::METAL { u::BUTTON } else { ARROW })?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(2), LocalGet(1)]);
            if n == u::METAL {
                metal!("scrollBarWidth", "I");
                metal!("isFreeStanding", "Z");
                let key = if k == "createIncreaseButton" {
                    "increaseButton"
                } else {
                    "decreaseButton"
                };
                c.extend([
                    ctor!(u::BUTTON, u::BUTTON_NEW, id),
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    store(class, slot(l, class, m, n, key, u::METAL_BTN)?),
                ]);
            } else {
                c.push(ctor!(ARROW, "(I)V", id));
            }
            c.push(LocalGet(2));
        }
        _ if k.starts_with("create") => {
            let &(_, _, ty) = u::LISTENERS
                .iter()
                .find(|&&(_, key, _)| key == k)
                .context("scroll bar listener factory")?;
            let id = l.allocate(class, ty)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                ctor!(ty, u::INIT, id),
                LocalGet(1),
            ]);
        }
        "getMinimumThumbSize" if n == u::METAL => {
            let id = l.allocate(class, DIM)?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(1)]);
            metal!("scrollBarWidth", "I");
            metal!("scrollBarWidth", "I");
            c.extend([ctor!(DIM, "(II)V", id), LocalGet(1)]);
        }
        "getMinimumThumbSize" => get!("minimumThumbSize", u::DIM),
        "getMaximumThumbSize" => get!("maximumThumbSize", u::DIM),
        "getMaximumSize" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, DIM)?;
            c.extend([
                l.new_object(id),
                LocalTee(2),
                I32Const(i32::MAX),
                I32Const(i32::MAX),
                ctor!(DIM, "(II)V", id),
                LocalGet(2),
            ]);
        }
        "getSupportsAbsolutePositioning" => get!("supportsAbsolutePositioning", "Z"),
        "isThumbRollover" => get!("thumbRollover", "Z"),
        "setThumbRollover" => {
            get!("thumbRollover", "Z");
            c.extend([LocalGet(1), I32Ne, If(E)]);
            set!("thumbRollover", "Z", LocalGet(1));
            bar!();
            c.extend([call!(AWT, "repaint", "()V"), End]);
        }
        "getThumbBounds" => get!("thumbRect", u::RECT),
        "getTrackBounds" => get!("trackRect", u::RECT),
        "setThumbBounds" => {
            get!("thumbRect", u::RECT);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                call!(RECT, "setBounds", u::AREA),
            ]);
            bar!();
            c.extend([
                call!(AWT, "repaint", "()V"),
                LocalGet(0),
                I32Const(0),
                call!(u::BASIC, "setThumbRollover", "(Z)V"),
            ]);
        }
        "addLayoutComponent" | "removeLayoutComponent" => {}
        "minimumLayoutSize" | "preferredLayoutSize" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(
                u::BASIC,
                "getPreferredSize",
                "(Ljavax/swing/JComponent;)Ljava/awt/Dimension;"
            ),
        ]),
        "layoutContainer" => {
            get!("isDragging", "Z");
            c.extend([If(E), Return, End]);
            bar!();
            c.extend([call!(BAR, "getOrientation", "()I"), If(E), LocalGet(0)]);
            bar!();
            c.extend([
                call!(u::BASIC, "layoutVScrollbar", u::BAR),
                Else,
                LocalGet(0),
            ]);
            bar!();
            c.extend([call!(u::BASIC, "layoutHScrollbar", u::BAR), End]);
        }
        "layoutHScrollbar" | "layoutVScrollbar" => return layout::bind(l, class, m, c),
        "scrollByUnit" | "scrollByBlock" => {
            bar!();
            bar!();
            c.extend([call!(BAR, "getValue", "()I"), I64ExtendI32S]);
            bar!();
            c.extend([
                LocalGet(1),
                call!(
                    BAR,
                    if k == "scrollByUnit" {
                        "getUnitIncrement"
                    } else {
                        "getBlockIncrement"
                    },
                    "(I)I"
                ),
                I64ExtendI32S,
                I64Const(1),
                I64Const(-1),
                LocalGet(1),
                I32Const(0),
                I32GtS,
                Select,
                I64Mul,
                I64Add,
                F64ConvertI64S,
                I32TruncSatF64S,
                call!(BAR, "setValue", "(I)V"),
            ]);
        }
        _ => bail!("unknown scroll bar UI operation {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
