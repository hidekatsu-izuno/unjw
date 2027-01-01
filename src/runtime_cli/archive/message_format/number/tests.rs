use super::*;

#[test]
fn shared_values_preserve_locale_and_mutations_are_private() {
    let jp = symbols(25, &["ja", "", "JP", ""].map(String::from));
    let legacy = symbols(25, &["ja", "", "JP", "JP"].map(String::from));
    assert_eq!(legacy.locale, (25, "ja-JP-u-ca-japanese-x-lvariant-JP"));
    assert_eq!(jp.locale, (25, "ja-JP"));
    assert!(Arc::ptr_eq(&jp.data, &legacy.data));
    assert!(std::ptr::eq(
        jp.decimal(&Style::Currency),
        legacy.decimal(&Style::Currency)
    ));

    let chars = jp.numbering_characters(Some("thai"));
    assert_eq!(chars[0], '๐' as u16);
    let mut texts = jp.texts().map(|s| Some(s.encode_utf16().collect()));
    texts[2] = Some(vec![b'X'.into()]);
    let changed = jp.with_public(chars, &texts);
    assert_eq!(changed.currency, "X");
    assert_eq!(changed.zero, chars[0]);
    assert_eq!(legacy.zero, b'0' as u16);
    assert_eq!(jp.currency, "￥");
}

#[test]
fn locale_fallback_keeps_selected_release() {
    for version in JavaVersion::ALL {
        let release = i32::from(version.release());
        let resolve =
            |lang, region| symbols(release, &[lang, "", region, ""].map(String::from)).locale;
        assert_eq!(resolve("zz", "ZZ"), (release, "und"));
        assert_eq!(resolve("iw", "IL"), resolve("he", "IL"));
        assert_eq!(resolve("in", "ID"), resolve("id", "ID"));
        assert_eq!(resolve("ji", ""), resolve("yi", ""));
        assert_eq!(resolve("fr", "ZZ"), (release, "fr"));
    }
}
