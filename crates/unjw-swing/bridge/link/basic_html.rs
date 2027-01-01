//! HTML captions share the Swing editor kit, document and layout implementations.
use super::*;
use unjw_swing::api::{
    basic_html::*,
    component::COMPONENT,
    highlighter::{
        VIEW,
        view::{ALLOC, AXIS, CHILD, FACTORY, GET_ELEMENT, SET_PARENT, VIEW_TYPE},
    },
    html_kit::{DOC as HTML_DOC, KIT},
    text_views::PARAGRAPH,
};
const STR: &str = "java/lang/String";
const DOC: &str = "javax/swing/text/Document";
const ELEM: &str = "javax/swing/text/Element";
const SHAPE: &str = "java/awt/Shape";
const RECT: &str = "java/awt/Rectangle";
const ATTR: &str = "javax/swing/text/AttributeSet";
const E: BlockType = BlockType::Empty;
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, DOC | FACTORY | SHAPE | ELEM | ATTR),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($k:expr,$d:expr) => {
            Call(l.call(class, &method(HTML, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, RENDERER, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, RENDERER, $k, $d)?),
            ])
        };
    }
    macro_rules! ctor {
        ($t:expr,$d:expr,$id:expr) => {
            Call(
                l.construct(class, &method($t, "<init>", $d), $id, $id)?
                    .context("HTML caption constructor")?,
            )
        };
    }
    if m.class == RENDERER {
        nonnull(0, l, &mut c);
        match k {
            "<init>" => {
                put!("host", HOST_TYPE, LocalGet(1));
                put!("factory", FACTORY_TYPE, LocalGet(2));
                put!("view", VIEW_TYPE, LocalGet(3));
                c.extend([
                    LocalGet(3),
                    LocalGet(0),
                    call!(VIEW, "setParent", SET_PARENT),
                    LocalGet(0),
                ]);
                for axis in 0..2 {
                    c.extend([
                        LocalGet(3),
                        I32Const(axis),
                        call!(VIEW, "getPreferredSpan", AXIS),
                    ]);
                }
                c.push(call!(RENDERER, "setSize", "(FF)V"));
            }
            "getAttributes" => c.push(RefNull(NULL_REF)),
            "getMaximumSpan" => c.extend([I32Const(i32::MAX), F32ConvertI32S]),
            "getPreferredSpan" => {
                c.extend([LocalGet(1), I32Eqz, If(BlockType::Result(ValType::F32))]);
                get!("width", "I");
                c.extend([F32ConvertI32S, Else]);
                get!("view", VIEW_TYPE);
                c.extend([LocalGet(1), call!(VIEW, k, d), End]);
            }
            "preferenceChanged" => {
                for prop in ["revalidate", "repaint"] {
                    get!("host", HOST_TYPE);
                    c.push(call!(COMPONENT, prop, "()V"));
                }
            }
            "paint" => {
                locals.push(PAYLOAD);
                let rect = l.classes.load(RECT)?;
                c.extend([
                    LocalGet(2),
                    call!(SHAPE, "getBounds", "()Ljava/awt/Rectangle;"),
                    LocalSet(3),
                ]);
                get!("view", VIEW_TYPE);
                for side in ["width", "height"] {
                    field(rect, read_slot(l, class, m, RECT, side, "I")?, 3, &mut c);
                    c.push(F32ConvertI32S);
                }
                c.push(call!(VIEW, "setSize", "(FF)V"));
                get!("view", VIEW_TYPE);
                c.extend([LocalGet(1), LocalGet(2), call!(VIEW, k, d)]);
            }
            "setParent" => {
                let ty = l.allocate(class, "java/lang/Error")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(ty),
                    LocalTee(2),
                    lit!("Can't set parent on root view"),
                    ctor!("java/lang/Error", "(Ljava/lang/String;)V", ty),
                    LocalGet(2),
                    Throw(exceptions::TAG),
                ]);
            }
            "getViewCount" => c.push(I32Const(1)),
            "getView" => get!("view", VIEW_TYPE),
            "getContainer" => get!("host", HOST_TYPE),
            "getViewFactory" => get!("factory", FACTORY_TYPE),
            _ => {
                if k == "setSize" {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        I32TruncSatF32S,
                        store(class, slot(l, class, m, RENDERER, "width", "I")?),
                    ]);
                }
                get!("view", VIEW_TYPE);
                c.extend((1..=l.signature(d)?.params.len() as u32).map(LocalGet));
                c.push(call!(VIEW, k, d));
            }
        }
    } else {
        match k {
            "<init>" => nonnull(0, l, &mut c),
            "isHTMLString" => c.extend([
                LocalGet(0),
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                call!(STR, "length", "()I"),
                I32Const(6),
                I32LtS,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                I32Const(0),
                I32Const(6),
                call!(STR, "substring", "(II)Ljava/lang/String;"),
                lit!("<html>"),
                call!(STR, "equalsIgnoreCase", "(Ljava/lang/String;)Z"),
            ]),
            "createHTMLView" => {
                locals.extend([PAYLOAD; 7]);
                let kit = l.allocate(class, KIT)?;
                let reader = l.allocate(class, "java/io/StringReader")?;
                let renderer = l.allocate(class, RENDERER)?;
                c.extend([
                    l.new_object(kit),
                    LocalTee(2),
                    ctor!(KIT, "()V", kit),
                    LocalGet(2),
                    call!(KIT, "createDefaultDocument", VIEW_DOC),
                    LocalSet(3),
                    LocalGet(3),
                    I32Const(i32::MAX),
                    call!(HTML_DOC, "setAsynchronousLoadPriority", "(I)V"),
                    LocalGet(3),
                    I32Const(0),
                    call!(HTML_DOC, "setPreservesUnknownTags", "(Z)V"),
                    LocalGet(0),
                    lit!("html.base"),
                    call!(COMPONENT, "getClientProperty", GET),
                    LocalTee(4),
                    RefTestNonNull(HeapType::Concrete(l.classes.load("java/net/URL")?)),
                    If(E),
                    LocalGet(3),
                    LocalGet(4),
                    call!(HTML_DOC, "setBase", "(Ljava/net/URL;)V"),
                    End,
                    l.new_object(reader),
                    LocalTee(5),
                    LocalGet(1),
                    ctor!("java/io/StringReader", "(Ljava/lang/String;)V", reader),
                ]);
                c.push(Block(E));
                exceptions::open_catch(&mut c);
                c.extend([
                    LocalGet(2),
                    LocalGet(5),
                    LocalGet(3),
                    I32Const(0),
                    call!(
                        KIT,
                        "read",
                        "(Ljava/io/Reader;Ljavax/swing/text/Document;I)V"
                    ),
                    Br(2),
                ]);
                exceptions::close_catch(&mut c);
                c.extend([
                    Drop,
                    End,
                    LocalGet(2),
                    call!(KIT, "getViewFactory", GET_FACTORY),
                    LocalTee(6),
                    LocalGet(3),
                    call!(DOC, "getDefaultRootElement", GET_ELEMENT),
                    call!(
                        FACTORY,
                        "create",
                        "(Ljavax/swing/text/Element;)Ljavax/swing/text/View;"
                    ),
                    LocalSet(7),
                    l.new_object(renderer),
                    LocalTee(8),
                    LocalGet(0),
                    LocalGet(6),
                    LocalGet(7),
                    ctor!(RENDERER, unjw_swing::api::basic_html::INIT, renderer),
                    LocalGet(8),
                ]);
            }
            "parsedText" => {
                locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
                // The local BasicHTML uses String.strip, introduced after Java 8.
                // Java whitespace excludes non-breaking spaces. Every whitespace
                // code point fits in a single UTF-16 code unit.
                let whitespace = l.call(
                    class,
                    &method("java/lang/Character", "isWhitespace", "(C)Z"),
                    false,
                )?;
                c.extend([
                    LocalGet(0),
                    RefIsNull,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(0),
                    call!(VIEW, "getDocument", VIEW_DOC),
                    LocalSet(1),
                ]);
                exceptions::open_catch(&mut c);
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    LocalGet(1),
                    call!(DOC, "getLength", "()I"),
                    call!(DOC, "getText", "(II)Ljava/lang/String;"),
                    LocalTee(1),
                    call!(STR, "length", "()I"),
                    LocalSet(3),
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    LocalGet(3),
                    I32GeS,
                    BrIf(1),
                    LocalGet(1),
                    LocalGet(2),
                    call!(STR, "charAt", "(I)C"),
                    Call(whitespace),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    LocalGet(3),
                    I32GeS,
                    BrIf(1),
                    LocalGet(1),
                    LocalGet(3),
                    I32Const(1),
                    I32Sub,
                    call!(STR, "charAt", "(I)C"),
                    Call(whitespace),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(3),
                    I32Const(1),
                    I32Sub,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    call!(STR, "substring", "(II)Ljava/lang/String;"),
                    Return,
                ]);
                exceptions::close_catch(&mut c);
                c.extend([
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(
                        l.classes.load("javax/swing/text/BadLocationException")?,
                    )),
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    Throw(exceptions::TAG),
                    End,
                    RefNull(NULL_REF),
                ]);
            }
            "updateRenderer" => {
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
                let read = call!(COMPONENT, "getClientProperty", GET);
                let write = call!(COMPONENT, "putClientProperty", PUT);
                c.extend([
                    LocalGet(0),
                    lit!("html"),
                    read.clone(),
                    LocalSet(2),
                    LocalGet(0),
                    lit!("html.disable"),
                    read.clone(),
                    LocalTee(4),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(1),
                    Else,
                    LocalGet(4),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    I32Eqz,
                    End,
                    If(E),
                    LocalGet(1),
                    stat!("isHTMLString", IS_HTML),
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    stat!("createHTMLView", CREATE),
                    LocalSet(3),
                    End,
                    End,
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    Block(E),
                    Loop(E),
                    LocalGet(5),
                    LocalGet(2),
                    call!(VIEW, "getViewCount", "()I"),
                    I32GeS,
                    BrIf(1),
                    LocalGet(2),
                    LocalGet(5),
                    call!(VIEW, "getView", CHILD),
                    RefNull(NULL_REF),
                    call!(VIEW, "setParent", SET_PARENT),
                    LocalGet(5),
                    I32Const(1),
                    I32Add,
                    LocalSet(5),
                    Br(0),
                    End,
                    End,
                    End,
                    LocalGet(0),
                    lit!("html"),
                    LocalGet(3),
                    write.clone(),
                    LocalGet(0),
                    lit!("AccessibleName"),
                    read,
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(4),
                    LocalGet(2),
                    stat!("parsedText", TEXT),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                    End,
                    LocalGet(0),
                    lit!("AccessibleName"),
                    LocalGet(3),
                    stat!("parsedText", TEXT),
                    write,
                ]);
            }
            "getHTMLBaseline" => {
                locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
                let rect = l.allocate(class, RECT)?;
                let renderer = l.classes.load(RENDERER)?;
                let paragraph = l.classes.load(PARAGRAPH)?;
                c.extend([LocalGet(1), LocalGet(2), I32Or, I32Const(0), I32LtS, If(E)]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.extend([
                    End,
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(renderer)),
                    I32Eqz,
                    If(E),
                    I32Const(-1),
                    Return,
                    End,
                    LocalGet(0),
                    I32Const(0),
                    call!(VIEW, "getView", CHILD),
                    LocalTee(0),
                    LocalGet(1),
                    F32ConvertI32S,
                    LocalGet(2),
                    F32ConvertI32S,
                    call!(VIEW, "setSize", "(FF)V"),
                    l.new_object(rect),
                    LocalTee(3),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(1),
                    LocalGet(2),
                    ctor!(RECT, "(IIII)V", rect),
                    Block(E),
                    Loop(E),
                    LocalGet(0),
                    call!(VIEW, "getViewCount", "()I"),
                    LocalTee(5),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(5),
                    I32Const(1),
                    I32GtS,
                    If(BlockType::Result(ValType::I32)),
                    lit!("html"),
                    LocalGet(0),
                    call!(VIEW, "getElement", GET_ELEMENT),
                    call!(ELEM, "getName", "()Ljava/lang/String;"),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                    Else,
                    I32Const(0),
                    End,
                    LocalSet(5),
                    LocalGet(0),
                    LocalGet(5),
                    LocalGet(3),
                    call!(VIEW, "getChildAllocation", ALLOC),
                    LocalTee(3),
                    RefIsNull,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(5),
                    call!(VIEW, "getView", CHILD),
                    LocalSet(4),
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(paragraph)),
                    If(E),
                    LocalGet(3),
                    call!(SHAPE, "getBounds", "()Ljava/awt/Rectangle;"),
                    LocalSet(3),
                ]);
                for side in ["y", "height"] {
                    field(rect, read_slot(l, class, m, RECT, side, "I")?, 3, &mut c);
                }
                c.extend([
                    F32ConvertI32S,
                    LocalGet(4),
                    I32Const(1),
                    call!(VIEW, "getAlignment", AXIS),
                    F32Mul,
                    I32TruncSatF32S,
                    I32Add,
                    Return,
                    End,
                    LocalGet(4),
                    LocalSet(0),
                    Br(0),
                    End,
                    End,
                    I32Const(-1),
                ]);
            }
            _ => bail!("unexpected HTML helper {k}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
