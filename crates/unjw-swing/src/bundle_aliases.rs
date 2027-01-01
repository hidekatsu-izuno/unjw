//! UIDefaults derives ordinary labels, mnemonic key codes and character
//! positions from the combined text entries in resource bundles.
use std::collections::BTreeMap;

pub fn expand(source: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    for (suffix, title) in [(".titleAndMnemonic", true), (".textAndMnemonic", false)] {
        for (key, value) in source {
            let Some(base) = key.strip_suffix(suffix) else {
                continue;
            };
            if title && source.contains_key(&format!("{base}.textAndMnemonic")) {
                result.insert(format!("{base}Title"), value.replace('&', ""));
                continue;
            }
            let mut aliases = |suffixes: &[&str], v: String| {
                for suffix in suffixes {
                    result.insert(format!("{base}{suffix}"), v.clone());
                }
            };
            aliases(
                if title {
                    &["Title"]
                } else {
                    &["Text", "NameText", ".nameText"]
                },
                value.replace('&', ""),
            );
            let Some((before, after)) = value.split_once('&') else {
                continue;
            };
            aliases(
                &["DisplayedMnemonicIndex"],
                before.encode_utf16().count().to_string(),
            );
            if let Some(ch) = after.chars().next() {
                // Java's Character.toUpperCase(char) only returns one UTF-16 unit.
                let mut upper = ch.to_uppercase();
                let first = upper.next().unwrap_or(ch);
                let unit = if upper.next().is_none() && first.len_utf16() == 1 {
                    first as u16
                } else {
                    ch.encode_utf16(&mut [0; 2])[0]
                };
                aliases(
                    if title {
                        &["Mnemonic"]
                    } else {
                        &["Mnemonic", ".mnemonic", "NameMnemonic"]
                    },
                    unit.to_string(),
                );
            }
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_precedes_title_and_indices_use_utf16() {
        let got = expand(&BTreeMap::from([
            ("a.textAndMnemonic".into(), "🌱&go".into()),
            ("a.titleAndMnemonic".into(), "&Title".into()),
            ("b.titleAndMnemonic".into(), "End&".into()),
        ]));
        assert_eq!(got["aMnemonic"], "71");
        assert_eq!(got["aDisplayedMnemonicIndex"], "2");
        assert_eq!(got["aTitle"], "Title");
        assert_eq!(got["a.nameText"], "🌱go");
        assert_eq!(got["bDisplayedMnemonicIndex"], "3");
        assert!(!got.contains_key("bMnemonic"));
    }
}
