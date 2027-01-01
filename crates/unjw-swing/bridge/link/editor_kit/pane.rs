//! Editor and text panes use virtual kit calls so user kits can replace I/O.
use super::*;
use unjw_swing::api::{
    editor_kit::pane::*,
    text::{BASE_DOC, REPLACE, SET_DOC},
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let next = 1 + l.signature(d)?.params.len() as u32;
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let rich = n == RICH;
    let map = "java/util/HashMap";
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, DOC | DOC_API | ELEMENT | MUT | ATTR),
                )?
                .0,
            )
        };
    }
    macro_rules! special {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($v:expr) => {
            Call(l.string_literal(&$v.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$k,$d)?)])}}
    macro_rules! new{($name:expr,$ctor:expr $(,$arg:expr)*)=>{{
let id=l.allocate(class,$name)?;let init=l.construct(class,&method($name,"<init>",$ctor),id,id)?.context("editor pane delegate")?;
c.extend([l.new_object(id),LocalTee(next),$($arg,)* Call(init),LocalGet(next)]);
}}}
    macro_rules! require {
        ($ty:expr,$msg:expr) => {{
            let ty = l.classes.load($ty)?;
            c.push(LocalGet(1));
            l.type_test(ty, &mut c);
            c.extend([I32Eqz, If(E)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                lit!($msg),
                &mut c,
            );
            c.push(End);
        }};
    }
    macro_rules! doc {
        () => {
            c.extend([LocalGet(0), call!(TEXT_COMPONENT, "getDocument", GET_DOC)])
        };
    }
    macro_rules! kit {
        () => {
            c.extend([LocalGet(0), call!(PANE, "getEditorKit", GET_KIT)])
        };
    }
    match k {
        "<init>" => {
            let parent = if rich {
                PANE
            } else if n == PLAIN_KIT {
                DEFAULT
            } else {
                TEXT_COMPONENT
            };
            let p = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, "<init>", "()V"), p, class)?
                .context("pane superclass")?;
            c.extend([LocalGet(0), Call(init)]);
            if n == PANE {
                locals.push(PAYLOAD);
                new!(map, "()V");
                c.push(LocalSet(next));
                put!("typeHandlers", HANDLERS_MAP, LocalGet(next));
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    call!(PANE, "createDefaultEditorKit", GET_KIT),
                    call!(PANE, "setEditorKit", SET_KIT),
                ]);
                if next == 3 {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        call!(PANE, "setContentType", SINGLE),
                        LocalGet(0),
                        LocalGet(2),
                        call!(PANE, "setText", SINGLE),
                    ]);
                }
            } else if rich && next == 2 {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(RICH, "setStyledDocument", SET_STYLED),
                ]);
            }
        }
        "getViewFactory" => c.push(LocalGet(0)),
        "create" => {
            locals.push(PAYLOAD);
            new!(
                "javax/swing/text/WrappedPlainView",
                "(Ljavax/swing/text/Element;)V",
                LocalGet(1)
            );
        }
        "getUIClassID" => c.push(lit!((if rich { "TextPaneUI" } else { "EditorPaneUI" }))),
        "createDefaultEditorKit" => {
            locals.push(PAYLOAD);
            new!(if rich { STYLED } else { PLAIN_KIT }, "()V");
        }
        "getEditorKit" => {
            get!("kit", KIT_TYPE);
            c.extend([RefIsNull, If(E)]);
            put!(
                "kit",
                KIT_TYPE,
                LocalGet(0),
                call!(PANE, "createDefaultEditorKit", GET_KIT)
            );
            c.push(End);
            get!("kit", KIT_TYPE);
        }
        "getStyledEditorKit" => kit!(),
        "getInputAttributes" => {
            kit!();
            c.push(call!(STYLED, "getInputAttributes", INPUT));
        }
        "getStyledDocument" => doc!(),
        "setEditorKit" if rich => {
            require!(STYLED, "Must be StyledEditorKit");
            c.extend([LocalGet(0), LocalGet(1), special!(PANE, k, d)]);
        }
        "setEditorKit" => {
            locals.push(PAYLOAD);
            get!("kit", KIT_TYPE);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(0),
                call!(KIT, "deinstall", INSTALL),
                End,
            ]);
            put!("kit", KIT_TYPE, LocalGet(1));
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(0),
                call!(KIT, "install", INSTALL),
                LocalGet(0),
                LocalGet(1),
                call!(KIT, "createDefaultDocument", GET_DOC),
                call!(TEXT_COMPONENT, "setDocument", SET_DOC),
                End,
                LocalGet(0),
                lit!("editorKit"),
                LocalGet(2),
                LocalGet(1),
                call!(
                    "javax/swing/JComponent",
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "setDocument" | "setStyledDocument" => {
            if k == "setDocument" {
                require!(DOC_API, "Model must be StyledDocument");
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                special!(TEXT_COMPONENT, "setDocument", SET_DOC),
            ]);
        }
        "paramString" if rich => c.extend([LocalGet(0), special!(PANE, k, d)]),
        "paramString" => {
            // The component debug suffix uses the fields directly, avoiding
            // the default-kit initialization done by getEditorKit().
            locals.push(PAYLOAD);
            let concat = call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
            c.extend([LocalGet(0), special!(TEXT_COMPONENT, k, d)]);
            for (key, ty, prefix) in [
                ("kit", KIT_TYPE, ",kit="),
                ("typeHandlers", HANDLERS_MAP, ",typeHandlers="),
            ] {
                c.extend([lit!(prefix), concat.clone()]);
                get!(key, ty);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(1),
                    call!("java/lang/Object", "toString", MIME),
                    Else,
                    lit!(""),
                    End,
                    concat.clone(),
                ]);
            }
        }
        "getContentType" => {
            get!("kit", KIT_TYPE);
            c.extend([RefIsNull, If(E), RefNull(NULL_REF), Return, End]);
            get!("kit", KIT_TYPE);
            c.push(call!(KIT, "getContentType", MIME));
        }
        "setContentType" => {
            locals.extend([ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(1),
                I32Const(59),
                call!(STR, "indexOf", "(I)I"),
                LocalTee(2),
                I32Const(0),
                I32GeS,
                If(E),
                LocalGet(1),
                call!(STR, "toLowerCase", MIME),
                lit!("text/"),
                call!(STR, "startsWith", "(Ljava/lang/String;)Z"),
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(STR, "substring", "(I)Ljava/lang/String;"),
                special!(PANE, "setCharsetFromContentTypeParameters", SINGLE),
                End,
                LocalGet(1),
                I32Const(0),
                LocalGet(2),
                call!(STR, "substring", "(II)Ljava/lang/String;"),
                call!(STR, "trim", MIME),
                LocalSet(1),
                End,
                LocalGet(1),
                LocalGet(0),
                call!(PANE, "getContentType", MIME),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                If(E),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(PANE, "getEditorKitForContentType", FOR_TYPE),
                LocalTee(3),
                LocalGet(0),
                call!(PANE, "getEditorKit", GET_KIT),
                RefEq,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(3),
                call!(PANE, "setEditorKit", SET_KIT),
                End,
            ]);
        }
        "setText" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            doc!();
            c.extend([
                LocalTee(3),
                I32Const(0),
                LocalGet(3),
                call!(DOC, "getLength", "()I"),
                call!(DOC, "remove", "(II)V"),
                LocalGet(1),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(STR, "isEmpty", "()Z"),
                If(E),
                Return,
                End,
            ]);
            kit!();
            new!("java/io/StringReader", SINGLE, LocalGet(1));
            c.extend([LocalGet(3), I32Const(0), call!(KIT, "read", READ)]);
        }
        "getText" => {
            locals.push(PAYLOAD);
            kit!();
            new!("java/io/StringWriter", "()V");
            doc!();
            c.push(I32Const(0));
            doc!();
            c.extend([
                call!(DOC, "getLength", "()I"),
                call!(KIT, "write", WRITE),
                LocalGet(1),
                call!("java/io/StringWriter", "toString", MIME),
            ]);
        }
        "addStyle" | "getStyle" | "removeStyle" => {
            doc!();
            c.extend((1..next).map(LocalGet));
            c.push(call!(DOC_API, k, d));
        }
        "getLogicalStyle"
        | "setLogicalStyle"
        | "getParagraphAttributes"
        | "getCharacterAttributes" => {
            doc!();
            c.extend([
                LocalGet(0),
                call!(TEXT_COMPONENT, "getCaretPosition", "()I"),
            ]);
            match k {
                "getLogicalStyle" => c.push(call!(DOC_API, k, styled::GET_LOGICAL)),
                "setLogicalStyle" => c.extend([LocalGet(1), call!(DOC_API, k, styled::LOGICAL)]),
                _ => c.extend([
                    call!(
                        DOC_API,
                        if k == "getCharacterAttributes" {
                            "getCharacterElement"
                        } else {
                            "getParagraphElement"
                        },
                        GET_LINE
                    ),
                    call!(ELEMENT, "getAttributes", PARENT),
                ]),
            }
        }
        "setCharacterAttributes" | "setParagraphAttributes" => {
            locals.extend([ValType::I32, ValType::I32, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(TEXT_COMPONENT, "getSelectionStart", "()I"),
                LocalSet(3),
                LocalGet(0),
                call!(TEXT_COMPONENT, "getSelectionEnd", "()I"),
                LocalGet(3),
                I32Sub,
                LocalSet(4),
            ]);
            if k == "setCharacterAttributes" {
                c.extend([
                    LocalGet(4),
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    call!(RICH, "getInputAttributes", INPUT),
                    LocalSet(5),
                    LocalGet(2),
                    If(E),
                    LocalGet(5),
                    LocalGet(5),
                    call!(MUT, "removeAttributes", ALL),
                    End,
                    LocalGet(5),
                    LocalGet(1),
                    call!(MUT, "addAttributes", ALL),
                    Return,
                    End,
                ]);
            }
            doc!();
            c.extend([
                LocalGet(3),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                call!(DOC_API, k, styled::SET_ATTR),
            ]);
        }
        "replaceSelection" | "insertIcon" | "insertComponent" => {
            locals.extend([PAYLOAD, ValType::I32, ValType::I32, PAYLOAD]);
            let embedded = k != "replaceSelection";
            if !embedded {
                c.extend([
                    LocalGet(0),
                    call!(TEXT_COMPONENT, "isEditable", "()Z"),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                ]);
                if !rich {
                    kit!();
                    c.extend([
                        RefTestNonNull(HeapType::Concrete(l.classes.load(STYLED)?)),
                        I32Eqz,
                        If(E),
                        LocalGet(0),
                        LocalGet(1),
                        special!(TEXT_COMPONENT, k, d),
                        Return,
                        End,
                    ]);
                }
            }
            kit!();
            c.extend([call!(STYLED, "getInputAttributes", INPUT), LocalSet(2)]);
            if embedded {
                let (name, sig) = if k == "insertIcon" {
                    (
                        "setIcon",
                        "(Ljavax/swing/text/MutableAttributeSet;Ljavax/swing/Icon;)V",
                    )
                } else {
                    (
                        "setComponent",
                        "(Ljavax/swing/text/MutableAttributeSet;Ljava/awt/Component;)V",
                    )
                };
                c.extend([
                    LocalGet(2),
                    LocalGet(2),
                    call!(MUT, "removeAttributes", ALL),
                    LocalGet(2),
                    LocalGet(1),
                    Call(l.call(class, &method(STYLE, name, sig), false)?),
                    lit!(" "),
                    LocalSet(1),
                ]);
            }
            c.extend([
                LocalGet(0),
                call!(TEXT_COMPONENT, "getSelectionStart", "()I"),
                LocalSet(3),
                LocalGet(0),
                call!(TEXT_COMPONENT, "getSelectionEnd", "()I"),
                LocalGet(3),
                I32Sub,
                LocalSet(4),
            ]);
            doc!();
            c.extend([
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BASE_DOC)?)),
                If(E),
                LocalGet(5),
                LocalGet(3),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                call!(ATTR, "copyAttributes", PARENT),
                call!(BASE_DOC, "replace", REPLACE),
                Else,
                LocalGet(4),
                If(E),
                LocalGet(5),
                LocalGet(3),
                LocalGet(4),
                call!(DOC, "remove", "(II)V"),
                End,
                LocalGet(5),
                LocalGet(3),
                LocalGet(1),
                LocalGet(2),
                call!(ATTR, "copyAttributes", PARENT),
                call!(DOC, "insertString", INSERT_TEXT),
                End,
            ]);
            if embedded {
                c.extend([
                    LocalGet(2),
                    LocalGet(2),
                    call!(MUT, "removeAttributes", ALL),
                ]);
            }
        }
        _ => bail!("unknown pane method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
