//! Dispatch visible runs to the protected text hooks. Tabs advance to
//! the next stop, while carriage returns and line feeds have no advance.
use super::*;
use unjw_swing::api::{highlighter as hl, text::TEXT_COMPONENT};
const CARET: &str = "javax/swing/text/Caret";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let fp = m.descriptor.contains("Ljava/awt/Graphics2D;");
    let draw = if fp {
        tv::wrapped::DRAW_FP_TEXT
    } else {
        DRAW_TEXT
    };
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    // Both signatures have five explicit parameters.
    locals.extend([PAYLOAD, I, I, I, PAYLOAD]);
    c.extend([
        LocalGet(0),
        call!(VIEW, "getContainer", v::HOST),
        LocalSet(6),
    ]);
    if matches!(k, "drawLine" | "paintRange") {
        // 7 selection start, 8 selection end; invisible selection is empty.
        c.extend([
            LocalGet(6),
            call!(TEXT_COMPONENT, "getHighlighter", hl::GET),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(6),
            call!(TEXT_COMPONENT, "getCaret", "()Ljavax/swing/text/Caret;"),
            Call(
                l.virtual_call(class, &method(CARET, "isSelectionVisible", "()Z"), true)?
                    .0,
            ),
            If(EMPTY),
            LocalGet(6),
            call!(TEXT_COMPONENT, "getSelectionStart", "()I"),
            LocalSet(7),
            LocalGet(6),
            call!(TEXT_COMPONENT, "getSelectionEnd", "()I"),
            LocalSet(8),
            End,
            End,
            LocalGet(0),
            call!(VIEW, "getDocument", GET_DOC),
            call!(DOC, "getLength", "()I"),
            LocalTee(9),
            LocalGet(2),
            I32LtS,
            If(EMPTY),
            LocalGet(9),
            LocalSet(2),
            End,
        ]);
        macro_rules! segment {
            ($which:expr,$until:expr) => {
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    LocalGet(1),
                    LocalGet($until),
                    call!(n, $which, draw),
                    LocalSet(4),
                    LocalGet($until),
                    LocalSet(1),
                ])
            };
        }
        c.extend([
            LocalGet(7),
            LocalGet(8),
            I32LtS,
            LocalGet(7),
            LocalGet(2),
            I32LtS,
            I32And,
            LocalGet(8),
            LocalGet(1),
            I32GtS,
            I32And,
            If(EMPTY),
            LocalGet(7),
            LocalGet(1),
            I32GtS,
            If(EMPTY),
        ]);
        segment!("drawUnselectedText", 7);
        c.extend([
            End,
            LocalGet(8),
            LocalGet(2),
            I32GtS,
            If(EMPTY),
            LocalGet(2),
            LocalSet(8),
            End,
        ]);
        segment!("drawSelectedText", 8);
        c.extend([End, LocalGet(1), LocalGet(2), I32LtS, If(EMPTY)]);
        segment!("drawUnselectedText", 2);
        c.push(End);
    } else {
        c.push(LocalGet(1));
        if k == "drawSelectedText" {
            c.extend([
                LocalGet(6),
                call!(TEXT_COMPONENT, "getSelectedTextColor", tv::COLOR),
            ]);
        } else {
            c.extend([
                LocalGet(6),
                call!(AWT, "isEnabled", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(6),
                call!(AWT, "getForeground", tv::COLOR),
                Else,
                LocalGet(6),
                call!(TEXT_COMPONENT, "getDisabledTextColor", tv::COLOR),
                End,
            ]);
        }
        c.extend([
            call!(G, "setColor", "(Ljava/awt/Color;)V"),
            LocalGet(0),
            call!(VIEW, "getDocument", GET_DOC),
            LocalGet(4),
            LocalGet(5),
            LocalGet(4),
            I32Sub,
            call!(DOC, "getText", READ_TEXT),
            LocalSet(6),
        ]);
        // 7 run start, 8 current index, 9 current character (-1 at end).
        c.extend([
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(8),
            LocalGet(6),
            call!(STRING, "length", "()I"),
            I32Eq,
            If(BlockType::Result(I)),
            I32Const(-1),
            Else,
            LocalGet(6),
            LocalGet(8),
            call!(STRING, "charAt", "(I)C"),
            End,
            LocalTee(9),
            I32Const(-1),
            I32Eq,
        ]);
        for code in [9, 10, 13] {
            c.extend([LocalGet(9), I32Const(code), I32Eq, I32Or]);
        }
        c.extend([
            If(EMPTY),
            LocalGet(7),
            LocalGet(8),
            I32LtS,
            If(EMPTY),
            LocalGet(1),
            LocalGet(6),
            LocalGet(7),
            LocalGet(8),
            call!(STRING, "substring", "(II)Ljava/lang/String;"),
            LocalTee(10),
            LocalGet(2),
            LocalGet(3),
            if fp {
                call!(
                    "java/awt/Graphics2D",
                    "drawString",
                    "(Ljava/lang/String;FF)V"
                )
            } else {
                call!(G, "drawString", "(Ljava/lang/String;II)V")
            },
            LocalGet(2),
        ]);
        get!("metrics", METRICS_TYPE);
        c.extend([
            LocalGet(10),
            call!(METRICS, "stringWidth", "(Ljava/lang/String;)I"),
            if fp { F32ConvertI32S } else { Nop },
            if fp { F32Add } else { I32Add },
            LocalSet(2),
            End,
            LocalGet(9),
            I32Const(-1),
            I32Eq,
            BrIf(2),
            LocalGet(9),
            I32Const(9),
            I32Eq,
            If(EMPTY),
            LocalGet(0),
            LocalGet(2),
            if fp { Nop } else { F32ConvertI32S },
            LocalGet(4),
            LocalGet(8),
            I32Add,
            call!(n, "nextTabStop", tv::EXPAND),
            if fp { Nop } else { I32TruncSatF32S },
            LocalSet(2),
            End,
            LocalGet(8),
            I32Const(1),
            I32Add,
            LocalSet(7),
            End,
            LocalGet(8),
            I32Const(1),
            I32Add,
            LocalSet(8),
            Br(0),
            End,
            End,
            LocalGet(2),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
