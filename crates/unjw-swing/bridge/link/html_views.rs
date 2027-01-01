#![allow(unused_macros)]
//! HTMLFactory and HTML views layered on the standard text-view operations.
use super::*;
use unjw_swing::api::{
    attributes as a, css,
    highlighter::{VIEW, view as v},
    html as h, html_kit as kit, html_views as hv,
    jlist::BIAS,
    text::{ELEMENT, GET_DOC, TEXT_COMPONENT},
    text_views as tv,
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const F: ValType = ValType::F32;
const STR: &str = "java/lang/String";
const OBJ: &str = "java/lang/Object";
const G: &str = "java/awt/Graphics";
const RECT: &str = "java/awt/Rectangle";
const SHAPE: &str = "java/awt/Shape";
const GET_BOUNDS: &str = "()Ljava/awt/Rectangle;";
macro_rules! ops {
    ($l:ident,$class:ident,$m:ident,$n:ident,$c:ident) => {
        macro_rules! call {
            ($t:expr,$key:expr,$sig:expr) => {
                Call(
                    $l.virtual_call(
                        $class,
                        &method($t, $key, $sig),
                        matches!($t, ELEMENT | a::ATTR | SHAPE | "javax/swing/Icon"),
                    )?
                    .0,
                )
            };
        }
        macro_rules! direct {
            ($t:expr,$key:expr,$sig:expr) => {
                Call($l.special_call($class, &method($t, $key, $sig), false)?.0)
            };
        }
        macro_rules! stat {
            ($t:expr,$key:expr,$sig:expr) => {
                Call($l.call($class, &method($t, $key, $sig), false)?)
            };
        }
        macro_rules! get {
            ($key:expr,$sig:expr) => {
                field(
                    $class,
                    read_slot($l, $class, $m, $n, $key, $sig)?,
                    0,
                    &mut $c,
                )
            };
        }
        macro_rules! put {
            ($key:expr,$sig:expr,$val:expr) => {
                $c.extend([
                    LocalGet(0),
                    cast($class),
                    $val,
                    store($class, slot($l, $class, $m, $n, $key, $sig)?),
                ])
            };
        }
        macro_rules! lit {
            ($s:expr) => {
                Call($l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
            };
        }
        macro_rules! key {
            ($t:expr,$key:expr,$sig:expr) => {{
                let ty = $l.classes.load($t)?;
                let id = $l
                    .field(
                        $class,
                        $m,
                        &FieldRef {
                            class: $t.into(),
                            name: $key.into(),
                            descriptor: $sig.into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                $c.extend([Call($l.initialize(ty)), GlobalGet(id)]);
            }};
        }
        macro_rules! attr {
            ($t:expr,$key:expr,$sig:expr) => {{
                $c.extend([
                    LocalGet(0),
                    call!(VIEW, "getElement", v::GET_ELEMENT),
                    call!(ELEMENT, "getAttributes", tv::ATTR),
                ]);
                key!($t, $key, $sig);
                $c.push(call!(a::ATTR, "getAttribute", a::GET));
            }};
        }
        macro_rules! html {
            ($key:expr) => {
                attr!(h::ATTRIBUTE, $key, h::ATTRIBUTE_TYPE)
            };
        }
        macro_rules! axis {
            () => {{
                $c.extend([LocalGet(1), I32Const(1), I32GtU, If(E)]);
                throw(Builtin::IllegalArgumentException, $l, &mut $c);
                $c.push(End);
            }};
        }
    };
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if hv::table::binding(n) {
        return table::bind(l, class, m);
    }
    let parent = hv::parent(n).context("HTML view type")?;
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    ops!(l, class, m, n, c);
    match (n, k) {
        (hv::FACTORY, "<init>") => {}
        (hv::FACTORY, "create") => return factory::bind(l, class, m, c),
        (_, "<init>") => {
            let ty = l.classes.load(parent)?;
            let axis = hv::axis(parent);
            let ctor = l
                .construct(
                    class,
                    &method(parent, k, if axis { tv::AXIS_INIT } else { tv::INIT_VIEW }),
                    ty,
                    class,
                )?
                .context("HTML view superclass")?;
            c.extend([LocalGet(0), LocalGet(1)]);
            if axis {
                c.push(if hv::axis(n) {
                    LocalGet(2)
                } else {
                    I32Const(i32::from(n != hv::HEAD))
                });
            }
            c.push(Call(ctor));
        }
        (_, "getStyleSheet") => c.extend([
            LocalGet(0),
            call!(VIEW, "getDocument", GET_DOC),
            call!(kit::DOC, k, kit::GET_SS),
        ]),
        (_, "getAttributes") => c.extend([
            LocalGet(0),
            call!(VIEW, "getElement", v::GET_ELEMENT),
            call!(ELEMENT, k, tv::ATTR),
        ]),
        (hv::INLINE, "setPropertiesFromAttributes") => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), direct!(tv::LABEL, k, d)]);
            for (name, property, value) in [
                ("Underline", "TEXT_DECORATION", "underline"),
                ("StrikeThrough", "TEXT_DECORATION", "line-through"),
                ("Superscript", "VERTICAL_ALIGN", "sup"),
                ("Subscript", "VERTICAL_ALIGN", "sub"),
            ] {
                attr!(css::KEY, property, css::KEY_TYPE);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    LocalGet(1),
                    call!(OBJ, "toString", "()Ljava/lang/String;"),
                    lit!(value),
                    call!(STR, "contains", "(Ljava/lang/CharSequence;)Z"),
                    call!(tv::LABEL, &format!("set{name}"), "(Z)V"),
                    End,
                ]);
            }
            c.extend([LocalGet(0), cast(class), lit!("nowrap")]);
            attr!(css::KEY, "WHITE_SPACE", css::KEY_TYPE);
            c.extend([
                call!(STR, "equals", a::BOOL),
                store(class, slot(l, class, m, n, "nowrap", "Z")?),
            ]);
        }
        (hv::PARA, "setPropertiesFromAttributes") => {
            c.extend([LocalGet(0), direct!(tv::PARAGRAPH, k, d)])
        }
        (hv::BLOCK | hv::IMG, "setPropertiesFromAttributes") => {}
        (hv::INLINE, "changedUpdate") => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            direct!(tv::LABEL, k, d),
            LocalGet(0),
            RefNull(NULL_REF),
            I32Const(1),
            I32Const(1),
            call!(VIEW, "preferenceChanged", v::CHANGED),
        ]),
        (hv::INLINE | hv::BR | hv::HR, "getBreakWeight") => {
            if n == hv::INLINE {
                get!("nowrap", "Z");
                c.extend([If(E), I32Const(0), Return, End]);
            } else {
                c.extend([LocalGet(1), I32Eqz, If(E), I32Const(3000), Return, End]);
            }
            if n == hv::HR {
                c.push(I32Const(0));
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    direct!(parent, k, d),
                ]);
            }
        }
        (hv::BLOCK | hv::HR, "getResizeWeight") => {
            if n == hv::BLOCK {
                axis!();
            }
            c.extend([LocalGet(1), I32Eqz]);
        }
        (hv::HEAD, "loadChildren") => {}
        (hv::HEAD, "modelToView") => c.push(LocalGet(2)),
        (hv::HEAD, "getNextVisualPositionFrom") => {
            let arr = l.classes.load(v::BIASES)?;
            c.extend([LocalGet(5), cast(arr), I32Const(0)]);
            key!(BIAS, "Forward", "Ljavax/swing/text/Position$Bias;");
            c.extend([
                ArraySet(arr),
                LocalGet(0),
                call!(VIEW, "getEndOffset", "()I"),
            ]);
        }
        (hv::HEAD, _) => c.push(F32Const(0f32.into())),
        (hv::BLOCK, "getAlignment") => {
            axis!();
            locals.extend([F, PAYLOAD]);
            c.extend([
                LocalGet(1),
                I32Eqz,
                LocalGet(0),
                call!(VIEW, "getViewCount", "()I"),
                I32Eqz,
                I32Or,
                If(E),
                F32Const(0f32.into()),
                Return,
                End,
                LocalGet(0),
                I32Const(1),
                call!(VIEW, "getPreferredSpan", v::AXIS),
                LocalTee(2),
                I32TruncSatF32S,
                I32Eqz,
                If(E),
                F32Const(0f32.into()),
                Return,
                End,
                LocalGet(0),
                I32Const(0),
                call!(VIEW, "getView", v::CHILD),
                LocalTee(3),
                I32Const(1),
                call!(VIEW, "getPreferredSpan", v::AXIS),
                LocalGet(3),
                I32Const(1),
                call!(VIEW, k, d),
                F32Mul,
                LocalGet(2),
                F32Div,
            ]);
        }
        (hv::LIST, "getAlignment") => {
            axis!();
            c.push(F32Const(0.5f32.into()));
        }
        (hv::PARA, "isVisible") => c.extend([
            LocalGet(0),
            call!(VIEW, "getViewCount", "()I"),
            I32Const(0),
            I32GtS,
        ]),
        (
            hv::PARA | hv::NOFRAMES | hv::EDITABLE | hv::HIDDEN,
            "getMinimumSpan" | "getMaximumSpan" | "getPreferredSpan",
        ) => {
            c.extend([
                LocalGet(0),
                call!(VIEW, "isVisible", "()Z"),
                I32Eqz,
                If(E),
                F32Const(0f32.into()),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                direct!(parent, k, d),
            ]);
            if n == hv::HIDDEN {
                c.extend([
                    F32Const(30f32.into()),
                    F32Const(0f32.into()),
                    LocalGet(1),
                    I32Eqz,
                    Select,
                    F32Max,
                ]);
            }
        }
        (hv::IMG | hv::HR, _) => return image::bind(l, class, m, c),
        _ => return component::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
mod component;
mod factory;
mod image;

mod table;
