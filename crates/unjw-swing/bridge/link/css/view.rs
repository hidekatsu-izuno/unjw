//! Resolve the view's presentation hints, matching style rules and inline
//! declarations. Resolve inherited keys against the current parent view.
use super::*;
use unjw_swing::api::{
    css::view as spec_view,
    highlighter::{VIEW, view},
    html, html_kit,
    text::{ELEMENT, GET_DOC},
};
const ENUM: &str = "java/util/Enumeration";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let n = m.class.as_str();
    let k = m.name.as_str();
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $key, $d),
                    matches!($t, attr::ATTR | ELEMENT | ENUM),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$key:expr,$d:expr) => {
            Call(l.call(class, &method($t, $key, $d), false)?)
        };
    }
    let base = if n == spec::conversion::SMALL {
        ctx::SMALL
    } else {
        attr::SIMPLE
    };
    macro_rules! parent {
        ($key:expr,$d:expr) => {
            Call(l.special_call(class, &method(base, $key, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! constant {
        ($t:expr,$key:expr,$d:expr) => {{
            let id = l.classes.load($t)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $key.into(),
                        descriptor: $d.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(idx)]);
        }};
    }
    macro_rules! css {
        ($key:expr) => {{
            let id = l.classes.load(spec::KEY)?;
            c.extend([
                Call(l.initialize(id)),
                GlobalGet(symbol(l, class, m, spec::KEY, $key)?),
            ]);
        }};
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! num {
        ($mode:expr) => {
            c.extend([
                LocalGet(2),
                call!(OBJ, "toString", spec::GET_TEXT),
                call!(STR, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
                I32Const($mode),
                I32Const(4),
                F32Const(0f32.into()),
                Call(l.import(Import::SwingCssNumber)),
            ])
        };
    }
    match k {
        "getViewAttributes" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, spec_view::SET)?;
            let ctor = l
                .construct(
                    class,
                    &method(spec_view::SET, "<init>", spec_view::INIT),
                    id,
                    id,
                )?
                .context("view attributes")?;
            c.extend([
                l.new_object(id),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                Call(ctor),
                LocalGet(2),
            ]);
        }
        "<init>" => {
            // 3 element, 4 attributes, 5 translated, 6 names, 7 tag, 8 scratch.
            locals.extend([PAYLOAD; 6]);
            let parent = l.classes.load(attr::SIMPLE)?;
            let ctor = l
                .construct(class, &method(attr::SIMPLE, "<init>", "()V"), parent, class)?
                .context("CSS attribute set")?;
            c.extend([LocalGet(0), Call(ctor)]);
            put!("sheet", spec_view::SHEET_TYPE, 1);
            put!("host", view::VIEW_TYPE, 2);
            let doc = l.classes.load(html_kit::DOC)?;
            let tag = l.classes.load(html::TAG)?;
            c.extend([
                LocalGet(2),
                call!(VIEW, "getDocument", GET_DOC),
                RefTestNonNull(HeapType::Concrete(doc)),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(VIEW, "getElement", view::GET_ELEMENT),
                LocalTee(3),
                call!(ELEMENT, "getAttributes", attr::PARENT),
                LocalSet(4),
                LocalGet(1),
                LocalGet(4),
                call!(spec::SHEET, "translateHTMLToCSS", spec_view::TRANSLATE),
                LocalSet(5),
            ]);
            // A legacy bgcolor is weaker than an author rule. An explicit
            // background-color is an inline declaration and takes priority.
            c.push(LocalGet(4));
            constant!(html::ATTRIBUTE, "BGCOLOR", html::ATTRIBUTE_TYPE);
            c.extend([call!(attr::ATTR, "isDefined", attr::BOOL), LocalGet(4)]);
            css!("background-color");
            c.extend([
                call!(attr::ATTR, "isDefined", attr::BOOL),
                I32Eqz,
                I32And,
                If(E),
                LocalGet(5),
            ]);
            css!("background-color");
            c.extend([
                call!(attr::ATTR, "getAttribute", attr::GET),
                LocalTee(8),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
            ]);
            css!("background-color");
            c.extend([
                LocalGet(8),
                call!(attr::SIMPLE, "addAttribute", attr::ADD),
                LocalGet(5),
            ]);
            css!("background-color");
            c.extend([
                Call(
                    l.virtual_call(
                        class,
                        &method(attr::MUT, "removeAttribute", "(Ljava/lang/Object;)V"),
                        true,
                    )?
                    .0,
                ),
                End,
                End,
            ]);
            macro_rules! rule {
                () => {
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(7),
                        LocalGet(3),
                        call!(spec::SHEET, "getRule", spec::RULE_ELEMENT),
                        call!(attr::SIMPLE, "addAttributes", attr::ALL),
                    ])
                };
            }
            c.extend([
                LocalGet(3),
                call!(ELEMENT, "isLeaf", "()Z"),
                If(E),
                LocalGet(4),
                call!(attr::ATTR, "getAttributeNames", attr::NAMES),
                LocalSet(6),
                Block(E),
                Loop(E),
                LocalGet(6),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(6),
                call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
                LocalTee(7),
                RefTestNonNull(HeapType::Concrete(tag)),
                I32Eqz,
                BrIf(0),
                LocalGet(7),
            ]);
            constant!(html::TAG, "A", html::TAG_TYPE);
            c.extend([
                RefEq,
                If(E),
                LocalGet(4),
                LocalGet(7),
                call!(attr::ATTR, "getAttribute", attr::GET),
                LocalTee(8),
            ]);
            let attr_set = l.classes.load(attr::ATTR)?;
            l.type_test(attr_set, &mut c);
            c.extend([If(E), LocalGet(8)]);
            constant!(html::ATTRIBUTE, "HREF", html::ATTRIBUTE_TYPE);
            c.extend([
                call!(attr::ATTR, "getAttribute", attr::GET),
                RefIsNull,
                BrIf(2),
                End,
                End,
            ]);
            rule!();
            c.extend([Br(0), End, End, Else, LocalGet(4)]);
            constant!(attr::STYLE, "NameAttribute", attr::VALUE);
            c.extend([
                call!(attr::ATTR, "getAttribute", attr::GET),
                LocalTee(7),
                RefTestNonNull(HeapType::Concrete(tag)),
                If(E),
            ]);
            rule!();
            c.extend([End, End, LocalGet(0)]);
            constant!(attr::STYLE, "NameAttribute", attr::VALUE);
            c.extend([
                call!(attr::SIMPLE, "removeAttribute", "(Ljava/lang/Object;)V"),
                LocalGet(0),
                LocalGet(5),
                call!(attr::SIMPLE, "addAttributes", attr::ALL),
            ]);
        }
        "getResolveParent" => {
            locals.push(PAYLOAD);
            get!("host", view::VIEW_TYPE);
            c.extend([
                call!(VIEW, "getParent", view::PARENT),
                LocalTee(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!(VIEW, "getAttributes", attr::PARENT),
            ]);
        }
        "isDefined" | "getAttribute" => {
            locals.push(PAYLOAD);
            let style = l.classes.load(attr::STYLE)?;
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(style)),
                If(E),
            ]);
            for &(key, css_key) in spec_view::MAPPING {
                c.push(LocalGet(1));
                constant!(attr::STYLE, key, attr::VALUE);
                c.extend([RefEq, If(E), LocalGet(0)]);
                css!(css_key);
                if k == "isDefined" {
                    c.extend([parent!(k, attr::BOOL), Return, End]);
                    continue;
                }
                c.extend([
                    call!(n, k, attr::GET),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
                match key {
                    "FontFamily" => c.push(LocalGet(2)),
                    "FontSize" | "Bold" => {
                        num!(if key == "Bold" {
                            guest::WEIGHT
                        } else {
                            guest::FONT_SIZE
                        });
                        c.push(if key == "Bold" {
                            stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;")
                        } else {
                            stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;")
                        });
                    }
                    "Italic" | "Underline" | "StrikeThrough" | "Superscript" | "Subscript" => {
                        let token = match key {
                            "Italic" => "italic",
                            "Underline" => "underline",
                            "StrikeThrough" => "line-through",
                            "Superscript" => "sup",
                            _ => "sub",
                        };
                        c.extend([
                            LocalGet(2),
                            call!(OBJ, "toString", spec::GET_TEXT),
                            lit!(token),
                            call!(STR, "contains", "(Ljava/lang/CharSequence;)Z"),
                            stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                        ]);
                    }
                    "Foreground" | "Background" => {
                        get!("sheet", spec_view::SHEET_TYPE);
                        c.extend([
                            LocalGet(2),
                            call!(OBJ, "toString", spec::GET_TEXT),
                            call!(spec::SHEET, "stringToColor", spec::GET_COLOR),
                        ]);
                    }
                    "Alignment" => {
                        for (i, value) in ["center", "right", "justify"].into_iter().enumerate() {
                            c.extend([
                                lit!(value),
                                LocalGet(2),
                                call!(STR, "equals", attr::BOOL),
                                If(E),
                                I32Const(i as i32 + 1),
                                stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                                Return,
                                End,
                            ]);
                        }
                        c.extend([
                            I32Const(0),
                            stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                        ]);
                    }
                    _ => {
                        num!(guest::BOX_LENGTH);
                        c.extend([
                            F32ReinterpretI32,
                            stat!("java/lang/Float", "valueOf", "(F)Ljava/lang/Float;"),
                        ]);
                    }
                }
                c.extend([Return, End]);
            }
            c.push(End);
            if k == "isDefined" {
                c.extend([LocalGet(0), LocalGet(1), parent!(k, attr::BOOL)]);
            } else if n != spec_view::SET {
                c.extend([LocalGet(0), LocalGet(1), parent!(k, attr::GET)]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    parent!("isDefined", attr::BOOL),
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    parent!(k, attr::GET),
                    Return,
                    End,
                    LocalGet(1),
                ]);
                css!("font-size");
                c.extend([
                    RefEq,
                    If(E),
                    lit!("100%"),
                    Return,
                    End,
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(spec::KEY)?)),
                    If(E),
                    LocalGet(1),
                    call!(spec::KEY, "isInherited", "()Z"),
                    If(E),
                    LocalGet(0),
                    call!(n, "getResolveParent", attr::PARENT),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    LocalGet(1),
                    call!(attr::ATTR, "getAttribute", attr::GET),
                    Return,
                    End,
                    End,
                    End,
                    RefNull(NULL_REF),
                ]);
            }
        }
        _ => bail!("unknown stylesheet view operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
