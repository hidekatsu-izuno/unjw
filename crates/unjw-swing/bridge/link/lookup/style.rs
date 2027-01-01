//! Protected hooks for LayoutStyle subclasses, with caller-supplied icons.
use super::*;
use unjw_swing::api::{
    component::{ABSTRACT_BUTTON as B, CHECK, LABEL as JL},
    style::{DEFAULT as STYLE, STYLE_TYPE},
};
const ICON: &str = "javax/swing/Icon";
const INSETS: &str = "java/awt/Insets";
pub(crate) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == ICON)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! inset {
        ($key:expr) => {
            field(
                l.classes.load(INSETS)?,
                read_slot(l, class, m, INSETS, $key, "I")?,
                3,
                &mut c,
            )
        };
    }
    if !matches!(k, "<clinit>" | "getInstance") {
        nonnull(0, l, &mut c);
    }
    match k {
        "<clinit>" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, STYLE)?;
            let init = l
                .construct(class, &method(STYLE, "<init>", "()V"), ty, ty)?
                .context("DefaultLayoutStyle constructor")?;
            c.extend([
                l.new_object(ty),
                LocalTee(0),
                Call(init),
                LocalGet(0),
                global(l, class, m, "INSTANCE", STYLE_TYPE)?,
            ]);
        }
        "getInstance" => c.push(global(l, class, m, "INSTANCE", STYLE_TYPE)?),
        "flipDirection" => {
            for (index, reverse) in [(1, 5), (3, 7), (5, 1), (7, 3)] {
                c.extend([
                    LocalGet(1),
                    I32Const(index),
                    I32Eq,
                    If(E),
                    I32Const(reverse),
                    Return,
                    End,
                ]);
            }
            c.push(I32Const(0));
        }
        "isLabelAndNonlabel" => {
            let id = l.classes.load(JL)?;
            c.extend([
                LocalGet(3),
                I32Const(3),
                I32Eq,
                LocalGet(3),
                I32Const(7),
                I32Eq,
                I32Or,
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(id)),
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(id)),
                I32Xor,
                I32And,
            ]);
        }
        "getButtonGap" if d != u::GAP => {
            let pair = d == u::PAIR;
            let pos = if pair { 3 } else { 2 };
            let value = pos + 1;
            c.extend([
                LocalGet(value),
                LocalGet(0),
                LocalGet(1),
                LocalGet(pos),
                call!(STYLE, k, u::GAP),
                I32Sub,
                LocalSet(value),
            ]);
            if pair {
                c.extend([
                    LocalGet(value),
                    I32Const(0),
                    I32GtS,
                    If(E),
                    LocalGet(value),
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(0),
                    LocalGet(pos),
                    call!(STYLE, "flipDirection", "(I)I"),
                    call!(STYLE, k, u::GAP),
                    I32Sub,
                    LocalSet(value),
                    End,
                ]);
            }
            c.extend([
                LocalGet(value),
                I32Const(0),
                LocalGet(value),
                I32Const(0),
                I32GtS,
                Select,
            ]);
        }
        "getIndent" | "getButtonGap" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(JC, "getUIClassID", "()Ljava/lang/String;"),
                LocalTee(3),
                lit!("CheckBoxUI"),
                RefEq,
                LocalGet(3),
                lit!("RadioButtonUI"),
                RefEq,
                I32Or,
                I32Eqz,
                If(E),
                I32Const(0),
                Return,
                End,
            ]);
            if k == "getButtonGap" {
                c.extend([
                    LocalGet(1),
                    call!(B, "isBorderPainted", "()Z"),
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(1),
                    call!(JC, "getBorder", "()Ljavax/swing/border/Border;"),
                ]);
                let res = l.classes.load("javax/swing/plaf/UIResource")?;
                l.type_test(res, &mut c);
                c.extend([
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(1),
                    call!(JC, "getInsets", "()Ljava/awt/Insets;"),
                    LocalTee(3),
                    RefIsNull,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                ]);
                for (pos, key) in [(1, "top"), (3, "right"), (5, "bottom"), (7, "left")] {
                    c.extend([LocalGet(2), I32Const(pos), I32Eq, If(E)]);
                    inset!(key);
                    c.extend([Return, End]);
                }
            } else {
                locals.extend([PAYLOAD, I, I]);
                c.extend([
                    LocalGet(1),
                    call!(JC, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(3),
                    LocalGet(1),
                    call!(B, "getIcon", "()Ljavax/swing/Icon;"),
                    LocalTee(4),
                    RefIsNull,
                    If(E),
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(CHECK)?)),
                    If(BlockType::Result(PAYLOAD)),
                    lit!("CheckBox.icon"),
                    Else,
                    lit!("RadioButton.icon"),
                    End,
                    Call(l.call(
                        class,
                        &method(MANAGER, "getIcon", "(Ljava/lang/Object;)Ljavax/swing/Icon;"),
                        false,
                    )?),
                    LocalSet(4),
                    End,
                    LocalGet(1),
                    call!(
                        B,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                    LocalSet(5),
                    LocalGet(1),
                    call!(B, "getHorizontalAlignment", "()I"),
                    LocalSet(6),
                ]);
                for (pos, key, absolute, ltr, rtl) in
                    [(7, "left", 2, 10, 11), (3, "right", 4, 11, 10)]
                {
                    c.extend([
                        LocalGet(2),
                        I32Const(pos),
                        I32Eq,
                        LocalGet(5),
                        If(BlockType::Result(I)),
                        LocalGet(6),
                        I32Const(absolute),
                        I32Eq,
                        LocalGet(6),
                        I32Const(ltr),
                        I32Eq,
                        I32Or,
                        Else,
                        LocalGet(6),
                        I32Const(rtl),
                        I32Eq,
                        End,
                        I32And,
                        If(E),
                    ]);
                    inset!(key);
                    c.extend([
                        LocalGet(4),
                        call!(ICON, "getIconWidth", "()I"),
                        I32Add,
                        LocalGet(1),
                        call!(B, "getIconTextGap", "()I"),
                        I32Add,
                        Return,
                        End,
                    ]);
                }
            }
            c.push(I32Const(0));
        }
        _ => bail!("unknown layout style method {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
