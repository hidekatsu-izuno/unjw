//! Build-time Jakarta Validation configuration for REST and validator factories.
use crate::java::binary_archive::BinaryArchive;
use crate::wasm::deployment_xml::{Document, Node};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek};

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

impl Settings {
    fn parse(xml: &str) -> Option<Self> {
        let doc = Document::parse(xml).ok()?;
        let root = doc.root_element();
        if !root.has_tag_name("validation-config") {
            return None;
        }
        let ns = root.view().get_namespace_uri()?;
        let version = root.view().get_attribute("version")?;
        match (ns.as_str(), version.trim()) {
            ("https://jakarta.ee/xml/ns/validation/configuration", "3.0" | "3.1")
            | ("http://xmlns.jcp.org/xml/ns/validation/configuration", "2.0") => {}
            _ => return None,
        }
        let mut spec = Self::default();
        let mut next = 0;
        for child in elements(root, &ns)? {
            let tag = TAGS.iter().position(|name| child.has_tag_name(name))?;
            if tag < next {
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
    let mut settings = std::str::from_utf8(&bytes).ok().and_then(Settings::parse);
    if let Some(spec) = &mut settings
        && !spec.mappings.is_empty()
    {
        spec.beans = mappings::read(archive, &spec.mappings, &mut spec.definitions)?;
    }
    Ok(settings)
}
