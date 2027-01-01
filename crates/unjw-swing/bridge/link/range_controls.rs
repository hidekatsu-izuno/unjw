//! Field access and virtual calls for guest range models and UI delegates.
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    events::REGISTRY,
    laf::{GET_UI, MANAGER},
    range_controls::*,
    spinner::{CHANGE_DESC, REG_TYPE},
};
const EMPTY: BlockType = BlockType::Empty;
fn literal<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let bar = matches!(owner, BAR | BAR_RELAY);
    let scroll = matches!(owner, SCROLL | SCROLL_RELAY);
    let widget = if bar {
        BAR
    } else if scroll {
        SCROLL
    } else {
        SLIDER
    };
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let args = l.signature(desc)?.params.len() as u32;
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! index {
        ($k:expr,$ty:expr) => {
            slot(l, class, m, owner, $k, $ty)?
        };
    }
    macro_rules! get {
        ($k:expr,$ty:expr) => {
            field(class, index!($k, $ty), 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$ty:expr,$v:expr) => {
            c.extend([LocalGet(0), cast(class), $v, store(class, index!($k, $ty))])
        };
    }
    macro_rules! function {
        ($ty:expr,$key:expr,$desc:expr) => {
            l.virtual_call(class, &method($ty, $key, $desc), $ty == BOUNDED)?
                .0
        };
    }
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(function!($ty, $key, $desc))
        };
    }
    macro_rules! init {($ty:expr,$desc:expr,$local:expr,$($arg:expr),*)=>{{
        let id=l.allocate(class,$ty)?;
        let init=l.construct(class,&method($ty,"<init>",$desc),id,id)?.context("range dependency")?;
        c.extend([l.new_object(id),LocalTee($local),$($arg,)*Call(init)]);
    }};}
    match key {
        "<init>" if owner != widget => put!("target", "Ljavax/swing/JComponent;", LocalGet(1)),
        "stateChanged" if scroll => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                invoke!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalSet(2),
            ]);
            get!("target", "Ljavax/swing/JComponent;");
            c.extend([
                I32Const(601),
                I32Const(5),
                LocalGet(2),
                invoke!(BOUNDED, "getValue", "()I"),
                LocalGet(2),
                invoke!(BOUNDED, "getValueIsAdjusting", "()Z"),
                invoke!(SCROLL, "fireAdjustmentValueChanged", "(IIIZ)V"),
            ]);
        }
        "getAdjustmentListeners" | "addAdjustmentListener" | "removeAdjustmentListener" => {
            let ty = l.classes.load(ADJUST_LISTENER)?;
            get!("listenerList", REG_TYPE);
            c.push(Call(l.class_mirror(ty).1));
            if args == 0 {
                c.push(invoke!(
                    REGISTRY,
                    "getListeners",
                    unjw_swing::api::spinner::GET_LISTENERS
                ));
            } else {
                c.extend([
                    LocalGet(1),
                    invoke!(
                        REGISTRY,
                        if key.starts_with("add") {
                            "add"
                        } else {
                            "remove"
                        },
                        "(Ljava/lang/Class;Ljava/util/EventListener;)V"
                    ),
                ]);
            }
        }
        "fireAdjustmentValueChanged" => {
            locals.push(PAYLOAD);
            let next = args + 1;
            l.classes.load("[Ljava/awt/event/AdjustmentListener;")?;
            let array = l
                .classes
                .reference_array()
                .context("adjustment listeners")?;
            c.extend([
                LocalGet(0),
                invoke!(SCROLL, "getAdjustmentListeners", ADJUST_ARRAY),
                cast(array),
            ]);
            let adjusting = if args == 4 {
                LocalGet(4)
            } else {
                invoke!(SCROLL, "getValueIsAdjusting", "()Z")
            };
            let id = l.allocate(class, ADJUST_EVENT)?;
            let ctor = l
                .construct(
                    class,
                    &method(ADJUST_EVENT, "<init>", "(Ljava/awt/Adjustable;IIIZ)V"),
                    id,
                    id,
                )?
                .context("adjustment event")?;
            c.extend([
                l.new_object(id),
                LocalTee(next),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
            ]);
            if args == 3 {
                c.push(LocalGet(0));
            }
            c.extend([
                adjusting,
                Call(ctor),
                LocalGet(next),
                RefFunc(
                    l.virtual_call(
                        class,
                        &method(
                            ADJUST_LISTENER,
                            "adjustmentValueChanged",
                            "(Ljava/awt/event/AdjustmentEvent;)V",
                        ),
                        true,
                    )?
                    .0,
                ),
                Call(l.import(Import::SwingAdjustment)),
            ]);
        }
        "stateChanged" => {
            get!("target", "Ljavax/swing/JComponent;");
            c.push(invoke!(widget, "fireStateChanged", "()V"));
        }
        "<init>" => {
            let parent = l.classes.load(COMPONENT)?;
            let init = l
                .construct(class, &method(COMPONENT, "<init>", "()V"), parent, class)?
                .context("range component")?;
            c.extend([LocalGet(0), Call(init)]);
            let obj = args + 1;
            let orientation = obj + 1;
            locals.push(PAYLOAD);
            locals.extend([ValType::I32; 4]);
            init!(REGISTRY, "()V", obj,);
            put!("listenerList", REG_TYPE, LocalGet(obj));
            if !bar {
                c.extend([
                    LocalGet(0),
                    invoke!(widget, "createChangeListener", NEW_RELAY),
                    LocalSet(obj),
                ]);
                put!("changeListener", RELAY, LocalGet(obj));
                if !scroll {
                    put!("paintTrack", "Z", I32Const(1));
                }
            }
            if scroll {
                let ori = if args == 0 { I32Const(1) } else { LocalGet(1) };
                c.extend([ori, LocalSet(orientation)]);
                put!("unitIncrement", "I", I32Const(1));
                if args == 5 {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(3),
                        I32Const(1),
                        LocalGet(3),
                        Select,
                        store(class, index!("blockIncrement", "I")),
                    ]);
                    init!(
                        "javax/swing/DefaultBoundedRangeModel",
                        "(IIII)V",
                        obj,
                        LocalGet(2),
                        LocalGet(3),
                        LocalGet(4),
                        LocalGet(5)
                    );
                } else {
                    put!("blockIncrement", "I", I32Const(10));
                    init!(
                        "javax/swing/DefaultBoundedRangeModel",
                        "(IIII)V",
                        obj,
                        I32Const(0),
                        I32Const(10),
                        I32Const(0),
                        I32Const(100)
                    );
                }
            } else if desc == WRITE_RANGE {
                c.extend([LocalGet(1), LocalSet(obj)]);
            } else {
                c.extend([I32Const(i32::from(bar)), I32Const(args as i32)]);
                for index in 1..=4 {
                    c.push(if index <= args {
                        LocalGet(index)
                    } else {
                        I32Const(0)
                    });
                }
                c.push(Call(l.import(Import::SwingRangeInitial)));
                for index in (orientation..=orientation + 3).rev() {
                    c.push(LocalSet(index));
                }
                init!(
                    "javax/swing/DefaultBoundedRangeModel",
                    "(IIII)V",
                    obj,
                    LocalGet(orientation + 3),
                    I32Const(0),
                    LocalGet(orientation + 1),
                    LocalGet(orientation + 2)
                );
            }
            c.extend([
                LocalGet(0),
                LocalGet(obj),
                invoke!(widget, "setModel", WRITE_RANGE),
                LocalGet(0),
                LocalGet(orientation),
                invoke!(widget, "setOrientation", "(I)V"),
                LocalGet(0),
                invoke!(widget, "updateUI", "()V"),
            ]);
            if bar {
                put!("paintBorder", "Z", I32Const(1));
            }
        }
        "createChangeListener" => {
            locals.push(PAYLOAD);
            init!(
                if bar {
                    BAR_RELAY
                } else if scroll {
                    SCROLL_RELAY
                } else {
                    SLIDER_RELAY
                },
                RELAY_ARG,
                1,
                LocalGet(0)
            );
            c.push(LocalGet(1));
        }
        "getModel" => get!(model_field(widget), BOUNDED_TYPE),
        "setModel" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                invoke!(widget, "getModel", READ_RANGE),
                LocalSet(2),
            ]);
            if bar {
                c.extend([LocalGet(1), LocalGet(2), RefEq, If(EMPTY), Return, End]);
            }
            c.extend([LocalGet(0), LocalGet(2), LocalGet(1)]);
            get!("changeListener", RELAY);
            c.extend([
                I32Const(i32::from(bar)),
                I32Const(index!(model_field(widget), BOUNDED_TYPE) as i32),
                I32Const(index!("changeListener", RELAY) as i32),
                RefFunc(function!(BOUNDED, "removeChangeListener", CHANGE_DESC)),
                RefFunc(function!(widget, "createChangeListener", NEW_RELAY)),
                RefFunc(function!(BOUNDED, "addChangeListener", CHANGE_DESC)),
                RefFunc(function!(BOUNDED, "setExtent", "(I)V")),
                Call(l.import(Import::SwingRangeModel)),
            ]);
            if scroll || widget == SLIDER {
                c.extend([
                    LocalGet(0),
                    literal(l, "model"),
                    LocalGet(2),
                    LocalGet(1),
                    invoke!(
                        COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
            }
        }
        "getVisibleAmount" | "setVisibleAmount" => {
            c.extend([LocalGet(0), invoke!(SCROLL, "getModel", READ_RANGE)]);
            if args == 1 {
                c.push(LocalGet(1));
            }
            c.push(invoke!(
                BOUNDED,
                if args == 0 { "getExtent" } else { "setExtent" },
                desc
            ));
        }
        "setMinimumSize" | "setMaximumSize" => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(COMPONENT, key, desc), false)?
                    .0,
            ),
        ]),
        "getPreferredSize" => {
            use unjw_swing::api::laf::{METAL_SCROLL_BAR, SYNTH_SCROLL_BAR};
            use unjw_swing::plaf::metal::MetalScrollBarUI;
            locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
            if owner == METAL_SCROLL_BAR {
                let wide = MetalScrollBarUI::preferred_dimensions(17, true);
                let flush = MetalScrollBarUI::preferred_dimensions(15, true);
                c.extend([
                    LocalGet(1),
                    literal(l, "JScrollBar.isFreeStanding"),
                    invoke!(
                        COMPONENT,
                        "getClientProperty",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    LocalTee(2),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(1),
                    Else,
                    LocalGet(2),
                    invoke!("java/lang/Boolean", "booleanValue", "()Z"),
                    End,
                    If(EMPTY),
                    I32Const(wide.width),
                    LocalSet(3),
                    I32Const(wide.height),
                    LocalSet(4),
                    Else,
                    I32Const(flush.width),
                    LocalSet(3),
                    I32Const(flush.height),
                    LocalSet(4),
                    End,
                ]);
            } else {
                c.extend([
                    I32Const(48),
                    LocalSet(3),
                    I32Const(if owner == SYNTH_SCROLL_BAR { 15 } else { 16 }),
                    LocalSet(4),
                ]);
            }
            c.extend([
                LocalGet(1),
                invoke!(SCROLL, "getOrientation", "()I"),
                If(EMPTY),
            ]);
            init!("java/awt/Dimension", "(II)V", 2, LocalGet(4), LocalGet(3));
            c.push(Else);
            init!("java/awt/Dimension", "(II)V", 2, LocalGet(3), LocalGet(4));
            c.extend([End, LocalGet(2)]);
        }
        "getMinimumSize" | "getMaximumSize" => {
            let dim = "java/awt/Dimension";
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
            c.extend([
                LocalGet(0),
                invoke!(SCROLL, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(1),
            ]);
            let limit = if key == "getMinimumSize" {
                5
            } else {
                i16::MAX as i32
            };
            for (i, k) in ["width", "height"].into_iter().enumerate() {
                c.extend([
                    LocalGet(0),
                    invoke!(SCROLL, "getOrientation", "()I"),
                    I32Const(i as i32),
                    I32Eq,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(limit),
                    Else,
                ]);
                field(
                    l.classes.load(dim)?,
                    slot(l, class, m, dim, k, "I")?,
                    1,
                    &mut c,
                );
                c.extend([End, LocalSet(3 + i as u32)]);
            }
            init!(dim, "(II)V", 2, LocalGet(3), LocalGet(4));
            c.push(LocalGet(2));
        }
        "setEnabled" => {
            let container = "java/awt/Container";
            let array = l.classes.load("[Ljava/awt/Component;")?;
            locals.extend([PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(COMPONENT, key, desc), false)?
                        .0,
                ),
                LocalGet(0),
                invoke!(container, "getComponents", "()[Ljava/awt/Component;"),
                LocalSet(2),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(2),
                cast(array),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(2),
                cast(array),
                LocalGet(3),
                ArrayGet(array),
                LocalGet(1),
                invoke!("java/awt/Component", key, desc),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
        }
        "setValues" => c.extend([
            LocalGet(0),
            invoke!(SCROLL, "getModel", READ_RANGE),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            LocalGet(0),
            invoke!(SCROLL, "getValueIsAdjusting", "()Z"),
            invoke!(BOUNDED, "setRangeProperties", "(IIIIZ)V"),
        ]),
        "setMinimum" | "setMaximum" if widget == SLIDER => {
            let (getter, prop) = if key == "setMinimum" {
                ("getMinimum", "minimum")
            } else {
                ("getMaximum", "maximum")
            };
            locals.push(ValType::I32);
            c.extend([
                LocalGet(0),
                invoke!(widget, "getModel", READ_RANGE),
                invoke!(BOUNDED, getter, "()I"),
                LocalSet(2),
                LocalGet(0),
                invoke!(widget, "getModel", READ_RANGE),
                LocalGet(1),
                invoke!(BOUNDED, key, desc),
                LocalGet(0),
                literal(l, prop),
                LocalGet(2),
                LocalGet(1),
                invoke!(widget, "firePropertyChange", "(Ljava/lang/String;II)V"),
            ]);
        }
        "getValue"
        | "getMinimum"
        | "getMaximum"
        | "getValueIsAdjusting"
        | "getExtent"
        | "setValue"
        | "setMinimum"
        | "setMaximum"
        | "setValueIsAdjusting"
        | "setExtent" => {
            c.extend([LocalGet(0), invoke!(widget, "getModel", READ_RANGE)]);
            if key == "setValue" && widget == SLIDER {
                locals.push(PAYLOAD);
                c.extend([
                    LocalTee(2),
                    invoke!(BOUNDED, "getValue", "()I"),
                    LocalGet(1),
                    I32Eq,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                ]);
            }
            if args == 1 {
                c.push(LocalGet(1));
            }
            c.push(invoke!(BOUNDED, key, desc));
        }
        "getPercentComplete" => {
            get!("model", BOUNDED_TYPE);
            for getter in ["getMaximum", "getMinimum", "getValue"] {
                c.push(RefFunc(function!(BOUNDED, getter, "()I")));
            }
            c.push(Call(l.import(Import::SwingProgressFraction)));
        }
        "getString" => {
            let fmt = "java/text/NumberFormat";
            let ty = "Ljava/text/NumberFormat;";
            get!("progressString", "Ljava/lang/String;");
            c.extend([RefIsNull, If(BlockType::Result(PAYLOAD))]);
            get!("format", ty);
            c.extend([RefIsNull, If(EMPTY)]);
            put!(
                "format",
                ty,
                Call(l.call(
                    class,
                    &method(fmt, "getPercentInstance", "()Ljava/text/NumberFormat;"),
                    false
                )?)
            );
            c.push(End);
            get!("format", ty);
            c.extend([
                LocalGet(0),
                invoke!(BAR, "getPercentComplete", "()D"),
                invoke!(fmt, "format", "(D)Ljava/lang/String;"),
                Else,
            ]);
            get!("progressString", "Ljava/lang/String;");
            c.push(End);
        }
        "setString" => {
            locals.push(PAYLOAD);
            get!("progressString", "Ljava/lang/String;");
            c.push(LocalSet(2));
            put!("progressString", "Ljava/lang/String;", LocalGet(1));
            c.extend([
                LocalGet(0),
                literal(l, "string"),
                LocalGet(2),
                LocalGet(1),
                invoke!(
                    COMPONENT,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                LocalGet(0),
                invoke!(COMPONENT, "repaint", "()V"),
            ]);
        }
        "getUIClassID" => c.push(literal(l, ui_id(widget))),
        "getUI" => {
            let index = slot(
                l,
                class,
                m,
                COMPONENT,
                "ui",
                "Ljavax/swing/plaf/ComponentUI;",
            )?;
            field(class, index, 0, &mut c);
        }
        "setUI" => c.extend([
            LocalGet(0),
            LocalGet(1),
            invoke!(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
        ]),
        "updateUI" => c.extend([
            LocalGet(0),
            LocalGet(0),
            Call(l.call(class, &method(MANAGER, "getUI", GET_UI), false)?),
            invoke!(
                widget,
                "setUI",
                &format!("(Ljavax/swing/plaf/{};)V", ui_id(widget))
            ),
        ]),
        _ => {
            let (prop, ty) = match key {
                "isStringPainted" | "setStringPainted" => ("paintString".to_owned(), "Z"),
                "isBorderPainted" | "setBorderPainted" => ("paintBorder".to_owned(), "Z"),
                "isIndeterminate" | "setIndeterminate" => ("indeterminate".to_owned(), "Z"),
                _ => (
                    property_name(&key[3..]),
                    if desc.contains('Z') { "Z" } else { "I" },
                ),
            };
            if !key.starts_with("set") {
                get!(&prop, ty)
            } else {
                if key == "setOrientation" {
                    super::component::validate_placement(l, 0, &mut c);
                }
                if bar || widget == SLIDER {
                    locals.push(ValType::I32);
                    get!(&prop, ty);
                    c.push(LocalSet(2));
                }
                put!(&prop, ty, LocalGet(1));
                if bar || widget == SLIDER {
                    let name = match key {
                        "setStringPainted" => "stringPainted",
                        "setBorderPainted" => "borderPainted",
                        _ => prop.as_str(),
                    };
                    c.extend([
                        LocalGet(0),
                        literal(l, name),
                        LocalGet(2),
                        LocalGet(1),
                        invoke!(
                            COMPONENT,
                            "firePropertyChange",
                            if ty == "Z" {
                                "(Ljava/lang/String;ZZ)V"
                            } else {
                                "(Ljava/lang/String;II)V"
                            }
                        ),
                    ]);
                    if widget == SLIDER || matches!(key, "setStringPainted" | "setOrientation") {
                        c.extend([LocalGet(0), invoke!(COMPONENT, "revalidate", "()V")]);
                    }
                    if key != "setIndeterminate" {
                        c.extend([LocalGet(0), invoke!(COMPONENT, "repaint", "()V")]);
                    }
                }
            }
        }
    }
    if widget == SLIDER && key == "updateUI" {
        c.extend([LocalGet(0), invoke!(widget, "updateLabelUIs", "()V")]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
