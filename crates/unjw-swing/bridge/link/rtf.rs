//! Document access for the Rust RTF codec.
use super::*;
use unjw_swing::api::{
    attributes::{MUT, PAINT, PARENT, SET, SIMPLE, STR, STYLE},
    editor_kit::{READ, STYLED, WRITE},
    rtf::{DOC, FAMILY, KIT, MAKE, PROPS, PUT, QUERY},
    styled::SET_ATTR,
    text::{DOC as DOCUMENT, ELEMENT, GET_LINE, INSERT_TEXT},
};
const STRING: &str = "java/lang/String";
const COLOR: &str = "java/awt/Color";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, DOCUMENT | DOC | ELEMENT),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($v:expr) => {
            Call(l.string_literal(&$v.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match k {
        "<init>" => {
            let ty = l.classes.load(STYLED)?;
            let init = l
                .construct(class, &method(STYLED, k, d), ty, class)?
                .context("styled kit")?;
            c.extend([LocalGet(0), Call(init)]);
        }
        "getContentType" => c.push(lit!(unjw_swing::text::rtf::RTFEditorKit::CONTENT_TYPE)),
        "attributes" => {
            let ty = l.allocate(class, SIMPLE)?;
            let init = l
                .construct(class, &method(SIMPLE, "<init>", "()V"), ty, ty)?
                .context("RTF attributes")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(ty), LocalTee(1), Call(init), LocalGet(1)]);
        }
        "attribute" => {
            locals.push(PAYLOAD);
            for (i, &(key, kind, _)) in PROPS.iter().enumerate() {
                c.extend([
                    LocalGet(2),
                    I32Const(i as i32),
                    I32Eq,
                    If(BlockType::Empty),
                    LocalGet(1),
                ]);
                match kind {
                    STR => c.extend([
                        LocalGet(4),
                        stat!(STRING, "valueOf", "([C)Ljava/lang/String;"),
                    ]),
                    PAINT => {
                        let ty = l.allocate(class, COLOR)?;
                        let init = l
                            .construct(class, &method(COLOR, "<init>", "(I)V"), ty, ty)?
                            .context("RTF color")?;
                        c.extend([
                            l.new_object(ty),
                            LocalTee(5),
                            LocalGet(3),
                            Call(init),
                            LocalGet(5),
                        ]);
                    }
                    "F" => c.extend([LocalGet(3), F32ReinterpretI32]),
                    _ => c.push(LocalGet(3)),
                }
                c.extend([
                    stat!(STYLE, &format!("set{key}"), &format!("(L{MUT};{kind})V")),
                    Return,
                    End,
                ]);
            }
        }
        "query" => {
            for (i, &(key, kind, _)) in PROPS.iter().enumerate().skip(1) {
                let prefix = if kind == "Z" { "is" } else { "get" };
                c.extend([
                    LocalGet(2),
                    I32Const(i as i32),
                    I32Eq,
                    If(BlockType::Empty),
                    LocalGet(1),
                    stat!(STYLE, &format!("{prefix}{key}"), &format!("({SET}){kind}")),
                ]);
                match kind {
                    PAINT => c.push(call!(COLOR, "getRGB", "()I")),
                    "F" => c.push(I32ReinterpretF32),
                    _ => {}
                }
                c.extend([Return, End]);
            }
            c.push(I32Const(0));
        }
        "family" => c.extend([
            LocalGet(1),
            stat!(
                STYLE,
                "getFontFamily",
                "(Ljavax/swing/text/AttributeSet;)Ljava/lang/String;"
            ),
            call!(STRING, "toCharArray", "()[C"),
        ]),
        "read" => {
            let reader = d == READ;
            let ty = l.classes.load(DOC)?;
            c.push(LocalGet(2));
            l.type_test(ty, &mut c);
            c.extend([
                I32Eqz,
                If(BlockType::Empty),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(l.special_call(class, &method(STYLED, k, d), false)?.0),
                Return,
                End,
            ]);
            let chars = l.classes.load("[C")?;
            let (stream, sig, buffer) = if reader {
                ("java/io/Reader", "([CII)I", chars)
            } else {
                ("java/io/InputStream", "([BII)I", l.classes.load("[B")?)
            };
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                I32Const(reader as i32),
                I32Const(4096),
                l.new_array(buffer),
                I32Const(0),
                l.new_array(chars),
                RefFunc(vf!(stream, "read", sig)),
                RefFunc(vf!(KIT, "attributes", MAKE)),
                RefFunc(vf!(KIT, "attribute", PUT)),
                RefFunc(l.call(
                    class,
                    &method(STRING, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                RefFunc(vf!(DOCUMENT, "insertString", INSERT_TEXT)),
                RefFunc(vf!(DOC, "setParagraphAttributes", SET_ATTR)),
                RefFunc(vf!(DOCUMENT, "getLength", "()I")),
                Call(l.import(Import::SwingRtfRead)),
            ]);
        }
        "write" if d == WRITE => exceptions::throw_new_with_message(
            l.exception(Builtin::IOException),
            lit!("RTF is an 8-bit format"),
            &mut c,
        ),
        "write" => {
            let ty = l.classes.load(DOC)?;
            let bytes = l.classes.load("[B")?;
            let chars = l.classes.load("[C")?;
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2), LocalGet(2)]);
            l.type_test(ty, &mut c);
            c.extend([
                LocalGet(2),
                I32Const(0),
                LocalGet(2),
                call!(DOCUMENT, "getLength", "()I"),
                call!(DOCUMENT, "getText", unjw_swing::api::text::READ),
                call!(STRING, "toCharArray", "()[C"),
                cast(chars),
                I32Const(4096),
                l.new_array(bytes),
                RefFunc(vf!(DOC, "getCharacterElement", GET_LINE)),
                RefFunc(vf!(DOC, "getParagraphElement", GET_LINE)),
                RefFunc(vf!(ELEMENT, "getEndOffset", "()I")),
                RefFunc(vf!(ELEMENT, "getAttributes", PARENT)),
                RefFunc(vf!(KIT, "query", QUERY)),
                RefFunc(vf!(KIT, "family", FAMILY)),
                RefFunc(vf!("java/io/OutputStream", "write", "([BII)V")),
                Call(l.import(Import::SwingRtfWrite)),
            ]);
        }
        _ => bail!("unknown RTF editor method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
