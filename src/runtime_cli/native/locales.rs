//! Materialize the selected host tables for the native runtime. The shared
//! compiler and its source data remain unchanged.
use super::super::{archive::release_data, locale_data};
use anyhow::Result;
use std::{
    fs,
    io::{Cursor, Read, Write},
    path::Path,
};
use unjw::java::{JavaVersion, binary_archive::LocaleSelection};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

pub(super) fn generate(root: &Path, output: &Path, set: &LocaleSelection) -> Result<()> {
    let source = root.join("src/runtime_data");
    fs::create_dir_all(output.join("break-iterator"))?;
    for version in JavaVersion::ALL {
        let release = version.release();
        for (filename, sep) in [
            (format!("available-locales-{release}.txt"), '|'),
            (format!("break-iterator/locales-{release}.tsv"), '\t'),
        ] {
            let text = fs::read_to_string(source.join(&filename))?;
            fs::write(output.join(filename), locale_data::rows(&text, sep, set))?;
        }
    }
    let extra = "decimal-symbols-extra.tsv";
    fs::write(
        output.join(extra),
        locale_data::table(extra, &fs::read_to_string(source.join(extra))?, set),
    )?;
    let thai = "break-iterator/thai-dictionary.bin";
    if set.retains_tag("th") {
        fs::copy(source.join(thai), output.join(thai))?;
    } else {
        fs::write(output.join(thai), [])?;
    }
    let collator = fs::read(source.join("collator.zip"))?;
    fs::write(
        output.join("collator.zip"),
        unjw::java::collation::select_profiles(&collator, set)?,
    )?;
    for file in [
        "locale-display.bin",
        "locale-qualifiers.bin",
        "locale-qualifiers-tz.bin",
    ] {
        let data = fs::read(source.join(file))?;
        fs::write(
            output.join(file),
            super::super::archive::locale::packed::selected(&data, set),
        )?;
    }
    let mut calendars = Vec::new();
    for file in [
        "calendar-names.zip",
        "currency.zip",
        "util-descriptions.zip",
        "date-format.zip",
        "runtime-tables.zip",
    ] {
        let mut zip = ZipArchive::new(Cursor::new(fs::read(source.join(file))?))?;
        let mut out = ZipWriter::new(fs::File::create(output.join(file))?);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i)?;
            let name = entry.name()?.into_owned();
            let mut text = String::new();
            entry.read_to_string(&mut text)?;
            if let Some(prefix) = name.strip_suffix("releases.tsv") {
                for version in JavaVersion::ALL {
                    let release = version.release();
                    let rows = release_data::filter_release_mask(&text, version.index());
                    let selected = locale_data::table(prefix, &rows, set);
                    out.start_file(format!("{prefix}{release}.tsv"), options)?;
                    if prefix == "date-format-" {
                        calendars.push(selected.lines().map(|s| s != "-").collect::<Vec<_>>());
                        for row in selected.lines().filter(|s| *s != "-") {
                            writeln!(out, "{row}")?;
                        }
                    } else {
                        out.write_all(selected.as_bytes())?;
                    }
                }
            } else {
                let table = if file == "util-descriptions.zip" {
                    ""
                } else {
                    &name
                };
                out.start_file(&name, options)?;
                out.write_all(locale_data::table(table, &text, set).as_bytes())?;
            }
        }
        out.finish()?;
    }
    use unjw::wasm::archive_runtime::zoned_date_time::pattern::{CalendarLabels, zone_names};
    fs::write(
        output.join("calendar-labels.bin"),
        CalendarLabels::select_profiles(&calendars),
    )?;
    fs::write(
        output.join("zone-names.bin"),
        zone_names::select_profiles(set)?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_locale_tables_keep_root_and_selected_rows() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path();
        let mut set = LocaleSelection::default();
        set.add("ja").unwrap();
        generate(Path::new(env!("CARGO_MANIFEST_DIR")), dir, &set)?;
        let read = |file: &str, member: &str| -> Result<String> {
            let mut zip = ZipArchive::new(fs::File::open(dir.join(file))?)?;
            let mut text = String::new();
            zip.by_name(member)?.read_to_string(&mut text)?;
            Ok(text)
        };
        for file in [
            "locale-display.bin",
            "locale-qualifiers.bin",
            "locale-qualifiers-tz.bin",
        ] {
            let data = fs::read(dir.join(file))?;
            let tags = crate::runtime_cli::archive::locale::packed::tags(&data);
            assert!(tags.find("ja|||").is_some());
            assert!(tags.find("|||").is_some());
            assert!(tags.find("fr|||").is_none());
        }
        for release in JavaVersion::ALL {
            let n = release.release();
            let dates = read("date-format.zip", &format!("date-format-{n}.tsv"))?;
            assert!(
                dates
                    .lines()
                    .all(|r| r.starts_with("ja") || r.starts_with("und\t"))
            );
            assert!(dates.lines().any(|r| r.starts_with("ja-JP\t")));
            assert!(dates.lines().any(|r| r.starts_with("und\t")));
        }
        let numbers = read("runtime-tables.zip", "decimal-formats.tsv")?;
        assert!(numbers.contains("\tja-JP\t"));
        assert!(!numbers.contains("\tfr-FR\t"));
        assert!(fs::read(dir.join("break-iterator/thai-dictionary.bin"))?.is_empty());
        Ok(())
    }
}
