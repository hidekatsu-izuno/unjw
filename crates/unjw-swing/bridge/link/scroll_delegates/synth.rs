use super::*;
use unjw_swing::{
    api::{spinner_ui::SYNTH_ARROW, synth as sy, text_views::themes as t},
    plaf::synth::SynthConstants as state,
};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let sb = n == a::SB;
    if matches!(
        k,
        "createUI" | "getContext" | "updateStyle" | "propertyChange"
    ) || (!sb && matches!(k, "update" | "paintBorder"))
        || k == "paint" && d == a::PAINT
    {
        return super::super::panel_ui::bind(l, class, m);
    }
    let mut locals = vec![];
    let parent = if sb { u::BASIC } else { s::BASIC };
    let base = l.classes.load(parent)?;
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $key, $d), false)?.0)
        };
    }
    macro_rules! special {
        ($t:expr,$key:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $key, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($key:expr) => {
            Call(l.string_literal(&$key.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! read {
        ($key:expr,$ty:expr) => {
            field(base, read_slot(l, class, m, parent, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! component {
        () => {
            if sb {
                read!("scrollbar", u::SCROLL);
            } else {
                read!("scrollpane", s::PANE_TYPE);
            }
        };
    }
    macro_rules! style {
        () => {
            field(
                class,
                read_slot(l, class, m, n, "style", sy::STYLE_REF)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! ctx {
        () => {{
            c.push(LocalGet(0));
            component!();
            c.push(call!(n, "getContext", t::GET_CONTEXT));
        }};
    }
    macro_rules! inherit {
        () => {{
            c.push(LocalGet(0));
            if !sb {
                c.push(LocalGet(1));
            }
            c.push(special!(parent, k, d));
        }};
    }
    match k {
        "installListeners" | "uninstallListeners" => {
            inherit!();
            component!();
            c.extend([
                LocalGet(0),
                call!(
                    AWT,
                    if k == "installListeners" {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    "(Ljava/beans/PropertyChangeListener;)V"
                ),
            ]);
        }
        "installDefaults" => {
            if sb {
                inherit!();
            }
            c.push(LocalGet(0));
            component!();
            c.push(special!(n, "updateStyle", a::SET));
            if sb {
                style!();
                c.extend([RefIsNull, If(E), Return, End]);
                for (key, prop, default) in [
                    ("scrollBarWidth", "ScrollBar.thumbHeight", 14),
                    ("incrGap", "ScrollBar.incrementButtonGap", 0),
                    ("decrGap", "ScrollBar.decrementButtonGap", 0),
                ] {
                    c.extend([LocalGet(0), cast(base)]);
                    style!();
                    ctx!();
                    c.extend([
                        lit!(prop),
                        I32Const(default),
                        call!(
                            sy::STYLE,
                            "getInt",
                            "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I"
                        ),
                        store(base, slot(l, class, m, parent, key, "I")?),
                    ]);
                }
            }
        }
        "uninstallDefaults" => {
            style!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            style!();
            ctx!();
            c.extend([
                call!(
                    sy::STYLE,
                    "uninstallDefaults",
                    "(Ljavax/swing/plaf/synth/SynthContext;)V"
                ),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, slot(l, class, m, n, "style", sy::STYLE_REF)?),
                End,
            ]);
            inherit!();
        }
        "configureScrollBarColors" => {}
        "getSupportsAbsolutePositioning" => {
            style!();
            ctx!();
            c.extend([
                lit!("ScrollBar.allowsAbsolutePositioning"),
                I32Const(0),
                call!(
                    sy::STYLE,
                    "getBoolean",
                    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z"
                ),
            ]);
        }
        "getMinimumThumbSize" => {
            locals.push(PAYLOAD);
            let dim = l.allocate(class, DIM)?;
            style!();
            ctx!();
            c.extend([
                lit!("ScrollBar.minimumThumbSize"),
                call!(sy::STYLE, "get", sy::READ),
                LocalTee(1),
                RefIsNull,
                If(E),
                l.new_object(dim),
                LocalTee(1),
            ]);
            for i in [1, 0] {
                read!("scrollBarWidth", "I");
                c.push(I32Const(7));
                component!();
                c.extend([
                    call!(BAR, "getOrientation", "()I"),
                    I32Const(i),
                    I32Eq,
                    Select,
                ]);
            }
            c.extend([
                Call(
                    l.construct(class, &method(DIM, "<init>", "(II)V"), dim, dim)?
                        .context("thumb dimension")?,
                ),
                End,
                LocalGet(1),
            ]);
        }
        "createIncreaseButton" | "createDecreaseButton" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, SYNTH_ARROW)?;
            c.extend([
                l.new_object(id),
                LocalTee(2),
                LocalGet(1),
                Call(
                    l.construct(class, &method(SYNTH_ARROW, "<init>", "(I)V"), id, id)?
                        .context("Synth arrow")?,
                ),
                LocalGet(2),
                lit!("ScrollBar.button"),
                call!(AWT, "setName", "(Ljava/lang/String;)V"),
                LocalGet(2),
            ]);
        }
        "setThumbRollover" => c.extend([LocalGet(0), LocalGet(1), special!(parent, k, d)]),
        "paint" if !sb => {
            c.extend([LocalGet(0), LocalGet(2)]);
            component!();
            c.push(special!(parent, k, a::PAINT));
        }
        "paint" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let id = l.allocate(class, sy::CONTEXT)?;
            let regions = l.classes.load(sy::REGION)?;
            for (key, region, bounds) in [
                ("paintTrack", "SCROLL_BAR_TRACK", "getTrackBounds"),
                ("paintThumb", "SCROLL_BAR_THUMB", "getThumbBounds"),
            ] {
                let idx = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: sy::REGION.into(),
                            name: region.into(),
                            descriptor: sy::REGION_REF.into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                c.extend([
                    Call(l.initialize(regions)),
                    GlobalGet(idx),
                    LocalSet(3),
                    l.new_object(id),
                    LocalTee(4),
                ]);
                component!();
                c.push(LocalGet(3));
                component!();
                c.extend([
                    LocalGet(3),
                    Call(l.call(class, &method(laf::SYNTH, "getStyle", sy::STYLE_FOR), false)?),
                ]);
                if key == "paintThumb" {
                    c.extend([
                        I32Const(state::MOUSE_OVER as i32),
                        LocalGet(1),
                        call!(sy::CONTEXT, "getComponentState", "()I"),
                        LocalGet(0),
                        call!(parent, "isThumbRollover", "()Z"),
                        Select,
                    ]);
                } else {
                    c.extend([LocalGet(1), call!(sy::CONTEXT, "getComponentState", "()I")]);
                }
                c.extend([
                    Call(
                        l.construct(class, &method(sy::CONTEXT, "<init>", sy::CTOR), id, id)?
                            .context("scroll context")?,
                    ),
                    LocalGet(0),
                    LocalGet(4),
                    LocalGet(2),
                    LocalGet(0),
                    call!(parent, bounds, u::GET_RECT),
                    call!(n, key, a::PART),
                ]);
            }
        }
        "paintTrack" | "paintThumb" | "paintBorder" | "update" => {
            let update = k == "update";
            let border = k == "paintBorder";
            let (context, painter) = if update {
                (3, 4)
            } else if border {
                (1, 7)
            } else {
                (1, 4)
            };
            if update {
                locals.push(PAYLOAD);
                ctx!();
                c.push(LocalSet(3));
            }
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(context),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet(context),
                call!(sy::STYLE, "getPainter", sy::GET_PAINTER),
                LocalTee(painter),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            for suffix in ["Background", "Border"] {
                if update && suffix == "Border" || border && suffix == "Background" {
                    continue;
                }
                c.extend([LocalGet(painter), LocalGet(context)]);
                let part = if update {
                    c.extend([
                        LocalGet(1),
                        I32Const(0),
                        I32Const(0),
                        LocalGet(2),
                        call!(AWT, "getWidth", "()I"),
                        LocalGet(2),
                        call!(AWT, "getHeight", "()I"),
                    ]);
                    ""
                } else if border {
                    c.extend((2..=6).map(LocalGet));
                    ""
                } else {
                    c.push(LocalGet(2));
                    let r = l.classes.load(RECT)?;
                    for key in ["x", "y", "width", "height"] {
                        field(r, read_slot(l, class, m, RECT, key, "I")?, 3, &mut c);
                    }
                    if k == "paintThumb" { "Thumb" } else { "Track" }
                };
                component!();
                c.extend([
                    call!(BAR, "getOrientation", "()I"),
                    call!(
                        sy::PAINTER,
                        &format!("paintScrollBar{part}{suffix}"),
                        sy::ORIENT
                    ),
                ]);
            }
            c.push(End);
            if update {
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    LocalGet(1),
                    call!(n, "paint", t::PAINT_CONTEXT),
                ]);
            }
        }
        _ => bail!("unknown synth scroll operation {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
