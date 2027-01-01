//! Bridge HTML events back into the guest, preserving tag and attribute key identity.
use super::*;
use unjw_swing::api::{
    attributes as attrs, html as h,
    html_parser::{
        CALLBACK, CHANGED, DELEGATOR, DISPATCH, END, EOL, ERROR, INIT_CHANGED, PARSER, START, TEXT,
    },
};
const STR: &str = "java/lang/String";
const STRING: &str = "Ljava/lang/String;";
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    if !matches!(k, "dispatch" | "<clinit>" | "createDTD" | "setDefaultDTD") {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! stat {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(l.call(class, &method($owner, $key, $desc), false)?)
        };
    }
    macro_rules! implied {
        () => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: CALLBACK.into(),
                    name: "IMPLIED".into(),
                    descriptor: attrs::VALUE.into(),
                },
                true,
                n == CALLBACK,
            )?
            .index
        };
    }
    macro_rules! string {
        ($id:expr) => {
            c.extend([
                LocalGet($id),
                stat!(STR, "valueOf", "([C)Ljava/lang/String;"),
            ])
        };
    }
    macro_rules! new{($owner:expr,$sig:expr,$local:expr $(,$arg:expr)*)=>{{
 let ty=l.allocate(class,$owner)?;
 let ctor=l.construct(class,&method($owner,"<init>",$sig),ty,ty)?.context("constructing parser callback value")?;
 c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($local),$($arg,)*Call(ctor)]);
 }}}
    match (n, k) {
        (CALLBACK, "<clinit>") => c.extend([
            Call(
                l.string_literal(&"_implied_".encode_utf16().collect::<Vec<_>>())
                    .1,
            ),
            GlobalSet(implied!()),
        ]),
        (PARSER | CALLBACK, "<init>") | (DELEGATOR, "setDefaultDTD") => {}
        (CALLBACK, _) => {}
        (CHANGED | DELEGATOR, "<init>") => {
            let owner = if n == CHANGED {
                "java/io/IOException"
            } else {
                PARSER
            };
            let ty = l.classes.load(owner)?;
            let ctor = l
                .construct(class, &method(owner, k, "()V"), ty, class)?
                .context("parser superclass")?;
            c.extend([LocalGet(0), Call(ctor)]);
            if n == CHANGED {
                for (key, d, i) in [("spec", STRING, 1), ("key", "Z", 2)] {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(i),
                        store(class, slot(l, class, m, n, key, d)?),
                    ]);
                }
            }
        }
        (CHANGED, "getCharSetSpec") => {
            field(class, read_slot(l, class, m, n, "spec", STRING)?, 0, &mut c)
        }
        (CHANGED, "keyEqualsCharSet") => {
            field(class, read_slot(l, class, m, n, "key", "Z")?, 0, &mut c)
        }
        (DELEGATOR, "createDTD") => c.push(LocalGet(0)),
        (DELEGATOR, "parse") => {
            nonnull(1, l, &mut c);
            nonnull(2, l, &mut c);
            let chars = l.classes.load("[C")?;
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                I32Const(4096),
                l.new_array(chars),
                RefFunc(
                    l.virtual_call(class, &method("java/io/Reader", "read", "([CII)I"), false)?
                        .0,
                ),
                RefFunc(l.call(class, &method(DELEGATOR, "dispatch", DISPATCH), false)?),
                Call(l.import(Import::SwingHtmlParse)),
            ]);
        }
        (DELEGATOR, "dispatch") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            // cb, event kind, position, chars, attribute value, attributes, string, key/tag, value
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
            for (code, key) in [(1, "handleText"), (2, "handleComment")] {
                kind!(code);
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    LocalGet(2),
                    call!(CALLBACK, key, TEXT),
                ]);
                done!();
            }
            string!(3);
            c.push(LocalSet(6));
            kind!(3);
            c.extend([
                LocalGet(0),
                LocalGet(6),
                call!(CALLBACK, "handleEndOfLineString", EOL),
            ]);
            done!();
            kind!(4);
            new!(CHANGED, INIT_CHANGED, 7, LocalGet(6), LocalGet(2));
            c.extend([LocalGet(7), Throw(exceptions::TAG), End]);
            kind!(5);
            c.extend([
                LocalGet(0),
                LocalGet(6),
                LocalGet(2),
                call!(CALLBACK, "handleError", ERROR),
            ]);
            done!();
            // 6 creates / augments a tag's MutableAttributeSet. 7 is implied.
            c.extend([
                LocalGet(1),
                I32Const(8),
                I32Ne,
                LocalGet(5),
                RefIsNull,
                I32And,
                If(EMPTY),
            ]);
            new!(attrs::SIMPLE, "()V", 5);
            c.push(End);
            c.extend([
                LocalGet(1),
                I32Const(6),
                I32Eq,
                LocalGet(1),
                I32Const(7),
                I32Eq,
                I32Or,
                If(EMPTY),
                LocalGet(1),
                I32Const(7),
                I32Eq,
                If(EMPTY),
            ]);
            let callback = l.classes.load(CALLBACK)?;
            c.extend([
                Call(l.initialize(callback)),
                GlobalGet(implied!()),
                LocalSet(7),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                LocalSet(8),
                Else,
                LocalGet(6),
                stat!(h::HTML, "getAttributeKey", h::GET_ATTRIBUTE),
                LocalTee(7),
                RefIsNull,
                If(EMPTY),
                LocalGet(6),
                LocalSet(7),
                End,
            ]);
            string!(4);
            c.extend([
                LocalSet(8),
                End,
                LocalGet(5),
                LocalGet(7),
                LocalGet(8),
                call!(attrs::SIMPLE, "addAttribute", attrs::ADD),
                LocalGet(5),
                Return,
                End,
            ]);
            c.extend([
                LocalGet(6),
                stat!(h::HTML, "getTag", h::GET_TAG),
                LocalTee(7),
                RefIsNull,
                If(EMPTY),
            ]);
            new!(h::UNKNOWN, h::INIT, 7, LocalGet(6));
            c.push(End);
            kind!(8);
            c.extend([
                LocalGet(0),
                LocalGet(7),
                LocalGet(2),
                call!(CALLBACK, "handleEndTag", END),
            ]);
            done!();
            for (code, key) in [(9, "handleStartTag"), (10, "handleSimpleTag")] {
                kind!(code);
                c.extend([
                    LocalGet(0),
                    LocalGet(7),
                    LocalGet(5),
                    LocalGet(2),
                    call!(CALLBACK, key, START),
                ]);
                done!();
            }
            c.push(RefNull(NULL_REF));
        }
        _ => bail!("unknown HTML parser method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
