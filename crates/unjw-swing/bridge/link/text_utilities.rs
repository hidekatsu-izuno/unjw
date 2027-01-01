//! Utilities delegates locale-sensitive boundaries to the guest BreakIterator
//! and visual positions to the text component's actual UI delegate.
use super::*;
use unjw_swing::api::{
    text::{BAD, DOC, ELEMENT, GET_DOC, GET_LINE, GET_ROOT, READ, SEGMENT, TEXT_COMPONENT},
    text_utilities::{BOUNDARY, FLOAT_OFFSET, MEASURE, OFFSET, PARAGRAPH, POSITION, UTILS, VIEW},
    text_views::TAB,
};
mod tabs;
mod words;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const F: ValType = ValType::F32;
const D: ValType = ValType::F64;
const R: &str = "java/awt/geom/Rectangle2D";
const STR: &str = "java/lang/String";
const BREAK: &str = "java/text/BreakIterator";
pub(super) fn bind<Rd: Read + Seek>(l: &mut Linker<Rd>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == DOC)?.0)
        };
    }
    match k {
        "<init>" => nonnull(0, l, &mut c),
        "modelToView2D" => {
            use unjw_swing::api::{
                caret::BIAS_TYPE, highlighter::GET_TEXT_UI, jlist::BIAS, laf::TEXT_DELEGATE,
            };
            nonnull(0, l, &mut c);
            let ty = l.classes.load(BIAS)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: BIAS.into(),
                        name: "Forward".into(),
                        descriptor: BIAS_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([LocalGet(0),call!(TEXT_COMPONENT,"getUI",GET_TEXT_UI),LocalGet(0),LocalGet(1),Call(l.initialize(ty)),GlobalGet(index),
                call!(TEXT_DELEGATE,k,"(Ljavax/swing/text/JTextComponent;ILjavax/swing/text/Position$Bias;)Ljava/awt/geom/Rectangle2D;")]);
        }
        "getRowStart" | "getRowEnd" | "getPositionAbove" | "getPositionBelow" => {
            let step = k.starts_with("getPosition");
            let down = matches!(k, "getRowEnd" | "getPositionBelow");
            let fp = k == "getRowEnd" || d.ends_with("IF)I");
            let mut cur = 2;
            if step {
                cur += 1;
            }
            let limit = cur + 1;
            let rect = cur + 2;
            let y = cur + 3;
            let best = cur + 4;
            let span = cur + 5;
            locals.extend([I, I, PAYLOAD, D, D, D]);
            let view = if fp {
                call!(TEXT_COMPONENT, "modelToView2D", VIEW)
            } else {
                call!(TEXT_COMPONENT, "modelToView", "(I)Ljava/awt/Rectangle;")
            };
            c.extend([LocalGet(0), LocalGet(1)]);
            if step {
                c.extend([
                    Call(l.call(
                        class,
                        &method(
                            UTILS,
                            if down { "getRowEnd" } else { "getRowStart" },
                            POSITION,
                        ),
                        false,
                    )?),
                    I32Const(if down { 1 } else { -1 }),
                    I32Add,
                    LocalTee(cur),
                    I32Const(0),
                    if down { I32LeS } else { I32LtS },
                    If(E),
                    I32Const(-1),
                    Return,
                    End,
                    F64Const((i32::MAX as f64).into()),
                    LocalSet(best),
                ]);
            } else {
                c.extend([LocalSet(cur), Drop]);
            }
            if down {
                c.extend([
                    LocalGet(0),
                    call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                    call!(DOC, "getLength", "()I"),
                    LocalSet(limit),
                ]);
                if step {
                    c.extend([
                        LocalGet(cur),
                        LocalGet(limit),
                        I32GtS,
                        If(E),
                        LocalGet(1),
                        Return,
                        End,
                    ]);
                }
            }
            c.extend([
                LocalGet(0),
                LocalGet(cur),
                view.clone(),
                LocalTee(rect),
                RefIsNull,
                If(E),
                I32Const(-1),
                Return,
                End,
                LocalGet(rect),
                call!(R, "getY", "()D"),
                LocalSet(y),
                Block(E),
                Loop(E),
                LocalGet(rect),
                call!(R, "getY", "()D"),
                LocalGet(y),
                F64Ne,
                BrIf(1),
            ]);
            if step {
                c.extend([
                    LocalGet(rect),
                    call!(R, "getX", "()D"),
                    LocalGet(2),
                    if fp { F64PromoteF32 } else { F64ConvertI32S },
                    F64Sub,
                    F64Abs,
                    LocalTee(span),
                    LocalGet(best),
                    F64Lt,
                    If(E),
                    LocalGet(span),
                    LocalSet(best),
                ]);
            } else {
                c.extend([
                    LocalGet(rect),
                    call!(R, "getHeight", "()D"),
                    F64Const(0.0.into()),
                    F64Ne,
                    If(E),
                ]);
            }
            c.extend([
                LocalGet(cur),
                LocalSet(1),
                End,
                LocalGet(cur),
                I32Const(if down { 1 } else { -1 }),
                I32Add,
                LocalTee(cur),
                LocalGet(limit),
                if down { I32GtS } else { I32LtS },
                BrIf(1),
                LocalGet(0),
                LocalGet(cur),
                view,
                LocalTee(rect),
                RefIsNull,
                I32Eqz,
                BrIf(0),
                End,
                End,
                LocalGet(1),
            ]);
        }
        "getWordStart"
        | "getWordEnd"
        | "getPreviousWord"
        | "getNextWord"
        | "getParagraphElement"
        | "wordSegment" => return words::bind(l, class, m),
        _ => return tabs::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
