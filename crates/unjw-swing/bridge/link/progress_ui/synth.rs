use super::*;
const STYLE_I: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I";
const STYLE_Z: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z";
const SYN: &str = p::SYNTH;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if k == "getContext" || k == "propertyChange" || k == "paint" && d == b::PAINT {
        return super::super::panel_ui::bind(l, class, m);
    }
    if k == "paint" || k == "paintText" {
        return super::paint::bind(l, class, m);
    }
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let start = l.signature(d)?.params.len() as u32 + 1;
    let bar = start;
    let context = start + 1;
    let style = start + 2;
    let locals = vec![PAYLOAD; 3];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! direct {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! read {
        () => {
            field(
                class,
                read_slot(l, class, m, SYN, "style", sy::STYLE_REF)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, SYN, "style", sy::STYLE_REF)?),
            ])
        };
    }
    field(
        l.classes.load(UI)?,
        read_slot(l, class, m, UI, "progressBar", p::BAR_REF)?,
        0,
        &mut c,
    );
    c.push(LocalSet(bar));
    match k {
        "installListeners" | "uninstallListeners" => c.extend([
            LocalGet(0),
            direct!(UI, k, d),
            LocalGet(bar),
            LocalGet(0),
            call!(
                AWT,
                if k == "installListeners" {
                    "addPropertyChangeListener"
                } else {
                    "removePropertyChangeListener"
                },
                PROP
            ),
        ]),
        "installDefaults" => c.extend([
            LocalGet(0),
            LocalGet(bar),
            direct!(SYN, "updateStyle", b::UI_ARG),
        ]),
        "updateStyle" | "uninstallDefaults" => {
            if k == "updateStyle" {
                let region = l.classes.load(sy::REGION)?;
                c.extend([
                    Call(l.initialize(region)),
                    LocalGet(bar),
                    LocalGet(bar),
                    Call(l.call(
                        class,
                        &method(laf::SYNTH, "getRegion", sy::REGION_FOR),
                        false,
                    )?),
                    Call(l.call(class, &method(laf::SYNTH, "getStyle", sy::STYLE_FOR), false)?),
                    LocalTee(style),
                ]);
                read!();
                c.extend([RefEq, If(E), Return, End]);
            }
            read!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            read!();
            c.extend([
                LocalGet(0),
                LocalGet(bar),
                I32Const(1),
                direct!(SYN, "getContext", unjw_swing::api::panel_ui::CONTEXT),
                call!(
                    sy::STYLE,
                    "uninstallDefaults",
                    "(Ljavax/swing/plaf/synth/SynthContext;)V"
                ),
                End,
            ]);
            put!(LocalGet(style));
            if k == "updateStyle" {
                c.extend([
                    LocalGet(style),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(style),
                    LocalGet(0),
                    LocalGet(bar),
                    I32Const(1),
                    direct!(SYN, "getContext", unjw_swing::api::panel_ui::CONTEXT),
                    LocalTee(context),
                    call!(
                        sy::STYLE,
                        "installDefaults",
                        "(Ljavax/swing/plaf/synth/SynthContext;)V"
                    ),
                ]);
                for (key, default) in [
                    ("cellLength", 1),
                    ("cellSpacing", 0),
                    ("progressPadding", 0),
                    ("tileWidth", 15),
                    ("glowWidth", 0),
                    ("tileWhenIndeterminate", 0),
                    ("rotateText", 0),
                    ("paintOutsideClip", 0),
                ] {
                    let boolean = matches!(
                        key,
                        "tileWhenIndeterminate" | "rotateText" | "paintOutsideClip"
                    );
                    let cell = key.starts_with("cell");
                    let ty = if boolean { "Z" } else { "I" };
                    c.push(LocalGet(0));
                    if !cell {
                        c.push(cast(class));
                    }
                    c.extend([
                        LocalGet(style),
                        LocalGet(context),
                        lit(l, &format!("ProgressBar.{key}")),
                        I32Const(default),
                        call!(
                            sy::STYLE,
                            if boolean { "getBoolean" } else { "getInt" },
                            if boolean { STYLE_Z } else { STYLE_I }
                        ),
                    ]);
                    if cell {
                        c.push(call!(
                            UI,
                            if key == "cellLength" {
                                "setCellLength"
                            } else {
                                "setCellSpacing"
                            },
                            "(I)V"
                        ));
                    } else {
                        c.push(store(class, slot(l, class, m, SYN, key, ty)?));
                    }
                }
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(style),
                    LocalGet(context),
                    lit(l, "ProgressBar.minBarSize"),
                    call!(sy::STYLE, "get", sy::READ),
                    store(
                        class,
                        slot(l, class, m, SYN, "minBarSize", "Ljava/awt/Dimension;")?,
                    ),
                ]);
                for (variant, factor) in [("large", 1.15f64), ("small", 0.857), ("mini", 0.784)] {
                    c.extend([
                        lit(l, variant),
                        LocalGet(bar),
                        lit(l, "JComponent.sizeVariant"),
                        call!(JC, "getClientProperty", GET),
                        call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                        If(E),
                        LocalGet(0),
                        cast(class),
                    ]);
                    field(
                        class,
                        read_slot(l, class, m, SYN, "tileWidth", "I")?,
                        0,
                        &mut c,
                    );
                    c.extend([
                        F64ConvertI32S,
                        F64Const(factor.into()),
                        F64Mul,
                        I32TruncSatF64S,
                        store(class, slot(l, class, m, SYN, "tileWidth", "I")?),
                        End,
                    ]);
                }
                c.push(End);
            }
        }
        "update" | "paintBorder" => {
            let update = k == "update";
            if update {
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(SYN, "getContext", t::GET_CONTEXT),
                ]);
            } else {
                c.push(LocalGet(1));
            }
            c.extend([
                LocalTee(context),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet(context),
                call!(sy::STYLE, "getPainter", sy::GET_PAINTER),
                LocalTee(style),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(style),
                LocalGet(context),
            ]);
            if update {
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(bar),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(bar),
                    call!(AWT, "getHeight", "()I"),
                ]);
            } else {
                c.extend((2..=6).map(LocalGet));
            }
            c.extend([
                LocalGet(bar),
                call!(BAR, "getOrientation", "()I"),
                call!(
                    sy::PAINTER,
                    if update {
                        "paintProgressBarBackground"
                    } else {
                        "paintProgressBarBorder"
                    },
                    sy::ORIENT
                ),
                End,
            ]);
            if update {
                c.extend([
                    LocalGet(0),
                    LocalGet(context),
                    LocalGet(1),
                    call!(SYN, "paint", t::PAINT_CONTEXT),
                ]);
            }
        }
        _ => bail!("unsupported Synth progress operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
