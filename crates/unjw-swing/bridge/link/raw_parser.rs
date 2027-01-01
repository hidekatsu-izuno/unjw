//! Route parser events through overridable Parser hooks before notifying a document.
use super::*;
use unjw_swing::api::{attributes as a, dtd as t, html_parser as hp, raw_parser::*};
const EMPTY: BlockType = BlockType::Empty;
const STR: &str = "java/lang/String";
const ST: &str = "java/util/Stack";
const ELEMENT: &str = "()Ljavax/swing/text/html/parser/Element;";
const TAG: &str = "()Ljavax/swing/text/html/HTML$Tag;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let raw = l.classes.load(RAW)?;
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$sig:expr) => {
            field(raw, read_slot(l, class, m, RAW, $key, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put {($key:expr,$sig:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(raw),$($v,)+store(raw,slot(l,class,m,RAW,$key,$sig)?)])}}
    macro_rules! call {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(l.virtual_call(class, &method($owner, $key, $sig), false)?.0)
        };
    }
    macro_rules! stat {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(l.call(class, &method($owner, $key, $sig), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($ty:expr,$sig:expr,$id:expr $(,$v:expr)*)=>{{
let ty=l.allocate(class,$ty)?;
let init=l.construct(class,&method($ty,"<init>",$sig),ty,ty)?.context("HTML parser state")?;
c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($id),$($v,)*Call(init)]);
}}}
    match (n, k) {
        (DOC, "<init>") => {
            let ctor = l
                .construct(class, &method(RAW, k, CTOR), raw, class)?
                .context("Parser constructor")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
        }
        (RAW, "<init>") => {
            locals.push(PAYLOAD);
            put!("dtd", DTD_REF, LocalGet(1));
            new!(a::SIMPLE, "()V", 2);
            put!("attributes", ATTR_REF, LocalGet(2));
            new!(ST, "()V", 2);
            put!("stack", STACK, LocalGet(2));
            put!("ignore", "Z", I32Const(1));
            put!("markup", t::S, lit!(""));
        }
        (_, "getCurrentLine") => get!("line", "I"),
        (_, "getCurrentPos") => get!("pos", "I"),
        (_, "getAttributes") => get!("attributes", ATTR_REF),
        (_, "flushAttributes") => {
            get!("attributes", ATTR_REF);
            get!("attributes", ATTR_REF);
            c.push(call!(
                a::SIMPLE,
                "removeAttributes",
                "(Ljavax/swing/text/AttributeSet;)V"
            ));
        }
        (_, "makeTag") if d == MAKE_SIMPLE => {
            c.extend([LocalGet(0), LocalGet(1), I32Const(0), call!(RAW, k, MAKE)])
        }
        (_, "makeTag") => {
            locals.push(PAYLOAD);
            new!(t::TAG, TAG_CTOR, 3, LocalGet(1), LocalGet(2));
            c.push(LocalGet(3));
        }
        (_, "error") => {
            let count = ERRORS
                .iter()
                .position(|&s| s == d)
                .context("parser error arity")?
                + 1;
            c.push(LocalGet(0));
            if count < 4 {
                for i in 1..=count {
                    c.push(LocalGet(i as u32));
                }
                c.extend([lit!("?"), call!(RAW, "error", ERRORS[count])]);
            } else {
                get!("line", "I");
                c.push(LocalGet(1));
                for i in 2..=4 {
                    c.extend([
                        lit!(" "),
                        call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        LocalGet(i),
                        call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                    ]);
                }
                c.push(call!(RAW, "handleError", ERROR));
            }
        }
        (_, "handleEOFInComment") => c.extend([
            LocalGet(0),
            lit!("eof.comment"),
            call!(RAW, "error", ERRORS[0]),
        ]),
        (_, "handleTitle") => {
            c.extend([LocalGet(0), LocalGet(1), call!(RAW, "handleText", "([C)V")])
        }
        (_, "parseDTDMarkup") => get!("markup", t::S),
        (_, "parseMarkupDeclarations") => {
            c.extend([
                LocalGet(1),
                call!("java/lang/StringBuffer", "toString", t::TO_STRING),
                lit!("DOCTYPE"),
                call!(STR, "equalsIgnoreCase", "(Ljava/lang/String;)Z"),
                If(BlockType::Result(ValType::I32)),
                LocalGet(0),
                call!(RAW, "parseDTDMarkup", t::TO_STRING),
                Drop,
                I32Const(1),
                Else,
                I32Const(0),
                End,
            ]);
        }
        (_, "markFirstTime") => {
            for (name, flag) in [
                ("html", "seenHtml"),
                ("head", "seenHead"),
                ("body", "seenBody"),
            ] {
                c.extend([
                    LocalGet(1),
                    call!(t::ELEMENT, "getName", t::TO_STRING),
                    lit!(name),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                put!(flag, "Z", I32Const(1));
                c.push(End);
            }
        }
        (_, "startTag") => {
            c.extend([
                LocalGet(1),
                call!(t::TAG, "getElement", ELEMENT),
                call!(t::ELEMENT, "isEmpty", "()Z"),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                call!(RAW, "handleEmptyTag", TAG_PARAM),
                Else,
            ]);
            get!("stack", STACK);
            c.extend([
                LocalGet(1),
                call!(ST, "push", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                Drop,
                LocalGet(0),
                LocalGet(1),
                call!(RAW, "handleStartTag", TAG_PARAM),
                End,
            ]);
        }
        (_, "endTag") => {
            get!("stack", STACK);
            c.extend([call!(ST, "empty", "()Z"), I32Eqz, If(EMPTY), LocalGet(0)]);
            get!("stack", STACK);
            c.extend([
                call!(ST, "pop", "()Ljava/lang/Object;"),
                call!(RAW, "handleEndTag", TAG_PARAM),
                End,
            ]);
        }
        (DOC, "parse") => {
            put!("callback", CB_REF, LocalGet(2));
            put!("ignore", "Z", LocalGet(3));
            c.extend([LocalGet(0), LocalGet(1), call!(RAW, "parse", INPUT)]);
        }
        (RAW, "parse") => {
            nonnull(1, l, &mut c);
            put!("line", "I", I32Const(1));
            put!("pos", "I", I32Const(0));
            for key in ["seenHtml", "seenHead", "seenBody", "title"] {
                put!(key, "Z", I32Const(0));
            }
            get!("stack", STACK);
            c.push(call!(ST, "clear", "()V"));
            c.extend([LocalGet(1), LocalGet(0)]);
            get!("ignore", "Z");
            c.extend([I32Const(2), I32Or]);
            let chars = l.classes.load("[C")?;
            c.extend([
                I32Const(4096),
                l.new_array(chars),
                RefFunc(
                    l.virtual_call(class, &method("java/io/Reader", "read", "([CII)I"), false)?
                        .0,
                ),
                RefFunc(l.call(class, &method(RAW, "dispatch", DISPATCH), false)?),
                Call(l.import(Import::SwingHtmlParse)),
                LocalGet(1),
                call!("java/io/Reader", "close", "()V"),
            ]);
        }
        (RAW, "dispatch") => {
            // Input uses the same UTF-16 attribute and charset conversion as ParserDelegator.
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            macro_rules! kind {
                ($code:expr) => {
                    c.extend([LocalGet(1), I32Const($code), I32Eq, If(EMPTY)])
                };
            }
            macro_rules! done {
                () => {
                    c.extend([RefNull(NULL_REF), Return, End])
                };
            }
            macro_rules! string {
                () => {
                    c.extend([LocalGet(3), stat!(STR, "valueOf", "([C)Ljava/lang/String;")])
                };
            }
            kind!(11);
            put!("line", "I", LocalGet(2));
            done!();
            kind!(12);
            string!();
            c.push(LocalSet(6));
            put!("markup", t::S, LocalGet(6));
            new!(
                "java/lang/StringBuffer",
                "(Ljava/lang/String;)V",
                7,
                lit!("DOCTYPE")
            );
            c.extend([
                LocalGet(0),
                LocalGet(7),
                call!(
                    RAW,
                    "parseMarkupDeclarations",
                    "(Ljava/lang/StringBuffer;)Z"
                ),
                Drop,
            ]);
            done!();
            put!("pos", "I", LocalGet(2));
            kind!(1);
            get!("title", "Z");
            c.extend([
                If(EMPTY),
                LocalGet(0),
                LocalGet(3),
                call!(RAW, "handleTitle", "([C)V"),
                Else,
                LocalGet(0),
                LocalGet(3),
                call!(RAW, "handleText", "([C)V"),
                End,
            ]);
            done!();
            kind!(2);
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(RAW, "handleComment", "([C)V"),
            ]);
            done!();
            kind!(3);
            get!("callback", CB_REF);
            c.extend([LocalTee(6), RefIsNull, I32Eqz, If(EMPTY), LocalGet(6)]);
            string!();
            c.extend([call!(hp::CALLBACK, "handleEndOfLineString", hp::EOL), End]);
            done!();
            kind!(5);
            c.push(LocalGet(0));
            get!("line", "I");
            string!();
            c.push(call!(RAW, "handleError", ERROR));
            done!();
            c.extend([
                LocalGet(1),
                I32Const(8),
                I32LtS,
                If(EMPTY),
                RefNull(NULL_REF),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                stat!(hp::DELEGATOR, "dispatch", hp::DISPATCH),
                Return,
                End,
            ]);
            kind!(8);
            c.extend([LocalGet(0), I32Const(0), call!(RAW, "endTag", "(Z)V")]);
            put!("title", "Z", I32Const(0));
            done!();
            c.extend([LocalGet(5), RefIsNull, If(EMPTY)]);
            new!(a::SIMPLE, "()V", 5);
            c.push(End);
            put!("attributes", ATTR_REF, LocalGet(5));
            let cb = l.classes.load(hp::CALLBACK)?;
            let implied = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: hp::CALLBACK.into(),
                        name: "IMPLIED".into(),
                        descriptor: a::VALUE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                Call(l.initialize(cb)),
                LocalGet(5),
                GlobalGet(implied),
                call!(a::SIMPLE, "isDefined", "(Ljava/lang/Object;)Z"),
                LocalSet(8),
            ]);
            string!();
            c.push(LocalSet(6));
            put!(
                "title",
                "Z",
                LocalGet(6),
                lit!("title"),
                call!(STR, "equals", "(Ljava/lang/Object;)Z")
            );
            get!("dtd", DTD_REF);
            c.extend([
                LocalGet(6),
                call!(t::DTD, "getElement", t::ELEM_BY_NAME),
                LocalSet(7),
                LocalGet(0),
                LocalGet(7),
                call!(RAW, "markFirstTime", ELEM_PARAM),
                LocalGet(0),
                LocalGet(7),
                LocalGet(8),
                call!(RAW, "makeTag", MAKE),
                LocalSet(6),
            ]);
            kind!(10);
            c.extend([
                LocalGet(0),
                LocalGet(6),
                call!(RAW, "handleEmptyTag", TAG_PARAM),
            ]);
            done!();
            c.extend([
                LocalGet(0),
                LocalGet(6),
                call!(RAW, "startTag", TAG_PARAM),
                RefNull(NULL_REF),
            ]);
        }
        (DOC, "handleError") => {
            get!("callback", CB_REF);
            c.push(LocalGet(2));
            get!("pos", "I");
            c.push(call!(hp::CALLBACK, k, hp::ERROR));
        }
        (DOC, "handleText" | "handleComment") => {
            get!("callback", CB_REF);
            c.push(LocalGet(1));
            get!("pos", "I");
            c.push(call!(hp::CALLBACK, k, hp::TEXT));
        }
        (DOC, "handleStartTag" | "handleEndTag" | "handleEmptyTag") => {
            get!("callback", CB_REF);
            c.extend([LocalGet(1), call!(t::TAG, "getHTMLTag", TAG)]);
            if k == "handleEndTag" {
                get!("pos", "I");
                c.push(call!(hp::CALLBACK, k, hp::END));
            } else {
                c.extend([LocalGet(0), call!(RAW, "getAttributes", GET_ATTR)]);
                get!("pos", "I");
                c.push(call!(
                    hp::CALLBACK,
                    if k == "handleEmptyTag" {
                        "handleSimpleTag"
                    } else {
                        k
                    },
                    hp::START
                ));
                locals.push(PAYLOAD);
                new!(a::SIMPLE, "()V", 2);
                put!("attributes", ATTR_REF, LocalGet(2));
            }
        }
        (
            RAW,
            "handleText" | "handleComment" | "handleError" | "handleStartTag" | "handleEndTag"
            | "handleEmptyTag",
        ) => {}
        _ => bail!("unsupported parser method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
