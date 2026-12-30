use super::*;

fn xml(annotation: &str, include: bool) -> String {
    format!(
        r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
        <constraint-definition annotation="example.{annotation}">
          <validated-by include-existing-validators="{include}"><value>example.Check</value></validated-by>
        </constraint-definition>
    </constraint-mappings>"#
    )
}

#[test]
fn definition_order_and_active_defaults() {
    let mut catalog = MappingSet::default();
    let first = xml("A", false);
    let other = xml("A", true);
    let deployed = xml("Z", false);
    for document in [&deployed, &first, &first, &other] {
        assert!(catalog.append_candidate(document.as_bytes()));
    }
    let mut input = MappingSet::default();
    assert!(input.append(other.as_bytes()));
    let mut mask = [0, 1];
    assert!(catalog.select(&input, &mut mask, true, true));
    assert_eq!(mask, [2, 1]);
    assert!(catalog.select(&input, &mut mask, false, true));
    assert_eq!(mask, [2, 0]);
    assert!(!catalog.select(&input, &mut mask, true, true));
    assert!(!input.append(first.as_bytes()));
}

#[test]
fn last_definition_choice_does_not_wrap_to_zero() {
    let mut primary = BTreeMap::new();
    let mut choices = DefinitionChoices::default();
    let declaration = |i: u16| Definition {
        include: false,
        validators: vec![format!("example/Check{i}")],
    };
    let document = |i| BTreeMap::from([("Z".to_owned(), declaration(i))]);
    for i in 1..=255 {
        assert!(choices.merge(&mut primary, document(i)));
    }
    assert!(choices.merge(&mut primary, document(255)));
    let mut overflow = document(256);
    overflow.insert("A".to_owned(), declaration(1));
    assert!(!choices.merge(&mut primary, overflow));
    assert!(!primary.contains_key("A"));
    assert_eq!(
        choices.choice("Z", &primary["Z"], &declaration(255)),
        Some(255)
    );
    assert_eq!(choices.choice("Z", &primary["Z"], &declaration(256)), None);
}

#[test]
fn validator_overrides_only_reserve_bounds_for_new_modules() {
    let document = |min: i32| {
        format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
          <bean class="example.Bean"><field name="text">
            <constraint annotation="jakarta.validation.constraints.Size">
              <element name="min">{min}</element>
            </constraint>
          </field></bean>
          <constraint-definition annotation="jakarta.validation.constraints.Size">
            <validated-by include-existing-validators="false"><value>example.Exact</value></validated-by>
          </constraint-definition>
        </constraint-mappings>"#
        )
    };
    let catalog = || {
        let mut set = MappingSet::default();
        assert!(set.append_candidate(document(1).as_bytes()));
        set
    };
    let mut input = MappingSet::default();
    assert!(input.append(document(3).as_bytes()));
    let mut text = Vec::new();
    // Bean, field and definition. A field with just one constraint
    // has no per-rule flag. Legacy modules keep exact values.
    let mut legacy = [0; 3];
    assert!(catalog().select_factory(&catalog(), &mut legacy, 4, &mut text));
    assert_eq!(legacy, [1, 1, 1]);
    legacy.fill(0);
    assert!(!catalog().select_factory(&input, &mut legacy, 4, &mut text));
    let mut current = [0; 11];
    assert!(catalog().select_factory(&input, &mut current, 4 | VALIDATOR_BOUNDS, &mut text));
    assert_eq!(&current[..3], &[1, 1, 1]);
    assert_eq!(&current[3..7], &3_i32.to_le_bytes());
    assert_eq!(&current[7..], &i32::MAX.to_le_bytes());
    assert!(text.is_empty());
}

#[test]
fn decimal_bounds_keep_source_text_and_legacy_layout() {
    let document = |value: &str| {
        format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
        <bean class="example.Bean"><field name="price">
        <constraint annotation="jakarta.validation.constraints.DecimalMax">
        <element name="value">{value}</element></constraint>
        <constraint annotation="jakarta.validation.constraints.Min">
        <element name="value">-4294967297</element></constraint>
        </field></bean></constraint-mappings>"#
        )
    };
    let mut catalog = MappingSet::default();
    assert!(catalog.append_candidate(document("0").as_bytes()));
    let mut input = MappingSet::default();
    let value = "+1.234567890123456789000E+9";
    assert!(input.append(document(value).as_bytes()));
    let mut old = [0u8; 2 + 8 + 2];
    assert!(!catalog.select(&input, &mut old, false, true));
    assert!(catalog.select(&catalog, &mut old, false, true));
    assert_eq!(&old[2..10], &(-4294967297_i64).to_le_bytes());
    let mut mask = [0u8; 2 + 16 + 2];
    let mut text = Vec::new();
    assert!(catalog.select_factory(&input, &mut mask, 2 | 4 | 16, &mut text));
    assert_eq!(&mask[..2], &[1, 1]);
    assert_eq!(&mask[2..6], &(mask.len() as i32).to_le_bytes());
    assert_eq!(&mask[6..10], &(value.len() as i32).to_le_bytes());
    assert_eq!(&mask[10..18], &(-4294967297_i64).to_le_bytes());
    assert_eq!(&mask[18..], &[1, 1]);
    assert_eq!(text, value.as_bytes());
}

#[test]
fn factory_pattern_slot_does_not_change_legacy_selection() {
    let document = |pattern: &str| {
        format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
        <bean class="example.Bean"><field name="mail">
        <constraint annotation="jakarta.validation.constraints.Email">{pattern}</constraint>
        </field></bean></constraint-mappings>"#
        )
    };
    let mut catalog = MappingSet::default();
    assert!(catalog.append_candidate(document("").as_bytes()));
    let mut input = MappingSet::default();
    let regexp = r".*@日本\.example";
    assert!(
        input.append(document(&format!(r#"<element name="regexp">{regexp}</element>"#)).as_bytes())
    );
    let mut mask = [0u8; 10];
    let mut text = Vec::new();
    assert!(catalog.select(&catalog, &mut [0; 2], false, true));
    assert!(!catalog.select(&input, &mut [0; 2], false, true));
    assert!(catalog.select_factory(&input, &mut mask, 2 | 4 | 16 | 32, &mut text));
    assert_eq!(text, regexp.as_bytes());
    assert_eq!(&mask[2..6], &10_i32.to_le_bytes());
    assert_eq!(&mask[6..], &(regexp.len() as i32).to_le_bytes());
}

#[test]
fn decimal_inclusion_requires_module_support() {
    let document = |flag: &str| {
        let mut set = MappingSet::default();
        let xml = format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
        <bean class="example.Bean"><field name="amount">
        <constraint annotation="jakarta.validation.constraints.DecimalMin">
        <element name="value">1.000</element>{flag}</constraint>
        </field></bean></constraint-mappings>"#
        );
        assert!(set.append(xml.as_bytes()));
        set
    };
    let open = r#"<element name="inclusive">false</element>"#;
    let closed = r#"<element name="inclusive">true</element>"#;
    let legacy = 2 | 4 | 16;
    let current = legacy | 64;
    let mut mask = [0; 10];
    let mut text = Vec::new();
    assert!(!document("").select_factory(&document(open), &mut mask, legacy, &mut text));
    for (linked, supplied, expected) in [("", open, i32::MIN | 5), (open, closed, 5), (open, "", 5)]
    {
        mask.fill(0);
        assert!(document(linked).select_factory(
            &document(supplied),
            &mut mask,
            current,
            &mut text
        ));
        assert_eq!(text, b"1.000");
        assert_eq!(&mask[6..], &expected.to_le_bytes());
    }
    for (value, expected) in [
        ("TrUe", 5),
        ("FALSE", i32::MIN | 5),
        ("other", i32::MIN | 5),
    ] {
        let supplied = format!(r#"<element name="inclusive">{value}</element>"#);
        mask.fill(0);
        assert!(document(open).select_factory(&document(&supplied), &mut mask, current, &mut text));
        assert_eq!(&mask[6..], &expected.to_le_bytes());
    }
}

#[test]
fn xml_pattern_flags_keep_order_and_mask() {
    let document = |flags: &str| {
        let xml = format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
        <bean class="example.Bean"><field name="name">
        <constraint annotation="jakarta.validation.constraints.Pattern">
        <element name="regexp">X</element>{flags}</constraint>
        </field></bean></constraint-mappings>"#
        );
        let mut set = MappingSet::default();
        assert!(set.append(xml.as_bytes()));
        set
    };
    let flags = r#"<element name="flags"><value>CANON_EQ</value><value>CASE_INSENSITIVE</value><value>CANON_EQ</value></element>"#;
    let input = document(flags);
    let legacy = 2 | 4 | 32;
    let current = legacy | 128;
    let mut text = Vec::new();
    assert!(!document("").select_factory(&input, &mut [0; 10], legacy, &mut text));
    let mut mask = [0; 10];
    assert!(document("").select_factory(&input, &mut mask, current, &mut text));
    assert_eq!(&mask[2..6], &18i32.to_le_bytes());
    assert_eq!(&mask[6..], &(i32::MIN | 1).to_le_bytes());
    assert_eq!(text, [6, 1, 6, 3, 0, 0, 0, 130, b'X']);
    assert!(document(flags).select_factory(&document(""), &mut [0; 10], current, &mut text));
    assert_eq!(text, b"X");
    let invalid = document(r#"<element name="flags">LITERAL</element>"#);
    assert!(!document("").select_factory(&invalid, &mut [0; 10], current, &mut text));
}

#[test]
fn empty_site_uses_omission_only_when_annotation_handling_is_inherited() {
    let document = |body: &str| {
        format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
        <bean class="example.Input">{body}</bean></constraint-mappings>"#
        )
    };
    let mut catalog = MappingSet::default();
    let full = document(
        r#"<field name="x"><constraint annotation="jakarta.validation.constraints.NotNull"/></field>"#,
    );
    assert!(catalog.append_candidate(full.as_bytes()));
    for (body, ok) in [
        (r#"<field name="x"/>"#, true),
        (r#"<field name="x" ignore-annotations="true"/>"#, true),
        (r#"<field name="x" ignore-annotations="false"/>"#, false),
        (r#"<field name="y"/>"#, false),
        (r#"<field name="x"><valid/></field>"#, false),
    ] {
        let mut input = MappingSet::default();
        assert!(input.append(document(body).as_bytes()));
        let mut mask = [0, 1];
        assert_eq!(catalog.select(&input, &mut mask, false, true), ok, "{body}");
        if ok {
            assert_eq!(mask, [1, 0]);
        }
    }
}

#[test]
fn identical_supplied_constraints_share_a_slot_but_placeholders_do_not() {
    let size = |min| {
        format!(
            r#"<constraint annotation="jakarta.validation.constraints.Size"><element name="min">{min}</element></constraint>"#
        )
    };
    let document = |body: String| {
        format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
        <bean class="example.Input"><field name="x">{body}</field></bean>
        </constraint-mappings>"#
        )
    };
    let mut catalog = MappingSet::default();
    assert!(catalog.append_candidate(document(size(0).repeat(2)).as_bytes()));
    for repeats in [1, 5] {
        // Each factory starts with a fresh mask. Reusing an active bean
        // would exercise duplicate registration instead of deduplication.
        let mut mask = [0; 2 + 16 + 2];
        let mut input = MappingSet::default();
        let repeated = (size(7) + &size(3) + &size(7)).repeat(repeats);
        assert!(input.append(document(repeated).as_bytes()));
        assert!(catalog.select(&input, &mut mask, false, true));
        assert_eq!(&mask[2..6], &7i32.to_le_bytes());
        assert_eq!(&mask[10..14], &3i32.to_le_bytes());
        assert_eq!(&mask[18..], &[1, 1]);
    }
    let mut distinct = MappingSet::default();
    assert!(distinct.append(document(size(7) + &size(3) + &size(8)).as_bytes()));
    assert!(!catalog.select(&distinct, &mut [0; 2 + 16 + 2], false, true));
}

#[test]
fn default_packages_are_scoped_to_their_declarations() {
    let document = |package: &str, field: &str, rule: &str| {
        format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
          <default-package>{package}</default-package>
          <bean class="example.Input"><field name="{field}">{rule}</field></bean>
        </constraint-mappings>"#
        )
    };
    let simple = document(
        "jakarta.validation.constraints",
        "x",
        r#"<constraint annotation="NotNull"/>"#,
    );
    let grouped = |package| {
        document(
            package,
            "y",
            r#"<constraint annotation="jakarta.validation.constraints.NotBlank"><groups><value>Checks</value></groups></constraint>"#,
        )
    };
    let mut catalog = MappingSet::default();
    assert!(catalog.append_candidate(simple.as_bytes()));
    assert!(catalog.append_candidate(grouped("first").as_bytes()));
    for (xml, expected) in [
        (
            document(
                "other",
                "x",
                r#"<constraint annotation="jakarta.validation.constraints.NotNull"/>"#,
            ),
            true,
        ),
        (grouped("first"), true),
        (
            grouped("second").replace(">Checks<", ">first.Checks<"),
            true,
        ),
        (grouped("second"), false),
    ] {
        let mut input = MappingSet::default();
        assert!(input.append(xml.as_bytes()));
        assert_eq!(catalog.select(&input, &mut [0; 3], false, true), expected);
    }
}

#[test]
fn cross_parameter_flags_preserve_legacy_return_slots() {
    let document = |rules: &str| {
        format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
          <bean class="example.Input"><method name="check">
          <parameter type="int"/><parameter type="int"/>
          <cross-parameter>{rules}</cross-parameter>
          <return-value><constraint annotation="jakarta.validation.constraints.NotNull"/>
            <constraint annotation="jakarta.validation.constraints.NotBlank"/></return-value>
          </method></bean></constraint-mappings>"#
        )
    };
    let first = r#"<constraint annotation="example.First"/>"#;
    let second = r#"<constraint annotation="example.Second"/>"#;
    let both = document(&format!("{first}{second}"));
    let select = |xml: &str, features: i32, mask: &mut [u8]| {
        let mut catalog = MappingSet::default();
        assert!(catalog.append_candidate(both.as_bytes()));
        let mut input = MappingSet::default();
        assert!(input.append(xml.as_bytes()));
        catalog.select_factory(&input, mask, features, &mut Vec::new())
    };
    let mut legacy = [0; 4];
    assert!(select(&both, 4, &mut legacy));
    assert_eq!(legacy, [1, 1, 1, 1]);
    assert!(!select(&document(second), 4, &mut [0; 4]));
    let mut current = [0; 6];
    assert!(select(&document(second), 4 | 256, &mut current));
    assert_eq!(current, [1, 1, 0, 1, 1, 1]);
}

#[test]
fn additional_class_rules_do_not_change_active_defaults() {
    let doc = |class: &str, rule: &str| {
        format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
      <bean class="example.{class}"><class><constraint annotation="example.{rule}"/></class></bean>
    </constraint-mappings>"#
        )
    };
    let catalog = || {
        let mut linked = MappingSet::default();
        for (name, rule) in [("A", "Primary"), ("A", "Additional"), ("B", "Other")] {
            assert!(linked.append_candidate(doc(name, rule).as_bytes()));
        }
        linked
    };
    let mut input = MappingSet::default();
    assert!(input.append(doc("B", "Other").as_bytes()));
    let mut mask = [1, 0, 0, 0];
    assert!(catalog().select_factory(&input, &mut mask, 256 | 8 | 4 | 1, &mut Vec::new()));
    assert_eq!(mask, [1, 1, 1, 0]);
    let mut supplied = MappingSet::default();
    assert!(supplied.append(doc("A", "Additional").as_bytes()));
    let mut mask = [0; 4];
    assert!(catalog().select_factory(&supplied, &mut mask, 256 | 8 | 4, &mut Vec::new()));
    assert_eq!(mask, [1, 0, 0, 1]);
}

#[test]
fn class_selection_is_independent_of_field_selection() {
    let doc = |site: &str| {
        format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
            <bean class="example.Row">{site}<field name="value">
              <constraint annotation="jakarta.validation.constraints.NotNull"/>
            </field></bean></constraint-mappings>"#
        )
    };
    let class = r#"<class><constraint annotation="example.Check"/></class>"#;
    let features = 512 | 256 | 8 | 4;
    for first in ["", class] {
        let catalog = || {
            let mut linked = MappingSet::default();
            assert!(linked.append_candidate(doc(first).as_bytes()));
            assert!(linked.append_candidate(doc(class).as_bytes()));
            linked
        };
        for site in ["", "<class/>", class] {
            let mut input = MappingSet::default();
            assert!(input.append(doc(site).as_bytes()));
            let mut mask = [0; 3];
            assert!(catalog().select_factory(&input, &mut mask, features, &mut Vec::new()));
            assert_eq!(mask, [1, 1, u8::from(site == class)]);
        }
        let mut mask = [1, 1, 0];
        assert!(catalog().select_factory(
            &MappingSet::default(),
            &mut mask,
            features | 1,
            &mut Vec::new()
        ));
        assert_eq!(mask, [1, 1, u8::from(first == class)]);
    }
}

#[test]
fn unknown_mapping_targets_require_guest_error_support() {
    let document = |name: &str, member: &str| {
        let xml = format!(
            r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
          <bean class="example.{name}">{member}</bean></constraint-mappings>"#
        );
        let mut set = MappingSet::default();
        assert!(set.append(xml.as_bytes()));
        set
    };
    let catalog = document("Row", r#"<method name="apply"/>"#);
    let other = document("Other", "");
    let changed = document(
        "Row",
        r#"<method name="apply"><parameter type="int"/></method>"#,
    );
    assert_eq!(catalog.selection_failure(&other, 1024), -3);
    assert_eq!(catalog.selection_failure(&changed, 1024), -4);
    assert_eq!(catalog.selection_failure(&catalog, 1024), -2);
    for input in [&other, &changed] {
        assert_eq!(catalog.selection_failure(input, 511), -2);
    }
}

#[test]
fn duplicate_class_and_cross_rules_preserve_distinct_messages() {
    let first = r#"<constraint annotation="example.Check"><message>a</message></constraint>"#;
    let second = first.replace(">a<", ">b<");
    let xml = format!(
        r#"<constraint-mappings xmlns="https://jakarta.ee/xml/ns/validation/mapping" version="3.1">
        <bean class="example.Row"><class>{first}{first}{second}</class>
        <method name="apply"><parameter type="int"/>
          <cross-parameter>{first}{second}{first}</cross-parameter>
        </method></bean></constraint-mappings>"#
    );
    let mut input = MappingSet::default();
    assert!(input.append(xml.as_bytes()));
    for (features, count) in [(0, 3), (256, 2)] {
        input.normalize_extended_sites(features);
        let bean = input.beans.values().next().unwrap();
        assert_eq!(bean.class.as_ref().unwrap().rules.len(), count);
        let method = bean.methods.values().next().unwrap();
        assert_eq!(method.cross.as_ref().unwrap().rules.len(), count);
    }
}
