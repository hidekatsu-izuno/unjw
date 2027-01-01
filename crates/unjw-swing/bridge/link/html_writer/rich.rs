use super::*;
use unjw_swing::api::{
    html as h,
    style_context::{GET_STYLE, NAMED, STYLE_API},
    styled,
};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($o, $k, $d),
                    matches!($o, DOC | ELEMENT | ATTR | ENUM | STYLE_API),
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
    macro_rules! base{($k:expr,$d:expr $(,$v:expr)*)=>{c.extend([LocalGet(0),$($v,)*call!(BASE,$k,$d)])};}
    macro_rules! own{($k:expr,$d:expr $(,$v:expr)*)=>{c.extend([LocalGet(0),$($v,)*call!(name,$k,$d)])};}
    macro_rules! text {
        ($s:expr) => {
            base!("write", STRING, lit(l, $s))
        };
    }
    macro_rules! simple {
        ($k:expr) => {
            base!($k, "()V")
        };
    }
    macro_rules! attribute {
        ($i:expr,$o:expr,$k:expr,$d:expr) => {{
            let id = l.classes.load($o)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $o.into(),
                        name: $k.into(),
                        descriptor: $d.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                Call(l.initialize(id)),
                LocalGet($i),
                GlobalGet(index),
                call!(ATTR, "getAttribute", GET),
            ]);
        }};
    }
    macro_rules! attrs {
        ($i:expr) => {
            c.extend([LocalGet($i), call!(ELEMENT, "getAttributes", PARENT)])
        };
    }
    macro_rules! named {
        ($i:expr,$s:expr) => {
            c.extend([
                lit(l, $s),
                LocalGet($i),
                call!(ELEMENT, "getName", READ),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
            ])
        };
    }
    macro_rules! style {
        ($i:expr,$k:expr) => {
            attribute!($i, STYLE, $k, VALUE)
        };
    }
    macro_rules! open {
        ($s:expr) => {
            own!("writeStartTag", STRING, lit(l, $s))
        };
    }
    macro_rules! close {
        ($s:expr) => {
            own!("writeEndTag", STRING, lit(l, $s))
        };
    }
    macro_rules! concat {
        () => {
            call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;")
        };
    }
    match (name, key) {
        (MINIMAL, "write") => {
            open!("<html>");
            own!("writeHeader", "()V");
            own!("writeBody", "()V");
            close!("</html>");
        }
        (MINIMAL, "writeStartTag" | "writeEndTag") => {
            if key == "writeEndTag" {
                simple!("decrIndent");
            }
            simple!("indent");
            base!("write", STRING, LocalGet(1));
            base!("write", "(C)V", I32Const(10));
            if key == "writeStartTag" {
                simple!("incrIndent");
            }
        }
        (MINIMAL, "writeHeader") => {
            for s in ["<head>", "<style>", "<!--"] {
                open!(s);
            }
            own!("writeStyles", "()V");
            for s in ["-->", "</style>", "</head>"] {
                close!(s);
            }
        }
        (MINIMAL, "writeStyles") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            base!("getDocument", GET_DOC);
            c.extend([
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(styled::DOC)?)),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(styled::DOC, "getStyleNames", "()Ljava/util/Enumeration;"),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                LocalGet(2),
                call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
                call!(styled::DOC, "getStyle", GET_STYLE),
                LocalTee(3),
                call!(ATTR, "getAttributeCount", "()I"),
                I32Const(1),
                I32LeS,
                BrIf(0),
            ]);
            simple!("indent");
            text!("p.");
            base!(
                "write",
                STRING,
                LocalGet(3),
                call!(STYLE_API, "getName", READ)
            );
            text!(" {\n");
            simple!("incrIndent");
            base!("writeAttributes", ALL, LocalGet(3));
            simple!("decrIndent");
            simple!("indent");
            text!("}\n");
            c.extend([Br(0), End, End]);
        }
        (MINIMAL, "writeBody") => {
            locals.extend([PAYLOAD, PAYLOAD, I]);
            base!("getElementIterator", GET_ITER);
            c.extend([LocalTee(1), call!(ITER, "current", GET_ROOT), Drop]);
            open!("<body>");
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(1),
                call!(ITER, "next", GET_ROOT),
                LocalTee(2),
                RefIsNull,
                BrIf(1),
                LocalGet(0),
                LocalGet(2),
                call!(BASE, "inRange", TEST),
                I32Eqz,
                BrIf(0),
                LocalGet(2),
                call!(ELEMENT, "isLeaf", "()Z"),
                I32Eqz,
                If(E),
                LocalGet(3),
                If(E),
            ]);
            own!("writeEndParagraph", "()V");
            c.extend([End, I32Const(0), LocalSet(3)]);
            own!("writeStartParagraph", ELEMENT_ARG, LocalGet(2));
            c.push(Else);
            own!("isText", TEST, LocalGet(2));
            c.push(If(E));
            own!("writeContent", CONTENT, LocalGet(2), LocalGet(3), I32Eqz);
            c.push(Else);
            own!("writeLeaf", ELEMENT_ARG, LocalGet(2));
            c.extend([
                End,
                I32Const(1),
                LocalSet(3),
                End,
                Br(0),
                End,
                End,
                LocalGet(3),
                If(E),
            ]);
            own!("writeEndParagraph", "()V");
            c.push(End);
            close!("</body>");
        }
        (MINIMAL, "writeStartParagraph") => {
            locals.push(PAYLOAD);
            attrs!(1);
            c.push(LocalSet(2));
            style!(2, "ResolveAttribute");
            c.extend([
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(NAMED)?)),
                If(E),
            ]);
            own!(
                "writeStartTag",
                STRING,
                lit(l, "<p class="),
                LocalGet(2),
                call!(STYLE_API, "getName", READ),
                concat!(),
                lit(l, ">"),
                concat!()
            );
            c.push(Else);
            open!("<p>");
            c.push(End);
        }
        (MINIMAL, "writeEndParagraph") => {
            own!("endMask", "()V");
            own!("inFontTag", "()Z");
            c.push(If(E));
            own!("endSpan", "()V");
            c.push(Else);
            text!("\n");
            c.push(End);
            close!("</p>");
        }
        (MINIMAL, "isText") => named!(1, "content"),
        (MINIMAL, "writeLeaf") => {
            simple!("indent");
            for (s, k) in [("icon", "writeImage"), ("component", "writeComponent")] {
                named!(1, s);
                c.push(If(E));
                own!(k, ELEMENT_ARG, LocalGet(1));
                c.push(End);
            }
        }
        (MINIMAL, "writeImage" | "writeComponent") => {}
        (MINIMAL, "writeContent") => {
            locals.push(PAYLOAD);
            attrs!(1);
            c.push(LocalSet(3));
            own!("writeNonHTMLAttributes", ALL, LocalGet(3));
            c.extend([LocalGet(2), If(E)]);
            simple!("indent");
            c.push(End);
            own!("writeHTMLTags", ALL, LocalGet(3));
            base!("text", ELEMENT_ARG, LocalGet(1));
        }
        (MINIMAL, "writeHTMLTags") => {
            locals.push(I);
            get!("fontMask", "I");
            c.push(LocalSet(2));
            for (k, b, t) in [
                ("isUnderline", 4, "<u>"),
                ("isItalic", 2, "<i>"),
                ("isBold", 1, "<b>"),
            ] {
                c.extend([
                    LocalGet(2),
                    I32Const(b),
                    I32And,
                    I32Eqz,
                    LocalGet(1),
                    Call(l.call(
                        class,
                        &method(STYLE, k, "(Ljavax/swing/text/AttributeSet;)Z"),
                        false,
                    )?),
                    I32And,
                    If(E),
                ]);
                text!(t);
                c.extend([LocalGet(2), I32Const(b), I32Or, LocalSet(2), End]);
            }
            set!("fontMask", "I", LocalGet(2));
        }
        (MINIMAL, "endMask") => {
            for (b, t) in [(1, "</b>"), (2, "</i>"), (4, "</u>")] {
                get!("fontMask", "I");
                c.extend([I32Const(b), I32And, If(E)]);
                text!(t);
                c.push(End);
            }
            set!("fontMask", "I", I32Const(0));
        }
        (MINIMAL, "text") => {
            locals.push(PAYLOAD);
            base!("getText", GET_TEXT, LocalGet(1));
            c.extend([
                LocalTee(2),
                lit(l, "\n"),
                call!(STR, "endsWith", "(Ljava/lang/String;)Z"),
                If(E),
                LocalGet(2),
                I32Const(0),
                LocalGet(2),
                call!(STR, "length", "()I"),
                I32Const(1),
                I32Sub,
                call!(STR, "substring", "(II)Ljava/lang/String;"),
                LocalSet(2),
                End,
            ]);
            base!("write", STRING, LocalGet(2));
        }
        (MINIMAL, "inFontTag") => {
            get!("fontAttributes", SET);
            c.extend([RefIsNull, I32Eqz]);
        }
        (MINIMAL, "endFontTag" | "endSpan") => {
            text!("\n");
            close!(if key == "endFontTag" {
                "</font>"
            } else {
                "</span>"
            });
            set!("fontAttributes", SET, RefNull(NULL_REF));
        }
        (MINIMAL, "startFontTag") => {
            own!("inFontTag", "()Z");
            c.push(If(E));
            own!("endFontTag", "()V");
            c.push(End);
            own!(
                "writeStartTag",
                STRING,
                lit(l, "<font style=\""),
                LocalGet(1),
                concat!(),
                lit(l, "\">"),
                concat!()
            );
        }
        (MINIMAL, "writeNonHTMLAttributes") => {
            locals.extend([PAYLOAD, PAYLOAD, I]);
            own!("inFontTag", "()Z");
            c.push(If(E));
            get!("fontAttributes", SET);
            c.extend([
                LocalGet(1),
                call!(ATTR, "isEqual", "(Ljavax/swing/text/AttributeSet;)Z"),
                If(E),
                Return,
                End,
                End,
                lit(l, ""),
                LocalSet(2),
            ]);
            for (name, prefix) in [
                ("Foreground", "color: #"),
                ("FontSize", "font-size: "),
                ("FontFamily", "font-family: "),
            ] {
                style!(1, name);
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    call!(STR, "length", "()I"),
                    If(E),
                    LocalGet(2),
                    lit(l, "; "),
                    concat!(),
                    LocalSet(2),
                    End,
                    LocalGet(2),
                    lit(l, prefix),
                    concat!(),
                ]);
                if name == "Foreground" {
                    c.extend([
                        I32Const(0x1000000),
                        LocalGet(3),
                        call!("java/awt/Color", "getRGB", "()I"),
                        I32Const(0xffffff),
                        I32And,
                        I32Or,
                        Call(l.call(
                            class,
                            &method("java/lang/Integer", "toHexString", "(I)Ljava/lang/String;"),
                            false,
                        )?),
                        I32Const(1),
                        call!(STR, "substring", "(I)Ljava/lang/String;"),
                        concat!(),
                    ]);
                } else {
                    c.extend([
                        LocalGet(3),
                        call!("java/lang/Object", "toString", READ),
                        concat!(),
                    ]);
                }
                if name == "FontSize" {
                    c.extend([lit(l, "pt"), concat!()]);
                }
                c.extend([LocalSet(2), End]);
            }
            own!("inFontTag", "()Z");
            c.extend([LocalTee(4), If(E)]);
            own!("endMask", "()V");
            own!("endSpan", "()V");
            c.push(End);
            c.extend([LocalGet(2), call!(STR, "length", "()I"), If(E)]);
            own!("endMask", "()V");
            own!(
                "writeStartTag",
                STRING,
                lit(l, "<span style=\""),
                LocalGet(2),
                concat!(),
                lit(l, "\">"),
                concat!()
            );
            c.extend([LocalGet(4), If(E)]);
            simple!("indent");
            c.push(End);
            set!("fontAttributes", SET, LocalGet(1));
            c.push(End);
        }
        (HTML, "write") => {
            locals.extend([PAYLOAD, I]);
            base!("setCurrentLineLength", "(I)V", I32Const(0));
            base!("setCanWrapLines", "(Z)V", I32Const(0));
            set!("wroteHead", "Z", I32Const(0));
            set!("inPre", "Z", I32Const(0));
            set!("inContent", "Z", I32Const(0));
            base!("getDocument", GET_DOC);
            c.extend([call!(DOC, "getDefaultRootElement", GET_ROOT), LocalSet(1)]);
            named!(1, "html");
            c.push(If(E));
            own!("writeElement", ELEMENT_ARG, LocalGet(1));
            c.extend([Return, End]);
            // The initial HTMLDocument has a body with one ordinary paragraph.
            // Plain sections supplied by custom styled documents need the same wrapper.
            text!("<html>\n");
            simple!("incrIndent");
            get!("completeDoc", "Z");
            c.push(If(E));
            simple!("indent");
            text!("<head>\n\n");
            simple!("indent");
            text!("</head>\n");
            c.push(End);
            simple!("indent");
            text!("<body>\n");
            simple!("incrIndent");
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(1),
                call!(ELEMENT, "getElementCount", "()I"),
                I32GeS,
                BrIf(1),
            ]);
            own!(
                "writeElement",
                ELEMENT_ARG,
                LocalGet(1),
                LocalGet(2),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;")
            );
            c.extend([
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
            simple!("decrIndent");
            simple!("indent");
            text!("</body>\n");
            simple!("decrIndent");
            text!("</html>\n");
        }
        (HTML, "writeElement") => {
            locals.extend([I, I]);
            get!("completeDoc", "Z");
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BASE, "inRange", TEST),
                I32Or,
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(ELEMENT, "isLeaf", "()Z"),
                If(E),
            ]);
            own!("emptyTag", ELEMENT_ARG, LocalGet(1));
            c.extend([Return, End]);
            own!("synthesizedElement", TEST, LocalGet(1));
            c.extend([LocalTee(3), I32Eqz, If(E)]);
            own!("startTag", ELEMENT_ARG, LocalGet(1));
            simple!("incrIndent");
            c.push(End);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(1),
                call!(ELEMENT, "getElementCount", "()I"),
                I32GeS,
                BrIf(1),
            ]);
            own!(
                "writeElement",
                ELEMENT_ARG,
                LocalGet(1),
                LocalGet(2),
                call!(ELEMENT, "getElement", "(I)Ljavax/swing/text/Element;")
            );
            c.extend([
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(3),
                I32Eqz,
                If(E),
            ]);
            simple!("decrIndent");
            own!("endTag", ELEMENT_ARG, LocalGet(1));
            c.push(End);
        }
        (HTML, "synthesizedElement") => {
            named!(1, "p-implied");
            get!("inPre", "Z");
            named!(1, "p");
            c.extend([I32And, I32Or]);
        }
        (HTML, "matchNameAttribute" | "isBlockTag") => {
            locals.push(PAYLOAD);
            style!(1, "NameAttribute");
            let i = if key == "isBlockTag" { 2 } else { 3 };
            c.extend([
                LocalTee(i),
                RefTestNonNull(HeapType::Concrete(l.classes.load(h::TAG)?)),
                If(BlockType::Result(I)),
                LocalGet(i),
            ]);
            if i == 2 {
                c.push(call!(h::TAG, "isBlock", "()Z"));
            } else {
                c.extend([LocalGet(2), RefEq]);
            }
            c.extend([Else, I32Const(0), End]);
        }
        (HTML, "emptyTag") => {
            locals.extend([PAYLOAD, I]);
            attrs!(1);
            c.push(LocalSet(2));
            get!("inContent", "Z");
            get!("inPre", "Z");
            c.push(I32Or);
            base!("getCurrentLineLength", "()I");
            c.extend([I32Or, I32Eqz, If(E)]);
            simple!("indent");
            c.push(End);
            own!("closeOutUnwantedEmbeddedTags", ALL, LocalGet(2));
            own!("writeEmbeddedTags", ALL, LocalGet(2));
            named!(1, "content");
            c.push(If(E));
            set!("inContent", "Z", I32Const(1));
            base!("text", ELEMENT_ARG, LocalGet(1));
            c.extend([Return, End]);
            named!(1, "comment");
            c.push(If(E));
            own!("comment", ELEMENT_ARG, LocalGet(1));
            c.extend([Return, End]);
            attribute!(2, h::ATTRIBUTE, "ENDTAG", h::ATTRIBUTE_TYPE);
            c.extend([RefIsNull, I32Eqz, LocalTee(3), If(E)]);
            text!("</");
            c.push(Else);
            text!("<");
            c.push(End);
            base!(
                "write",
                STRING,
                LocalGet(1),
                call!(ELEMENT, "getName", READ)
            );
            c.push(LocalGet(0));
            attrs!(1);
            c.push(call!(BASE, "writeAttributes", ALL));
            text!(">");
            named!(1, "title");
            c.extend([LocalGet(3), I32Eqz, I32And, If(E), LocalGet(0)]);
            base!("getDocument", GET_DOC);
            c.extend([
                lit(l, "title"),
                call!(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                call!(BASE, "write", STRING),
                Else,
            ]);
            get!("inContent", "Z");
            c.extend([I32Eqz, If(E)]);
            simple!("writeLineSeparator");
            c.extend([End, End]);
        }
        (HTML, "comment") => {
            locals.push(PAYLOAD);
            attrs!(1);
            c.push(LocalSet(2));
            text!("<!--");
            c.push(LocalGet(0));
            attribute!(2, h::ATTRIBUTE, "COMMENT", h::ATTRIBUTE_TYPE);
            c.push(call!(BASE, "write", STRING));
            text!("-->\n");
        }
        (HTML, "startTag" | "endTag") => {
            let open = key == "startTag";
            own!("closeOutUnwantedEmbeddedTags", ALL, RefNull(NULL_REF));
            own!("synthesizedElement", TEST, LocalGet(1));
            c.extend([If(E), Return, End]);
            get!("inContent", "Z");
            c.push(If(E));
            base!("isLineEmpty", "()Z");
            get!("inPre", "Z");
            c.extend([I32Or, I32Eqz, If(E)]);
            simple!("writeLineSeparator");
            c.push(End);
            set!("inContent", "Z", I32Const(0));
            c.push(End);
            if open {
                named!(1, "head");
                c.push(If(E));
                set!("wroteHead", "Z", I32Const(1));
                c.push(End);
                named!(1, "body");
                get!("completeDoc", "Z");
                c.push(I32And);
                get!("wroteHead", "Z");
                c.extend([I32Eqz, I32And, If(E)]);
                simple!("indent");
                text!("<head>\n\n");
                simple!("indent");
                text!("</head>\n");
                set!("wroteHead", "Z", I32Const(1));
                c.push(End);
            }
            get!("inPre", "Z");
            c.extend([I32Eqz, If(E)]);
            simple!("indent");
            c.push(End);
            named!(1, "pre");
            c.push(If(E));
            set!("inPre", "Z", I32Const(i32::from(open)));
            if open {
                set!(
                    "preEndOffset",
                    "I",
                    LocalGet(1),
                    call!(ELEMENT, "getEndOffset", "()I")
                );
            }
            c.push(End);
            text!(if open { "<" } else { "</" });
            named!(1, "paragraph");
            c.push(If(E));
            text!(if open {
                "p style=\"margin-top: 0\""
            } else {
                "p"
            });
            c.push(Else);
            base!(
                "write",
                STRING,
                LocalGet(1),
                call!(ELEMENT, "getName", READ)
            );
            if open {
                c.push(LocalGet(0));
                attrs!(1);
                c.push(call!(BASE, "writeAttributes", ALL));
            }
            c.push(End);
            text!(">");
            get!("inPre", "Z");
            c.extend([I32Eqz, If(E)]);
            simple!("writeLineSeparator");
            c.push(End);
            if open {
                for (elem, k) in [("textarea", "textAreaContent"), ("select", "selectContent")] {
                    named!(1, elem);
                    c.extend([If(E), LocalGet(0)]);
                    attrs!(1);
                    c.extend([call!(HTML, k, ALL), End]);
                }
            }
        }
        (HTML, "text") => {
            locals.extend([I, I]);
            set!("replaceEntities", "Z", I32Const(1));
            get!("inPre", "Z");
            c.push(If(E));
            for (index, method_name, arithmetic) in
                [(2, "getStartOffset", "max"), (3, "getEndOffset", "min")]
            {
                base!(method_name, "()I");
                c.extend([
                    LocalGet(1),
                    call!(ELEMENT, method_name, "()I"),
                    Call(l.call(class, &method("java/lang/Math", arithmetic, "(II)I"), false)?),
                    LocalSet(index),
                ]);
            }
            c.extend([LocalGet(3), LocalGet(3)]);
            get!("preEndOffset", "I");
            c.extend([
                I32Eq,
                I32Sub,
                LocalTee(3),
                LocalGet(2),
                I32GtS,
                If(E),
                LocalGet(0),
            ]);
            base!("getDocument", GET_DOC);
            c.extend([
                LocalGet(2),
                LocalGet(3),
                LocalGet(2),
                I32Sub,
                call!(DOC, "getText", TEXT_READ),
                call!(BASE, "write", STRING),
                End,
                Else,
            ]);
            base!("setCanWrapLines", "(Z)V", I32Const(1));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(BASE, key, ELEMENT_ARG), false)?
                        .0,
                ),
            ]);
            base!("setCanWrapLines", "(Z)V", I32Const(0));
            c.push(End);
            set!("replaceEntities", "Z", I32Const(0));
        }
        (HTML, "output") => {
            let arr = l.classes.load("[C")?;
            get!("replaceEntities", "Z");
            c.extend([
                If(E),
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                LocalGet(3),
                Call(l.import(Import::SwingWriterEntities)),
                LocalTee(1),
                cast(arr),
                ArrayLen,
                LocalSet(3),
                I32Const(0),
                LocalSet(2),
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(l.special_call(class, &method(BASE, key, CHARS), false)?.0),
            ]);
        }
        (HTML, "writeLineSeparator") => {
            locals.push(I);
            get!("replaceEntities", "Z");
            c.push(LocalSet(1));
            set!("replaceEntities", "Z", I32Const(0));
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(BASE, key, "()V"), false)?.0),
            ]);
            set!("replaceEntities", "Z", LocalGet(1));
        }
        (OPTION, "<init>") => {
            set!(
                "attr",
                SET,
                LocalGet(1),
                call!(ATTR, "copyAttributes", PARENT)
            );
            c.extend([LocalGet(0), cast(class)]);
            attribute!(1, h::ATTRIBUTE, "SELECTED", h::ATTRIBUTE_TYPE);
            c.extend([
                RefIsNull,
                I32Eqz,
                store(class, slot(l, class, m, OPTION, "selected", "Z")?),
            ]);
        }
        (OPTION, "setLabel") => set!("label", LINE, LocalGet(1)),
        (OPTION, "setSelection") => set!("selected", "Z", LocalGet(1)),
        (OPTION, "getLabel" | "toString") => get!("label", LINE),
        (OPTION, "getAttributes") => get!("attr", SET),
        (OPTION, "isSelected") => get!("selected", "Z"),
        (OPTION, "getValue") => {
            locals.push(PAYLOAD);
            get!("attr", SET);
            c.push(LocalSet(1));
            attribute!(1, h::ATTRIBUTE, "VALUE", h::ATTRIBUTE_TYPE);
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            get!("label", LINE);
            c.extend([Return, End, LocalGet(1)]);
        }
        (HTML, "writeOption") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            simple!("indent");
            text!("<option");
            c.extend([
                LocalGet(1),
                call!(OPTION, "getAttributes", PARENT),
                LocalSet(2),
            ]);
            attribute!(2, h::ATTRIBUTE, "VALUE", h::ATTRIBUTE_TYPE);
            c.extend([LocalTee(3), RefIsNull, I32Eqz, If(E)]);
            text!(" value=\"");
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!("java/lang/Object", "toString", READ),
            ]);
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
            c.push(call!(BASE, "write", STRING));
            text!("\"");
            c.extend([End, LocalGet(1), call!(OPTION, "isSelected", "()Z"), If(E)]);
            text!(" selected");
            c.push(End);
            text!(">");
            base!(
                "write",
                STRING,
                LocalGet(1),
                call!(OPTION, "getLabel", READ)
            );
            simple!("writeLineSeparator");
        }
        (HTML, "textAreaContent" | "selectContent") => {
            locals.extend([PAYLOAD, I]);
            style!(1, "ModelAttribute");
            c.push(LocalTee(2));
            let list = "javax/swing/ListModel";
            let area = key == "textAreaContent";
            let model = l.classes.load(if area { DOC } else { list })?;
            l.type_test(model, &mut c);
            c.extend([I32Eqz, If(E), Return, End]);
            simple!("incrIndent");
            if area {
                simple!("indent");
                set!("replaceEntities", "Z", I32Const(1));
                base!(
                    "write",
                    STRING,
                    LocalGet(2),
                    I32Const(0),
                    LocalGet(2),
                    call!(DOC, "getLength", "()I"),
                    call!(DOC, "getText", TEXT_READ)
                );
                set!("replaceEntities", "Z", I32Const(0));
                simple!("writeLineSeparator");
            } else {
                c.extend([
                    Block(E),
                    Loop(E),
                    LocalGet(3),
                    LocalGet(2),
                    Call(
                        l.virtual_call(class, &method(list, "getSize", "()I"), true)?
                            .0,
                    ),
                    I32GeS,
                    BrIf(1),
                ]);
                own!(
                    "writeOption",
                    OPTION_ARG,
                    LocalGet(2),
                    LocalGet(3),
                    Call(
                        l.virtual_call(
                            class,
                            &method(list, "getElementAt", "(I)Ljava/lang/Object;"),
                            true
                        )?
                        .0
                    )
                );
                c.extend([
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
            }
            simple!("decrIndent");
        }
        (HTML, "writeEmbeddedTags") => {
            const V: &str = "java/util/Vector";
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
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(h::TAG)?)),
                I32Eqz,
                BrIf(0),
                LocalGet(3),
                call!(h::TAG, "toString", READ),
                lit(l, "form"),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                BrIf(0),
            ]);
            get!("tags", VECTOR);
            c.extend([
                LocalGet(3),
                call!(V, "contains", "(Ljava/lang/Object;)Z"),
                BrIf(0),
            ]);
            text!("<");
            base!(
                "write",
                STRING,
                LocalGet(3),
                call!(h::TAG, "toString", READ)
            );
            c.extend([
                LocalGet(1),
                LocalGet(3),
                call!(ATTR, "getAttribute", GET),
                LocalTee(4),
            ]);
            let attr = l.classes.load(ATTR)?;
            l.type_test(attr, &mut c);
            c.push(If(E));
            base!("writeAttributes", ALL, LocalGet(4));
            c.push(End);
            text!(">");
            for (prop, i) in [("tags", 3), ("tagValues", 4)] {
                get!(prop, VECTOR);
                c.extend([LocalGet(i), call!(V, "addElement", "(Ljava/lang/Object;)V")]);
            }
            c.extend([Br(0), End, End]);
        }
        (HTML, "closeOutUnwantedEmbeddedTags") => {
            const V: &str = "java/util/Vector";
            locals.extend([I, I, PAYLOAD, PAYLOAD]);
            get!("tags", VECTOR);
            c.extend([
                call!(V, "size", "()I"),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(3),
                LocalGet(2),
                I32GeS,
                BrIf(1),
            ]);
            for (prop, i) in [("tags", 4), ("tagValues", 5)] {
                get!(prop, VECTOR);
                c.extend([
                    LocalGet(3),
                    call!(V, "elementAt", "(I)Ljava/lang/Object;"),
                    LocalSet(i),
                ]);
            }
            c.extend([
                LocalGet(1),
                RefIsNull,
                BrIf(1),
                LocalGet(1),
                LocalGet(4),
                call!(ATTR, "isDefined", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(5),
                LocalGet(1),
                LocalGet(4),
                call!(ATTR, "getAttribute", GET),
                Call(l.call(
                    class,
                    &method(
                        "java/util/Objects",
                        "equals",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                    ),
                    false,
                )?),
                I32Eqz,
                BrIf(1),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(3),
                I32LeS,
                BrIf(1),
                LocalGet(2),
                I32Const(1),
                I32Sub,
                LocalSet(2),
            ]);
            text!("</");
            c.push(LocalGet(0));
            get!("tags", VECTOR);
            c.extend([
                LocalGet(2),
                call!(V, "elementAt", "(I)Ljava/lang/Object;"),
                call!(h::TAG, "toString", READ),
                call!(BASE, "write", STRING),
            ]);
            text!(">");
            for prop in ["tags", "tagValues"] {
                get!(prop, VECTOR);
                c.extend([LocalGet(2), call!(V, "removeElementAt", "(I)V")]);
            }
            c.extend([Br(0), End, End]);
        }
        _ => bail!("unexpected HTML writer method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
