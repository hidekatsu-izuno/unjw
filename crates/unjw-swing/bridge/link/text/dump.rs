//! AbstractDocument.dump walks the application-visible tree, so overrides of
//! element names, attributes and child access remain observable.
use super::*;
use unjw_swing::api::attributes as a;
const OUT: &str = "java/io/PrintStream";
const NAME: &str = "()Ljava/lang/String;";
const TEXT: &str = "(Ljava/lang/String;)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($n, $k, $d),
                    matches!($n, ELEMENT | DOC | "java/util/Enumeration"),
                )?
                .0,
            )
        };
    }
    if m.class == BASE_DOC {
        let element = l.classes.load(ABSTRACT_ELEMENT)?;
        for getter in ["getDefaultRootElement", "getBidiRootElement"] {
            c.extend([
                LocalGet(0),
                call!(BASE_DOC, getter, GET_ROOT),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(element)),
                If(EMPTY),
                LocalGet(2),
                LocalGet(1),
                I32Const(0),
                call!(ABSTRACT_ELEMENT, "dump", DUMP_ELEMENT),
                End,
            ]);
        }
        c.push(End);
        return Ok(Body::new([PAYLOAD], c));
    }
    let locals = [
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
    ];
    macro_rules! print {
        ($s:expr) => {
            c.extend([LocalGet(1), literal(l, $s), call!(OUT, "print", TEXT)])
        };
    }
    macro_rules! indent {
        ($extra:expr) => {
            c.extend([
                I32Const(0),
                LocalSet(3),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(2),
                I32Const($extra),
                I32Add,
                I32GeS,
                BrIf(1),
                LocalGet(1),
                literal(l, "  "),
                call!(OUT, "print", TEXT),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ])
        };
    }
    indent!(0);
    print!("<");
    c.extend([
        LocalGet(1),
        LocalGet(0),
        call!(ELEMENT, "getName", NAME),
        LocalTee(5),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        literal(l, "??"),
        Else,
        LocalGet(5),
        End,
        call!(OUT, "print", TEXT),
        LocalGet(0),
        call!(ABSTRACT_ELEMENT, "getAttributeCount", "()I"),
        If(EMPTY),
        LocalGet(1),
        literal(l, ""),
        call!(OUT, "println", TEXT),
        LocalGet(0),
        call!(ABSTRACT_ELEMENT, "getAttributeNames", a::NAMES),
        LocalSet(5),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(5),
        call!("java/util/Enumeration", "hasMoreElements", "()Z"),
        I32Eqz,
        BrIf(1),
    ]);
    indent!(1);
    c.extend([
        LocalGet(1),
        LocalGet(5),
        call!(
            "java/util/Enumeration",
            "nextElement",
            "()Ljava/lang/Object;"
        ),
        LocalTee(6),
        call!(OUT, "print", "(Ljava/lang/Object;)V"),
    ]);
    print!("=");
    c.extend([
        LocalGet(1),
        LocalGet(0),
        LocalGet(6),
        call!(ABSTRACT_ELEMENT, "getAttribute", a::GET),
        call!(OUT, "println", "(Ljava/lang/Object;)V"),
        Br(0),
        End,
        End,
    ]);
    indent!(0);
    c.extend([
        End,
        LocalGet(1),
        literal(l, ">"),
        call!(OUT, "println", TEXT),
        LocalGet(0),
        call!(ELEMENT, "isLeaf", "()Z"),
        If(EMPTY),
    ]);
    indent!(1);
    print!("[");
    for (getter, id) in [("getStartOffset", 7), ("getEndOffset", 8)] {
        if id == 8 {
            print!(",");
        }
        c.extend([
            LocalGet(1),
            LocalGet(0),
            call!(ELEMENT, getter, "()I"),
            LocalTee(id),
            call!(OUT, "print", "(I)V"),
        ]);
    }
    print!("]");
    c.extend([
        Block(BlockType::Result(PAYLOAD)),
        TryTable(
            EMPTY,
            std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                tag: exceptions::TAG,
                label: 0,
            }]),
        ),
        LocalGet(0),
        call!(ELEMENT, "getDocument", GET_DOC),
        LocalGet(7),
        LocalGet(8),
        LocalGet(7),
        I32Sub,
        call!(DOC, "getText", READ),
        LocalSet(5),
    ]);
    print!("[");
    c.extend([
        LocalGet(5),
        call!(STRING, "length", "()I"),
        I32Const(40),
        I32GtS,
        If(EMPTY),
        LocalGet(1),
        LocalGet(5),
        I32Const(0),
        I32Const(40),
        call!(STRING, "substring", READ),
        call!(OUT, "print", TEXT),
    ]);
    print!("...");
    c.extend([
        Else,
        LocalGet(1),
        LocalGet(5),
        call!(OUT, "print", TEXT),
        End,
        LocalGet(1),
        literal(l, "]"),
        call!(OUT, "println", TEXT),
        Return,
        End,
        Unreachable,
        End,
        LocalTee(6),
        RefTestNonNull(HeapType::Concrete(l.classes.load(BAD)?)),
        I32Eqz,
        If(EMPTY),
        LocalGet(6),
        Throw(exceptions::TAG),
        End,
        Else,
        LocalGet(0),
        call!(ELEMENT, "getElementCount", "()I"),
        LocalSet(7),
        Block(EMPTY),
        Loop(EMPTY),
        LocalGet(4),
        LocalGet(7),
        I32GeU,
        BrIf(1),
        LocalGet(0),
        LocalGet(4),
        call!(ELEMENT, "getElement", GET_LINE),
        LocalGet(1),
        LocalGet(2),
        I32Const(1),
        I32Add,
        call!(ABSTRACT_ELEMENT, "dump", DUMP_ELEMENT),
        LocalGet(4),
        I32Const(1),
        I32Add,
        LocalSet(4),
        Br(0),
        End,
        End,
        End,
        End,
    ]);
    Ok(Body::new(locals, c))
}
