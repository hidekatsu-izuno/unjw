//! The entry image chooses the locale inventory before any Java host services start.
//! Like the shared JDK table caches this selection is immutable for the CLI process.
use std::sync::OnceLock;
use unjw::java::binary_archive::LocaleSelection;

#[cfg(feature = "compiler")]
const SECTION: &str = "unjw.locales.v1";

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Inventory {
    pub selection: LocaleSelection,
    release: i32,
    available: String,
    breaks: String,
}

static IMAGE: OnceLock<Inventory> = OnceLock::new();

pub(super) fn selection() -> Option<&'static LocaleSelection> {
    IMAGE.get().map(|image| &image.selection)
}

pub(super) fn inventory(release: i32, breaks: bool) -> Option<&'static str> {
    let image = IMAGE.get().filter(|image| image.release == release)?;
    Some(if breaks {
        &image.breaks
    } else {
        &image.available
    })
}

#[cfg(feature = "compiler")]
pub(crate) fn embed_locales(
    wasm: &mut Vec<u8>,
    version: unjw::java::JavaVersion,
    selection: &LocaleSelection,
) -> anyhow::Result<()> {
    use super::archive::locale::{available_locales_data, break_locales_data};
    use wasm_encoder::{Encode, Section};
    let release = i32::from(version.release());
    let image = Inventory {
        selection: selection.clone(),
        release,
        available: rows(available_locales_data(release)?, '|', selection),
        breaks: rows(break_locales_data(release)?, '\t', selection),
    };
    let section = wasm_encoder::CustomSection {
        name: SECTION.into(),
        data: serde_json::to_vec(&image)?.into(),
    };
    wasm.push(section.id());
    section.encode(wasm);
    Ok(())
}

#[cfg(feature = "compiler")]
pub(super) fn read_image(wasm: &[u8]) -> anyhow::Result<Option<Inventory>> {
    if memchr::memmem::find(wasm, SECTION.as_bytes()).is_none() {
        return Ok(None);
    }
    // A WASI HTTP component contains the application's core module.
    for payload in wasmparser::Parser::new(0).parse_all(wasm) {
        if let wasmparser::Payload::CustomSection(s) = payload?
            && s.name() == SECTION
        {
            let image: Inventory = serde_json::from_slice(s.data())?;
            for (text, sep) in [(&image.available, '|'), (&image.breaks, '\t')] {
                anyhow::ensure!(
                    text.lines().all(|line| line.split(sep).count() == 4),
                    "malformed locale inventory"
                );
            }
            return Ok(Some(image));
        }
    }
    Ok(None)
}

#[cfg(feature = "compiler")]
pub(super) fn install(wasm: &[u8]) -> anyhow::Result<()> {
    if let Some(image) = read_image(wasm)? {
        IMAGE
            .set(image)
            .map_err(|_| anyhow::anyhow!("locale inventory already initialized"))?;
    }
    Ok(())
}

pub(super) fn matches(row: &str, separator: char, selection: &LocaleSelection) -> bool {
    let mut fields = row.splitn(4, separator);
    selection.retains(std::array::from_fn(|_| fields.next().unwrap_or("")))
}

#[cfg(feature = "compiler")]
pub(super) fn rows(text: &str, sep: char, selection: &LocaleSelection) -> String {
    text.lines()
        .filter(|row| matches(row, sep, selection))
        .collect::<Vec<_>>()
        .join("\n")
}

// The localized name archives use @ headers followed by a variable number of
// rows. Currency codes and region mappings before the first header are global.
fn names(text: &str, set: &LocaleSelection) -> String {
    let mut keep = true;
    text.lines()
        .filter(|line| {
            if let Some(header) = line.strip_prefix("@\t") {
                keep = matches(header.split('\t').next().unwrap(), '|', set);
            }
            keep
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn tags(list: &str, set: &LocaleSelection) -> String {
    list.split(',')
        .filter(|s| set.retains_tag(s))
        .collect::<Vec<_>>()
        .join(",")
}

pub(super) fn table(name: &str, text: &str, set: &LocaleSelection) -> String {
    let column = match name {
        "" | "tz-" => return names(text, set),
        "compact-formats.tsv" | "decimal-numbering.tsv" => 2,
        "decimal-formats.tsv" | "chrono-field-names.tsv" | "decimal-symbols-extra.tsv" => 1,
        "day-period.tsv" => 0,
        s if s.ends_with('-') => 0,
        _ => return text.to_owned(),
    };
    let mut result = String::new();
    for line in text.lines() {
        let mut fields = line.split('\t').collect::<Vec<_>>();
        let Some(field) = fields.get_mut(column) else {
            continue;
        };
        let selected = if name == "day-period.tsv" {
            field
                .split(';')
                .filter_map(|group| {
                    let (releases, list) = group.split_once(':')?;
                    let kept = tags(list, set);
                    (!kept.is_empty()).then(|| format!("{releases}:{kept}"))
                })
                .collect::<Vec<_>>()
                .join(";")
        } else {
            tags(field, set)
        };
        if selected.is_empty() {
            // CalendarLabels uses the original row number in each release.
            if name == "date-format-" {
                result.push_str("-\n");
            }
            continue;
        }
        *field = &selected;
        result.push_str(&fields.join("\t"));
        result.push('\n');
    }
    result
}
