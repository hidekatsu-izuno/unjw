use super::super::{synth as sy, text_views::themes as t};
use super::*;
pub const UI: &str = "javax/swing/plaf/synth/SynthSliderUI";
pub const TRACK_LISTENER: &str = "javax/swing/plaf/synth/SynthSliderUI$SynthTrackListener";
pub const TRACK_INIT: &str = "(Ljavax/swing/plaf/synth/SynthSliderUI;)V";
pub const PART: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Graphics;Ljava/awt/Rectangle;)V";
pub const REGION: &str = "(Ljavax/swing/plaf/synth/Region;)Ljavax/swing/plaf/synth/SynthContext;";
pub const STYLES: [(&str, &str); 3] = [
    ("style", "SLIDER"),
    ("sliderTrackStyle", "SLIDER_TRACK"),
    ("sliderThumbStyle", "SLIDER_THUMB"),
];
pub(in super::super) fn declare(f: &mut Definition) {
    f.super_class = Some(TRACK.into());
    f.declare_field(
        FINAL,
        "synthOwner",
        "Ljavax/swing/plaf/synth/SynthSliderUI;",
    );
    let a = PUBLIC | NATIVE;
    f.declare_method(a, "<init>", TRACK_INIT);
    for k in [
        "mousePressed",
        "mouseDragged",
        "mouseMoved",
        "mouseReleased",
        "mouseExited",
    ] {
        f.declare_method(a, k, b::MOUSE);
    }
}
pub(in super::super) fn extend(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.interfaces.push(t::SYNTH_UI.into());
    f.interfaces
        .push("java/beans/PropertyChangeListener".into());
    for (key, _) in STYLES {
        f.declare_field(PRIVATE, key, sy::STYLE_REF);
    }
    for key in ["thumbWidth", "thumbHeight", "trackHeight", "trackBorder"] {
        f.declare_field(PRIVATE, key, "I");
    }
    for key in ["paintValue", "thumbActive", "thumbPressed"] {
        f.declare_field(PRIVATE, key, "Z");
    }
    f.declare_field(PRIVATE, "valueRect", RECT);
    f.declare_method(p, "<init>", ARG);
    f.declare_method(
        FINAL | NATIVE,
        "updateThumb",
        "(Ljava/awt/event/MouseEvent;I)V",
    );
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    for key in [
        "installDefaults",
        "uninstallDefaults",
        "installListeners",
        "uninstallListeners",
    ] {
        f.declare_method(p, key, ARG);
    }
    f.declare_method(PRIVATE | NATIVE, "updateStyle", ARG);
    f.declare_method(a, "getContext", t::GET_CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "getContext", panel_ui::CONTEXT);
    f.declare_method(PRIVATE | NATIVE, "subcontext", REGION);
    f.declare_method(a, "propertyChange", menu::FIRE_PROP);
    f.declare_method(p, "createTrackListener", &format!("({SLIDER}){TRACK_REF}"));
    for key in [
        "calculateGeometry",
        "calculateThumbLocation",
        "layout",
        "recalculateIfInsetsChanged",
    ] {
        f.declare_method(p, key, "()V");
    }
    f.declare_method(a, "setThumbLocation", "(II)V");
    f.declare_method(p, "getThumbSize", toolbar::SIZE);
    for key in ["getMinimumSize", "getPreferredSize"] {
        f.declare_method(a, key, b::SIZE);
    }
    f.declare_method(a, "getBaseline", panel_ui::BASELINE);
    for key in ["valueForXPosition", "valueForYPosition"] {
        f.declare_method(a, key, "(I)I");
    }
    f.declare_method(p, "xPositionForValue", "(I)I");
    f.declare_method(p, "yPositionForValue", "(III)I");
    for key in ["paint", "update"] {
        f.declare_method(a, key, b::PAINT);
    }
    f.declare_method(p, "paint", t::PAINT_CONTEXT);
    f.declare_method(a, "paintBorder", t::PAINT_BOUNDARY);
    for key in ["paintTrack", "paintThumb"] {
        f.declare_method(p, key, PART);
    }
}
