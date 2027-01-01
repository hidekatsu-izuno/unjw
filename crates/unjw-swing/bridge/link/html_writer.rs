//! Adapt the writer's virtual hooks without retaining a reference to an
//! application Writer or a document node outside the guest heap.
use super::*;
use unjw_swing::api::{
    attributes::{ALL, ATTR, GET, PARENT, SET, STYLE, VALUE},
    element_cursor::ITER,
    html_writer::{
        ABSTRACT_WRITER as BASE, CHARS, CONTENT, DOC_RANGE, DOC_TYPE, ELEMENT_ARG, GET_ITER,
        GET_TEXT, HTML_WRITER as HTML, IT, LINE, MINIMAL, OPTION, OPTION_ARG, OUT, PROPS, READ,
        ROOT_INIT, ROOT_RANGE, STRING, TEST, VECTOR,
    },
    text::{DOC, ELEMENT, GET_DOC, GET_ROOT, READ as TEXT_READ},
};
mod rich;
mod styles;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const WRITER: &str = "java/io/Writer";
const STR: &str = "java/lang/String";
const ENUM: &str = "java/util/Enumeration";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let next = l.signature(d)?.params.len() as u32 + 1;
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($o, $k, $d),
                    matches!($o, DOC | ELEMENT | ATTR | ENUM),
                )?
                .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, name, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! set{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,name,$k,$d)?)])};}
    macro_rules! invoke{($k:expr,$d:expr $(,$v:expr)*)=>{c.extend([LocalGet(0),$($v,)*call!(BASE,$k,$d)])};}
    macro_rules! text {
        ($s:expr) => {
            invoke!("write", STRING, lit(l, $s))
        };
    }
    macro_rules! elem {
        ($i:expr,$key:expr) => {
            c.extend([LocalGet($i), call!(ELEMENT, $key, "()I")])
        };
    }
    macro_rules! read {
        ($key:expr) => {
            invoke!($key, "()I")
        };
    }
    macro_rules! write_chars {
        ($i:expr,$key:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet($i),
                I32Const(0),
                LocalGet($i),
                cast(l.classes.load("[C")?),
                ArrayLen,
                call!(BASE, $key, CHARS),
            ])
        };
    }
    if name == HTML {
        if key == "convertToHTML32" {
            return styles::convert(l, class, m, c);
        }
        if matches!(
            key,
            "writeAttributes" | "closeOutUnwantedEmbeddedTags" | "writeEmbeddedTags"
        ) {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(i32::from(key != "writeAttributes")),
                call!(
                    HTML,
                    "convertToHTML32",
                    unjw_swing::api::html_writer::CONVERT
                ),
                LocalSet(1),
            ]);
        }
    }
    if name == OPTION {
        return rich::bind(l, class, m, c);
    }
    if key == "<init>" && name != BASE {
        let base = l.classes.load(BASE)?;
        let init = l
            .construct(class, &method(BASE, key, DOC_RANGE), base, class)?
            .context("writer superclass")?;
        c.extend([LocalGet(0), LocalGet(1), LocalGet(2)]);
        if next == 3 {
            c.extend([I32Const(0), LocalGet(2), call!(DOC, "getLength", "()I")]);
        } else {
            c.extend([LocalGet(3), LocalGet(4)]);
        }
        c.push(Call(init));
        if name == HTML {
            locals.push(PAYLOAD);
            let id = l.allocate(class, "java/util/Vector")?;
            let init = l
                .construct(class, &method("java/util/Vector", "<init>", "()V"), id, id)?
                .context("HTML writer tags")?;
            for prop in ["tags", "tagValues"] {
                c.extend([l.new_object(id), LocalTee(next), Call(init)]);
                set!(prop, VECTOR, LocalGet(next));
            }
            invoke!("setLineLength", "(I)V", I32Const(80));
            if next == 3 {
                set!("completeDoc", "Z", I32Const(1));
            } else {
                set!(
                    "completeDoc",
                    "Z",
                    LocalGet(3),
                    I32Eqz,
                    LocalGet(2),
                    call!(DOC, "getLength", "()I"),
                    LocalGet(4),
                    I32Eq,
                    I32And
                );
            }
        }
    } else if key == "writeAttributes" {
        locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
        c.extend([
            LocalGet(1),
            call!(ATTR, "getAttributeNames", "()Ljava/util/Enumeration;"),
            LocalSet(2),
            Block(E),
            Loop(E),
            LocalGet(2),
            call!(ENUM, "hasMoreElements", "()Z"),
            I32Eqz,
            BrIf(1),
            LocalGet(2),
            call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
            LocalSet(3),
        ]);
        if name == HTML {
            use unjw_swing::api::html as h;
            let endtag = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: h::ATTRIBUTE.into(),
                        name: "ENDTAG".into(),
                        descriptor: h::ATTRIBUTE_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            let attr = l.classes.load(h::ATTRIBUTE)?;
            c.extend([
                Call(l.initialize(attr)),
                LocalGet(3),
                GlobalGet(endtag),
                RefEq,
                BrIf(0),
            ]);
            for id in [STYLE, h::TAG] {
                c.extend([
                    LocalGet(3),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(id)?)),
                    BrIf(0),
                ]);
            }
        }
        if name == MINIMAL {
            c.extend([
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(STYLE)?)),
                I32Eqz,
                BrIf(0),
            ]);
            invoke!("indent", "()V");
        } else {
            text!(" ");
        }
        let show = Call(l.call(
            class,
            &method(STR, "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;"),
            false,
        )?);
        invoke!("write", STRING, LocalGet(3), show.clone());
        text!(if name == MINIMAL {
            ":"
        } else if name == HTML {
            "=\""
        } else {
            "="
        });
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(3),
            call!(ATTR, "getAttribute", GET),
            show,
        ]);
        if name == HTML {
            for (src, dst) in [
                ("&", "&amp;"),
                ("\"", "&quot;"),
                ("<", "&lt;"),
                (">", "&gt;"),
            ] {
                c.extend([
                    lit(l, src),
                    lit(l, dst),
                    call!(
                        STR,
                        "replace",
                        "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;"
                    ),
                ]);
            }
        }
        c.push(call!(BASE, "write", STRING));
        if name == MINIMAL {
            text!(";\n");
        } else if name == HTML {
            text!("\"");
        }
        c.extend([Br(0), End, End]);
    } else if name != BASE {
        return rich::bind(l, class, m, c);
    } else if let Some(&(k, _, ty)) = PROPS
        .iter()
        .find(|(_, suffix, _)| key.get(3..) == Some(*suffix))
    {
        if key.starts_with("get") {
            get!(k, ty);
        } else {
            set!(k, ty, LocalGet(1));
            if key == "setCurrentLineLength" {
                set!("isLineEmpty", "Z", LocalGet(1), I32Eqz);
            }
        }
    } else {
        match key {
            "<init>" => {
                let root = matches!(d, ROOT_INIT | ROOT_RANGE);
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
                set!("indentSpace", "I", I32Const(2));
                set!("maxLineLength", "I", I32Const(100));
                set!("canWrapLines", "Z", I32Const(1));
                set!("out", OUT, LocalGet(1));
                if root {
                    set!(
                        "doc",
                        DOC_TYPE,
                        LocalGet(2),
                        call!(ELEMENT, "getDocument", GET_DOC)
                    );
                } else {
                    set!("doc", DOC_TYPE, LocalGet(2));
                }
                let iter = l.allocate(class, ITER)?;
                let ctor = l
                    .construct(class, &method(ITER, key, ELEMENT_ARG), iter, iter)?
                    .context("writer cursor")?;
                c.extend([l.new_object(iter), LocalTee(next), LocalGet(2)]);
                if !root {
                    c.push(call!(DOC, "getDefaultRootElement", GET_ROOT));
                }
                c.push(Call(ctor));
                set!("it", IT, LocalGet(next));
                if next == 5 {
                    set!("startOffset", "I", LocalGet(3));
                    set!("endOffset", "I", LocalGet(3), LocalGet(4), I32Add);
                } else if root {
                    set!(
                        "endOffset",
                        "I",
                        LocalGet(2),
                        call!(ELEMENT, "getEndOffset", "()I")
                    );
                } else {
                    set!(
                        "endOffset",
                        "I",
                        LocalGet(2),
                        call!(DOC, "getLength", "()I")
                    );
                }
                if !root {
                    c.extend([
                        LocalGet(0),
                        LocalGet(2),
                        lit(l, "__EndOfLine__"),
                        call!(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                        LocalTee(next + 1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(STR)?)),
                        If(BlockType::Result(PAYLOAD)),
                        LocalGet(next + 1),
                        Else,
                        Call(l.call(
                            class,
                            &method("java/lang/System", "lineSeparator", READ),
                            false,
                        )?),
                        End,
                        call!(BASE, "setLineSeparator", STRING),
                    ]);
                }
            }
            "inRange" => {
                locals.extend([I, I, I]);
                read!("getStartOffset");
                c.push(LocalSet(2));
                read!("getEndOffset");
                c.push(LocalSet(3));
                elem!(1, "getStartOffset");
                c.extend([
                    LocalTee(4),
                    LocalGet(2),
                    I32GeS,
                    LocalGet(4),
                    LocalGet(3),
                    I32LtS,
                    I32And,
                    LocalGet(2),
                    LocalGet(4),
                    I32GeS,
                    LocalGet(2),
                ]);
                elem!(1, "getEndOffset");
                c.extend([I32LtS, I32And, I32Or]);
            }
            "text" | "getText" => {
                locals.extend([I, I]);
                let raw = key == "getText";
                elem!(1, "getStartOffset");
                if !raw {
                    read!("getStartOffset");
                    c.push(Call(l.call(
                        class,
                        &method("java/lang/Math", "max", "(II)I"),
                        false,
                    )?));
                }
                c.push(LocalSet(2));
                elem!(1, "getEndOffset");
                if !raw {
                    read!("getEndOffset");
                    c.push(Call(l.call(
                        class,
                        &method("java/lang/Math", "min", "(II)I"),
                        false,
                    )?));
                }
                c.push(LocalSet(3));
                if !raw {
                    c.extend([
                        LocalGet(2),
                        LocalGet(3),
                        I32GeS,
                        If(E),
                        Return,
                        End,
                        LocalGet(0),
                    ]);
                }
                invoke!("getDocument", GET_DOC);
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(2),
                    I32Sub,
                    call!(DOC, "getText", TEXT_READ),
                ]);
                if !raw {
                    c.push(call!(BASE, "write", STRING));
                }
            }
            "isLineEmpty" => get!("isLineEmpty", "Z"),
            "incrIndent" | "decrIndent" => {
                let inc = key == "incrIndent";
                locals.extend([I, I]);
                get!("offsetIndent", "I");
                c.extend([LocalTee(1), I32Const(0), I32GtS]);
                get!("indentLevel", "I");
                c.extend([I32Const(if inc { 1 } else { -1 }), I32Add, LocalSet(2)]);
                if inc {
                    c.push(LocalGet(2));
                    read!("getIndentSpace");
                    c.push(I32Mul);
                    read!("getLineLength");
                    c.extend([I32GeS, I32Or]);
                }
                c.push(If(E));
                set!(
                    "offsetIndent",
                    "I",
                    LocalGet(1),
                    I32Const(if inc { 1 } else { -1 }),
                    I32Add
                );
                c.push(Else);
                set!("indentLevel", "I", LocalGet(2));
                c.push(End);
            }
            "indent" => {
                locals.extend([I, I]);
                let arr = l.classes.load("[C")?;
                read!("getIndentLevel");
                read!("getIndentSpace");
                c.extend([I32Mul, LocalSet(1)]);
                invoke!("isLineEmpty", "()Z");
                read!("getCurrentLineLength");
                c.extend([
                    I32Eqz,
                    I32And,
                    LocalSet(2),
                    LocalGet(0),
                    I32Const(32),
                    LocalGet(1),
                    ArrayNew(arr),
                    I32Const(0),
                    LocalGet(1),
                    call!(BASE, "output", CHARS),
                    LocalGet(2),
                    If(E),
                ]);
                set!("isLineEmpty", "Z", I32Const(1));
                c.push(End);
            }
            "writeLineSeparator" => {
                locals.push(PAYLOAD);
                invoke!("getLineSeparator", READ);
                c.extend([call!(STR, "toCharArray", "()[C"), LocalSet(1)]);
                write_chars!(1, "output");
                invoke!("setCurrentLineLength", "(I)V", I32Const(0));
            }
            "output" => {
                invoke!("getWriter", "()Ljava/io/Writer;");
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    call!(WRITER, "write", CHARS),
                    LocalGet(0),
                ]);
                read!("getCurrentLineLength");
                c.extend([
                    LocalGet(3),
                    I32Add,
                    call!(BASE, "setCurrentLineLength", "(I)V"),
                ]);
            }
            "write" if d == "(C)V" => {
                let arr = l.classes.load("[C")?;
                invoke!(
                    "write",
                    CHARS,
                    LocalGet(1),
                    ArrayNewFixed {
                        array_type_index: arr,
                        array_size: 1
                    },
                    I32Const(0),
                    I32Const(1)
                );
            }
            "write" if d == STRING => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                    LocalGet(1),
                    call!(STR, "toCharArray", "()[C"),
                    LocalSet(2),
                ]);
                write_chars!(2, "write");
            }
            "write" => {
                locals.extend([I, I, I]);
                let arr = l.classes.load("[C")?;
                c.extend([
                    Block(E),
                    Loop(E),
                    LocalGet(3),
                    I32Const(0),
                    I32LeS,
                    BrIf(1),
                    LocalGet(1),
                    cast(arr),
                    LocalGet(2),
                    LocalGet(3),
                ]);
                read!("getCurrentLineLength");
                read!("getLineLength");
                invoke!("getCanWrapLines", "()Z");
                c.extend([
                    Call(l.import(Import::SwingWriterBreak)),
                    LocalSet(6),
                    LocalSet(5),
                    LocalTee(4),
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(4),
                    call!(BASE, "output", CHARS),
                    End,
                    LocalGet(6),
                    If(E),
                ]);
                invoke!("writeLineSeparator", "()V");
                c.extend([LocalGet(6), I32Const(2), I32Eq, If(E)]);
                invoke!("indent", "()V");
                c.extend([
                    End,
                    End,
                    LocalGet(2),
                    LocalGet(5),
                    I32Add,
                    LocalSet(2),
                    LocalGet(3),
                    LocalGet(5),
                    I32Sub,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
            }
            _ => bail!("unexpected writer {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
