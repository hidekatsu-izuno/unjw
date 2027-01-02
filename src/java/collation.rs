//! Connect Java locale selection to the shared collator tables.
pub use unjw_text::collation::*;

#[cfg(feature = "compiler")]
pub fn select_profiles(
    bytes: &[u8],
    set: &crate::java::binary_archive::LocaleSelection,
) -> anyhow::Result<Vec<u8>> {
    unjw_text::collation::select_profiles(bytes, |fields| set.retains(fields))
}
