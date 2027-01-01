//! ListResourceBundle classes backed by the same localized data as UIDefaults.
use super::*;
pub const LIST: &str = "java/util/ListResourceBundle";
pub const CONTENTS: &str = "()[[Ljava/lang/Object;";
pub fn names() -> impl Iterator<Item = String> {
    ["basic", "metal", "synth"].into_iter().flat_map(|family| {
        ["", "_ja", "_de", "_zh_CN"]
            .into_iter()
            .map(move |loc| format!("javax/swing/plaf/{family}/resources/{family}{loc}"))
    })
}
pub fn data(name: &str) -> Option<&'static str> {
    let path = name.strip_prefix("javax/swing/plaf/")?;
    let (family, suffix) = path.split_once("/resources/")?;
    let index = match suffix.strip_prefix(family)? {
        "" => 0,
        "_ja" => 1,
        "_de" => 2,
        "_zh_CN" => 3,
        _ => return None,
    };
    Some(match family {
        "basic" => crate::laf::BASIC[index],
        "metal" => crate::laf::METAL[index],
        "synth" => crate::laf::SYNTH[index],
        _ => return None,
    })
}
pub fn binding(n: &str) -> bool {
    data(n).is_some()
}
pub(super) fn declare(f: &mut Definition, _: &str) {
    f.access |= FINAL;
    f.super_class = Some(LIST.into());
    f.declare_method(PUBLIC | NATIVE, "<init>", "()V");
    f.declare_method(PROTECTED | FINAL | NATIVE, "getContents", CONTENTS);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn localized_resource_tables() {
        let mut count = 0;
        for name in names() {
            let table = data(&name).unwrap();
            let mut keys = std::collections::HashSet::new();
            for row in table.lines() {
                let (key, _) = row.split_once('\t').unwrap();
                assert!(keys.insert(key), "{name} duplicates {key}");
            }
            assert!(!keys.is_empty());
            count += 1;
        }
        assert_eq!(count, 12);
        assert!(!binding("javax/swing/plaf/basic/resources/metal"));
    }
}
