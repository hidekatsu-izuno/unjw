//! Keep accessible objects in the application heap. Rebuild the hyperlink
//! index lazily after document changes and notify the pane on activation.
use super::*;
use unjw_swing::api::{
    accessible::{ACCESS_TEXT, CONTEXT_GET},
    component::COMPONENT,
    editor_kit::access::{
        ACTION_DESC, ACTION_OBJECT, BASE, CHILD, CHILD_INIT, DOC_TYPE, HTML, LINK, LIST_TYPE,
        LISTEN, OWNER, ROLE, ROOT, SUPER_LINK, SUPPORT, SUPPORT_INIT, SUPPORT_TYPE,
    },
    element_cursor::ITER,
    html, html_kit,
    icon::CONTEXT,
    text,
};
const LIST: &str = "java/util/ArrayList";
const EVENT: &str = "javax/swing/event/HyperlinkEvent";
const TYPE: &str = "javax/swing/event/HyperlinkEvent$EventType";
const CTX: &str = "javax/accessibility/AccessibleContext";
const STATE: &str = "javax/accessibility/AccessibleState";
const URL: &str = "java/net/URL";
const VOID: &str = "()V";
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($target:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($target, $name, $desc),
                    matches!($target, DOC | ELEMENT | ATTR),
                )?
                .0,
            )
        };
    }
    macro_rules! get {
        ($t:expr,$key:expr,$ty:expr,$idx:expr) => {{
            let id = l.classes.load($t)?;
            field(id, read_slot(l, class, m, $t, $key, $ty)?, $idx, &mut c)
        }};
    }
    macro_rules! set {
        ($t:expr,$key:expr,$ty:expr) => {
            store(class, slot(l, class, m, $t, $key, $ty)?)
        };
    }
    macro_rules! constant {
        ($t:expr,$key:expr) => {{
            let id = l.classes.load($t)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $key.into(),
                        descriptor: format!("L{};", $t),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(idx)]);
        }};
    }
    macro_rules! new{($t:expr,$ctor:expr,$idx:expr $(,$arg:expr)*)=>{{
let id=l.allocate(class,$t)?;let init=l.construct(class,&method($t,"<init>",$ctor),id,id)?.context("editor accessibility")?;
c.extend([l.new_object(id),LocalTee($idx),$($arg,)*Call(init)]);
}}}
    macro_rules! pane {
        () => {
            get!(BASE, "pane", OWNER, 0)
        };
    }
    macro_rules! links {
        () => {
            get!(SUPPORT, "hyperlinks", LIST_TYPE, 0)
        };
    }
    macro_rules! href {
        ($i:expr,$tmp:expr) => {{
            c.extend([
                LocalGet($i),
                call!(
                    ELEMENT,
                    "getAttributes",
                    "()Ljavax/swing/text/AttributeSet;"
                ),
            ]);
            constant!(html::TAG, "A");
            c.extend([
                call!(ATTR, "getAttribute", unjw_swing::api::attributes::GET),
                LocalTee($tmp),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet($tmp),
            ]);
            constant!(html::ATTRIBUTE, "HREF");
            c.extend([
                call!(ATTR, "getAttribute", unjw_swing::api::attributes::GET),
                End,
            ]);
        }};
    }
    if n == html_kit::KIT {
        locals.push(PAYLOAD);
        get!(html_kit::KIT, "theEditor", OWNER, 0);
        c.extend([
            LocalTee(1),
            RefIsNull,
            If(E),
            RefNull(NULL_REF),
            Return,
            End,
        ]);
        let cache = slot(l, class, m, n, "accessibleContext", CONTEXT)?;
        field(class, cache, 0, &mut c);
        c.extend([RefIsNull, If(E)]);
        locals.push(PAYLOAD);
        new!(ROOT, INSTALL, 2, LocalGet(1));
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(2),
            store(class, cache),
            End,
        ]);
        field(class, cache, 0, &mut c);
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    if matches!(n, ROOT | CHILD) {
        macro_rules! editor {
            () => {
                get!(n, "pane", OWNER, 0)
            };
        }
        macro_rules! tag {
            ($key:expr) => {{
                c.extend([
                    Call(l.string_literal(&$key.encode_utf16().collect::<Vec<_>>()).1),
                    LocalGet(4),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                ]);
            }};
        }
        match k {
            "<init>" => {
                let (base, descriptor) = if n == CHILD {
                    ("javax/accessibility/AccessibleContext", "()V")
                } else {
                    (ACCESS_TEXT, "(Ljavax/swing/text/JTextComponent;)V")
                };
                let parent = l.classes.load(base)?;
                let init = l
                    .construct(class, &method(base, k, descriptor), parent, class)?
                    .context("HTML accessibility")?;
                c.push(LocalGet(0));
                if n != CHILD {
                    c.push(LocalGet(1));
                }
                c.extend([
                    Call(init),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    set!(n, "pane", OWNER),
                ]);
                if n == CHILD {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(2),
                        set!(n, "element", NODE),
                        LocalGet(0),
                        cast(class),
                        LocalGet(3),
                        set!(n, "index", "I"),
                    ]);
                }
            }
            "getAccessibleContext" => c.push(LocalGet(0)),
            "getAccessibleIndexInParent" => {
                if n == ROOT {
                    c.push(I32Const(-1));
                } else {
                    get!(n, "index", "I", 0);
                }
            }
            "getAccessibleRole" | "getAccessibleName" | "getAccessibleText" => {
                locals.extend([PAYLOAD; 4]);
                if n == CHILD {
                    get!(n, "element", NODE, 0);
                    c.extend([LocalTee(1), call!(ELEMENT, "getName", MIME), LocalSet(4)]);
                    for (name, role) in [("img", "ICON"), ("table", "TABLE")] {
                        tag!(name);
                        c.push(If(E));
                        if k == "getAccessibleRole" {
                            constant!(ROLE, role);
                        } else if k == "getAccessibleText" {
                            c.push(RefNull(NULL_REF));
                        } else if name == "img" {
                            c.extend([
                                LocalGet(1),
                                call!(
                                    ELEMENT,
                                    "getAttributes",
                                    "()Ljavax/swing/text/AttributeSet;"
                                ),
                            ]);
                            constant!(html::ATTRIBUTE, "ALT");
                            c.push(call!(
                                ATTR,
                                "getAttribute",
                                unjw_swing::api::attributes::GET
                            ));
                        } else {
                            constant!(ROLE, role);
                            c.push(call!(ROLE, "toString", MIME));
                        }
                        c.extend([Return, End]);
                    }
                }
                if k == "getAccessibleRole" {
                    constant!(ROLE, "TEXT");
                } else if k == "getAccessibleText" {
                    c.push(if n == CHILD {
                        LocalGet(0)
                    } else {
                        RefNull(NULL_REF)
                    });
                } else {
                    editor!();
                    c.extend([
                        call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                        Call(
                            l.string_literal(&"title".encode_utf16().collect::<Vec<_>>())
                                .1,
                        ),
                        call!(DOC, "getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    ]);
                }
            }
            "getAccessibleDescription" => {
                editor!();
                c.push(call!(PANE, "getContentType", MIME));
            }
            "getAccessibleChildrenCount" | "getAccessibleChild" | "getAccessibleAt" => {
                let count = k == "getAccessibleChildrenCount";
                let hit = k == "getAccessibleAt";
                if n == CHILD {
                    c.push(if count {
                        I32Const(0)
                    } else {
                        RefNull(NULL_REF)
                    });
                } else {
                    if count {
                        locals.push(PAYLOAD);
                    }
                    locals.extend([
                        PAYLOAD,
                        PAYLOAD,
                        PAYLOAD,
                        ValType::I32,
                        PAYLOAD,
                        ValType::I32,
                        ValType::I32,
                    ]);
                    if hit {
                        c.extend([
                            LocalGet(1),
                            RefIsNull,
                            If(E),
                            RefNull(NULL_REF),
                            Return,
                            End,
                        ]);
                        editor!();
                        c.extend([
                            LocalGet(1),
                            call!(TEXT_COMPONENT, "viewToModel", "(Ljava/awt/Point;)I"),
                            LocalSet(8),
                        ]);
                    }
                    editor!();
                    c.extend([call!(TEXT_COMPONENT, "getDocument", GET_DOC), LocalSet(3)]);
                    new!(ITER, "(Ljavax/swing/text/Document;)V", 2, LocalGet(3));
                    c.extend([
                        Block(E),
                        Loop(E),
                        LocalGet(2),
                        call!(ITER, "next", text::GET_ROOT),
                        LocalTee(3),
                        RefIsNull,
                        BrIf(1),
                        LocalGet(3),
                        call!(ELEMENT, "getStartOffset", "()I"),
                        LocalGet(7),
                        I32LtS,
                        BrIf(0),
                        LocalGet(3),
                        call!(ELEMENT, "getName", MIME),
                        LocalSet(4),
                    ]);
                    tag!("table");
                    c.push(If(E));
                    c.extend([
                        LocalGet(3),
                        call!(ELEMENT, "getEndOffset", "()I"),
                        LocalSet(7),
                        Else,
                    ]);
                    tag!("content");
                    tag!("img");
                    c.push(I32Or);
                    tag!("caption");
                    c.extend([I32Or, I32Eqz, BrIf(1), End]);
                    if !count {
                        if hit {
                            c.extend([
                                LocalGet(8),
                                LocalGet(3),
                                call!(ELEMENT, "getStartOffset", "()I"),
                                I32GeS,
                                LocalGet(8),
                                LocalGet(3),
                                call!(ELEMENT, "getEndOffset", "()I"),
                                I32LtS,
                                I32And,
                            ]);
                        } else {
                            c.extend([LocalGet(1), LocalGet(5), I32Eq]);
                        }
                        c.push(If(E));
                        for (tag, ty) in [
                            ("img", unjw_swing::api::html_nodes::ICON),
                            ("table", unjw_swing::api::html_table_access::TABLE),
                            ("", unjw_swing::api::html_nodes::TEXT),
                        ] {
                            if !tag.is_empty() {
                                tag!(tag);
                                c.push(If(E));
                            }
                            editor!();
                            c.push(LocalSet(4));
                            new!(ty, CHILD_INIT, 6, LocalGet(4), LocalGet(3), LocalGet(5));
                            c.extend([LocalGet(6), Return]);
                            if !tag.is_empty() {
                                c.push(End);
                            }
                        }
                        c.push(End);
                    }
                    c.extend([
                        LocalGet(5),
                        I32Const(1),
                        I32Add,
                        LocalSet(5),
                        Br(0),
                        End,
                        End,
                        if count {
                            LocalGet(5)
                        } else {
                            RefNull(NULL_REF)
                        },
                    ]);
                }
            }
            _ => bail!("unknown HTML accessibility method {m:?}"),
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    match k {
        "getAccessibleContext" => {
            let cache = slot(l, class, m, COMPONENT, "accessibleContext", CONTEXT)?;
            locals.push(PAYLOAD);
            field(class, cache, 0, &mut c);
            c.extend([
                LocalSet(1),
                LocalGet(0),
                call!(PANE, "getEditorKit", GET_KIT),
                RefTestNonNull(HeapType::Concrete(l.classes.load(html_kit::KIT)?)),
                If(E),
            ]);
            for kind in [HTML, BASE] {
                if kind == BASE {
                    c.push(Else);
                }
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(kind)?)),
                ]);
                if kind == BASE {
                    c.extend([
                        LocalGet(1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(HTML)?)),
                        I32Eqz,
                        I32And,
                    ]);
                }
                c.extend([If(E), LocalGet(1), Return, End]);
                new!(kind, INSTALL, 1, LocalGet(0));
            }
            c.extend([
                End,
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, cache),
                LocalGet(1),
            ]);
        }
        "<init>" if n == LINK => {
            let parent = l.classes.load(SUPER_LINK)?;
            if let Some(init) = l.construct(class, &method(SUPER_LINK, k, VOID), parent, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                set!(LINK, "support", SUPPORT_TYPE),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                set!(LINK, "element", NODE),
            ]);
        }
        "<init>" => {
            let (superclass, ty) = if n == BASE {
                (ACCESS_TEXT, "(Ljavax/swing/text/JTextComponent;)V")
            } else {
                (BASE, INSTALL)
            };
            let parent = l.classes.load(superclass)?;
            let init = l
                .construct(class, &method(superclass, k, ty), parent, class)?
                .context("text accessibility")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
            if n == BASE {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    set!(BASE, "pane", OWNER),
                ]);
            }
            if n == SUPPORT {
                locals.push(PAYLOAD);
                new!(LIST, VOID, 2);
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    set!(SUPPORT, "hyperlinks", LIST_TYPE),
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                    LocalTee(2),
                    set!(SUPPORT, "doc", DOC_TYPE),
                    LocalGet(2),
                    LocalGet(0),
                    call!(DOC, "addDocumentListener", LISTEN),
                ]);
            }
        }
        "getAccessibleDescription" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(CTX, k, d), false)?.0),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                Return,
                End,
            ]);
            pane!();
            c.extend([
                Call(
                    l.string_literal(&"AccessibleDescription".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                Return,
                End,
            ]);
            pane!();
            c.push(call!(PANE, "getContentType", MIME));
        }
        "getAccessibleStateSet" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(ACCESS_TEXT, k, d), false)?.0),
                LocalTee(1),
            ]);
            constant!(STATE, "MULTI_LINE");
            c.extend([
                call!(
                    "javax/accessibility/AccessibleStateSet",
                    "add",
                    "(Ljavax/accessibility/AccessibleState;)Z"
                ),
                Drop,
                LocalGet(1),
            ]);
        }
        "getAccessibleText" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            pane!();
            c.extend([LocalSet(1)]);
            get!(HTML, "support", SUPPORT_TYPE, 0);
            c.extend([LocalTee(2), RefIsNull, I32Eqz, If(E)]);
            get!(SUPPORT, "doc", DOC_TYPE, 2);
            c.extend([
                LocalGet(1),
                call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                RefEq,
                If(E),
                LocalGet(2),
                Return,
                End,
            ]);
            get!(SUPPORT, "doc", DOC_TYPE, 2);
            c.extend([
                LocalGet(2),
                call!(DOC, "removeDocumentListener", LISTEN),
                End,
            ]);
            new!(SUPPORT, INSTALL, 2, LocalGet(1));
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(2),
                set!(HTML, "support", SUPPORT_TYPE),
                LocalGet(2),
            ]);
        }
        "changedUpdate" | "insertUpdate" | "removeUpdate" => c.extend([
            LocalGet(0),
            cast(class),
            I32Const(0),
            set!(SUPPORT, "linksValid", "Z"),
        ]),
        "buildLinkTable" => {
            locals.extend([PAYLOAD; 4]);
            links!();
            c.push(call!(LIST, "clear", VOID));
            pane!();
            c.extend([call!(TEXT_COMPONENT, "getDocument", GET_DOC), LocalSet(1)]);
            new!(ITER, "(Ljavax/swing/text/Document;)V", 2, LocalGet(1));
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(2),
                call!(ITER, "next", text::GET_ROOT),
                LocalTee(1),
                RefIsNull,
                BrIf(1),
                LocalGet(1),
                call!(ELEMENT, "isLeaf", "()Z"),
                I32Eqz,
                BrIf(0),
            ]);
            href!(1, 3);
            c.extend([RefIsNull, BrIf(0)]);
            new!(LINK, SUPPORT_INIT, 4, LocalGet(0), LocalGet(1));
            links!();
            c.extend([
                LocalGet(4),
                call!(LIST, "add", "(Ljava/lang/Object;)Z"),
                Drop,
                Br(0),
                End,
                End,
                LocalGet(0),
                cast(class),
                I32Const(1),
                set!(SUPPORT, "linksValid", "Z"),
            ]);
        }
        "getLink" | "getLinkCount" | "getLinkIndex" | "getLinkText" => {
            get!(SUPPORT, "linksValid", "Z", 0);
            c.extend([
                I32Eqz,
                If(E),
                LocalGet(0),
                Call(
                    l.special_call(class, &method(SUPPORT, "buildLinkTable", VOID), false)?
                        .0,
                ),
                End,
            ]);
            match k {
                "getLinkCount" => {
                    links!();
                    c.push(call!(LIST, "size", "()I"));
                }
                "getLinkIndex" => {
                    locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
                    pane!();
                    c.extend([
                        call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                        call!(DOC, "getDefaultRootElement", text::GET_ROOT),
                        LocalSet(2),
                        Block(E),
                        Loop(E),
                        LocalGet(2),
                        call!(ELEMENT, "isLeaf", "()Z"),
                        BrIf(1),
                        LocalGet(2),
                        LocalGet(2),
                        LocalGet(1),
                        call!(ELEMENT, "getElementIndex", "(I)I"),
                        call!(ELEMENT, "getElement", GET_LINE),
                        LocalSet(2),
                        Br(0),
                        End,
                        End,
                        Block(E),
                        Loop(E),
                        LocalGet(3),
                    ]);
                    links!();
                    c.extend([call!(LIST, "size", "()I"), I32GeS, BrIf(1)]);
                    links!();
                    c.extend([LocalGet(3), call!(LIST, "get", ACTION_OBJECT), LocalSet(4)]);
                    get!(LINK, "element", NODE, 4);
                    c.extend([
                        LocalGet(2),
                        RefEq,
                        If(E),
                        LocalGet(3),
                        Return,
                        End,
                        LocalGet(3),
                        I32Const(1),
                        I32Add,
                        LocalSet(3),
                        Br(0),
                        End,
                        End,
                        I32Const(-1),
                    ]);
                }
                "getLinkText" => {
                    links!();
                    c.extend([LocalGet(1), call!(LIST, "get", ACTION_OBJECT)]);
                    locals.push(PAYLOAD);
                    let element = l.classes.load(ELEMENT)?;
                    l.checked_cast(element, 2, &mut c);
                    c.extend([
                        LocalTee(2),
                        RefIsNull,
                        If(E),
                        RefNull(NULL_REF),
                        Return,
                        End,
                    ]);
                    exceptions::open_catch(&mut c);
                    pane!();
                    c.extend([
                        call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                        LocalGet(2),
                        call!(ELEMENT, "getStartOffset", "()I"),
                        LocalGet(2),
                        call!(ELEMENT, "getEndOffset", "()I"),
                        LocalGet(2),
                        call!(ELEMENT, "getStartOffset", "()I"),
                        I32Sub,
                        call!(DOC, "getText", text::READ),
                        Return,
                    ]);
                    exceptions::close_catch(&mut c);
                    c.extend([
                        LocalTee(2),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(text::BAD)?)),
                        I32Eqz,
                        If(E),
                        LocalGet(2),
                        Throw(exceptions::TAG),
                        End,
                        RefNull(NULL_REF),
                    ]);
                }
                _ => {
                    c.extend([LocalGet(1), I32Const(0), I32LtS, LocalGet(1)]);
                    links!();
                    c.extend([
                        call!(LIST, "size", "()I"),
                        I32GeS,
                        I32Or,
                        If(E),
                        RefNull(NULL_REF),
                        Return,
                        End,
                    ]);
                    links!();
                    c.extend([LocalGet(1), call!(LIST, "get", ACTION_OBJECT)]);
                }
            }
        }
        "isValid" => {
            locals.push(PAYLOAD);
            get!(LINK, "support", SUPPORT_TYPE, 0);
            c.push(LocalSet(1));
            get!(SUPPORT, "linksValid", "Z", 1);
        }
        "getAccessibleActionCount" => c.push(I32Const(1)),
        "getStartIndex" | "getEndIndex" => {
            get!(LINK, "element", NODE, 0);
            c.push(call!(
                ELEMENT,
                if k == "getStartIndex" {
                    "getStartOffset"
                } else {
                    "getEndOffset"
                },
                "()I"
            ));
        }
        "getAccessibleActionAnchor" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(LINK, "getAccessibleActionDescription", ACTION_DESC),
        ]),
        "doAccessibleAction" | "getAccessibleActionDescription" | "getAccessibleActionObject" => {
            locals.extend([PAYLOAD; 4]);
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(LINK, "isValid", "()Z"),
                I32Eqz,
                I32Or,
                If(E),
                if k == "doAccessibleAction" {
                    I32Const(0)
                } else {
                    RefNull(NULL_REF)
                },
                Return,
                End,
            ]);
            get!(LINK, "support", SUPPORT_TYPE, 0);
            c.push(LocalSet(2));
            get!(BASE, "pane", OWNER, 2);
            c.push(LocalSet(2));
            match k {
                "doAccessibleAction" => {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        call!(LINK, "getAccessibleActionObject", ACTION_OBJECT),
                        LocalTee(3),
                        RefIsNull,
                        If(E),
                        I32Const(0),
                        Return,
                        End,
                    ]);
                    constant!(TYPE, "ACTIVATED");
                    c.push(LocalSet(4));
                    new!(
                        EVENT,
                        "(Ljava/lang/Object;Ljavax/swing/event/HyperlinkEvent$EventType;Ljava/net/URL;)V",
                        5,
                        LocalGet(2),
                        LocalGet(4),
                        LocalGet(3)
                    );
                    c.extend([
                        LocalGet(2),
                        LocalGet(5),
                        call!(
                            PANE,
                            "fireHyperlinkUpdate",
                            "(Ljavax/swing/event/HyperlinkEvent;)V"
                        ),
                        I32Const(1),
                    ]);
                }
                "getAccessibleActionObject" => {
                    get!(LINK, "element", NODE, 0);
                    c.push(LocalSet(3));
                    href!(3, 4);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        If(E),
                        RefNull(NULL_REF),
                        Return,
                        End,
                    ]);
                    exceptions::open_catch(&mut c);
                    new!(
                        URL,
                        "(Ljava/net/URL;Ljava/lang/String;)V",
                        5,
                        LocalGet(2),
                        call!(PANE, "getPage", unjw_swing::api::editor_kit::page::GET_PAGE),
                        LocalGet(4)
                    );
                    c.extend([LocalGet(5), Return]);
                    exceptions::close_catch(&mut c);
                    c.extend([
                        LocalTee(4),
                        RefTestNonNull(HeapType::Concrete(
                            l.classes.load("java/net/MalformedURLException")?,
                        )),
                        I32Eqz,
                        If(E),
                        LocalGet(4),
                        Throw(exceptions::TAG),
                        End,
                        RefNull(NULL_REF),
                    ]);
                }
                _ => {
                    exceptions::open_catch(&mut c);
                    c.extend([
                        LocalGet(2),
                        call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                        LocalGet(0),
                        call!(LINK, "getStartIndex", "()I"),
                        LocalGet(0),
                        call!(LINK, "getEndIndex", "()I"),
                        LocalGet(0),
                        call!(LINK, "getStartIndex", "()I"),
                        I32Sub,
                        call!(DOC, "getText", text::READ),
                        Return,
                    ]);
                    exceptions::close_catch(&mut c);
                    c.extend([
                        LocalTee(4),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(text::BAD)?)),
                        I32Eqz,
                        If(E),
                        LocalGet(4),
                        Throw(exceptions::TAG),
                        End,
                        RefNull(NULL_REF),
                    ]);
                }
            }
        }
        "getAccessibleChild" | "getAccessibleChildrenCount" | "getAccessibleAt" => {
            let next = if k == "getAccessibleChildrenCount" {
                1
            } else {
                2
            };
            locals.push(PAYLOAD);
            pane!();
            c.extend([
                call!(PANE, "getEditorKit", GET_KIT),
                LocalTee(next),
                RefTestNonNull(HeapType::Concrete(l.classes.load(html_kit::KIT)?)),
                If(E),
                LocalGet(next),
                call!(html_kit::KIT, "getAccessibleContext", CONTEXT_GET),
                LocalTee(next),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(next),
            ]);
            if k == "getAccessibleAt" {
                c.extend([
                    call!(
                        CTX,
                        "getAccessibleComponent",
                        "()Ljavax/accessibility/AccessibleComponent;"
                    ),
                    LocalTee(next),
                    RefIsNull,
                    LocalGet(1),
                    RefIsNull,
                    I32Or,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(next),
                    LocalGet(1),
                    Call(
                        l.virtual_call(
                            class,
                            &method("javax/accessibility/AccessibleComponent", k, d),
                            true,
                        )?
                        .0,
                    ),
                ]);
            } else {
                if next == 2 {
                    c.push(LocalGet(1));
                }
                c.push(call!(CTX, k, d));
            }
            c.extend([
                Return,
                End,
                End,
                if next == 1 {
                    I32Const(0)
                } else {
                    RefNull(NULL_REF)
                },
            ]);
        }
        _ => bail!("unsupported editor accessibility method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
