//! Shared locale fallback and lazy indexes for embedded name tables.

use std::{collections::HashMap, sync::OnceLock};

const ROOT: &str = "|||";
type Values = HashMap<&'static str, &'static str>;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Language,
    Country,
    Script,
    Qualifier,
    Symbol,
    Currency,
}

struct Section {
    parent: &'static str,
    rows: &'static str,
    values: [OnceLock<Values>; 2],
}

impl Section {
    fn values(&self, kind: Kind) -> &Values {
        // Each archive contains exactly two kinds of names. Index only the
        // requested kind, even if the other one has many more entries.
        let (slot, prefix) = match kind {
            Kind::Language => (0, "L\t"),
            Kind::Country => (1, "C\t"),
            Kind::Script | Kind::Symbol => (0, "S\t"),
            Kind::Qualifier => (1, "Q\t"),
            Kind::Currency => (1, "N\t"),
        };
        self.values[slot].get_or_init(|| {
            self.rows
                .lines()
                .filter_map(|row| {
                    let pair = row.strip_prefix(prefix)?;
                    Some(pair.split_once('\t').expect("localized name"))
                })
                .collect()
        })
    }
}

pub(super) struct Names {
    text: &'static str,
    sections: OnceLock<HashMap<&'static str, Section>>,
}

impl Names {
    pub(super) fn new(text: &'static str) -> Self {
        Self {
            text,
            sections: OnceLock::new(),
        }
    }

    // Only split at locale headers. Empty sections still carry a parent.
    fn sections(&self) -> &HashMap<&'static str, Section> {
        self.sections.get_or_init(|| {
            self.text
                .strip_prefix("@\t")
                .expect("locale header")
                .split("\n@\t")
                .map(|section| {
                    let (header, rows) = section.split_once('\n').unwrap_or((section, ""));
                    let (id, parent) = header.split_once('\t').expect("locale parent");
                    (
                        id,
                        Section {
                            parent,
                            rows,
                            values: Default::default(),
                        },
                    )
                })
                .collect()
        })
    }

    pub(super) fn get(
        &self,
        [language, script, region, variant]: [&str; 4],
        kind: Kind,
        key: &str,
    ) -> Option<&'static str> {
        let sections = self.sections();
        let mut current = select([language, script, region, variant], |id| sections.get(id))?;
        loop {
            if let Some(&value) = current.values(kind).get(key) {
                return Some(value);
            }
            if current.parent.is_empty() {
                return None;
            }
            current = sections.get(current.parent)?;
        }
    }
}

pub(super) fn canonical_language(language: &str) -> &str {
    match language {
        "iw" => "he",
        "ji" => "yi",
        "in" => "id",
        other => other,
    }
}

pub(super) fn select<T>(
    [language, script, region, variant]: [&str; 4],
    lookup: impl Fn(&str) -> Option<T>,
) -> Option<T> {
    let language = canonical_language(language);
    for script in [script, ""] {
        let mut variant = variant;
        loop {
            let key = format!("{language}|{script}|{region}|{variant}");
            if let Some(section) = lookup(&key) {
                return Some(section);
            }
            if variant.is_empty() {
                break;
            }
            variant = variant.rsplit_once('_').map_or("", |(parent, _)| parent);
        }
        let key = format!("{language}|{script}||");
        if let Some(section) = lookup(&key) {
            return Some(section);
        }
    }
    lookup(ROOT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_only_requested_indexes_and_follows_empty_parents() {
        let names = Names::new(
            "@\the||IL|\the|||\n@\the|||\t|||\nL\tja\tJapanese\nC\tJP\tJapan\n@\tfr|||\t|||\nL\tja\tjaponais\n@\t|||\t\nL\ten\tEnglish\n",
        );
        assert!(names.sections.get().is_none());
        let locale = ["iw", "", "IL", "POSIX_EXTRA"];
        assert_eq!(names.get(locale, Kind::Language, "ja"), Some("Japanese"));
        let sections = names.sections();
        assert!(sections["he|||"].values[0].get().is_some());
        assert!(sections["he|||"].values[1].get().is_none());
        assert!(sections["fr|||"].values[0].get().is_none());
        assert!(sections[ROOT].values[0].get().is_none());
        assert_eq!(names.get(locale, Kind::Country, "JP"), Some("Japan"));
        assert_eq!(names.get(locale, Kind::Language, "en"), Some("English"));
        assert_eq!(names.get(locale, Kind::Country, "ZZ"), None);
    }

    #[test]
    fn separates_currency_symbol_and_name_at_the_same_key() {
        let names = Names::new("@\t|||\t\nN\tUSD\tUS Dollar\nS\tUSD\t$");
        let locale = ["zz", "", "ZZ", ""];
        assert_eq!(names.get(locale, Kind::Symbol, "USD"), Some("$"));
        assert!(names.sections()[ROOT].values[1].get().is_none());
        assert_eq!(names.get(locale, Kind::Currency, "USD"), Some("US Dollar"));
    }
}
