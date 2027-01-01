//! Collect preferred component dimensions into one integer buffer and
//! apply the bounds calculated by the native button layout policy.
use super::*;
use spec::layout::{PROPS, SIZE, TYPE};
const DIMENSION: &str = "java/awt/Dimension";
const INSETS: &str = "java/awt/Insets";
const ORIENT: &str = "java/awt/ComponentOrientation";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, TYPE, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, TYPE, $k, $d)?),
            ])
        };
    }
    macro_rules! read {
        ($t:expr,$i:expr,$k:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    match key {
        "<init>" => {
            put!("syncAllWidths", "Z", LocalGet(1));
            put!("padding", "I", LocalGet(2));
            put!("centersChildren", "Z", I32Const(1));
            if m.descriptor == "(ZIIZ)V" {
                put!("orientation", "I", LocalGet(3));
                put!("reverseButtons", "Z", LocalGet(4));
            }
        }
        "addLayoutComponent" | "removeLayoutComponent" => {}
        "preferredLayoutSize" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(TYPE, "minimumLayoutSize", SIZE),
        ]),
        "layoutContainer" | "minimumLayoutSize" => {
            let apply = key == "layoutContainer";
            let ints = l.classes.load("[I")?;
            let children = l.classes.load("[Ljava/awt/Component;")?;
            // Locals: children, size buffer, insets, preferred, i, count, w, h.
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT, INT]);
            macro_rules! loop_start {
                () => {
                    c.extend([
                        I32Const(0),
                        LocalSet(6),
                        Block(E),
                        Loop(E),
                        LocalGet(6),
                        LocalGet(7),
                        I32GeU,
                        BrIf(1),
                    ])
                };
            }
            macro_rules! loop_end {
                () => {
                    c.extend([
                        LocalGet(6),
                        I32Const(1),
                        I32Add,
                        LocalSet(6),
                        Br(0),
                        End,
                        End,
                    ])
                };
            }
            macro_rules! child {
                () => {
                    c.extend([LocalGet(2), cast(children), LocalGet(6), ArrayGet(children)])
                };
            }
            macro_rules! address {
                ($n:expr) => {
                    c.extend([
                        LocalGet(3),
                        cast(ints),
                        LocalGet(6),
                        I32Const(4),
                        I32Mul,
                        I32Const($n),
                        I32Add,
                    ])
                };
            }
            if !apply {
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(E)]);
            }
            c.extend([
                LocalGet(1),
                call!(CONT, "getComponents", "()[Ljava/awt/Component;"),
                LocalTee(2),
                cast(children),
                ArrayLen,
                LocalTee(7),
                If(E),
                LocalGet(7),
                I32Const(4),
                I32Mul,
                l.new_array(ints),
                LocalSet(3),
                LocalGet(1),
                call!(CONT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(4),
            ]);
            loop_start!();
            child!();
            c.extend([
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(5),
            ]);
            for (i, k) in [(2, "width"), (3, "height")] {
                address!(i);
                read!(DIMENSION, 5, k);
                c.push(ArraySet(ints));
            }
            loop_end!();
            c.extend([LocalGet(3), cast(ints)]);
            if apply {
                c.extend([LocalGet(1), call!(AWT, "getWidth", "()I")]);
            } else {
                c.push(I32Const(0));
            }
            for k in ["left", "top", "right", "bottom"] {
                read!(INSETS, 4, k);
            }
            if apply {
                c.extend([LocalGet(0), call!(TYPE, "getSyncAllWidths", "()Z")]);
            } else {
                get!("syncAllWidths", "Z");
            }
            get!("padding", "I");
            if apply {
                c.extend([LocalGet(0), call!(TYPE, "getCentersChildren", "()Z")]);
                get!("orientation", "I");
                c.extend([I32Const(2), I32Shl]);
                get!("reverseButtons", "Z");
                c.extend([
                    I32Const(1),
                    I32Shl,
                    I32Or,
                    LocalGet(1),
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!(ORIENT, "isLeftToRight", "()Z"),
                    I32Eqz,
                    I32Or,
                ]);
            } else {
                c.extend([I32Const(1), I32Const(0)]);
            }
            c.extend([
                Call(l.import(Import::SwingOptionPaneLayout)),
                LocalSet(9),
                LocalSet(8),
            ]);
            if apply {
                loop_start!();
                child!();
                for i in 0..4 {
                    address!(i);
                    c.push(ArrayGet(ints));
                }
                c.push(call!(AWT, "setBounds", "(IIII)V"));
                loop_end!();
                c.push(End);
            } else {
                let ty = l.allocate(class, DIMENSION)?;
                let ctor = l
                    .construct(class, &method(DIMENSION, "<init>", "(II)V"), ty, ty)?
                    .context("button layout size")?;
                c.extend([
                    End,
                    End,
                    l.new_object(ty),
                    LocalTee(5),
                    LocalGet(8),
                    LocalGet(9),
                    Call(ctor),
                    LocalGet(5),
                ]);
            }
        }
        _ => {
            let &(_, name, d) = PROPS
                .iter()
                .find(|(suffix, _, _)| key.get(3..) == Some(*suffix))
                .context("button layout property")?;
            if key.starts_with("get") {
                get!(name, d);
            } else {
                put!(name, d, LocalGet(1));
                if key == "setCentersChildren" {
                    put!("orientation", "I", I32Const(0));
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
