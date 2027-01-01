//! Shared listeners and application-created public handlers delegate to
//! the same state changes on the owning slider UI.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let ui = l.classes.load(UI)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == BOUNDED)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    macro_rules! prop {
        ($name:expr) => {
            c.extend([
                lit(l, $name),
                LocalGet(4),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
            ])
        };
    }
    macro_rules! init{($o:expr,$d:expr $(,$v:expr)*)=>{{
let ty=l.classes.load($o)?;
let ctor=l.construct(class,&method($o,"<init>",$d),ty,class)?.context("slider listener base")?;
c.extend([LocalGet(0),$($v,)*Call(ctor)]);
}};}
    if k == "<init>" {
        if n == u::METAL_PROP {
            init!(u::PROPERTY, u::INIT, LocalGet(1));
            put!("metalUI", u::OWNER, LocalGet(1));
        } else {
            match n {
                u::ACTION => {
                    init!(unjw_swing::api::action::ACTION, "()V");
                    put!("slider", u::SLIDER, LocalGet(2));
                    put!("direction", "I", LocalGet(3));
                    put!("block", "Z", LocalGet(4));
                }
                u::SCROLL if d == u::SCROLL_INIT => {
                    put!("direction", "I", LocalGet(2));
                    put!("block", "Z", LocalGet(3));
                }
                u::SCROLL => {
                    put!("direction", "I", I32Const(1));
                    put!("block", "Z", I32Const(1));
                }
                u::TRACK => {
                    init!(unjw_swing::api::menu::INPUT_ADAPTER, "()V");
                }
                u::COMPONENT => {
                    init!("java/awt/event/ComponentAdapter", "()V");
                }
                _ => {}
            }
            put!("owner", u::OWNER, LocalGet(1));
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    if k == "isEnabled" {
        locals.push(PAYLOAD);
        get!("slider", u::SLIDER);
        c.extend([
            LocalTee(1),
            RefIsNull,
            If(BlockType::Result(I)),
            I32Const(1),
            Else,
            LocalGet(1),
            call!(AWT, k, d),
            End,
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    locals.extend([PAYLOAD; 3]);
    if n == u::METAL_PROP {
        c.extend([
            LocalGet(1),
            call!(
                "java/beans/PropertyChangeEvent",
                "getPropertyName",
                b::PREFIX
            ),
            LocalSet(4),
        ]);
        prop!(u::FILL);
        c.push(If(E));
        get!("metalUI", u::OWNER);
        c.extend([
            call!(u::METAL, "prepareFilledSliderField", "()V"),
            Else,
            LocalGet(0),
            LocalGet(1),
            Call(l.special_call(class, &method(u::PROPERTY, k, d), false)?.0),
            End,
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    let owner = n;
    field(
        l.classes.load(owner)?,
        read_slot(l, class, m, owner, "owner", u::OWNER)?,
        0,
        &mut c,
    );
    c.push(LocalSet(2));
    macro_rules! ui {
        ($key:expr,$d:expr) => {
            field(ui, read_slot(l, class, m, UI, $key, $d)?, 2, &mut c)
        };
    }
    macro_rules! repaint {
        () => {
            c.extend([LocalGet(3), call!(AWT, "repaint", "()V")])
        };
    }
    if n == u::ACTION {
        get!("slider", u::SLIDER);
    } else {
        ui!("slider", u::SLIDER);
    }
    c.push(LocalSet(3));
    match k {
        "setDirection" => put!("direction", "I", LocalGet(1)),
        "setScrollByBlock" => put!("block", "Z", LocalGet(1)),
        "componentMoved" | "componentShown" | "componentHidden" => {}
        "componentResized" => {
            c.extend([LocalGet(2), call!(UI, "calculateGeometry", "()V")]);
            repaint!();
        }
        "focusGained" | "focusLost" => repaint!(),
        "stateChanged" => {
            ui!("isDragging", "Z");
            c.extend([
                I32Eqz,
                If(E),
                LocalGet(2),
                call!(UI, "calculateThumbLocation", "()V"),
            ]);
            repaint!();
            c.extend([
                End,
                LocalGet(2),
                cast(ui),
                LocalGet(3),
                call!(S, "getValue", "()I"),
                store(ui, slot(l, class, m, UI, "lastValue", "I")?),
            ]);
        }
        "propertyChange" => {
            let evt = "java/beans/PropertyChangeEvent";
            c.extend([
                LocalGet(1),
                call!(evt, "getPropertyName", b::PREFIX),
                LocalSet(4),
            ]);
            prop!("model");
            c.push(If(E));
            for (key, op) in [
                ("getOldValue", "removeChangeListener"),
                ("getNewValue", "addChangeListener"),
            ] {
                c.extend([LocalGet(1), call!(evt, key, "()Ljava/lang/Object;")]);
                ui!("changeListener", u::EVENTS[1].2);
                c.push(call!(BOUNDED, op, "(Ljavax/swing/event/ChangeListener;)V"));
            }
            c.extend([LocalGet(2), call!(UI, "calculateThumbLocation", "()V")]);
            repaint!();
            c.extend([Return, End]);
            for (i, key) in [
                "orientation",
                "inverted",
                "labelTable",
                "majorTickSpacing",
                "minorTickSpacing",
                "paintTicks",
                "paintTrack",
                "font",
                "graphicsConfiguration",
                "paintLabels",
                "Slider.paintThumbArrowShape",
                "componentOrientation",
            ]
            .into_iter()
            .enumerate()
            {
                prop!(key);
                if i > 0 {
                    c.push(I32Or);
                }
            }
            c.extend([If(E), LocalGet(2), call!(UI, "calculateGeometry", "()V")]);
            repaint!();
            prop!("componentOrientation");
            c.extend([
                If(E),
                LocalGet(2),
                LocalGet(3),
                call!(UI, "installKeyboardActions", u::ARG),
                End,
                End,
            ]);
        }
        "actionPerformed" => {
            locals.push(I);
            get!("direction", "I");
            c.push(LocalSet(5));
            if n == u::ACTION {
                c.extend([
                    LocalGet(3),
                    call!(S, "getInverted", "()Z"),
                    If(E),
                    I32Const(0),
                    LocalGet(5),
                    I32Sub,
                    LocalSet(5),
                    End,
                    LocalGet(5),
                    I32Const(1),
                    I32GtS,
                    LocalGet(5),
                    I32Const(-1),
                    I32LtS,
                    I32Or,
                    If(E),
                    LocalGet(3),
                    LocalGet(5),
                    I32Const(-2),
                    I32Eq,
                    If(BlockType::Result(I)),
                    LocalGet(3),
                    call!(S, "getMinimum", "()I"),
                    Else,
                    LocalGet(3),
                    call!(S, "getMaximum", "()I"),
                    End,
                    call!(S, "setValue", "(I)V"),
                    Return,
                    End,
                ]);
            }
            get!("block", "Z");
            c.extend([
                If(E),
                LocalGet(2),
                LocalGet(5),
                call!(UI, "scrollByBlock", "(I)V"),
                Else,
                LocalGet(2),
                LocalGet(5),
                call!(UI, "scrollByUnit", "(I)V"),
                End,
            ]);
            if n == u::SCROLL {
                ui!("trackListener", u::TRACK_REF);
                c.extend([
                    LocalGet(5),
                    call!(u::TRACK, "shouldScroll", "(I)Z"),
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                    call!(TIMER, "stop", "()V"),
                    End,
                ]);
            }
        }
        _ => bail!("Unexpected slider event {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
