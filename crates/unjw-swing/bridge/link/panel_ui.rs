//! Panel, viewport and separator lifecycle. Synth delegates keep their style
//! until a property change requires a refresh.
use super::*;
use unjw_swing::{
    api::{
        button_ui as ui,
        component::COMPONENT as JC,
        laf::{self, LAF, MANAGER},
        panel_ui as p, resources as r, synth as s,
        text_views::themes as t,
    },
    plaf::synth::SynthConstants as state,
};
mod separator;
const AWT: &str = "java/awt/Component";
const G: &str = "java/awt/Graphics";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const STYLE_DEFAULTS: &str = "(Ljavax/swing/plaf/synth/SynthContext;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let viewport = matches!(n, p::VIEWPORT | p::SYNTH_VIEWPORT);
    let basic = matches!(n, p::BASIC | p::VIEWPORT);
    let separator = n == p::SEP;
    let view = unjw_swing::api::synth_views::prefix(n);
    let (prefix, arg) = if let Some(name) = view {
        (name, ui::UI_ARG)
    } else if n == unjw_swing::api::synth_buttons::BUTTON {
        ("Button", unjw_swing::api::component::BUTTON_ARG)
    } else if n == unjw_swing::api::option_pane::SYNTH {
        ("OptionPane", ui::UI_ARG)
    } else if n == unjw_swing::api::synth_labels::LABEL {
        ("Label", "(Ljavax/swing/JLabel;)V")
    } else if n == unjw_swing::api::tip_ui::SYNTH {
        ("ToolTip", ui::UI_ARG)
    } else if unjw_swing::api::synth_menus::synth(n) {
        (unjw_swing::api::synth_menus::prefix(n), ui::UI_ARG)
    } else if n == unjw_swing::api::scroll_delegates::SYNTH {
        ("ScrollPane", ui::UI_ARG)
    } else if n == unjw_swing::api::scroll_delegates::SB {
        ("ScrollBar", ui::UI_ARG)
    } else if n == unjw_swing::api::color_ui::SYNTH {
        ("ColorChooser",ui::UI_ARG)
    } else if n == unjw_swing::api::spinner_ui::SYNTH {
        ("Spinner", ui::UI_ARG)
    } else if n == unjw_swing::api::synth_containers::ROOT {
        ("RootPane", ui::UI_ARG)
    } else if n == unjw_swing::api::toolbar::SYNTH {
        ("ToolBar", ui::UI_ARG)
    } else if n == unjw_swing::api::progress_ui::SYNTH {
        ("ProgressBar", ui::UI_ARG)
    } else if n == unjw_swing::api::slider_ui::synth::UI {
        ("Slider", unjw_swing::api::slider_ui::ARG)
    } else if separator {
        ("Separator", unjw_swing::api::separator_ui::ARG)
    } else if viewport {
        ("Viewport", ui::UI_ARG)
    } else {
        ("Panel", p::PANEL)
    };
    let mut locals = vec![];
    let mut c = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! special {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! style {
        () => {
            field(
                class,
                read_slot(l, class, m, n, "style", s::STYLE_REF)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! set {
        ($v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, "style", s::STYLE_REF)?),
            ])
        };
    }
    macro_rules! constant {
        ($ty:expr,$field:expr,$d:expr) => {{
            let ty = l.classes.load($ty)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $ty.into(),
                        name: $field.into(),
                        descriptor: $d.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(ty)), GlobalGet(idx)]);
        }};
    }
    match k {
        "createUI" if basic => return super::button_ui::bind(l, class, m),
        "createUI" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, n)?;
            let init = l
                .construct(class, &method(n, "<init>", "()V"), ty, ty)?
                .context("Synth delegate")?;
            c.extend([l.new_object(ty), LocalTee(1), Call(init), LocalGet(1)]);
        }
        "installUI" | "uninstallUI" => {
            let parent = if n == p::SYNTH { p::BASIC } else { laf::UI };
            let install = k == "installUI";
            if !separator && (install || n == p::SYNTH_VIEWPORT) {
                c.extend([LocalGet(0), LocalGet(1), special!(parent, k, d)]);
            }
            let steps: &[&str] = match (n, install) {
                (p::SYNTH_VIEWPORT | p::SEP, true) => &["installDefaults", "installListeners"],
                (p::SYNTH_VIEWPORT | p::SEP, false) => &["uninstallListeners", "uninstallDefaults"],
                (p::SYNTH, true) => &["installListeners"],
                (p::SYNTH, false) => &["uninstallListeners"],
                (_, true) => &["installDefaults"],
                (_, false) => &["uninstallDefaults"],
            };
            for step in steps {
                c.extend([LocalGet(0), LocalGet(1), call!(n, step, arg)]);
            }
            if !separator && !install && n != p::SYNTH_VIEWPORT {
                c.extend([LocalGet(0), LocalGet(1), special!(parent, k, d)]);
            }
        }
        "installDefaults" if basic => {
            c.extend([LocalGet(1),lit!(format!("{prefix}.background")),lit!(format!("{prefix}.foreground")),lit!(format!("{prefix}.font")),stat!(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")]);
            if !viewport {
                c.extend([
                    LocalGet(1),
                    lit!("Panel.border"),
                    stat!(
                        LAF,
                        "installBorder",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                    ),
                ]);
            }
            c.extend([
                LocalGet(1),
                lit!("opaque"),
                I32Const(1),
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                stat!(
                    LAF,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "uninstallDefaults" if n == p::VIEWPORT => {}
        "uninstallDefaults" if n == p::BASIC => {
            c.extend([LocalGet(1), stat!(LAF, "uninstallBorder", ui::UI_ARG)])
        }
        "getBaseline" | "getBaselineResizeBehavior" => {
            let base = k == "getBaseline";
            let fallback = if base { 4 } else { 2 };
            let border = fallback + 1;
            locals.extend([if base { I } else { PAYLOAD }, PAYLOAD]);
            c.extend((0..fallback).map(LocalGet));
            c.extend([
                special!(laf::UI, k, d),
                LocalSet(fallback),
                LocalGet(1),
                call!(JC, "getBorder", "()Ljavax/swing/border/Border;"),
                LocalTee(border),
                RefTestNonNull(HeapType::Concrete(l.classes.load(r::ABSTRACT_BORDER)?)),
                If(E),
                LocalGet(border),
            ]);
            c.extend((1..fallback).map(LocalGet));
            c.extend([
                call!(
                    r::ABSTRACT_BORDER,
                    k,
                    if base {
                        "(Ljava/awt/Component;II)I"
                    } else {
                        r::RESIZE
                    }
                ),
                Return,
                End,
                LocalGet(fallback),
            ]);
        }
        "installListeners" | "uninstallListeners" => c.extend([
            LocalGet(1),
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
        ]),
        "installDefaults" => c.extend([LocalGet(0), LocalGet(1), special!(n, "updateStyle", arg)]),
        "updateStyle" | "uninstallDefaults" => {
            locals.push(PAYLOAD);
            if k == "updateStyle" {
                c.push(LocalGet(1));
                let regions = l.classes.load(s::REGION)?;
                c.extend([
                    Call(l.initialize(regions)),
                    LocalGet(1),
                    stat!(laf::SYNTH, "getRegion", s::REGION_FOR),
                ]);
                c.extend([stat!(laf::SYNTH, "getStyle", s::STYLE_FOR), LocalTee(2)]);
                style!();
                c.extend([RefEq, If(E), Return, End]);
            }
            style!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            style!();
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(state::ENABLED as i32),
                special!(n, "getContext", p::CONTEXT),
                call!(s::STYLE, "uninstallDefaults", STYLE_DEFAULTS),
                End,
            ]);
            set!(LocalGet(2));
            if k == "updateStyle" {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(state::ENABLED as i32),
                    special!(n, "getContext", p::CONTEXT),
                    call!(s::STYLE, "installDefaults", STYLE_DEFAULTS),
                ]);
                if view.is_some() && n != unjw_swing::api::synth_views::HEADER {
                    c.extend([LocalGet(0), LocalGet(1), special!(n, "applyStyle", arg)]);
                }
                if separator {
                    locals.push(PAYLOAD);
                    separator::size_default(l, class, &mut c)?;
                }
                c.push(End);
            }
        }
        "getContext" if d == p::CONTEXT => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, s::CONTEXT)?;
            let init = l
                .construct(class, &method(s::CONTEXT, "<init>", s::CTOR), ty, ty)?
                .context("Synth panel context")?;
            c.extend([l.new_object(ty), LocalTee(3), LocalGet(1)]);
            let regions = l.classes.load(s::REGION)?;
            c.extend([
                Call(l.initialize(regions)),
                LocalGet(1),
                stat!(laf::SYNTH, "getRegion", s::REGION_FOR),
            ]);
            style!();
            c.extend([LocalGet(2), Call(init), LocalGet(3)]);
        }
        "getContext" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(1),
            call!(AWT, "isEnabled", "()Z"),
            If(BlockType::Result(I)),
            I32Const((state::ENABLED | state::FOCUSED) as i32),
            I32Const(state::ENABLED as i32),
            LocalGet(1),
            call!(AWT, "isFocusOwner", "()Z"),
            Select,
            Else,
            I32Const(state::DISABLED as i32),
            End,
            special!(n, k, p::CONTEXT),
        ]),
        "getMinimumSize" | "getMaximumSize" | "getPreferredSize" => {
            return separator::size(l, class, m, c);
        }
        "paint" if d == t::PAINT_CONTEXT => {
            if separator {
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(1),
                    call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                    LocalSet(3),
                    LocalGet(1),
                    call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                    LocalGet(1),
                    call!(s::STYLE, "getPainter", s::GET_PAINTER),
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(4),
                    LocalGet(1),
                    LocalGet(2),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(3),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(3),
                    call!(AWT, "getHeight", "()I"),
                    LocalGet(3),
                    call!(separator::SEP, "getOrientation", "()I"),
                    call!(s::PAINTER, "paintSeparatorForeground", s::ORIENT),
                    End,
                ]);
            }
        }
        "paint" => c.extend([
            LocalGet(0),
            LocalGet(0),
            LocalGet(2),
            call!(n, "getContext", t::GET_CONTEXT),
            LocalGet(1),
            call!(n, k, t::PAINT_CONTEXT),
        ]),
        "propertyChange" => {
            let laf = l.classes.load(laf::SYNTH)?;
            locals.push(PAYLOAD);
            c.extend([
                stat!(MANAGER, "getLookAndFeel", laf::GET_LAF),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(laf)),
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(
                    laf::SYNTH,
                    "shouldUpdateStyleOnEvent",
                    "(Ljava/beans/PropertyChangeEvent;)Z"
                ),
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getSource",
                    "()Ljava/lang/Object;"
                ),
                special!(n, "updateStyle", arg),
                End,
                End,
            ]);
        }
        "paintBorder" if viewport => {}
        "paintBorder" | "update" => {
            let update = k == "update";
            let (ctx, painter) = if update { (3, 4) } else { (1, 7) };
            if update {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(n, "getContext", t::GET_CONTEXT),
                    LocalSet(ctx),
                    LocalGet(2),
                    call!(JC, "isOpaque", "()Z"),
                    If(E),
                    LocalGet(1),
                    LocalGet(ctx),
                    call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                    LocalGet(ctx),
                ]);
                constant!(s::COLOR, "BACKGROUND", s::COLOR_REF);
                c.extend([
                    call!(s::STYLE, "getColor", s::GET_COLOR),
                    call!(G, "setColor", "(Ljava/awt/Color;)V"),
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(2),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(2),
                    call!(AWT, "getHeight", "()I"),
                    call!(G, "fillRect", "(IIII)V"),
                    End,
                ]);
            }
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(ctx),
                call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                LocalGet(ctx),
                call!(s::STYLE, "getPainter", s::GET_PAINTER),
                LocalTee(painter),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(painter),
                LocalGet(ctx),
            ]);
            if update {
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(2),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(2),
                    call!(AWT, "getHeight", "()I"),
                ]);
                if separator {
                    c.extend([LocalGet(2), call!(separator::SEP, "getOrientation", "()I")]);
                }
                c.extend([
                    call!(
                        s::PAINTER,
                        &format!("paint{prefix}Background"),
                        if separator {
                            s::ORIENT
                        } else {
                            t::PAINT_BOUNDARY
                        }
                    ),
                    End,
                    LocalGet(0),
                    LocalGet(ctx),
                    LocalGet(1),
                    call!(n, "paint", t::PAINT_CONTEXT),
                ]);
            } else {
                c.extend((2..=6).map(LocalGet));
                if separator {
                    c.extend([
                        LocalGet(1),
                        call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                        call!(separator::SEP, "getOrientation", "()I"),
                        call!(s::PAINTER, "paintSeparatorBorder", s::ORIENT),
                        End,
                    ]);
                } else {
                    c.extend([
                        call!(
                            s::PAINTER,
                            &format!("paint{prefix}Border"),
                            t::PAINT_BOUNDARY
                        ),
                        End,
                    ]);
                }
            }
        }
        _ => bail!("unknown panel UI method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
