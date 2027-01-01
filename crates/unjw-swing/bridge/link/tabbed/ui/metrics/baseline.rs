//! A single baseline is exposed only if the tabs agree.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    macro_rules! placement {
        () => {{
            pane!();
            c.push(call!(PANE, "getTabPlacement", "()I"));
        }};
    }
    macro_rules! reject {
        () => {
            c.extend([If(EMPTY), I32Const(-1), Return, End])
        };
    }
    match k {
        "getBaselineOffset" if n == METAL => c.push(I32Const(0)),
        "getBaselineOffset" => {
            locals.push(ValType::I32);
            placement!();
            c.extend([
                LocalTee(1),
                I32Const(1),
                I32And,
                If(INT),
                I32Const(1),
                I32Const(-1),
            ]);
            pane!();
            c.extend([
                call!(PANE, "getTabCount", "()I"),
                I32Const(1),
                I32GtS,
                LocalGet(1),
                I32Const(3),
                I32Eq,
                I32Xor,
                Select,
                Else,
            ]);
            get!("maxTabHeight", "I");
            c.extend([I32Const(2), I32RemS, End]);
        }
        "getBaselineResizeBehavior" => {
            let ty =
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::BaselineResizeBehavior);
            let id = l.classes.load_builtin(ty);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(UI, k, &m.descriptor), false)?
                        .0,
                ),
                Drop,
                Call(l.initialize(id)),
            ]);
            placement!();
            c.extend([
                I32Const(3),
                I32Eq,
                If(OBJ),
                GlobalGet(l.object_constant(ty, "CONSTANT_DESCENT").index),
                Else,
                GlobalGet(l.object_constant(ty, "CONSTANT_ASCENT").index),
                End,
            ]);
        }
        "getBaseline" if m.descriptor == "(I)I" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
            pane!();
            c.extend([
                LocalGet(1),
                call!(PANE, "getTabComponentAt", "(I)Ljava/awt/Component;"),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(BASIC, "getBaselineOffset", "()I"),
            ]);
            reject!();
            c.extend([
                LocalGet(2),
                call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(3),
                LocalGet(0),
            ]);
            placement!();
            c.extend([
                LocalGet(1),
                call!(BASIC, "getTabInsets", "(II)Ljava/awt/Insets;"),
                LocalSet(4),
                LocalGet(2),
            ]);
            read!(DIM, 3, "width");
            read!(DIM, 3, "height");
            c.push(call!(AWT, "getBaseline", "(II)I"));
            get!("maxTabHeight", "I");
            read!(INS, 4, "top");
            c.push(I32Sub);
            read!(INS, 4, "bottom");
            c.push(I32Sub);
            read!(DIM, 3, "height");
            c.extend([I32Sub, I32Const(2), I32DivS, I32Add]);
            read!(INS, 4, "top");
            c.extend([
                I32Add,
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(BASIC, "getTextViewForTab", "(I)Ljavax/swing/text/View;"),
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(BASIC, "getFontMetrics", spec::FONT),
                LocalTee(2),
                call!(FM, "getHeight", "()I"),
                LocalSet(5),
                LocalGet(2),
                call!(FM, "getAscent", "()I"),
                LocalSet(6),
                Else,
                LocalGet(2),
            ]);
            for i in 0..=1 {
                c.extend([
                    LocalGet(2),
                    I32Const(i),
                    call!("javax/swing/text/View", "getPreferredSpan", "(I)F"),
                    I32TruncSatF32S,
                ]);
            }
            c.extend([
                LocalTee(5),
                static_call!(html::HTML, "getHTMLBaseline", html::BASELINE),
                LocalTee(6),
                I32Const(0),
                I32LtS,
            ]);
            reject!();
            c.push(End);
            get!("maxTabHeight", "I");
            c.extend([
                I32Const(2),
                I32DivS,
                LocalGet(5),
                I32Const(2),
                I32DivS,
                I32Sub,
                LocalGet(6),
                I32Add,
                LocalGet(0),
                call!(BASIC, "getBaselineOffset", "()I"),
                I32Add,
            ]);
        }
        "getBaseline" => {
            locals.extend([
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
            ]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(
                    l.special_call(class, &method(UI, k, &m.descriptor), false)?
                        .0,
                ),
                Drop,
            ]);
            pane!();
            c.extend([call!(PANE, "getTabCount", "()I"), I32Eqz]);
            reject!();
            placement!();
            c.extend([
                LocalSet(4),
                LocalGet(0),
                cast(class),
                LocalGet(0),
                LocalGet(4),
                call!(BASIC, "calculateMaxTabHeight", "(I)I"),
                set!("maxTabHeight", "I"),
                LocalGet(0),
                I32Const(0),
                call!(BASIC, "getBaseline", "(I)I"),
                LocalTee(5),
                I32Const(-1),
                I32Eq,
            ]);
            reject!();
            c.extend([
                LocalGet(0),
                call!(BASIC, "getFontMetrics", spec::FONT),
                call!(FM, "getHeight", "()I"),
                LocalSet(9),
                LocalGet(0),
                LocalGet(4),
                I32Const(0),
                LocalGet(9),
                call!(BASIC, "calculateTabHeight", "(III)I"),
                LocalSet(10),
                I32Const(1),
                LocalSet(6),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(6),
            ]);
            pane!();
            c.extend([
                call!(PANE, "getTabCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(4),
                I32Const(1),
                I32And,
                If(INT),
                LocalGet(0),
                LocalGet(6),
                call!(BASIC, "getBaseline", "(I)I"),
                LocalGet(5),
                I32Ne,
                Else,
                LocalGet(0),
                LocalGet(4),
                LocalGet(6),
                LocalGet(9),
                call!(BASIC, "calculateTabHeight", "(III)I"),
                LocalGet(10),
                I32Ne,
                End,
            ]);
            reject!();
            c.extend([
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
            ]);
            pane!();
            c.extend([
                call!(CONT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(7),
                LocalGet(0),
                LocalGet(4),
                call!(BASIC, "getTabAreaInsets", spec::GET_INSETS),
                LocalSet(8),
                LocalGet(4),
                I32Const(3),
                I32Eq,
                If(INT),
                LocalGet(3),
            ]);
            for id in [7, 8] {
                read!(INS, id, "bottom");
                c.push(I32Sub);
            }
            get!("maxTabHeight", "I");
            c.extend([I32Sub, Else]);
            read!(INS, 7, "top");
            read!(INS, 8, "top");
            c.extend([I32Add, End, LocalGet(5), I32Add]);
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
