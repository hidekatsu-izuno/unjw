//! Shared loader for version-masked embedded release ZIP tables.

use std::io::{Cursor, Read};
use zip::ZipArchive;

/// Read a per-release text table from an embedded ZIP archive.
///
/// Deduplicated archives store a single `<prefix>releases.tsv` entry whose lines
/// are prefixed with a hex 5-bit release mask (`1 << release_index`, for Java
/// 8, 11, 17, 21, 25). Legacy single-release entries (`<prefix><release>.tsv` or
/// `<prefix><release>`) are also accepted transparently.
pub(in crate::runtime_cli::archive) fn read_release_entry(
    archive_bytes: &[u8],
    prefix: &str,
    release: i32,
    release_index: usize,
) -> String {
    let select = |text: String| match crate::runtime_cli::locale_data::selection() {
        Some(set) => crate::runtime_cli::locale_data::table(prefix, &text, set),
        None => text,
    };
    let mut zip =
        ZipArchive::new(Cursor::new(archive_bytes)).expect("embedded release data archive");
    let bundled = format!("{prefix}releases.tsv");
    if let Ok(mut file) = zip.by_name(&bundled) {
        let mut raw = String::with_capacity(file.size() as usize);
        file.read_to_string(&mut raw)
            .expect("reading embedded release table");
        return select(filter_release_mask(&raw, release_index));
    }
    let name = format!("{prefix}{release}.tsv");
    if let Ok(mut file) = zip.by_name(&name) {
        let mut text = String::with_capacity(file.size() as usize);
        file.read_to_string(&mut text)
            .expect("reading embedded release profile");
        return select(text);
    }
    let mut file = zip
        .by_name(&format!("{prefix}{release}"))
        .expect("embedded release profile");
    let mut text = String::with_capacity(file.size() as usize);
    file.read_to_string(&mut text)
        .expect("reading embedded release profile");
    select(text)
}

/// Read a named entry from `runtime-tables.zip`.
pub(in crate::runtime_cli) fn read_runtime_bytes(name: &str) -> Vec<u8> {
    const ARCHIVE: &[u8] = include_bytes!(concat!(env!("UNJW_LOCALE_DIR"), "/runtime-tables.zip"));
    let mut zip = ZipArchive::new(Cursor::new(ARCHIVE)).expect("embedded runtime tables archive");
    let mut file = zip.by_name(name).expect("embedded runtime table entry");
    let mut bytes = Vec::with_capacity(file.size() as usize);
    file.read_to_end(&mut bytes)
        .expect("reading embedded runtime table");
    bytes
}

pub(in crate::runtime_cli::archive) fn read_runtime_table(name: &str) -> String {
    let text = String::from_utf8(read_runtime_bytes(name)).expect("UTF-8 runtime table");
    match crate::runtime_cli::locale_data::selection() {
        Some(set) => crate::runtime_cli::locale_data::table(name, &text, set),
        None => text,
    }
}

pub(in crate::runtime_cli) fn filter_release_mask(raw: &str, release_index: usize) -> String {
    let bit = 1u8 << release_index;
    let mut out = String::new();
    for line in raw.lines() {
        if let Some((mask, rest)) = line.split_once('\t')
            && u8::from_str_radix(mask, 16).is_ok_and(|value| (value & bit) != 0)
        {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(rest);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_release_archives_decode_all_five_releases() {
        let archives: &[(&str, &[u8], &str)] = &[
            (
                "locale-display",
                include_bytes!("../../runtime_data/locale-display.zip"),
                "",
            ),
            (
                "locale-qualifiers",
                include_bytes!("../../runtime_data/locale-qualifiers.zip"),
                "",
            ),
            (
                "locale-qualifiers-tz",
                include_bytes!("../../runtime_data/locale-qualifiers.zip"),
                "tz-",
            ),
            (
                "currency",
                include_bytes!("../../runtime_data/currency.zip"),
                "",
            ),
            (
                "calendar-names",
                include_bytes!("../../runtime_data/calendar-names.zip"),
                "",
            ),
            (
                "zone-names",
                include_bytes!("../../runtime_data/zone-names.zip"),
                "",
            ),
            (
                "legacy-zone-names",
                include_bytes!("../../runtime_data/legacy-zone-names.zip"),
                "",
            ),
            (
                "date-format",
                include_bytes!("../../runtime_data/date-format.zip"),
                "date-format-",
            ),
            (
                "date-styles",
                include_bytes!("../../runtime_data/date-format.zip"),
                "date-styles-",
            ),
            (
                "time-styles",
                include_bytes!("../../runtime_data/date-format.zip"),
                "time-styles-",
            ),
            (
                "time-text",
                include_bytes!("../../runtime_data/date-format.zip"),
                "time-text-",
            ),
        ];
        for (label, bytes, prefix) in archives {
            for (index, release) in [8, 11, 17, 21, 25].into_iter().enumerate() {
                let text = read_release_entry(bytes, prefix, release, index);
                assert!(
                    !text.is_empty(),
                    "{label} produced empty data for Java {release}"
                );
            }
        }
        let date_zip = include_bytes!("../../runtime_data/date-format.zip");
        for (index, release) in [8, 11, 17, 21, 25].into_iter().enumerate() {
            let names = read_release_entry(date_zip, "time-names-", release, index);
            assert_eq!(names.is_empty(), release < 11);
            let offsets = read_release_entry(date_zip, "date-time-offset-", release, index);
            assert_eq!(offsets.is_empty(), release < 17);
            let location = ["en".to_owned(), String::new(), "US".to_owned(), String::new()];
            let _ = super::super::date_format::symbols(release, &location);
        }
        assert!(!read_runtime_bytes("decimal-formats.bin").is_empty());
        for name in [
            "compact-formats.tsv",
            "decimal-numbering.tsv",
            "chrono-field-names.tsv",
            "day-period.tsv",
            "english-zone-parse.tsv",
            "charset-containment.tsv",
            "nameprep.txt",
        ] {
            assert!(!read_runtime_table(name).is_empty(), "empty runtime table {name}");
        }
    }
}
