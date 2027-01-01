//! ICC profile data and color conversion independent of the guest runtime.
mod convert;
pub mod icc;
pub use convert::plan::{ColorPlan, Layout};
pub use convert::profile::{BmpProfile, bmp_uses_tables, cmyk_color, profile_color};
pub use convert::{GRAY, LINEAR, SRGB, XYZ, color, linear_bmp, rgb8};
