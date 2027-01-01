#![allow(unused_macros)]
//! StyledEditorKit factory, style synchronization and glyph-run ownership.
use super::*;
use unjw_swing::api::{
    attributes as attrs,
    highlighter::{ONE_VIEW, VIEW, view as v},
    jlist::BIAS,
    style_context as styles,
    text::{BAD, DOC, ELEMENT, GET_DOC, SEGMENT},
    text_views as tv,
};
const EMPTY: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const F: ValType = ValType::F32;
const STYLED: &str = "javax/swing/text/StyledDocument";
const AWT: &str = "java/awt/Component";
const COLOR: &str = "Ljava/awt/Color;";
const FONT: &str = "Ljava/awt/Font;";
const METRICS: &str = "java/awt/FontMetrics";
const TOOLKIT: &str = "java/awt/Toolkit";
const RECT: &str = "java/awt/Rectangle";
const SHAPE: &str = "java/awt/Shape";
const G: &str = "java/awt/Graphics";
const BOUNDS: &str = "()Ljava/awt/Rectangle;";
const STRING: &str = "java/lang/String";

macro_rules! ops {
    ($l:ident,$class:ident,$m:ident,$n:ident,$c:ident) => {
        macro_rules! vf {
            ($t:expr,$key:expr,$sig:expr) => {
                $l.virtual_call(
                    $class,
                    &method($t, $key, $sig),
                    matches!(
                        $t,
                        ELEMENT
                            | STYLED
                            | DOC
                            | attrs::ATTR
                            | SHAPE
                            | tv::TAB
                            | v::FACTORY
                            | "javax/swing/Icon"
                    ),
                )?
                .0
            };
        }
        macro_rules! call {
            ($t:expr,$key:expr,$sig:expr) => {
                Call(vf!($t, $key, $sig))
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
        macro_rules! rect {
            ($id:expr,$key:expr) => {
                field(
                    $l.classes.load(RECT)?,
                    read_slot($l, $class, $m, RECT, $key, "I")?,
                    $id,
                    &mut $c,
                )
            };
        }
        macro_rules! bias {
            ($key:expr) => {{
                let ty = $l.classes.load(BIAS)?;
                let index = $l
                    .field(
                        $class,
                        $m,
                        &FieldRef {
                            class: BIAS.into(),
                            name: $key.into(),
                            descriptor: "Ljavax/swing/text/Position$Bias;".into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                $c.extend([Call($l.initialize(ty)), GlobalGet(index)]);
            }};
        }
        macro_rules! invalid_axis {
            () => {{
                $c.extend([LocalGet(1), I32Const(1), I32GtU, If(EMPTY)]);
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
    let mut c = vec![];
    let mut locals = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    if (matches!(n, tv::delegates::AREA | tv::delegates::PASSWORD) || tv::themes::binding(n))
        && matches!(
            k,
            "installDefaults" | "uninstallDefaults" | "getMinimumSize" | "getPreferredSize"
        )
    {
        return theme_defaults::bind(l, class, m, c);
    }
    if matches!(
        n,
        tv::delegates::EDITOR | tv::delegates::RICH | tv::themes::RICH
    ) && matches!(k, "installUI" | "uninstallUI" | "propertyChange")
    {
        return editor_display::bind(l, class, m, c);
    }
    if tv::themes::binding(n) {
        return themes::bind(l, class, m, c);
    }
    if n == tv::updates::HANDLER
        || matches!(n, tv::delegates::AREA | tv::flow::BASIC_UI)
            && matches!(
                k,
                "propertyChange"
                    | "installListeners"
                    | "uninstallListeners"
                    | "attachHandler"
                    | "detachHandler"
                    | "installDefaults"
                    | "uninstallDefaults"
                    | "installKeyboardActions"
                    | "uninstallKeyboardActions"
                    | "createKeymap"
            )
    {
        return updates::bind(l, class, m, c);
    }
    if tv::delegates::binding(n) {
        return delegates::bind(l, class, m, c);
    }
    if unjw_swing::api::async_box::binding(n) {
        return async_box::bind(l, class, m, c);
    }
    if unjw_swing::api::zone::binding(n) {
        return zone::bind(l, class, m, c);
    }
    if tv::flow::handles(n, k) {
        return flow::bind(l, class, m, c);
    }
    if tv::plain::binding(n) {
        return plain::bind(l, class, m, c);
    }
    if tv::wrapped::binding(n) {
        return wrapped::bind(l, class, m, c);
    }
    ops!(l, class, m, n, c);
    macro_rules! make {
        ($ty:expr) => {{
            let ty = l.allocate(class, $ty)?;
            let sig = if $ty == tv::BOX_VIEW {
                tv::AXIS_INIT
            } else {
                tv::INIT_VIEW
            };
            let init = l
                .construct(class, &method($ty, "<init>", sig), ty, ty)?
                .context("styled child view")?;
            c.extend([l.new_object(ty), LocalTee(3), LocalGet(1)]);
            if $ty == tv::BOX_VIEW {
                c.push(I32Const(1));
            }
            c.extend([Call(init), LocalGet(3), Return]);
        }};
    }
    match (n, k) {
        (tv::FACTORY, "<init>") => {}
        (tv::FACTORY, "create") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(ELEMENT, "getName", "()Ljava/lang/String;"),
                LocalSet(2),
            ]);
            for &(kind, ty) in tv::KINDS {
                c.extend([
                    lit!(kind),
                    LocalGet(2),
                    call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                make!(ty);
                c.push(End);
            }
            make!(tv::LABEL);
        }
        (tv::GLYPH | tv::PAINTER, "getNextVisualPositionFrom") => {
            return glyph_navigation::bind(l, class, m, c);
        }
        (
            tv::GLYPH,
            "clone" | "getMinimumSpan" | "breakView" | "getBreakWeight" | "getBreakSpot",
        ) => return glyph_breaks::bind(l, class, m, c),
        (tv::PAINTER | tv::PLAIN, _) => return painter::bind(l, class, m, c),
        (_, "<init>") => {
            let parent = match n {
                tv::LABEL => tv::GLYPH,
                tv::BOX_VIEW => tv::COMPOSITE,
                tv::FLOW => tv::BOX_VIEW,
                tv::PARAGRAPH => tv::FLOW,
                _ => VIEW,
            };
            let ty = l.classes.load(parent)?;
            let axis = matches!(parent, tv::BOX_VIEW | tv::FLOW);
            let init = l
                .construct(
                    class,
                    &method(parent, k, if axis { tv::AXIS_INIT } else { tv::INIT_VIEW }),
                    ty,
                    class,
                )?
                .context("view superclass")?;
            c.extend([LocalGet(0), LocalGet(1)]);
            if axis {
                c.push(if n == tv::PARAGRAPH {
                    I32Const(1)
                } else {
                    LocalGet(2)
                });
            }
            c.push(Call(init));
            match n {
                tv::ICON => c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    call!(ELEMENT, "getAttributes", tv::ATTR),
                    stat!(
                        attrs::STYLE,
                        "getIcon",
                        "(Ljavax/swing/text/AttributeSet;)Ljavax/swing/Icon;"
                    ),
                    store(class, slot(l, class, m, n, "icon", attrs::ICON)?),
                ]),
                tv::COMPOSITE => {
                    locals.push(PAYLOAD);
                    let ty = l.allocate(class, "java/util/Vector")?;
                    let ctor = l
                        .construct(class, &method("java/util/Vector", k, "()V"), ty, ty)?
                        .context("view children")?;
                    c.extend([l.new_object(ty), LocalTee(2), Call(ctor)]);
                    put!("children", "Ljava/util/Vector;", LocalGet(2));
                }
                tv::BOX_VIEW => put!("axis", "I", LocalGet(2)),
                tv::FLOW => {
                    put!("layoutSpan", "I", I32Const(i32::MAX));
                    locals.push(PAYLOAD);
                    let ty = l.allocate(class, tv::flow::STRATEGY)?;
                    let init = l
                        .construct(class, &method(tv::flow::STRATEGY, "<init>", "()V"), ty, ty)?
                        .context("flow layout strategy")?;
                    c.extend([l.new_object(ty), LocalTee(3), Call(init)]);
                    put!("strategy", tv::flow::STRATEGY_TYPE, LocalGet(3));
                }
                tv::PARAGRAPH => {
                    c.extend([LocalGet(0), call!(n, "setPropertiesFromAttributes", "()V")])
                }
                _ => {}
            }
        }
        (tv::ICON | tv::COMPONENT, _) => return embedded::bind(l, class, m, c),
        (
            tv::PARAGRAPH,
            "getFlowSpan"
            | "getFlowStart"
            | "getAlignment"
            | "paint"
            | "getBreakWeight"
            | "breakView"
            | "getTabBase"
            | "nextTabStop"
            | "getPartialSize"
            | "findOffsetToCharactersInString",
        ) => return paragraph::bind(l, class, m, c),
        (
            tv::COMPOSITE,
            "getNextVisualPositionFrom"
            | "getNextEastWestVisualPositionFrom"
            | "getNextNorthSouthVisualPositionFrom",
        )
        | (tv::BOX_VIEW | tv::COMPOSITE, "flipEastAndWestAtEnds") => {
            return composite_navigation::bind(l, class, m, c);
        }
        (tv::COMPOSITE, "modelToView" | "viewToModel") => {
            return composite_coordinates::bind(l, class, m, c);
        }
        (
            tv::PARAGRAPH,
            "getClosestPositionTo"
            | "getNextNorthSouthVisualPositionFrom"
            | "flipEastAndWestAtEnds",
        ) => return paragraph_navigation::bind(l, class, m, c),
        (tv::BOX_VIEW, "forwardUpdate")
        | (tv::PARAGRAPH, "findEdgeSpan" | "calculateMinorAxisRequirements" | "changedUpdate") => {
            return paragraph_measure::bind(l, class, m, c);
        }
        (tv::BOX_VIEW | tv::COMPOSITE | tv::PARAGRAPH | tv::FLOW, _) => {
            return boxes::bind(l, class, m, c);
        }
        (tv::LABEL, "sync") => {
            get!("font", FONT);
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(tv::LABEL, "setPropertiesFromAttributes", "()V"),
                End,
            ]);
        }
        (tv::LABEL, "setPropertiesFromAttributes") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getAttributes", tv::ATTR),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                LocalTee(2),
            ]);
            let ty = l.classes.load(STYLED)?;
            l.type_test(ty, &mut c);
            c.extend([I32Eqz, If(EMPTY)]);
            let err = "javax/swing/text/StateInvariantError";
            let ty = l.allocate(class, err)?;
            let ctor = l
                .construct(
                    class,
                    &method(err, "<init>", "(Ljava/lang/String;)V"),
                    ty,
                    ty,
                )?
                .context("styled document error")?;
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                lit!("LabelView needs StyledDocument"),
                Call(ctor),
                LocalGet(2),
                Throw(exceptions::TAG),
                End,
            ]);
            for (name, key, field_type, sig) in [
                ("getFont", "font", FONT, styles::SET_FONT),
                ("getForeground", "fg", COLOR, styles::COLOR_GET),
                ("getBackground", "bg", COLOR, styles::COLOR_GET),
            ] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    direct!(
                        tv::GLYPH,
                        name,
                        if sig == styles::SET_FONT {
                            tv::FONT
                        } else {
                            tv::COLOR
                        }
                    ),
                    store(class, slot(l, class, m, n, key, field_type)?),
                ]);
            }
            for &(name, _) in tv::FLAGS {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    stat!(
                        attrs::STYLE,
                        &format!("is{name}"),
                        "(Ljavax/swing/text/AttributeSet;)Z"
                    ),
                    call!(n, &format!("set{name}"), "(Z)V"),
                ]);
            }
        }
        (tv::LABEL, "setBackground") => put!("bg", COLOR, LocalGet(1)),
        (tv::LABEL, "changedUpdate") => {
            put!("font", FONT, RefNull(NULL_REF));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                direct!(tv::GLYPH, k, d),
            ]);
        }
        (tv::LABEL, "getFontMetrics") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(tv::LABEL, "sync", "()V"),
                LocalGet(0),
                call!(VIEW, "getContainer", v::HOST),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
            ]);
            get!("font", FONT);
            c.extend([
                call!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                Return,
                End,
                stat!(TOOLKIT, "getDefaultToolkit", "()Ljava/awt/Toolkit;"),
            ]);
            get!("font", FONT);
            c.push(call!(TOOLKIT, k, "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"));
        }
        (tv::LABEL, _) => {
            if k.starts_with("set") {
                let key = tv::FLAGS
                    .iter()
                    .find(|(key, _)| k.ends_with(*key))
                    .context("style flag")?
                    .1;
                put!(key, "Z", LocalGet(1));
            } else {
                c.extend([LocalGet(0), call!(tv::LABEL, "sync", "()V")]);
                match k {
                    "getFont" => get!("font", FONT),
                    "getBackground" => get!("bg", COLOR),
                    "getForeground" => get!("fg", COLOR),
                    _ => {
                        let key = tv::FLAGS
                            .iter()
                            .find(|(key, _)| k.ends_with(*key))
                            .context("label property")?
                            .1;
                        get!(key, "Z");
                    }
                }
            }
        }
        (tv::GLYPH, "getFont" | "getForeground" | "getBackground") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(VIEW, "getDocument", GET_DOC),
                LocalTee(1),
            ]);
            let ty = l.classes.load(STYLED)?;
            l.type_test(ty, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(0),
                call!(VIEW, "getAttributes", tv::ATTR),
                LocalSet(2),
            ]);
            if k == "getBackground" {
                let ty = l.classes.load(attrs::STYLE)?;
                let idx = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: attrs::STYLE.into(),
                            name: "Background".into(),
                            descriptor: attrs::VALUE.into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                c.extend([
                    LocalGet(2),
                    Call(l.initialize(ty)),
                    GlobalGet(idx),
                    call!(attrs::ATTR, "getAttribute", attrs::GET),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(
                    STYLED,
                    k,
                    if k == "getFont" {
                        styles::SET_FONT
                    } else {
                        styles::COLOR_GET
                    }
                ),
                Return,
                End,
            ]);
            if k != "getBackground" {
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getContainer", v::HOST),
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    call!(AWT, k, d),
                    Return,
                    End,
                ]);
            }
            c.push(RefNull(NULL_REF));
        }
        (tv::GLYPH, _) if k.starts_with("is") => c.extend([
            LocalGet(0),
            call!(VIEW, "getAttributes", tv::ATTR),
            stat!(attrs::STYLE, k, "(Ljavax/swing/text/AttributeSet;)Z"),
        ]),
        (tv::GLYPH, _) => return glyph::bind(l, class, m, c),
        _ => bail!("unknown text view {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

mod async_box;
mod box_layout;
mod boxes;
mod composite_coordinates;
mod composite_navigation;
mod delegates;
mod editor_display;
mod embedded;
mod flow;
mod geometry;
mod glyph;
mod glyph_breaks;
mod glyph_navigation;
mod painter;
mod paragraph;
mod paragraph_measure;
mod paragraph_navigation;
mod plain;
mod theme_defaults;
mod themes;
mod updates;
mod wrapped;
mod zone;
