//! Non-wrapping plain text, horizontally scrolling fields and masked text.
use super::*;
use wrapped as w;
pub const PLAIN_VIEW: &str = "javax/swing/text/PlainView";
pub const FIELD_VIEW: &str = "javax/swing/text/FieldView";
pub const PASSWORD_VIEW: &str = "javax/swing/text/PasswordView";
pub const LINE: &str = "(ILjava/awt/Graphics;II)V";
pub const LINE_FP: &str = "(ILjava/awt/Graphics2D;FF)V";
pub const DAMAGE: &str = "(IILjava/awt/Shape;Ljava/awt/Component;)V";
pub const RECTANGLE: &str = "(Ljava/awt/Shape;I)Ljava/awt/Rectangle;";
pub const ADJUST: &str = "(Ljava/awt/Shape;)Ljava/awt/Shape;";
pub const ECHO: &str = "(Ljava/awt/Graphics;IIC)I";
pub const ECHO_FP: &str = "(Ljava/awt/Graphics2D;FFC)F";
pub fn binding(n: &str) -> bool {
    matches!(n, PLAIN_VIEW | FIELD_VIEW | PASSWORD_VIEW)
}
pub fn parent(n: &str) -> &'static str {
    match n {
        PLAIN_VIEW => highlighter::VIEW,
        FIELD_VIEW => PLAIN_VIEW,
        _ => FIELD_VIEW,
    }
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.super_class = Some(parent(n).into());
    f.declare_method(a, "<init>", INIT_VIEW);
    for (k, d) in [
        ("getPreferredSpan", v::AXIS),
        ("modelToView", ONE_VIEW),
        ("viewToModel", v::TO_MODEL),
    ] {
        f.declare_method(a, k, d);
    }
    if n != PASSWORD_VIEW {
        f.declare_method(a, "paint", PAINT);
        for k in ["insertUpdate", "removeUpdate"] {
            f.declare_method(a, k, v::UPDATE);
        }
    }
    if n != FIELD_VIEW {
        for key in ["drawSelectedText", "drawUnselectedText"] {
            f.declare_method(p, key, w::DRAW_TEXT);
            f.declare_method(p, key, w::DRAW_FP_TEXT);
        }
    }
    match n {
        PLAIN_VIEW => {
            f.interfaces.push(TAB.into());
            f.declare_field(PROTECTED, "metrics", w::METRICS_TYPE);
            for (k, d) in [("lineBuffer", w::SEG), ("tabBase", "I"), ("tabSize", "F")] {
                f.declare_field(0, k, d);
            }
            f.declare_method(a, "nextTabStop", EXPAND);
            f.declare_method(a, "changedUpdate", v::UPDATE);
            f.declare_method(a, "setSize", "(FF)V");
            f.declare_method(p | FINAL, "getLineBuffer", w::BUFFER);
            for (k, d) in [
                ("getTabSize", "()I"),
                ("drawLine", LINE),
                ("drawLine", LINE_FP),
                ("updateMetrics", "()V"),
                ("updateDamage", v::UPDATE),
                ("damageLineRange", DAMAGE),
                ("lineToRect", RECTANGLE),
            ] {
                f.declare_method(p, k, d);
            }
            for d in [w::DRAW_LINE, w::DRAW_FP_LINE] {
                f.declare_method(FINAL | NATIVE, "paintRange", d);
            }
        }
        FIELD_VIEW => {
            f.declare_method(a, "getResizeWeight", "(I)I");
            f.declare_method(p, "getFontMetrics", FM);
            f.declare_method(p, "adjustAllocation", ADJUST);
        }
        PASSWORD_VIEW => {
            f.declare_method(p, "drawEchoCharacter", ECHO);
            f.declare_method(p, "drawEchoCharacter", ECHO_FP);
        }
        _ => unreachable!(),
    }
}
