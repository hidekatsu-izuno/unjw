//! Build-time Jakarta Validation configuration for REST and validator factories.
use crate::java::binary_archive::BinaryArchive;
use crate::wasm::deployment_xml::{Document, Node};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek};

pub(super) mod execution;
pub(super) mod mappings;

pub(super) const PATH: &str = "META-INF/validation.xml";
const TAGS: [&str; 10] = [
    "default-provider",
    "message-interpolator",
    "traversable-resolver",
    "constraint-validator-factory",
    "parameter-name-provider",
    "clock-provider",
    "value-extractor",
    "executable-validation",
    "constraint-mapping",
    "property",
];
const TYPES: [&str; 3] = ["CONSTRUCTORS", "NON_GETTER_METHODS", "GETTER_METHODS"];

#[derive(Default)]
pub(super) struct MappingCatalog {
    pub scalars: mappings::scalars::Scalars,
    pub positions: BTreeMap<String, (i32, bool)>,
    pub fields: BTreeMap<String, BTreeMap<String, (i32, bool)>>,
    pub getters: BTreeMap<String, BTreeMap<String, (i32, bool)>>,
    pub methods: BTreeMap<String, BTreeMap<String, (i32, bool)>>,
    pub annotation_suppressed: BTreeSet<String>,
    pub member_defaults: Vec<bool>,
    pub definition_defaults: Vec<bool>,
    pub definition_choices: mappings::DefinitionChoices,
    pub bound_offsets: BTreeMap<String, Vec<(mappings::BoundTarget, String, i32, i32)>>,
    pub additional_class_flags: BTreeSet<i32>,
    pub rule_bytes: usize,
    pub bound_bytes: usize,
    pub additional: Settings,
    pub literals: Vec<String>,
}

pub(super) struct Settings {
    pub(super) services: [Option<String>; 6],
    pub(super) extractors: BTreeSet<String>,
    pub(super) enabled: bool,
    pub(super) types: BTreeSet<&'static str>,
    pub(super) definitions: BTreeMap<String, mappings::Definition>,
    pub(super) beans: Option<BTreeMap<String, mappings::Mapping>>,
    pub(super) mappings: BTreeSet<String>,
    pub(super) properties: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            services: Default::default(),
            extractors: BTreeSet::new(),
            enabled: true,
            types: BTreeSet::from([TYPES[0], TYPES[1]]),
            definitions: BTreeMap::new(),
            beans: Some(BTreeMap::new()),
            mappings: BTreeSet::new(),
            properties: BTreeMap::new(),
        }
    }
}

fn value(node: Node<'_>) -> Option<String> {
    if node.children().any(|n| n.is_element()) {
        return None;
    }
    Some(
        node.view()
            .get_content()
            .unwrap_or_default()
            .trim()
            .to_owned(),
    )
}

fn elements<'a>(node: Node<'a>, ns: &str) -> Option<Vec<Node<'a>>> {
    let mut result = vec![];
    for child in node.children() {
        if child.is_element() {
            if child.view().get_namespace_uri().as_deref() != Some(ns) {
                return None;
            }
            result.push(child);
        } else if child.is_text() && !value(child)?.is_empty() {
            return None;
        }
    }
    Some(result)
}

// Validation 3.1 §§9.1.4 and 9.2. Version 1.0 predates the version
// attribute. Later descriptors must pair their version with their namespace.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Schema {
    V10,
    V11,
    Modern,
}

fn schema(ns: &str, kind: &str, version: Option<&str>) -> Option<Schema> {
    let (base, suffix) = ns.rsplit_once('/')?;
    if suffix != kind {
        return None;
    }
    match (base, version.map(str::trim)) {
        ("http://jboss.org/xml/ns/javax/validation", None) => Some(Schema::V10),
        ("http://jboss.org/xml/ns/javax/validation", Some("1.1")) => Some(Schema::V11),
        ("http://xmlns.jcp.org/xml/ns/validation", Some("2.0"))
        | ("https://jakarta.ee/xml/ns/validation", Some("3.0" | "3.1")) => Some(Schema::Modern),
        _ => None,
    }
}

impl Settings {
    fn parse(xml: &str) -> Option<Self> {
        let doc = Document::parse(xml).ok()?;
        let root = doc.root_element();
        if !root.has_tag_name("validation-config") {
            return None;
        }
        let ns = root.view().get_namespace_uri()?;
        let version = schema(
            &ns,
            "configuration",
            root.view().get_attribute("version").as_deref(),
        )?;
        let mut spec = Self::default();
        let mut next = 0;
        for child in elements(root, &ns)? {
            let tag = TAGS.iter().position(|name| child.has_tag_name(name))?;
            if tag < next
                || (version == Schema::V10 && (4..=7).contains(&tag))
                || (version == Schema::V11 && matches!(tag, 5 | 6))
            {
                return None;
            }
            next = tag + usize::from(!matches!(tag, 6 | 8 | 9));
            match tag {
                0..=5 => spec.services[tag] = Some(value(child)?),
                6 => {
                    spec.extractors.insert(value(child)?);
                }
                7 => spec.executable(child, &ns)?,
                8 => {
                    spec.mappings.insert(value(child)?);
                }
                9 => {
                    spec.properties
                        .insert(child.view().get_attribute("name")?, value(child)?);
                }
                _ => unreachable!(),
            }
        }
        Some(spec)
    }
    fn executable(&mut self, node: Node<'_>, ns: &str) -> Option<()> {
        self.enabled = match node.view().get_attribute("enabled").as_deref() {
            None | Some("true" | "1") => true,
            Some("false" | "0") => false,
            _ => return None,
        };
        let children = elements(node, ns)?;
        if children.is_empty() {
            return Some(());
        }
        if children.len() != 1 || !children[0].has_tag_name("default-validated-executable-types") {
            return None;
        }
        let types = elements(children[0], ns)?;
        if types.is_empty() {
            return None;
        }
        self.types.clear();
        let mut all = false;
        for ty in types {
            if !ty.has_tag_name("executable-type") {
                return None;
            }
            match value(ty)?.as_str() {
                "ALL" => all = true,
                "NONE" => (),
                name => {
                    self.types.insert(*TYPES.iter().find(|t| **t == name)?);
                }
            }
        }
        if all {
            self.types.extend(TYPES);
        }
        Some(())
    }
}

// Use the same byte interpretation for discovery and factory creation.
// A malformed sequence must not become a replacement character in a rule.
pub(super) fn decode_descriptor(bytes: &[u8], release: u16) -> Option<std::borrow::Cow<'_, str>> {
    use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE};
    let (encoding, skip) = Encoding::for_bom(bytes).unwrap_or_else(|| match bytes {
        [0, b'<', 0, b'?', ..] => (UTF_16BE, 0),
        [b'<', 0, b'?', 0, ..] => (UTF_16LE, 0),
        _ => (UTF_8, 0),
    });
    let bytes = &bytes[skip..];
    // Only UTF-16 requires decoding before looking at the declaration.
    let wide = if encoding != UTF_8 {
        Some(encoding.decode_without_bom_handling_and_without_replacement(bytes)?)
    } else {
        None
    };
    let header = wide.as_deref().map_or(bytes, str::as_bytes);
    if header.starts_with(b"<?xml") && header.get(5).is_some_and(u8::is_ascii_whitespace) {
        let end = header.windows(2).position(|w| w == b"?>")? + 2;
        if let Some(label) = super::deployment_xml::declaration_label(&header[..end]).ok()? {
            let declared = encoding_rs::java::for_label(label.as_bytes(), release)?;
            if wide.is_some() {
                if declared.name() != "UTF-16" && declared.name() != encoding.name() {
                    return None;
                }
            } else {
                if (skip != 0 && declared != UTF_8)
                    || declared.name().contains("UTF-16")
                    || declared.name().contains("UTF-32")
                {
                    return None;
                }
                return declared.decode_without_bom_handling_and_without_replacement(bytes);
            }
        }
    }
    wide.or_else(|| UTF_8.decode_without_bom_handling_and_without_replacement(bytes))
}

#[test]
fn descriptor_encodings() {
    fn decode_descriptor(bytes: &[u8]) -> Option<std::borrow::Cow<'_, str>> {
        super::validation_xml::decode_descriptor(bytes, 25)
    }
    let sjis = b"<?xml version='1.0' encoding='Shift_JIS'?><a>\x93\xfa\x96\x7b</a>";
    assert!(decode_descriptor(sjis).unwrap().contains("日本"));
    let text = "<?xml version=\"1.0\"?><message>日本語🌐</message>";
    assert!(matches!(
        decode_descriptor(text.as_bytes()),
        Some(std::borrow::Cow::Borrowed(_))
    ));
    for little in [true, false] {
        let mut bytes = Vec::new();
        for unit in text.encode_utf16() {
            bytes.extend(if little {
                unit.to_le_bytes()
            } else {
                unit.to_be_bytes()
            });
        }
        assert_eq!(decode_descriptor(&bytes).as_deref(), Some(text));
        let mut marked = if little {
            vec![0xff, 0xfe]
        } else {
            vec![0xfe, 0xff]
        };
        marked.extend(bytes);
        assert_eq!(decode_descriptor(&marked).as_deref(), Some(text));
        marked.pop();
        assert!(decode_descriptor(&marked).is_none());
    }
    assert!(decode_descriptor(b"\xfe\xff\xd8\x00").is_none());
    assert!(decode_descriptor(b"<\xff>").is_none());
    for (label, accepted) in [
        ("UTF-8", [true, false, false]),
        ("UTF-16", [false, true, true]),
        ("UTF-16BE", [false, true, false]),
        ("UTF-16LE", [false, false, true]),
    ] {
        let doc = format!("<?xml version='1.0' encoding='{label}'?><a/>");
        let be: Vec<_> = doc.encode_utf16().flat_map(u16::to_be_bytes).collect();
        let le: Vec<_> = doc.encode_utf16().flat_map(u16::to_le_bytes).collect();
        for (bytes, valid) in [doc.as_bytes(), &be, &le].into_iter().zip(accepted) {
            assert_eq!(decode_descriptor(bytes).is_some(), valid, "{label}");
        }
    }
}

// Invalid XML is reported when the Java application asks to use it.
// ignoreXmlConfiguration() must still be able to create a factory.
pub(super) fn read<R: Read + Seek>(archive: &mut BinaryArchive<R>) -> Result<Option<Settings>> {
    if !archive.has_classpath_resource(PATH) {
        return Ok(Some(Settings::default()));
    }
    let path: Vec<_> = PATH.encode_utf16().collect();
    let Some(resources) = archive.resource_names().remove(&path) else {
        return Ok(None);
    };
    let [entry] = resources.entries.as_slice() else {
        return Ok(None);
    };
    let bytes = archive.read_resource(*entry)?.0;
    let mut settings = decode_descriptor(&bytes, archive.target_release())
        .as_deref()
        .and_then(Settings::parse);
    if let Some(spec) = &mut settings
        && !spec.mappings.is_empty()
    {
        spec.beans = mappings::read(archive, &spec.mappings, &mut spec.definitions)?;
    }
    Ok(settings)
}

#[test]
fn legacy_descriptors_keep_their_schema_boundaries() {
    let config = |attrs: &str, body: &str| {
        Settings::parse(&format!(
        r#"<validation-config xmlns="http://jboss.org/xml/ns/javax/validation/configuration" {attrs}>{body}</validation-config>"#
    )).is_some()
    };
    assert!(config(
        "",
        "<constraint-mapping>rules.xml</constraint-mapping>"
    ));
    assert!(!config("", "<executable-validation/>"));
    assert!(config("version='1.1'", "<executable-validation/>"));
    assert!(!config(
        "version='1.1'",
        "<clock-provider>Clock</clock-provider>"
    ));
    assert!(!config("version='2.0'", ""));
    let mapping = |attrs: &str, body: &str| {
        mappings::MappingSet::default().append(format!(
        r#"<constraint-mappings xmlns="http://jboss.org/xml/ns/javax/validation/mapping" {attrs}><bean class="example.Bean">{body}</bean></constraint-mappings>"#
    ).as_bytes())
    };
    assert!(mapping("", "<field name='x'><valid/></field>"));
    let method = "<method name='foo'><return-value><valid/></return-value></method>";
    assert!(!mapping("", method));
    assert!(mapping("version='1.1'", method));
    assert!(!mapping(
        "version='1.1'",
        "<field name='x'><container-element-type><valid/></container-element-type></field>"
    ));
    assert!(!mapping(
        "version='1.1'",
        "<field name='x'><convert-group to='Next'/></field>"
    ));
    assert!(!mapping("version='3.1'", method));
    assert!(
        schema(
            "https://jakarta.ee/xml/ns/validation/mapping",
            "mapping",
            None
        )
        .is_none()
    );
}
