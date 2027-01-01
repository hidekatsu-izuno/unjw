//! StyleConstants edits pass through StyleContext's usual small-set cache.
//! Inline HTML tags for the same formatting are removed on a style edit.
use super::*;
use unjw_swing::api::{
    css::{conversion as convert, view as cv},
    html,
};
const ENUM: &str = "java/util/Enumeration";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if n != spec::SHEET && k != "<init>" {
        return super::view::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $key, $sig),
                    matches!($t, attr::ATTR | ENUM),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$key:expr,$sig:expr) => {
            Call(l.call(class, &method($t, $key, $sig), false)?)
        };
    }
    macro_rules! direct {
        ($key:expr,$sig:expr) => {
            Call(
                l.special_call(class, &method(ctx::CONTEXT, $key, $sig), false)?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! chars {
        () => {
            c.extend([
                call!(STR, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
            ])
        };
    }
    let remove = ctx::edit("(Ljava/lang/Object;)V");
    let add = ctx::edit(attr::ADD);
    match k {
        "<init>" => {
            let small = n == convert::SMALL;
            let (parent, sig) = if small {
                (ctx::SMALL, ctx::SMALL_INIT)
            } else {
                (attr::SIMPLE, attr::ALL)
            };
            let ty = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, k, sig), ty, class)?
                .context("CSS set superclass")?;
            c.push(LocalGet(0));
            if small {
                c.push(LocalGet(1));
            }
            c.extend([
                LocalGet(2),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, n, "sheet", cv::SHEET_TYPE)?),
            ]);
        }
        "createSmallAttributeSet" | "createLargeAttributeSet" => {
            let ty = if k == "createSmallAttributeSet" {
                convert::SMALL
            } else {
                convert::LARGE
            };
            let id = l.allocate(class, ty)?;
            let init = l
                .construct(class, &method(ty, "<init>", convert::INIT), id, id)?
                .context("CSS set")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                Call(init),
                LocalGet(2),
            ]);
        }
        "removeAttributes" if d.contains("Enumeration") => {
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2), direct!(k, d)])
        }
        "addAttributes" | "removeAttributes" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            if k == "removeAttributes" {
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    RefEq,
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    direct!(k, d),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(2),
                call!(attr::ATTR, "getAttributeNames", attr::NAMES),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(3),
                call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
                LocalSet(4),
                LocalGet(2),
                LocalGet(4),
                call!(attr::ATTR, "getAttribute", attr::GET),
                LocalSet(5),
            ]);
            if k == "addAttributes" {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(4),
                    LocalGet(5),
                    call!(n, "addAttribute", &add),
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    LocalGet(4),
                    LocalGet(5),
                    call!(attr::ATTR, "containsAttribute", attr::CONTAINS),
                    I32Eqz,
                    BrIf(0),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(4),
                    call!(n, "removeAttribute", &remove),
                ]);
            }
            c.extend([LocalSet(1), Br(0), End, End, LocalGet(1)]);
        }
        "addAttribute" | "removeAttribute" => {
            let adding = k == "addAttribute";
            let temp = if adding { 4 } else { 3 };
            locals.push(PAYLOAD);
            let style = l.classes.load(attr::STYLE)?;
            c.extend([
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(style)),
                If(E),
                LocalGet(2),
                stat!(html::HTML, "getTagForStyleConstantsKey", html::KEYS),
                LocalTee(temp),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(temp),
                call!(attr::ATTR, "isDefined", attr::BOOL),
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(temp),
                direct!("removeAttribute", &remove),
                LocalSet(1),
                End,
                End,
                Call(l.initialize(style)),
                Block(E),
            ]);
            for &(key, css) in cv::MAPPING {
                let id = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: attr::STYLE.into(),
                            name: key.into(),
                            descriptor: attr::VALUE.into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                let css_ty = l.classes.load(spec::KEY)?;
                c.extend([
                    LocalGet(2),
                    GlobalGet(id),
                    RefEq,
                    If(E),
                    Call(l.initialize(css_ty)),
                    GlobalGet(symbol(l, class, m, spec::KEY, css)?),
                    LocalSet(2),
                ]);
                if adding {
                    match key {
                        "Foreground" | "Background" => {
                            c.push(lit!(""));
                            chars!();
                            c.push(lit!(""));
                            chars!();
                            c.extend([
                                I32Const(guest::format::COLOR_TEXT),
                                LocalGet(3),
                                call!("java/awt/Color", "getRGB", "()I"),
                                Call(l.import(Import::SwingCssFormat)),
                                stat!(STR, "valueOf", "([C)Ljava/lang/String;"),
                            ]);
                        }
                        "Bold" | "Italic" | "Underline" | "StrikeThrough" | "Superscript"
                        | "Subscript" => {
                            let token = match key {
                                "Bold" => "bold",
                                "Italic" => "italic",
                                "Underline" => "underline",
                                "StrikeThrough" => "line-through",
                                "Superscript" => "sup",
                                _ => "sub",
                            };
                            let none = if key == "Bold" { "normal" } else { "" };
                            c.extend([
                                LocalGet(3),
                                call!("java/lang/Boolean", "booleanValue", "()Z"),
                                If(BlockType::Result(PAYLOAD)),
                                lit!(token),
                                Else,
                                lit!(none),
                                End,
                            ]);
                        }
                        "Alignment" => {
                            c.extend([
                                LocalGet(3),
                                call!("java/lang/Integer", "intValue", "()I"),
                                I32Const(1),
                                I32Eq,
                                If(BlockType::Result(PAYLOAD)),
                                lit!("center"),
                                Else,
                                LocalGet(3),
                                call!("java/lang/Integer", "intValue", "()I"),
                                I32Const(2),
                                I32Eq,
                                If(BlockType::Result(PAYLOAD)),
                                lit!("right"),
                                Else,
                                LocalGet(3),
                                call!("java/lang/Integer", "intValue", "()I"),
                                I32Const(3),
                                I32Eq,
                                If(BlockType::Result(PAYLOAD)),
                                lit!("justify"),
                                Else,
                                lit!("left"),
                                End,
                                End,
                                End,
                            ]);
                        }
                        "FontSize" => c.extend([
                            LocalGet(3),
                            call!("java/lang/Number", "floatValue", "()F"),
                            stat!(spec::SHEET, "getIndexOfSize", "(F)I"),
                            stat!(STR, "valueOf", "(I)Ljava/lang/String;"),
                        ]),
                        _ => c.extend([LocalGet(3), call!(OBJ, "toString", spec::GET_TEXT)]),
                    }
                    c.push(LocalSet(3));
                }
                c.extend([Br(1), End]);
            }
            c.extend([End, End, LocalGet(0), LocalGet(1), LocalGet(2)]);
            if adding {
                c.push(LocalGet(3));
            }
            c.push(direct!(k, d));
        }
        _ => bail!("unknown CSS attribute conversion {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
