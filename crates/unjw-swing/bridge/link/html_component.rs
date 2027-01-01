//! HTML element accessibility. The editor owns visual properties, while
//! geometry and focus positions are determined by the document element.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    editor_kit::{self, access as a},
    element_cursor, highlighter, html_component as h, icon, laf,
    text::{self, DOC, ELEMENT, TEXT_COMPONENT as TEXT},
};
const AWT: &str = "java/awt/Component";
const STATE: &str = "javax/accessibility/AccessibleState";
const RECT: &str = "java/awt/Rectangle";
const BIAS: &str = "javax/swing/text/Position$Bias";
const GET_RECT: &str = "()Ljava/awt/Rectangle;";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, DOC | ELEMENT | "java/awt/Shape"),
                )?
                .0,
            )
        };
    }
    macro_rules! read {
        ($t:expr,$k:expr,$d:expr,$i:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, $d)?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! set {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! pane {
        () => {
            read!(n, "pane", a::OWNER, 0)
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
    macro_rules! element {
        () => {
            if n == a::CHILD {
                read!(n, "element", element_cursor::NODE, 0);
            } else {
                pane!();
                c.extend([
                    call!(TEXT, "getDocument", text::GET_DOC),
                    call!(DOC, "getDefaultRootElement", text::GET_ROOT),
                ]);
            }
        };
    }
    match (n, k) {
        (h::ACCESS, "<init>") => set!("editor", a::OWNER, LocalGet(1)),
        (h::ACCESS, "getAccessibleContext") => {
            let id = l.allocate(class, a::ROOT)?;
            locals.push(PAYLOAD);
            read!(n, "context", icon::CONTEXT, 0);
            c.extend([LocalTee(1), RefIsNull, If(E), l.new_object(id), LocalTee(1)]);
            read!(n, "editor", a::OWNER, 0);
            c.push(Call(
                l.construct(
                    class,
                    &method(a::ROOT, "<init>", editor_kit::INSTALL),
                    id,
                    id,
                )?
                .context("accessible root")?,
            ));
            set!("context", icon::CONTEXT, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        (h::INFO, "<init>") => {
            set!("access", unjw_swing::api::html_info::ACCESS, LocalGet(1));
            set!("element", element_cursor::NODE, LocalGet(2));
            if d == h::PARENT {
                set!("parent", h::INFO_REF, LocalGet(3));
            }
        }
        (h::INFO, "getElement") => read!(n, "element", element_cursor::NODE, 0),
        (_, "<init>") => {
            c.push(LocalGet(0));
            read!(h::ACCESS, "editor", a::OWNER, 1);
            if n == a::CHILD {
                c.extend([
                    LocalGet(2),
                    call!(h::INFO, "getElement", text::GET_ROOT),
                    I32Const(-1),
                ]);
            }
            c.push(Call(
                l.construct(
                    class,
                    &method(
                        n,
                        "<init>",
                        if n == a::CHILD {
                            a::CHILD_INIT
                        } else {
                            editor_kit::INSTALL
                        },
                    ),
                    class,
                    class,
                )?
                .context("element context")?,
            ));
            set!("elementInfo", h::INFO_REF, LocalGet(2));
        }
        (_, "setElementInfo") => {
            set!("elementInfo", h::INFO_REF, LocalGet(1));
            if n == a::CHILD {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    call!(h::INFO, "getElement", text::GET_ROOT),
                    store(
                        class,
                        slot(l, class, m, n, "element", element_cursor::NODE)?,
                    ),
                ]);
            }
        }
        (_, "getAccessibleComponent") => c.push(LocalGet(0)),
        (_, "getAccessibleStateSet") => {
            let id = l.allocate(class, h::STATE)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(1),
                Call(
                    l.construct(class, &method(h::STATE, "<init>", "()V"), id, id)?
                        .context("HTML state set")?,
                ),
            ]);
            for (op, value) in [
                ("isEnabled", "ENABLED"),
                ("isEditable", "EDITABLE"),
                ("isEditable", "FOCUSABLE"),
                ("isVisible", "VISIBLE"),
                ("isShowing", "SHOWING"),
            ] {
                pane!();
                c.extend([
                    call!(if op == "isEditable" { TEXT } else { AWT }, op, "()Z"),
                    If(E),
                    LocalGet(1),
                ]);
                constant!(STATE, value);
                c.extend([
                    call!(h::STATE, "add", "(Ljavax/accessibility/AccessibleState;)Z"),
                    Drop,
                    End,
                ]);
            }
            c.push(LocalGet(1));
        }
        (_, "isFocusTraversable") => {
            pane!();
            c.push(call!(TEXT, "isEditable", "()Z"));
        }
        (_, "requestFocus") => {
            pane!();
            c.extend([call!(TEXT, "isEditable", "()Z"), If(E)]);
            pane!();
            c.extend([call!(AWT, "requestFocusInWindow", "()Z"), Drop]);
            pane!();
            element!();
            c.extend([
                call!(ELEMENT, "getStartOffset", "()I"),
                call!(TEXT, "setCaretPosition", "(I)V"),
                End,
            ]);
        }
        (_, "setBounds" | "setLocation") => {} // Layout owns the locations of document elements.
        (_, "getBounds") => {
            locals.extend([PAYLOAD; 3]);
            for key in ["getWidth", "getHeight"] {
                pane!();
                c.extend([
                    call!(AWT, key, "()I"),
                    I32Const(0),
                    I32LeS,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
            }
            pane!();
            c.extend([
                RefNull(NULL_REF),
                Call(l.call(
                    class,
                    &method(
                        UTILITIES,
                        "calculateInnerArea",
                        "(Ljavax/swing/JComponent;Ljava/awt/Rectangle;)Ljava/awt/Rectangle;",
                    ),
                    false,
                )?),
                LocalSet(1),
            ]);
            element!();
            c.push(LocalSet(2));
            pane!();
            c.push(call!(TEXT, "getUI", "()Ljavax/swing/plaf/TextUI;"));
            pane!();
            c.extend([
                call!(
                    laf::TEXT_DELEGATE,
                    "getRootView",
                    "(Ljavax/swing/text/JTextComponent;)Ljavax/swing/text/View;"
                ),
                LocalTee(3),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(3),
                LocalGet(2),
                call!(ELEMENT, "getStartOffset", "()I"),
            ]);
            constant!(BIAS, "Forward");
            c.extend([LocalGet(2), call!(ELEMENT, "getEndOffset", "()I")]);
            constant!(BIAS, "Backward");
            c.extend([
                LocalGet(1),
                call!(
                    "javax/swing/text/View",
                    "modelToView",
                    highlighter::MODEL_VIEW
                ),
                LocalTee(3),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(3),
                call!("java/awt/Shape", "getBounds", GET_RECT),
                End,
            ]);
        }
        (_, "contains" | "getLocation" | "getSize" | "getLocationOnScreen") => {
            let hit = k == "contains";
            let i = if hit { 2 } else { 1 };
            locals.push(PAYLOAD);
            if k == "getLocationOnScreen" {
                locals.push(PAYLOAD);
                pane!();
                c.extend([call!(AWT, k, d), LocalSet(2)]);
            }
            c.extend([
                LocalGet(0),
                call!(n, "getBounds", GET_RECT),
                LocalTee(i),
                RefIsNull,
                If(E),
                if hit { I32Const(0) } else { RefNull(NULL_REF) },
                Return,
                End,
            ]);
            if k == "getLocationOnScreen" {
                c.push(LocalGet(2));
                for key in ["x", "y"] {
                    read!(RECT, key, "I", 1);
                }
                c.extend([call!("java/awt/Point", "translate", "(II)V"), LocalGet(2)]);
            } else {
                c.push(LocalGet(i));
                if hit {
                    c.push(LocalGet(1));
                }
                c.push(call!(RECT, k, d));
            }
        }
        _ => {
            pane!();
            if !d.starts_with("()") {
                c.push(LocalGet(1));
            }
            c.push(call!(AWT, k, d));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
