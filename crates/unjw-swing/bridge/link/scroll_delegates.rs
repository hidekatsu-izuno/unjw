//! Basic and themed scroll-pane lifecycle methods.
use super::*;
use unjw_swing::api::{
    laf, range_controls::SCROLL as BAR, scroll as s, scroll_delegates as a, scrollbar_ui as u,
    viewport as v,
};
const AWT: &str = "java/awt/Component";
const BORDER: &str = "javax/swing/border/Border";
const JC: &str = "javax/swing/JComponent";
const DIM: &str = "java/awt/Dimension";
const RECT: &str = "java/awt/Rectangle";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const INT: BlockType = BlockType::Result(I);
mod baseline;
mod events;
mod keys;
mod synth;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    if a::binding(n) && n != a::ACTION || k.starts_with("update") && n == s::BASIC {
        return events::bind(l, class, m, c);
    }
    if k.starts_with("getBaseline") {
        return baseline::bind(l, class, m, c);
    }
    if k.ends_with("KeyboardActions") || n == a::ACTION {
        return keys::bind(l, class, m, c);
    }
    if matches!(n, a::SYNTH | a::SB) {
        return synth::bind(l, class, m, c);
    }
    macro_rules! stat {
        ($t:expr,$key:expr,$d:expr) => {
            Call(l.call(class, &method($t, $key, $d), false)?)
        };
    }
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $key, $d), $t == BORDER)?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($key:expr) => {
            Call(l.string_literal(&$key.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! pane {
        () => {
            field(
                l.classes.load(s::BASIC)?,
                read_slot(l, class, m, s::BASIC, "scrollpane", s::PANE_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    match k {
        "createUI" | "createMouseWheelListener" | "createScrollBarSwapListener" => {
            let ty = match k {
                "createUI" => n,
                "createMouseWheelListener" => a::WHEEL,
                _ => a::PROP,
            };
            let id = l.allocate(class, ty)?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(1)]);
            if ty != n {
                c.push(LocalGet(0));
            }
            c.extend([
                Call(
                    l.construct(
                        class,
                        &method(ty, "<init>", if ty == n { "()V" } else { a::INIT }),
                        id,
                        id,
                    )?
                    .context("scroll pane UI instance")?,
                ),
                LocalGet(1),
            ]);
        }
        "installUI" | "uninstallUI" | "installListeners" | "uninstallListeners" => {
            let desc = if k == "uninstallListeners" { a::SET } else { d };
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(s::BASIC, k, desc), false)?.0),
            ]);
        }
        "getMaximumSize" => {
            let id = l.allocate(class, DIM)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(2),
                I32Const(32767),
                I32Const(32767),
                Call(
                    l.construct(class, &method(DIM, "<init>", "(II)V"), id, id)?
                        .context("scroll maximum")?,
                ),
                LocalGet(2),
            ]);
        }
        "installDefaults" => {
            c.extend([LocalGet(1),lit!("ScrollPane.border"),stat!(laf::LAF,"installBorder","(Ljavax/swing/JComponent;Ljava/lang/String;)V"),LocalGet(1),lit!("ScrollPane.background"),lit!("ScrollPane.foreground"),lit!("ScrollPane.font"),stat!(laf::LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),LocalGet(1),lit!("opaque"),I32Const(1),stat!("java/lang/Boolean","valueOf","(Z)Ljava/lang/Boolean;"),stat!(laf::LAF,"installProperty","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V")]);
            let resource = l.classes.load(unjw_swing::api::resources::RESOURCE)?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(s::PANE, "getViewportBorder", s::GET_BORDER),
                LocalTee(2),
                RefIsNull,
                LocalGet(2),
            ]);
            l.type_test(resource, &mut c);
            c.extend([
                I32Or,
                If(E),
                LocalGet(1),
                lit!("ScrollPane.viewportBorder"),
                stat!(
                    laf::MANAGER,
                    "getBorder",
                    "(Ljava/lang/Object;)Ljavax/swing/border/Border;"
                ),
                call!(
                    s::PANE,
                    "setViewportBorder",
                    "(Ljavax/swing/border/Border;)V"
                ),
                End,
            ]);
        }
        "uninstallDefaults" => {
            let resource = l.classes.load(unjw_swing::api::resources::RESOURCE)?;
            c.extend([
                LocalGet(1),
                stat!(laf::LAF, "uninstallBorder", a::SET),
                LocalGet(1),
                call!(s::PANE, "getViewportBorder", s::GET_BORDER),
            ]);
            l.type_test(resource, &mut c);
            c.extend([
                If(E),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(
                    s::PANE,
                    "setViewportBorder",
                    "(Ljavax/swing/border/Border;)V"
                ),
                End,
            ]);
        }
        "paint" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            pane!();
            c.extend([
                call!(s::PANE, "getViewportBorder", s::GET_BORDER),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
            pane!();
            c.extend([
                call!(s::PANE, "getViewportBorderBounds", v::GET_RECT),
                LocalSet(4),
                LocalGet(3),
            ]);
            pane!();
            c.push(LocalGet(1));
            let r = l.classes.load(RECT)?;
            for key in ["x", "y", "width", "height"] {
                field(r, read_slot(l, class, m, RECT, key, "I")?, 4, &mut c);
            }
            c.push(call!(
                BORDER,
                "paintBorder",
                "(Ljava/awt/Component;Ljava/awt/Graphics;IIII)V"
            ));
        }
        _ => bail!("unknown scroll pane delegate {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
