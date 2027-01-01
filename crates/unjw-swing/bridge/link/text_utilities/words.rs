use super::*;
const STYLED: &str = "javax/swing/text/StyledDocument";
pub(super) fn bind<Rd: Read + Seek>(l: &mut Linker<Rd>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($o, $k, $d),
                    matches!($o, DOC | ELEMENT | STYLED),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! space {
        ($idx:expr) => {
            c.extend([
                LocalGet(6),
                $idx,
                call!(STR, "charAt", "(I)C"),
                stat!("java/lang/Character", "isWhitespace", "(C)Z"),
            ])
        };
    }
    macro_rules! no_more {
        () => {
            super::super::text::bad_location(l, class, 10, "No more words", 1, &mut c)?
        };
    }
    if k == "wordSegment" {
        // The local Java implementation gives Extension A ideographs the
        // same boundary behavior as the basic CJK unified ideographs.
        locals.extend([PAYLOAD, I, I]);
        let arr = l.classes.load("[C")?;
        c.extend([
            LocalGet(0),
            call!(STR, "toCharArray", "()[C"),
            LocalSet(1),
            Block(E),
            Loop(E),
            LocalGet(2),
            LocalGet(1),
            cast(arr),
            ArrayLen,
            I32GeS,
            BrIf(1),
            LocalGet(1),
            cast(arr),
            LocalGet(2),
            ArrayGetU(arr),
            LocalTee(3),
            I32Const(0x3400),
            I32GeS,
            LocalGet(3),
            I32Const(0x4dbf),
            I32LeS,
            I32And,
            If(E),
            LocalGet(1),
            cast(arr),
            LocalGet(2),
            I32Const(0x4e00),
            ArraySet(arr),
            End,
            LocalGet(2),
            I32Const(1),
            I32Add,
            LocalSet(2),
            Br(0),
            End,
            End,
            LocalGet(1),
            stat!(STR, "valueOf", "([C)Ljava/lang/String;"),
        ]);
    } else if k == "getParagraphElement" {
        locals.push(PAYLOAD);
        let styled = l.classes.load(STYLED)?;
        c.extend([
            LocalGet(0),
            call!(TEXT_COMPONENT, "getDocument", GET_DOC),
            LocalTee(2),
        ]);
        l.type_test(styled, &mut c);
        c.extend([
            If(E),
            LocalGet(2),
            LocalGet(1),
            call!(STYLED, k, GET_LINE),
            Return,
            End,
            LocalGet(2),
            call!(DOC, "getDefaultRootElement", GET_ROOT),
            LocalTee(2),
            LocalGet(2),
            LocalGet(1),
            call!(ELEMENT, "getElementIndex", "(I)I"),
            call!(ELEMENT, "getElement", GET_LINE),
            LocalTee(2),
            call!(ELEMENT, "getStartOffset", "()I"),
            LocalGet(1),
            I32LeS,
            LocalGet(1),
            LocalGet(2),
            call!(ELEMENT, "getEndOffset", "()I"),
            I32LtS,
            I32And,
            If(E),
            LocalGet(2),
            Return,
            End,
            RefNull(NULL_REF),
        ]);
    } else {
        let prev = k == "getPreviousWord";
        let next = k == "getNextWord";
        locals.extend([PAYLOAD, PAYLOAD, I, I, PAYLOAD, PAYLOAD, I, I, PAYLOAD]);
        c.extend([
            LocalGet(0),
            call!(TEXT_COMPONENT, "getDocument", GET_DOC),
            LocalSet(2),
            Loop(E),
            LocalGet(0),
            LocalGet(1),
            stat!(UTILS, "getParagraphElement", PARAGRAPH),
            LocalTee(3),
            RefIsNull,
            If(E),
        ]);
        if prev || next {
            no_more!();
        } else {
            let id = l.allocate(class, BAD)?;
            let ctor = l
                .construct(
                    class,
                    &method(BAD, "<init>", "(Ljava/lang/String;I)V"),
                    id,
                    id,
                )?
                .context("word location")?;
            c.extend([
                l.new_object(id),
                LocalTee(10),
                lit!("No word at "),
                LocalGet(1),
                stat!(STR, "valueOf", "(I)Ljava/lang/String;"),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                LocalGet(1),
                Call(ctor),
                LocalGet(10),
                Throw(TAG),
            ]);
        }
        c.extend([
            End,
            LocalGet(3),
            call!(ELEMENT, "getStartOffset", "()I"),
            LocalSet(4),
            LocalGet(3),
            call!(ELEMENT, "getEndOffset", "()I"),
        ]);
        if !prev {
            c.extend([
                LocalGet(2),
                call!(DOC, "getLength", "()I"),
                stat!("java/lang/Math", "min", "(II)I"),
            ]);
        }
        c.push(LocalSet(5));
        if prev || next {
            c.extend([
                LocalGet(1),
                LocalGet(4),
                I32LtS,
                LocalGet(1),
                LocalGet(5),
                if prev { I32GtS } else { I32GeS },
                I32Or,
                If(E),
            ]);
            no_more!();
            c.push(End);
        } else {
            c.extend([
                LocalGet(4),
                LocalGet(5),
                I32GeS,
                If(E),
                LocalGet(1),
                Return,
                End,
            ]);
        }
        c.extend([
            LocalGet(2),
            LocalGet(4),
            LocalGet(5),
            LocalGet(4),
            I32Sub,
            call!(DOC, "getText", READ),
            LocalSet(6),
            LocalGet(0),
            call!("java/awt/Component", "getLocale", "()Ljava/util/Locale;"),
            stat!(
                BREAK,
                "getWordInstance",
                "(Ljava/util/Locale;)Ljava/text/BreakIterator;"
            ),
            LocalTee(7),
            LocalGet(6),
            stat!(UTILS, "wordSegment", BOUNDARY),
            call!(BREAK, "setText", "(Ljava/lang/String;)V"),
            LocalGet(1),
            LocalGet(4),
            I32Sub,
            LocalSet(8),
        ]);
        if next {
            c.extend([LocalGet(9), LocalGet(8), I32Eqz, I32And, If(E)]);
            space!(I32Const(0));
            c.extend([I32Eqz, If(E), LocalGet(1), Return, End, End]);
        }
        if prev || next {
            c.extend([
                Block(E),
                LocalGet(7),
                LocalGet(8),
                call!(BREAK, if prev { "preceding" } else { "following" }, "(I)I"),
                LocalTee(8),
                I32Const(0),
                I32LtS,
                BrIf(0),
                LocalGet(8),
                LocalGet(6),
                call!(STR, "length", "()I"),
                I32GeS,
                BrIf(0),
            ]);
            space!(LocalGet(8));
            c.extend([
                If(E),
                LocalGet(7),
                call!(BREAK, if prev { "previous" } else { "next" }, "()I"),
                LocalSet(8),
                End,
                LocalGet(8),
                I32Const(0),
                I32LtS,
                BrIf(0),
                LocalGet(8),
                LocalGet(6),
                call!(STR, "length", "()I"),
                I32GeS,
                BrIf(0),
                LocalGet(4),
                LocalGet(8),
                I32Add,
                Return,
                End,
            ]);
            if next {
                c.extend([
                    LocalGet(3),
                    call!(ELEMENT, "getEndOffset", "()I"),
                    LocalSet(1),
                    I32Const(1),
                    LocalSet(9),
                ]);
            } else {
                c.extend([LocalGet(4), I32Const(1), I32Sub, LocalSet(1)]);
            }
            c.push(Br(0));
        } else {
            c.extend([
                LocalGet(4),
                LocalGet(7),
                LocalGet(8),
                LocalGet(6),
                call!(STR, "length", "()I"),
                I32Const(1),
                I32Sub,
                stat!("java/lang/Math", "min", "(II)I"),
                call!(BREAK, "following", "(I)I"),
            ]);
            if k == "getWordStart" {
                c.extend([Drop, LocalGet(7), call!(BREAK, "previous", "()I")]);
            }
            c.extend([I32Add, Return]);
        }
        c.extend([End, Unreachable]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
