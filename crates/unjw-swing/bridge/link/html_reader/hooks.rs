//! Protected HTMLReader methods. The guest parse buffer remains observable
//! to reader subclasses while the stream keeps document offsets in UTF-16.
use super::*;
use unjw_swing::api::element_spec::SPEC;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    let arr = l.classes.load("[C")?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ATTR | MUT))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, READER, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v),+,store(class,slot(l,class,m,READER,$k,$d)?)])}}
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! key {
        ($t:expr,$k:expr) => {
            key(l, class, m, $t, $k, &mut c)?
        };
    }
    macro_rules! close {
        () => {{
            c.push(LocalGet(0));
            key!(h::TAG, "IMPLIED");
            c.push(call!(READER, "blockClose", action::END));
        }};
    }
    macro_rules! implied {
        ($temp:expr) => {{
            get!("inParagraph", "Z");
            get!("inPre", "Z");
            c.extend([I32Or, I32Eqz, If(E)]);
            new(l, class, SIMPLE, $temp, &mut c)?;
            c.push(LocalGet(0));
            key!(h::TAG, "IMPLIED");
            c.extend([LocalGet($temp), call!(READER, "blockOpen", action::START)]);
            put!("inParagraph", "Z", I32Const(1));
            put!("impliedP", "Z", I32Const(1));
            c.push(End);
        }};
    }
    macro_rules! spec{($ty:expr,$attr:expr $(,$arg:expr)*)=>{{
    let id=l.allocate(class,SPEC)?;
    let desc=if $ty==3{"(Ljavax/swing/text/AttributeSet;S[CII)V"}else{"(Ljavax/swing/text/AttributeSet;S)V"};
    let ctor=l.construct(class,&method(SPEC,"<init>",desc),id,id)?.context("HTMLReader element")?;
    get!("parseBuffer",action::VECTOR);
    c.extend([l.new_object(id),LocalTee(temp_spec!()),$attr]);
    if $ty!=2{c.push(call!(ATTR,"copyAttributes",PARENT));}
    c.extend([I32Const($ty),$($arg,)* Call(ctor),LocalGet(temp_spec!()),call!(VECTOR,"addElement",ADD_ELEMENT)]);
 }}}
    let temp = match k {
        "blockOpen" | "addSpecialElement" => 3,
        "blockClose" => 2,
        _ => 5,
    };
    macro_rules! temp_spec {
        () => {
            temp
        };
    }
    match k {
        "pushCharacterStyle" => {
            get!("styleStack", action::VECTOR);
            get!("charAttr", action::MUTABLE);
            c.extend([
                call!(ATTR, "copyAttributes", PARENT),
                call!(VECTOR, "addElement", ADD_ELEMENT),
            ]);
        }
        "popCharacterStyle" => {
            locals.push(I);
            get!("styleStack", action::VECTOR);
            c.extend([
                call!(VECTOR, "size", "()I"),
                LocalTee(1),
                If(E),
                LocalGet(0),
                cast(class),
            ]);
            get!("styleStack", action::VECTOR);
            c.extend([
                call!(VECTOR, "lastElement", "()Ljava/lang/Object;"),
                store(
                    class,
                    slot(l, class, m, READER, "charAttr", action::MUTABLE)?,
                ),
            ]);
            get!("styleStack", action::VECTOR);
            c.extend([
                LocalGet(1),
                I32Const(1),
                I32Sub,
                call!(VECTOR, "removeElementAt", "(I)V"),
                End,
            ]);
        }
        "textAreaContent" => {
            get!("textAreaDocument", "Ljavax/swing/text/PlainDocument;");
            get!("textAreaDocument", "Ljavax/swing/text/PlainDocument;");
            c.extend([
                call!(text::PLAIN, "getLength", "()I"),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                RefNull(NULL_REF),
                call!(text::PLAIN, "insertString", text::INSERT_TEXT),
            ]);
        }
        "preContent" => {
            locals.extend([I, I, I, PAYLOAD]);
            c.extend([
                LocalGet(1),
                cast(arr),
                ArrayLen,
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(4),
                I32GeU,
                BrIf(1),
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                ArrayGetU(arr),
                I32Const(10),
                I32Eq,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                LocalGet(2),
                LocalGet(3),
                I32Sub,
                I32Const(1),
                I32Add,
                call!(READER, "addContent", "([CII)V"),
            ]);
            close!();
            new(l, class, SIMPLE, 5, &mut c)?;
            c.push(LocalGet(5));
            key!(css::KEY, "WHITE_SPACE");
            c.extend([lit!("pre"), call!(SIMPLE, "addAttribute", ADD), LocalGet(0)]);
            key!(h::TAG, "IMPLIED");
            c.extend([
                LocalGet(5),
                call!(READER, "blockOpen", action::START),
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(3),
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(3),
                LocalGet(4),
                I32LtU,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                LocalGet(4),
                LocalGet(3),
                I32Sub,
                call!(READER, "addContent", "([CII)V"),
                End,
            ]);
        }
        "blockOpen" | "addSpecialElement" => {
            locals.push(PAYLOAD);
            let open = k == "blockOpen";
            if open {
                get!("impliedP", "Z");
                c.push(If(E));
                close!();
                c.push(End);
                c.extend([LocalGet(0), cast(class)]);
                get!("depth", "I");
                c.extend([
                    I32Const(1),
                    I32Add,
                    store(class, slot(l, class, m, READER, "depth", "I")?),
                ]);
                put!("lastWasNewline", "Z", I32Const(0));
            } else {
                c.push(LocalGet(1));
                key!(h::TAG, "FRAME");
                c.extend([RefEq, I32Eqz, If(E)]);
                implied!(3);
                c.push(End);
                c.push(LocalGet(2));
                get!("charAttr", action::MUTABLE);
                c.push(call!(MUT, "addAttributes", ALL));
            }
            c.extend([
                LocalGet(2),
                lit!("_implied_"),
                call!(MUT, "removeAttribute", ADD_ELEMENT),
                LocalGet(2),
            ]);
            key!(STYLE, "NameAttribute");
            c.extend([LocalGet(1), call!(MUT, "addAttribute", ADD)]);
            if open {
                spec!(1, LocalGet(2));
                c.push(LocalGet(1));
                key!(h::TAG, "IMPLIED");
                c.extend([RefEq, If(E), Return, End]);
            } else {
                put!("emptyAnchor", "Z", I32Const(0));
                spec!(
                    3,
                    LocalGet(2),
                    lit!(" "),
                    call!(STR, "toCharArray", "()[C"),
                    I32Const(0),
                    I32Const(1)
                );
                c.push(LocalGet(1));
                key!(h::TAG, "FRAME");
                c.extend([RefEq, If(E)]);
                put!("lastWasNewline", "Z", I32Const(1));
                c.push(End);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                I32Const(0),
                call!(
                    READER,
                    if open { "appendStart" } else { "appendSimple" },
                    html_kit::START
                ),
            ]);
        }
        "blockClose" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), cast(class)]);
            get!("depth", "I");
            c.extend([
                I32Const(1),
                I32Sub,
                store(class, slot(l, class, m, READER, "depth", "I")?),
            ]);
            get!("lastWasNewline", "Z");
            c.extend([
                I32Eqz,
                If(E),
                LocalGet(0),
                call!(READER, "pushCharacterStyle", "()V"),
            ]);
            get!("charAttr", action::MUTABLE);
            c.extend([
                lit!("CR"),
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                call!(MUT, "addAttribute", ADD),
            ]);
            // The stream builder resolves paragraph breaks when the next block arrives.
            put!("closing", "Z", I32Const(1));
            c.extend([
                LocalGet(0),
                lit!("\n"),
                call!(STR, "toCharArray", "()[C"),
                I32Const(0),
                I32Const(1),
                I32Const(1),
                call!(READER, "addContent", "([CIIZ)V"),
                LocalGet(0),
                call!(READER, "popCharacterStyle", "()V"),
            ]);
            put!("closing", "Z", I32Const(0));
            put!("lastWasNewline", "Z", I32Const(1));
            c.push(End);
            get!("impliedP", "Z");
            c.push(If(E));
            put!("impliedP", "Z", I32Const(0));
            put!("inParagraph", "Z", I32Const(0));
            c.push(LocalGet(1));
            key!(h::TAG, "IMPLIED");
            c.extend([RefEq, I32Eqz, If(E)]);
            close!();
            c.extend([End, End]);
            spec!(2, RefNull(NULL_REF));
            c.push(LocalGet(1));
            key!(h::TAG, "IMPLIED");
            c.extend([
                RefEq,
                If(E),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                I32Const(0),
                call!(READER, "appendEnd", html_kit::STOP),
            ]);
        }
        "addContent" if m.descriptor == "([CII)V" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            I32Const(1),
            call!(READER, "addContent", "([CIIZ)V"),
        ]),
        "addContent" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([LocalGet(4), If(E)]);
            implied!(5);
            c.push(End);
            get!("charAttr", action::MUTABLE);
            c.push(LocalTee(6));
            key!(STYLE, "NameAttribute");
            key!(h::TAG, "CONTENT");
            c.push(call!(MUT, "addAttribute", ADD));
            put!("emptyAnchor", "Z", I32Const(0));
            spec!(3, LocalGet(6), LocalGet(1), LocalGet(2), LocalGet(3));
            c.extend([LocalGet(3), I32Const(0), I32LeS, If(E), Return, End]);
            put!(
                "lastWasNewline",
                "Z",
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                LocalGet(3),
                I32Add,
                I32Const(1),
                I32Sub,
                ArrayGetU(arr),
                I32Const(10),
                I32Eq
            );
            get!("closing", "Z");
            c.extend([
                If(E),
                Return,
                End,
                LocalGet(3),
                l.new_array(arr),
                LocalTee(5),
                cast(arr),
                I32Const(0),
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                LocalGet(3),
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
                LocalGet(0),
                LocalGet(5),
                I32Const(0),
                call!(READER, "appendText", "([CI)V"),
            ]);
        }
        _ => bail!("unknown HTMLReader hook {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
