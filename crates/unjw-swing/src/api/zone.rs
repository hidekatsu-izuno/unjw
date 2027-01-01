//! Logical sections of a long text document and their lazy view containers.
use super::*;
use highlighter::{ONE_VIEW, view as v};
pub const ZONES: &str = "javax/swing/text/ZoneView";
pub const ZONE: &str = "javax/swing/text/ZoneView$Zone";
pub const OWNER_TYPE: &str = "Ljavax/swing/text/ZoneView;";
pub const ZONE_INIT: &str = "(Ljavax/swing/text/ZoneView;Ljavax/swing/text/Element;Ljavax/swing/text/Position;Ljavax/swing/text/Position;)V";
pub const NEW_ZONE: &str = "(II)Ljavax/swing/text/View;";
pub const LOADED: &str = "(Ljavax/swing/text/View;)Z";
pub const VEC: &str = "Ljava/util/Vector;";
pub const RANGE: &str = "(II)V";
pub const GROUP: &str = "(I)[Ljavax/swing/text/View;";
pub fn binding(n: &str) -> bool {
    matches!(n, ZONE | ZONES)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    f.super_class = Some(
        if n == ZONES {
            text_views::BOX_VIEW
        } else {
            async_box::ASYNC
        }
        .into(),
    );
    for k in ["insertUpdate", "removeUpdate"] {
        f.declare_method(a, k, v::UPDATE);
    }
    f.declare_method(p, "loadChildren", async_box::LOAD);
    f.declare_method(p, "updateChildren", v::UPDATE_CHILDREN);
    f.declare_method(a, "getViewIndex", v::INDEX);
    if n == ZONES {
        f.declare_field(0, "maxZoneSize", "I");
        f.declare_field(0, "maxZonesLoaded", "I");
        f.declare_field(0, "loadedZones", VEC);
        for (k, d) in [
            ("<init>", text_views::AXIS_INIT),
            ("getMaximumZoneSize", "()I"),
            ("setMaximumZoneSize", "(I)V"),
            ("getMaxZonesLoaded", "()I"),
            ("setMaxZonesLoaded", "(I)V"),
        ] {
            f.declare_method(a, k, d);
        }
        for (k, d) in [
            ("zoneWasLoaded", v::SET_PARENT),
            ("unloadZone", v::SET_PARENT),
            ("isZoneLoaded", LOADED),
            ("createZone", NEW_ZONE),
            ("getViewIndexAtPosition", "(I)I"),
        ] {
            f.declare_method(p, k, d);
        }
        f.declare_method(NATIVE, "unloadOldZones", "()V");
        f.declare_method(NATIVE, "splitZone", "(III)V");
        f.declare_method(NATIVE | FINAL, "zoneArray", GROUP);
    } else {
        f.declare_field(FINAL, "owner", OWNER_TYPE);
        for k in ["start", "end"] {
            f.declare_field(PRIVATE, k, highlighter::POS);
        }
        for (k, d) in [
            ("<init>", ZONE_INIT),
            ("getStartOffset", "()I"),
            ("getEndOffset", "()I"),
            ("getAttributes", attributes::PARENT),
            ("isLoaded", "()Z"),
            ("load", "()V"),
            ("unload", "()V"),
            ("paint", async_box::PAINT),
            ("modelToView", ONE_VIEW),
            ("viewToModel", v::TO_MODEL),
            ("changedUpdate", v::UPDATE),
        ] {
            f.declare_method(a, k, d);
        }
        f.declare_method(p, "flushRequirementChanges", "()V");
    }
}
