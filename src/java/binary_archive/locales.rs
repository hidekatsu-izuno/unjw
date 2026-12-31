//! Build-time locale selection for both class path entries and physical JAR views.
use super::{BinaryArchive, ClassIndex, Dependency};
use crate::java::classfile::ClassFile;
use anyhow::Result;
use std::{
    collections::HashSet,
    io::{Read, Seek},
    sync::Arc,
};

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct LocaleSelection(Vec<[String; 4]>);

fn language(name: &str) -> &str {
    match name {
        "iw" => "he",
        "in" => "id",
        "ji" => "yi",
        _ => name,
    }
}

fn parse(tag: &str) -> Option<[String; 4]> {
    let mut parts = tag.split(['-', '_']).peekable();
    let lang = parts.next()?;
    let letters = |s: &str| s.bytes().all(|c| c.is_ascii_alphabetic());
    if !(2..=3).contains(&lang.len()) || !letters(lang) {
        return None;
    }
    let script = parts.next_if(|s| s.len() == 4 && letters(s)).unwrap_or("");
    let country = parts
        .next_if(|s| {
            s.len() == 2 && letters(s) || s.len() == 3 && s.bytes().all(|c| c.is_ascii_digit())
        })
        .unwrap_or("");
    let mut variant = String::new();
    for part in parts {
        if part.is_empty() || part.len() > 8 || !part.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        if !variant.is_empty() {
            variant.push('_');
        }
        variant.push_str(part);
    }
    Some([lang, script, country, &variant].map(str::to_ascii_lowercase))
}

impl LocaleSelection {
    pub fn add(&mut self, value: &str) -> Result<(), String> {
        for tag in value.split(',') {
            let parsed = parse(tag).ok_or_else(|| format!("invalid --keep-locale tag {tag:?}"))?;
            if !self.0.contains(&parsed) {
                self.0.push(parsed);
            }
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Root and less-specific parents are needed for ResourceBundle fallback.
    pub fn retains(&self, [lang, script, country, variant]: [&str; 4]) -> bool {
        if lang.is_empty() || self.is_empty() {
            return true;
        }
        self.0.iter().any(|[l, s, c, v]| {
            if language(l) != language(lang) {
                return false;
            }
            let compatible =
                |a: &str, b: &str| a.is_empty() || b.is_empty() || a.eq_ignore_ascii_case(b);
            let chinese_script = |region: &str| match region.to_ascii_lowercase().as_str() {
                "cn" | "sg" => "hans",
                "tw" | "hk" | "mo" => "hant",
                _ => "",
            };
            compatible(s, script)
                && compatible(c, country)
                && (l != "zh"
                    || compatible(s, chinese_script(country))
                        && compatible(script, chinese_script(c)))
                && (compatible(v, variant)
                    || v.strip_prefix(&variant.to_ascii_lowercase())
                        .is_some_and(|r| r.starts_with('_')))
        })
    }

    pub fn retains_tag(&self, tag: &str) -> bool {
        let tag = tag.split("-u-").next().unwrap_or(tag);
        tag == "und"
            || parse(tag).is_none_or(|parts| self.retains(parts.each_ref().map(String::as_str)))
    }

    fn excludes_bundle(&self, stem: &str) -> bool {
        let file = stem.rsplit('/').next().unwrap();
        for (pos, _) in file.match_indices('_') {
            let tag = &file[pos + 1..];
            let lang = tag.split('_').next().unwrap();
            // Do not treat ordinary names such as build_info or config_dev as bundles.
            if !lang.bytes().all(|b| b.is_ascii_lowercase()) || !(2..=3).contains(&lang.len()) {
                continue;
            }
            if lang.len() == 3 && !known_language(lang) {
                continue;
            }
            // Java uses a double underscore for a variant with no country.
            if let Some(parts) = parse(tag).or_else(|| {
                let (language, variant) = tag.split_once("__")?;
                let mut parts = parse(language)?;
                parts[3] = variant.to_ascii_lowercase();
                Some(parts)
            }) {
                return !self.retains(parts.each_ref().map(String::as_str));
            }
        }
        false
    }
}

fn known_language(name: &str) -> bool {
    static LANGUAGES: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    LANGUAGES
        .get_or_init(|| {
            include_str!("../../runtime_data/available-locales-25.txt")
                .lines()
                .filter_map(|line| line.split('|').next())
                .chain(
                    include_str!("../../runtime_data/locale-iso-languages.txt")
                        .lines()
                        .filter_map(|s| s.get(2..)),
                )
                .collect()
        })
        .contains(name)
}

#[derive(Default)]
pub(crate) struct BundleFilter {
    locales: LocaleSelection,
    classes: HashSet<String>,
}

impl BundleFilter {
    pub(crate) fn active(&self) -> bool {
        !self.locales.is_empty()
    }

    pub(crate) fn excludes(&self, path: &str) -> bool {
        if self.locales.is_empty() {
            return false;
        }
        let path = path
            .strip_prefix("WEB-INF/classes/")
            .or_else(|| path.strip_prefix("BOOT-INF/classes/"))
            .unwrap_or(path);
        let path = path
            .strip_prefix("META-INF/versions/")
            .and_then(|s| s.split_once('/'))
            .map_or(path, |(_, name)| name);
        if let Some(stem) = path.strip_suffix(".properties") {
            return self.locales.excludes_bundle(stem);
        }
        path.strip_suffix(".class").is_some_and(|name| {
            self.classes.contains(name)
                || name
                    .match_indices('$')
                    .any(|(end, _)| self.classes.contains(&name[..end]))
        })
    }
}

impl<R: Read + Seek> BinaryArchive<R> {
    fn is_bundle(&mut self, index: &ClassIndex, mut name: String) -> Result<bool> {
        let mut seen = HashSet::new();
        while seen.insert(name.clone()) {
            if matches!(
                name.as_str(),
                "java/util/ResourceBundle"
                    | "java/util/ListResourceBundle"
                    | "java/util/PropertyResourceBundle"
            ) {
                return Ok(true);
            }
            let Some(&(unit, entry)) = index.candidates(&name).first() else {
                break;
            };
            let bytes = self.read_entry(unit, entry)?;
            let Some(parent) = ClassFile::read_model(&bytes)
                .ok()
                .and_then(|(class, _)| class.super_class)
            else {
                break;
            };
            name = parent;
        }
        Ok(false)
    }

    /// Apply once after all dependencies have been attached, before linking.
    pub fn keep_locales(&mut self, locales: LocaleSelection) -> Result<()> {
        if locales.is_empty() {
            return Ok(());
        }
        let index = self.class_index();
        let mut classes = HashSet::new();
        for name in index.names() {
            if locales.excludes_bundle(&name) && self.is_bundle(&index, name.clone())? {
                classes.insert(name);
            }
        }
        self.bundles = BundleFilter { locales, classes };
        let keep = |entry: &super::Entry| !self.bundles.excludes(&entry.name);
        self.outer_resources.retain(keep);
        for unit in &mut self.units {
            if unit.entries.iter().chain(&unit.version_resources).all(keep) {
                continue;
            }
            let view = Arc::make_mut(&mut unit.index);
            view.entries.retain(keep);
            view.version_resources.retain(keep);
            if let Some(Dependency::Directory(dir)) =
                unit.library.map(|i| &mut self.dependencies[i])
            {
                for (i, entry) in view.entries.iter_mut().enumerate() {
                    entry.index = i;
                }
                for listing in &mut dir.listings {
                    listing
                        .children
                        .retain(|file| !self.bundles.excludes(&format!("{}{file}", listing.path)));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locale_fallback_and_bundle_names_in_nested_jars() -> Result<()> {
        use std::io::{Cursor, Write};
        use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
        let mut locales = LocaleSelection::default();
        locales.add("ja").unwrap();
        let filter = BundleFilter {
            locales,
            classes: HashSet::from(["app/Labels_fr".to_owned(), "app/Foo$Messages_fr".to_owned()]),
        };
        let mut dep = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default();
        for path in [
            "M.properties",
            "M_ja.properties",
            "M_fr.properties",
            "META-INF/versions/17/M_fr.properties",
            "app/Labels_fr.class",
            "app/Foo$Messages_fr.class",
            "app/Foo$Messages_fr$1.class",
            "M_fr__POSIX.properties",
        ] {
            dep.start_file(path, options)?;
            dep.write_all(b"data")?;
        }
        let mut war = ZipWriter::new(Cursor::new(Vec::new()));
        war.start_file("WEB-INF/classes/M_fr.properties", options)?;
        war.write_all(b"removed")?;
        war.start_file("WEB-INF/lib/dep.jar", options)?;
        war.write_all(&dep.finish()?.into_inner())?;
        let data = super::super::resource_bytes("app.war", war.finish()?.into_inner(), &filter)?;
        let mut root = ZipArchive::new(Cursor::new(data))?;
        assert_eq!(root.len(), 1);
        let mut dep = Vec::new();
        root.by_name("WEB-INF/lib/dep.jar")?.read_to_end(&mut dep)?;
        let mut dep = ZipArchive::new(Cursor::new(dep))?;
        assert_eq!(dep.len(), 2);
        dep.by_name("M.properties")?;
        dep.by_name("M_ja.properties")?;
        Ok(())
    }

    #[test]
    fn locale_fallback_and_bundle_names() {
        let mut set = LocaleSelection::default();
        assert!(!set.excludes_bundle("Messages_de"));
        set.add("ja,zh-TW").unwrap();
        set.add("en_US").unwrap();
        for name in [
            "Messages",
            "Messages_ja_JP",
            "Messages_zh_Hant",
            "a/b_en",
            "a/b_en_US",
            "config_dev",
            "foo_ja/bar",
        ] {
            assert!(!set.excludes_bundle(name), "{name}");
        }
        for name in [
            "Messages_zh_Hans",
            "a/b_en_GB",
            "abc_def_de",
            "Messages_fr_CA",
        ] {
            assert!(set.excludes_bundle(name), "{name}");
        }
        for invalid in ["", "en,,fr", "ja--JP", "123", "--help"] {
            assert!(set.add(invalid).is_err());
        }
    }
}
