//! Read only the component state needed for the particular border.
use super::*;
pub(super) fn collect<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    n: &str,
    flags: u32,
    painting: bool,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == MODEL)?.0)
        };
    }
    macro_rules! test {
        ($t:expr) => {
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load($t)?)),
            ])
        };
    }
    macro_rules! bit {
        ($bit:expr) => {
            c.extend([
                I32Const($bit),
                I32Mul,
                LocalGet(flags),
                I32Or,
                LocalSet(flags),
            ])
        };
    }
    macro_rules! flag {
        ($t:expr,$k:expr,$bit:expr) => {{
            c.extend([LocalGet(1), call!($t, $k, "()Z")]);
            bit!($bit);
        }};
    }
    macro_rules! parent {
        ($t:expr,$bit:expr) => {{
            c.extend([
                LocalGet(1),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                RefTestNonNull(HeapType::Concrete(l.classes.load($t)?)),
            ]);
            bit!($bit);
        }};
    }
    match n {
        b::BUTTON | b::TOGGLE | b::ROLLOVER | b::ITEM => {
            test!(if n == b::ITEM {
                "javax/swing/JMenuItem"
            } else {
                BUTTON
            });
            c.extend([I32Eqz, If(E), Return, End]);
            for (key, mask) in [
                ("isEnabled", b::ENABLED),
                ("isArmed", b::ARMED),
                ("isPressed", b::PRESSED),
                ("isSelected", b::SELECTED),
                ("isRollover", b::HOVER),
            ] {
                c.extend([
                    LocalGet(1),
                    call!(BUTTON, "getModel", GET_MODEL),
                    call!(MODEL, key, "()Z"),
                ]);
                bit!(mask);
            }
            if n == b::ITEM {
                parent!(BAR, b::TOP);
                test!("javax/swing/JMenu");
                bit!(b::MENU);
            } else {
                parent!(toolbar::BAR, b::IN_TOOLBAR);
                test!(PUSH);
                c.push(If(E));
                flag!(PUSH, "isDefaultButton", b::DEFAULT);
                c.push(End);
            }
        }
        b::TOOLBAR => {
            test!(toolbar::BAR);
            c.push(If(E));
            c.extend([
                LocalGet(1),
                call!(toolbar::BAR, "getOrientation", "()I"),
                I32Eqz,
            ]);
            bit!(b::HORIZONTAL);
            flag!(toolbar::BAR, "isFloatable", b::FLOATABLE);
            c.extend([
                LocalGet(1),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
            ]);
            bit!(b::RTL);
            if painting {
                c.extend([Else, Return]);
            }
            c.push(End);
        }
        b::FLUSH | b::FIELD => {
            flag!(AWT, "isEnabled", b::ENABLED);
            if n == b::FIELD {
                test!(TEXT_COMPONENT);
                c.extend([
                    If(BlockType::Result(I)),
                    LocalGet(1),
                    call!(TEXT_COMPONENT, "isEditable", "()Z"),
                    Else,
                    I32Const(1),
                    End,
                ]);
                bit!(b::EDITABLE);
            }
        }
        b::OPTION => {
            use unjw_swing::api::{component::COMPONENT, laf::MANAGER};
            let key = l
                .string_literal(
                    &"JInternalFrame.messageType"
                        .encode_utf16()
                        .collect::<Vec<_>>(),
                )
                .1;
            let int = l.classes.load("java/lang/Integer")?;
            test!(FRAME);
            c.extend([
                If(E),
                LocalGet(1),
                Call(key),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(flags + 1),
                RefTestNonNull(HeapType::Concrete(int)),
                If(E),
            ]);
            for (message, kind) in [(0, "error"), (2, "warning"), (3, "question")] {
                let attr = format!("OptionPane.{kind}Dialog.border.background");
                c.extend([
                    LocalGet(flags + 1),
                    call!("java/lang/Integer", "intValue", "()I"),
                    I32Const(message),
                    I32Eq,
                    If(E),
                    Call(l.string_literal(&attr.encode_utf16().collect::<Vec<_>>()).1),
                    Call(l.call(
                        class,
                        &method(MANAGER, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;"),
                        false,
                    )?),
                    LocalTee(flags + 2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(flags + 2),
                    call!("java/awt/Color", "getRGB", "()I"),
                    LocalSet(flags),
                    End,
                    End,
                ]);
            }
            c.extend([End, End]);
        }
        b::FRAME => {
            test!(FRAME);
            c.push(If(E));
            flag!(FRAME, "isSelected", b::SELECTED);
            flag!(FRAME, "isResizable", b::RESIZABLE);
            c.push(End);
        }
        b::BAR => {
            test!(BAR);
            c.extend([
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        toolbar::METAL,
                        "doesMenuBarBorderToolBar",
                        "(Ljavax/swing/JMenuBar;)Z",
                    ),
                    false,
                )?),
            ]);
            bit!(b::ADJACENT);
        }
        _ => {}
    }
    Ok(())
}
