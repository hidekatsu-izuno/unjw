//! Color operations used by NimbusLookAndFeel and region painters.
use unjw_swing::plaf::nimbus::{DerivedColor, derive_argb};
pub(super) fn derive(
    parent: i32,
    present: i32,
    hue: f32,
    saturation: f32,
    brightness: f32,
    alpha: i32,
) -> i32 {
    DerivedColor {
        hue,
        saturation,
        brightness,
        alpha,
    }
    .derive((present != 0).then_some(parent as u32)) as i32
}
pub(super) fn blend(a: i32, b: i32, midpoint: f32) -> i32 {
    derive_argb(a as u32, b as u32, midpoint) as i32
}

use unjw_swing::{
    controls::JComponent,
    defaults::Value,
    plaf::nimbus::{self, NimbusStyle, State},
};
pub(super) fn lookup(prefix: &str, state: i32, state_override: &str, key: &str) -> Option<Value> {
    let mut defaults = nimbus::defaults();
    let mut component = JComponent::default();
    if !state_override.is_empty() {
        component.put_client_property("Nimbus.State".into(), Some(state_override.to_owned()));
    }
    let style = NimbusStyle::new(prefix, &mut defaults);
    let mask = style.extended_state(
        &component,
        &State {
            synth: state as u32,
            ..State::default()
        },
    );
    style.get(mask, key).cloned().or_else(|| defaults.get(key))
}

mod region;
pub(super) use region::coordinate;

mod overrides;
pub(super) use overrides::overrides;

mod selectors;
pub(super) use selectors::prefix;
mod artwork;
pub(super) use artwork::pixels;
