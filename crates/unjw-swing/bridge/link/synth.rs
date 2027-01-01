#![allow(unused_macros)]
//! Guest-owned Synth regions, style contexts and painter callbacks.
use super::*;
use unjw_swing::api::{laf, synth as s};
use unjw_swing::plaf::synth::Region;
const EMPTY: BlockType = BlockType::Empty;
const STRING: &str = "java/lang/String";
const AWT: &str = "java/awt/Component";
const COMPONENT: &str = "javax/swing/JComponent";
const HASH: &str = "java/util/HashMap";
macro_rules! ops {
    ($l:ident,$class:ident,$m:ident,$n:ident,$c:ident) => {
        macro_rules! call {
            ($owner:expr,$name:expr,$desc:expr) => {
                Call(
                    $l.virtual_call($class, &method($owner, $name, $desc), false)?
                        .0,
                )
            };
        }
        macro_rules! static_call {
            ($owner:expr,$name:expr,$desc:expr) => {
                Call($l.call($class, &method($owner, $name, $desc), false)?)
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
            ($key:expr,$sig:expr,$value:expr) => {
                $c.extend([
                    LocalGet(0),
                    cast($class),
                    $value,
                    store($class, slot($l, $class, $m, $n, $key, $sig)?),
                ])
            };
        }
        macro_rules! lit {
            ($value:expr) => {
                Call(
                    $l.string_literal(&$value.encode_utf16().collect::<Vec<_>>())
                        .1,
                )
            };
        }
        macro_rules! global {
            ($key:expr,$sig:expr) => {
                $l.field(
                    $class,
                    $m,
                    &FieldRef {
                        class: $n.into(),
                        name: $key.into(),
                        descriptor: $sig.into(),
                    },
                    true,
                    $m.name == "<clinit>",
                )?
                .index
            };
        }
        macro_rules! make {
            ($name:expr,$idx:expr) => {{
                let ty = $l.allocate($class, $name)?;
                let init = $l
                    .construct($class, &method($name, "<init>", "()V"), ty, ty)?
                    .context("Synth resource")?;
                $c.extend([
                    Call($l.initialize(ty)),
                    $l.new_object(ty),
                    LocalTee($idx),
                    Call(init),
                    LocalGet($idx),
                ]);
            }};
        }
    };
}
pub(super) use ops;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if matches!(n, s::image::IMAGE | s::image::DELEGATE | s::image::LAZY) {
        return image::bind(l, class, m);
    }
    if matches!(n, s::GRAPHICS | s::graphics::WRAPPER) {
        return graphics::bind(l, class, m);
    }
    if matches!(n, s::default_style::ASSOC | s::default_style::INFO)
        || n == s::DEFAULT
            && match k {
                "<init>" => !matches!(m.descriptor.as_str(), s::XML | "()V"),
                "getColorForState" => m.descriptor != s::GET_COLOR,
                "getFontForState" => m.descriptor != s::GET_FONT,
                "getPainter" | "get" | "getInsets" | "isOpaque" | "synthValue" => false,
                _ => true,
            }
    {
        return default_style::bind(l, class, m);
    }
    if k == "synthValue"
        || n == s::LOADED
        || n == laf::SYNTH
            && !matches!(
                k,
                "getStyleFactory" | "getStyle" | "setStyleFactory" | "getRegion"
            )
        || n == s::DEFAULT && !(k == "<init>" && m.descriptor == "()V")
    {
        return loaded::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    if n != laf::SYNTH && !matches!(k, "<clinit>" | "getRegion") {
        nonnull(0, l, &mut c);
    }
    ops!(l, class, m, n, c);
    match (n, k) {
        (laf::SYNTH, "getStyleFactory") => {
            c.push(GlobalGet(global!("styleFactory", s::FACTORY_REF)))
        }
        (laf::SYNTH, "setStyleFactory") => c.extend([
            LocalGet(0),
            GlobalSet(global!("styleFactory", s::FACTORY_REF)),
        ]),
        (laf::SYNTH, "getStyle") => {
            locals.push(PAYLOAD);
            let factory = global!("styleFactory", s::FACTORY_REF);
            let fallback = global!("fallbackStyle", s::STYLE_REF);
            c.extend([
                GlobalGet(factory),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                GlobalGet(factory),
                LocalGet(0),
                LocalGet(1),
                call!(s::FACTORY, "getStyle", s::STYLE_FOR),
                Return,
                End,
                GlobalGet(fallback),
                RefIsNull,
                If(EMPTY),
            ]);
            make!(s::DEFAULT, 2);
            c.extend([GlobalSet(fallback), End, GlobalGet(fallback)]);
        }
        (laf::SYNTH, "getRegion") => {
            c.extend([LocalGet(0), static_call!(s::REGION, k, s::REGION_FOR)])
        }
        (s::REGION | s::COLOR, "<clinit>") => {
            let region = n == s::REGION;
            let values = if region { s::REGIONS } else { s::COLORS };
            locals.push(PAYLOAD);
            if region {
                make!(HASH, 0);
                c.push(GlobalSet(global!("regions", s::MAP)));
            }
            let ty = l.allocate(class, n)?;
            let ctor = l
                .construct(
                    class,
                    &method(
                        n,
                        "<init>",
                        if region {
                            s::REGION_CTOR
                        } else {
                            s::COLOR_CTOR
                        },
                    ),
                    ty,
                    ty,
                )?
                .context("Synth constant")?;
            for &(key, name) in values {
                c.extend([l.new_object(ty), LocalTee(0), lit!(name)]);
                if region {
                    let sub = Region::new(name).subregion;
                    if sub {
                        c.push(RefNull(NULL_REF));
                    } else {
                        c.push(lit!(format!("{name}UI")));
                    }
                    c.push(I32Const(i32::from(sub)));
                }
                c.extend([
                    Call(ctor),
                    LocalGet(0),
                    GlobalSet(global!(
                        key,
                        if region { s::REGION_REF } else { s::COLOR_REF }
                    )),
                ]);
            }
            if !region {
                c.extend([
                    I32Const(values.len() as i32),
                    GlobalSet(global!("MAX_COUNT", "I")),
                ]);
            }
        }
        (s::REGION | s::COLOR, "<init>") => {
            let region = n == s::REGION;
            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::NullPointerException),
                lit!(if region {
                    "You must specify a non-null name"
                } else {
                    "ColorType must have a valid description"
                }),
                &mut c,
            );
            c.push(End);
            put!("name", s::STR, LocalGet(1));
            if region {
                put!("subregion", "Z", LocalGet(3));
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    GlobalGet(global!("regions", s::MAP)),
                    LocalGet(2),
                    LocalGet(0),
                    call!(
                        HASH,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    Drop,
                    End,
                ]);
            } else {
                let count = global!("count", "I");
                put!("id", "I", GlobalGet(count));
                c.extend([GlobalGet(count), I32Const(1), I32Add, GlobalSet(count)]);
            }
        }
        (s::COLOR, "getID") => get!("id", "I"),
        (s::REGION | s::COLOR, "toString" | "getName") => get!("name", s::STR),
        (s::REGION, "isSubregion") => get!("subregion", "Z"),
        (s::REGION, "getRegion") => c.extend([
            GlobalGet(global!("regions", s::MAP)),
            LocalGet(0),
            call!(COMPONENT, "getUIClassID", laf::GET_TEXT),
            call!(HASH, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
        ]),
        (s::CONTEXT, "<init>") => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                LocalGet(2),
                RefIsNull,
                I32Or,
                LocalGet(3),
                RefIsNull,
                I32Or,
                If(EMPTY),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::NullPointerException),
                lit!("You must supply a non-null component, region and style"),
                &mut c,
            );
            c.push(End);
            put!("component", s::COMPONENT, LocalGet(1));
            put!("region", s::REGION_REF, LocalGet(2));
            put!("style", s::STYLE_REF, LocalGet(3));
            put!("state", "I", LocalGet(4));
        }
        (s::CONTEXT, "getComponent") => get!("component", s::COMPONENT),
        (s::CONTEXT, "getRegion") => get!("region", s::REGION_REF),
        (s::CONTEXT, "getStyle") => get!("style", s::STYLE_REF),
        (s::CONTEXT, "getComponentState") => get!("state", "I"),
        (s::FACTORY | s::PAINTER | s::GRAPHICS | s::STYLE | s::DEFAULT, "<init>") => {}
        (s::PAINTER, _) => {
            // The overloads taking an orientation delegate to the simpler hook.
            if m.descriptor == s::TAB {
                c.extend((0..=7).map(LocalGet));
                c.push(call!(n, k, s::ORIENT));
            } else if m.descriptor == s::ORIENT
                && !k.contains("Thumb")
                && !k.ends_with("Foreground")
                && !k.starts_with("paintTabbedPaneTabB")
                && k != "paintSplitPaneDragDivider"
            {
                c.extend((0..=6).map(LocalGet));
                c.push(call!(n, k, s::PAINT_BOUNDARY));
            }
        }
        (s::STYLE | s::DEFAULT, _) => return style::bind(l, class, m, c),
        _ => bail!("unknown synth API {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
mod default_style;
mod graphics;
mod image;
mod loaded;
mod style;
