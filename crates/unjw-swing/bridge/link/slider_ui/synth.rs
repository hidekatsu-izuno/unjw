//! A Synth slider owns three styles. The track and thumb dispatch to
//! their corresponding subregions, even when all styles are identical.
use super::*;
use u::synth as spec;
use unjw_swing::{
    api::{panel_ui, synth as sy, text_views::themes as t},
    slider_ui::synth as native,
};
mod layout;
mod paint;
mod tracker;
const SYN: &str = spec::UI;
const FM: &str = "java/awt/FontMetrics";
const UTILS: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/plaf/synth/SynthGraphicsUtils;";
const INSETS: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Insets;)Ljava/awt/Insets;";
const PROP: &str = "(Ljava/beans/PropertyChangeListener;)V";
const DEFAULTS: &str = "(Ljavax/swing/plaf/synth/SynthContext;)V";
fn region<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    key: &str,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let id = l.classes.load(sy::REGION)?;
    let idx = l
        .field(
            class,
            m,
            &FieldRef {
                class: sy::REGION.into(),
                name: key.into(),
                descriptor: sy::REGION_REF.into(),
            },
            true,
            false,
        )?
        .index;
    c.extend([Call(l.initialize(id)), GlobalGet(idx)]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if m.class == spec::TRACK_LISTENER {
        return tracker::bind(l, class, m);
    }
    if matches!(k, "getContext" | "propertyChange") || k == "paint" && d == b::PAINT {
        return super::super::panel_ui::bind(l, class, m);
    }
    if k.starts_with("paint") || k == "update" {
        return paint::bind(l, class, m);
    }
    let mut c = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    let mut locals = vec![PAYLOAD; 4];
    locals.extend([I; 2]);
    let start = l.signature(d)?.params.len() as u32 + u32::from(k != "createUI");
    let [slider, ctx, style, val, a, temp] = std::array::from_fn::<_, 6, _>(|i| start + i as u32);
    let ui = l.classes.load(UI)?;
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
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, SYN, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, SYN, $key, $d)?),
            ])
        };
    }
    macro_rules! init {
        ($o:expr,$d:expr) => {{
            let id = l.allocate(class, $o)?;
            let ctor = l
                .construct(class, &method($o, "<init>", $d), id, id)?
                .context("Synth slider")?;
            c.extend([l.new_object(id), LocalTee(val)]);
            ctor
        }};
    }
    if !matches!(k, "createUI" | "<init>") {
        field(
            ui,
            read_slot(l, class, m, UI, "slider", u::SLIDER)?,
            0,
            &mut c,
        );
        c.push(LocalSet(slider));
    }
    match k {
        "updateThumb" => {
            c.extend([LocalGet(2), I32Const(-1), I32Ne, If(E)]);
            field(
                ui,
                read_slot(l, class, m, UI, "thumbRect", u::RECT)?,
                0,
                &mut c,
            );
            for key in ["getX", "getY"] {
                c.extend([
                    LocalGet(1),
                    call!(unjw_swing::api::menu::MOUSE_BASE, key, "()I"),
                ]);
            }
            c.extend([call!(RECT, "contains", "(II)Z"), LocalSet(a), End]);
            put!("thumbActive", "Z", LocalGet(a));
            c.extend([
                LocalGet(2),
                I32Const(0),
                I32GtS,
                If(E),
                LocalGet(2),
                I32Const(1),
                I32Eq,
                LocalGet(a),
                I32And,
                LocalSet(a),
            ]);
            put!("thumbPressed", "Z", LocalGet(a));
            c.extend([End, LocalGet(slider), call!(AWT, "repaint", "()V")]);
        }

        "<init>" => {
            let ctor = l
                .construct(class, &method(UI, k, u::ARG), ui, class)?
                .context("Synth slider parent")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
            let ctor = init!(RECT, "()V");
            c.push(Call(ctor));
            put!("valueRect", u::RECT, LocalGet(val));
        }
        "createUI" => {
            let ctor = init!(SYN, u::ARG);
            c.extend([LocalGet(0), Call(ctor), LocalGet(val)]);
        }
        "createTrackListener" => {
            let ctor = init!(spec::TRACK_LISTENER, spec::TRACK_INIT);
            c.extend([LocalGet(0), Call(ctor), LocalGet(val)]);
        }
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            if add {
                c.extend([LocalGet(0), LocalGet(1), direct!(UI, k, d)]);
            }
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(
                    AWT,
                    if add {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    PROP
                ),
            ]);
            if !add {
                c.extend([LocalGet(0), LocalGet(1), direct!(UI, k, d)]);
            }
        }
        "subcontext" => {
            let ctor = init!(sy::CONTEXT, sy::CTOR);
            c.extend([LocalGet(slider), LocalGet(1), LocalGet(1)]);
            region(l, class, m, "SLIDER_THUMB", &mut c)?;
            c.extend([RefEq, LocalTee(a), If(BlockType::Result(PAYLOAD))]);
            get!("sliderThumbStyle", sy::STYLE_REF);
            c.push(Else);
            get!("sliderTrackStyle", sy::STYLE_REF);
            c.extend([
                End,
                LocalGet(slider),
                call!(AWT, "isEnabled", "()Z"),
                If(BlockType::Result(I)),
                LocalGet(a),
            ]);
            get!("thumbActive", "Z");
            c.extend([I32And, If(BlockType::Result(I)), I32Const(4), I32Const(2)]);
            get!("thumbPressed", "Z");
            c.extend([
                Select,
                Else,
                I32Const(1),
                End,
                I32Const(256),
                I32Const(0),
                LocalGet(slider),
                call!(AWT, "isFocusOwner", "()Z"),
                Select,
                I32Or,
                Else,
                I32Const(8),
                End,
                Call(ctor),
                LocalGet(val),
            ]);
        }
        "installDefaults" => c.extend([
            LocalGet(0),
            LocalGet(1),
            direct!(SYN, "updateStyle", u::ARG),
        ]),
        "updateStyle" | "uninstallDefaults" => {
            let update = k == "updateStyle";
            for (key, name) in spec::STYLES {
                let main = key == "style";
                macro_rules! context {
                    () => {{
                        c.push(LocalGet(0));
                        if main {
                            c.extend([
                                LocalGet(slider),
                                I32Const(1),
                                direct!(SYN, "getContext", panel_ui::CONTEXT),
                            ]);
                        } else {
                            region(l, class, m, name, &mut c)?;
                            c.push(direct!(SYN, "subcontext", spec::REGION));
                        }
                    }};
                }
                if update {
                    c.push(LocalGet(slider));
                    region(l, class, m, name, &mut c)?;
                    c.extend([
                        Call(l.call(
                            class,
                            &method(laf::SYNTH, "getStyle", sy::STYLE_FOR),
                            false,
                        )?),
                        LocalTee(style),
                    ]);
                    get!(key, sy::STYLE_REF);
                    c.extend([RefEq, I32Eqz, If(E)]);
                }
                get!(key, sy::STYLE_REF);
                c.extend([RefIsNull, I32Eqz, LocalTee(temp), If(E)]);
                get!(key, sy::STYLE_REF);
                context!();
                c.extend([call!(sy::STYLE, "uninstallDefaults", DEFAULTS), End]);
                put!(key, sy::STYLE_REF, LocalGet(style));
                if update {
                    c.push(LocalGet(style));
                    context!();
                    c.extend([LocalTee(ctx), call!(sy::STYLE, "installDefaults", DEFAULTS)]);
                    if main {
                        c.extend([
                            LocalGet(slider),
                            lit(l, "JComponent.sizeVariant"),
                            call!(JC, "getClientProperty", GET),
                            LocalSet(val),
                        ]);
                        for (field, default) in [
                            ("thumbWidth", 30),
                            ("thumbHeight", 14),
                            ("trackBorder", 1),
                            ("paintValue", 1),
                        ] {
                            let boolean = field == "paintValue";
                            c.extend([LocalGet(style),LocalGet(ctx),lit(l,&format!("Slider.{field}")),I32Const(default),call!(sy::STYLE,if boolean{"getBoolean"}else{"getInt"},if boolean{"(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z"}else{"(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I"}),LocalSet(a)]);
                            if field.starts_with("thumb") {
                                for (variant, factor) in
                                    [("large", 1.15f64), ("small", 0.857), ("mini", 0.784)]
                                {
                                    c.extend([
                                        lit(l, variant),
                                        LocalGet(val),
                                        call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                                        If(E),
                                        LocalGet(a),
                                        F64ConvertI32S,
                                        F64Const(factor.into()),
                                        F64Mul,
                                        I32TruncSatF64S,
                                        LocalSet(a),
                                        End,
                                    ]);
                                }
                            }
                            put!(field, if boolean { "Z" } else { "I" }, LocalGet(a));
                        }
                        get!("thumbHeight", "I");
                        get!("trackBorder", "I");
                        c.extend([I32Const(2), I32Mul, I32Add, LocalSet(a)]);
                        put!("trackHeight", "I", LocalGet(a));
                        c.extend([LocalGet(temp), If(E)]);
                        for key in ["uninstallKeyboardActions", "installKeyboardActions"] {
                            c.extend([LocalGet(0), LocalGet(slider), call!(UI, key, u::ARG)]);
                        }
                        c.push(End);
                    }
                    c.push(End);
                }
            }
        }
        _ => return layout::bind(l, class, m, c, slider),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
