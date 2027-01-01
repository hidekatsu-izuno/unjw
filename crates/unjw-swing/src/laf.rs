//! Installed look and feels and localized labels. The TSV data consists
//! only of key/value pairs from the checkout's Basic, Metal and Synth bundles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Metal,
    Nimbus,
    Synth,
    Multi,
}
pub const INSTALLED: [Theme; 2] = [Theme::Metal, Theme::Nimbus];
impl Theme {
    pub fn class(self) -> &'static str {
        match self {
            Self::Metal => "javax.swing.plaf.metal.MetalLookAndFeel",
            Self::Nimbus => "javax.swing.plaf.nimbus.NimbusLookAndFeel",
            Self::Synth => "javax.swing.plaf.synth.SynthLookAndFeel",
            Self::Multi => "javax.swing.plaf.multi.MultiLookAndFeel",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Metal => "Metal",
            Self::Nimbus => "Nimbus",
            Self::Synth => "Synth",
            Self::Multi => "Multiplex",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Synth => "Synth look and feel",
            Self::Multi => "Multiplexing Look and Feel",
            _ => self.id(),
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Metal => "The Java(tm) Look and Feel",
            Self::Nimbus => "Nimbus Look and Feel",
            Self::Synth => "Synth look and feel",
            Self::Multi => "Allows multiple UI instances per component instance",
        }
    }
    pub fn string(self, locale: &str, key: &str) -> Option<String> {
        let locale = match locale.split(['_', '-']).next()? {
            "ja" => 1,
            "de" => 2,
            "zh" if locale.contains("CN") || locale.contains("Hans") => 3,
            _ => 0,
        };
        let extra = match self {
            Self::Metal => &METAL,
            Self::Nimbus | Self::Synth => &SYNTH,
            Self::Multi => return None,
        };
        let lookup = |key: &str| {
            [extra[locale], BASIC[locale], extra[0], BASIC[0]]
                .into_iter()
                .find_map(|data| {
                    data.lines()
                        .filter_map(|line| line.split_once('\t'))
                        .find_map(|(k, v)| (k == key).then_some(v))
                })
        };
        if let Some(value) = lookup(key) {
            return Some(value.replace("\\n", "\n"));
        }
        if key.ends_with("AndMnemonic") {
            return None;
        }
        let (suffix, base) = [
            "DisplayedMnemonicIndex",
            "NameMnemonic",
            ".mnemonic",
            "Mnemonic",
            "NameText",
            ".nameText",
            "Text",
            "Title",
        ]
        .into_iter()
        .find_map(|s| key.strip_suffix(s).map(|b| (s, b)))?;
        let text = if suffix == "Title" {
            None
        } else {
            lookup(&format!("{base}.textAndMnemonic"))
        }
        .or_else(|| {
            if matches!(suffix, "Title" | "Mnemonic" | "DisplayedMnemonicIndex") {
                lookup(&format!("{base}.titleAndMnemonic"))
            } else {
                None
            }
        })?;
        match suffix {
            "DisplayedMnemonicIndex" => {
                Some(text.split_once('&')?.0.encode_utf16().count().to_string())
            }
            "NameMnemonic" | ".mnemonic" | "Mnemonic" => Some(
                (text
                    .split_once('&')?
                    .1
                    .chars()
                    .next()?
                    .to_uppercase()
                    .next()? as u32)
                    .to_string(),
            ),
            _ => Some(text.replace('&', "").replace("\\n", "\n")),
        }
    }
}
macro_rules! bundles {
    ($name:literal) => {
        [
            include_str!(concat!("../resources/", $name, ".tsv")),
            include_str!(concat!("../resources/", $name, "_ja.tsv")),
            include_str!(concat!("../resources/", $name, "_de.tsv")),
            include_str!(concat!("../resources/", $name, "_zh_CN.tsv")),
        ]
    };
}
pub(crate) const BASIC: [&str; 4] = bundles!("basic");
pub(crate) const METAL: [&str; 4] = bundles!("metal");
pub(crate) const SYNTH: [&str; 4] = bundles!("synth");
