//! The UI listens to changes on the bar itself, so replacing its model
//! leaves both the application and UI listeners intact.
use super::*;
use unjw_swing::api::{
    button_ui as b,
    component::COMPONENT as JC,
    laf::{self, LAF, MANAGER},
    progress_ui as p,
    range_controls::{BAR, BOUNDED, READ_RANGE, RELAY},
    synth as sy,
    text_views::themes as t,
    timer::TIMER,
    toolbar::SIZE,
};
mod animation;
mod listener;
mod measure;
mod paint;
mod synth;
const UI: &str = p::BASIC;
const AWT: &str = "java/awt/Component";
const RECT: &str = "java/awt/Rectangle";
const INS: &str = "java/awt/Insets";
const DIM: &str = "java/awt/Dimension";
const G: &str = "java/awt/Graphics";
const FM: &str = "java/awt/FontMetrics";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const GET_COLOR: &str = "(Ljava/lang/Object;)Ljava/awt/Color;";
const GET_INS: &str = "()Ljava/awt/Insets;";
const GET_ORIENT: &str = "()Ljava/awt/ComponentOrientation;";
const ORIENT: &str = "java/awt/ComponentOrientation";
const GET_TEXT: &str = "()Ljava/lang/String;";
const PROP: &str = "(Ljava/beans/PropertyChangeListener;)V";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
fn lit<R: Read + Seek>(l: &mut Linker<R>, key: &str) -> W<'static> {
    Call(l.string_literal(&key.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if p::binding(n) {
        return listener::bind(l, class, m);
    }
    if k == "createUI" {
        return super::panel_ui::bind(l, class, m);
    }
    if k == "<init>" {
        return Ok(Body::new(vec![], vec![End]));
    }
    if n == p::SYNTH
        && !matches!(
            k,
            "getBaseline" | "getPreferredSize" | "getBox" | "setAnimationIndex"
        )
    {
        return synth::bind(l, class, m);
    }
    if k.starts_with("paint") {
        return paint::bind(l, class, m);
    }
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let mut locals = vec![];
    let bar = l.signature(d)?.params.len() as u32 + 1;
    let ui = l.classes.load(UI)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(ui, read_slot(l, class, m, UI, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(ui),
                $v,
                store(ui, slot(l, class, m, UI, $key, $d)?),
            ])
        };
    }
    if k == "installUI" {
        put!("progressBar", p::BAR_REF, LocalGet(1));
    }
    locals.push(PAYLOAD);
    get!("progressBar", p::BAR_REF);
    c.push(LocalSet(bar));
    match k {
        "installUI" | "uninstallUI" => {
            let install = k == "installUI";
            let prefix = if install { "install" } else { "uninstall" };
            for index in 0..=2 {
                if index == if install { 2 } else { 0 } {
                    c.extend([
                        LocalGet(bar),
                        call!(BAR, "isIndeterminate", "()Z"),
                        If(E),
                        LocalGet(0),
                        call!(
                            UI,
                            if install {
                                "initIndeterminateValues"
                            } else {
                                "cleanUpIndeterminateValues"
                            },
                            "()V"
                        ),
                        End,
                    ]);
                } else {
                    let suffix = if index == if install { 0 } else { 1 } {
                        "Defaults"
                    } else {
                        "Listeners"
                    };
                    c.extend([LocalGet(0), call!(UI, &format!("{prefix}{suffix}"), "()V")]);
                }
            }
            if !install {
                put!("progressBar", p::BAR_REF, RefNull(NULL_REF));
            }
        }
        "installDefaults" => {
            locals.extend([I, PAYLOAD]);
            c.extend([LocalGet(bar),lit(l,"opaque"),I32Const(1),stat!("java/lang/Boolean","valueOf","(Z)Ljava/lang/Boolean;"),stat!(LAF,"installProperty","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"),LocalGet(bar),lit(l,"ProgressBar.border"),stat!(LAF,"installBorder","(Ljavax/swing/JComponent;Ljava/lang/String;)V"),LocalGet(bar),lit(l,"ProgressBar.background"),lit(l,"ProgressBar.foreground"),lit(l,"ProgressBar.font"),stat!(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")]);
            for key in ["cellLength", "cellSpacing"] {
                c.extend([
                    lit(l, &format!("ProgressBar.{key}")),
                    stat!(MANAGER, "getInt", "(Ljava/lang/Object;)I"),
                    LocalSet(2),
                ]);
                if key == "cellLength" {
                    c.extend([LocalGet(2), I32Eqz, If(E), I32Const(1), LocalSet(2), End]);
                }
                put!(key, "I", LocalGet(2));
            }
            for key in ["selectionForeground", "selectionBackground"] {
                c.extend([
                    lit(l, &format!("ProgressBar.{key}")),
                    stat!(MANAGER, "getColor", GET_COLOR),
                    LocalSet(3),
                ]);
                put!(key, p::COLOR, LocalGet(3));
            }
        }
        "uninstallDefaults" => c.extend([LocalGet(bar), stat!(LAF, "uninstallBorder", b::UI_ARG)]),
        "installListeners" | "uninstallListeners" => {
            let install = k == "installListeners";
            let prefix = if install { "add" } else { "remove" };
            if install {
                locals.push(PAYLOAD);
                let id = l.allocate(class, p::HANDLER)?;
                let ctor = l
                    .construct(class, &method(p::HANDLER, "<init>", p::INIT), id, id)?
                    .context("progress bar handler")?;
                c.extend([l.new_object(id), LocalTee(2), LocalGet(0), Call(ctor)]);
                put!("changeListener", RELAY, LocalGet(2));
            }
            for (listener, owner, desc) in [
                ("Change", BAR, "(Ljavax/swing/event/ChangeListener;)V"),
                ("PropertyChange", AWT, PROP),
            ] {
                c.push(LocalGet(bar));
                get!("changeListener", RELAY);
                c.push(call!(owner, &format!("{prefix}{listener}Listener"), desc));
            }
        }
        "getSelectionForeground" => get!("selectionForeground", p::COLOR),
        "getSelectionBackground" => get!("selectionBackground", p::COLOR),
        "getCellLength" | "getCellSpacing" => {
            let length = k == "getCellLength";
            c.extend([
                LocalGet(bar),
                call!(BAR, "isStringPainted", "()Z"),
                If(BlockType::Result(I)),
                I32Const(length as i32),
                Else,
            ]);
            get!(if length { "cellLength" } else { "cellSpacing" }, "I");
            c.push(End);
        }
        "setCellLength" => put!("cellLength", "I", LocalGet(1)),
        "setCellSpacing" => put!("cellSpacing", "I", LocalGet(1)),
        "getAnimationIndex" => get!("animationIndex", "I"),
        "getFrameCount" => get!("numFrames", "I"),
        "getAmountFull" => {
            c.extend([
                LocalGet(bar),
                call!(BAR, "getMinimum", "()I"),
                LocalGet(bar),
                call!(BAR, "getMaximum", "()I"),
                I32Eq,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(3),
                LocalGet(2),
                LocalGet(bar),
                call!(BAR, "getOrientation", "()I"),
                Select,
                F64ConvertI32S,
                LocalGet(bar),
                call!(BAR, "getPercentComplete", "()D"),
                F64Mul,
                F64Const(0.5f64.into()),
                F64Add,
                F64Floor,
                I32TruncSatF64S,
                End,
            ]);
        }
        "getBaseline"
        | "getBaselineResizeBehavior"
        | "getStringPlacement"
        | "getPreferredInnerHorizontal"
        | "getPreferredInnerVertical"
        | "getMinimumSize"
        | "getMaximumSize"
        | "getPreferredSize" => return measure::bind(l, class, m, c, bar),
        _ => return animation::bind(l, class, m, c, bar),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
