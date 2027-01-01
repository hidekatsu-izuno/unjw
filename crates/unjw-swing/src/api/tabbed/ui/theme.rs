use super::*;
use crate::api::text_views::themes as t;
pub(super) fn extend(f: &mut Definition) {
    f.interfaces.push(t::SYNTH_UI.into());
    f.interfaces
        .push("java/beans/PropertyChangeListener".into());
    f.declare_field(PRIVATE, "nudgeSelectedLabel", "Z");
    let a = PUBLIC | NATIVE;
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    for (k, d) in [
        ("paint", DRAW),
        ("update", DRAW),
        ("paintBorder", t::PAINT_BOUNDARY),
        ("propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
        ("getContext", t::GET_CONTEXT),
    ] {
        f.declare_method(a, k, d)
    }
    for (k, d) in [
        ("installDefaults", "()V"),
        ("uninstallDefaults", "()V"),
        ("installListeners", "()V"),
        ("uninstallListeners", "()V"),
        ("getBaseline", "(I)I"),
        ("getTabLabelShiftX", SHIFT),
        ("getTabLabelShiftY", SHIFT),
        ("getFontMetrics", FONT),
        ("getTabInsets", "(II)Ljava/awt/Insets;"),
        ("calculateMaxTabHeight", "(I)I"),
        ("calculateMaxTabWidth", "(I)I"),
        ("calculateTabWidth", WIDTH),
        ("createLayoutManager", MANAGER),
        ("createMouseListener", "()Ljava/awt/event/MouseListener;"),
        ("createScrollButton", BUTTON),
        ("setRolloverTab", "(I)V"),
        ("paint", t::PAINT_CONTEXT),
        ("paintTabArea", AREA),
        ("paintContentBorder", AREA),
        ("paintTabBackground", FACE),
        ("paintTabBorder", FACE),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d)
    }
}
