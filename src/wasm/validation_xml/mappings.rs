//! Parse classpath mapping documents without loading application classes.
//! Resolve annotation element types later, against the same classes as the validator.
use super::*;

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Mapping {
    pub package: String,
    pub ignore: bool,
    pub class: Option<Site>,
    pub sequence: Option<Vec<String>>,
    pub fields: BTreeMap<String, Site>,
    pub alternatives: BTreeMap<String, Vec<Site>>,
    pub getters: BTreeMap<String, Site>,
    pub getter_alternatives: BTreeMap<String, Vec<Site>>,
    pub method_alternatives: BTreeMap<String, Vec<Executable>>,
    pub methods: BTreeMap<String, Executable>,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Executable {
    pub ignore: bool,
    pub parameters: Vec<Site>,
    pub cross: Option<Site>,
    pub result: Option<Site>,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Site {
    pub ignore: bool,
    pub rules: Vec<Rule>,
    pub containers: BTreeMap<Option<u8>, Site>,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Rule {
    pub name: String,
    pub attributes: Attributes,
}

pub(crate) type Attributes = BTreeMap<String, Vec<Input>>;
#[derive(Clone, PartialEq)]
pub(crate) enum Input {
    Text(String),
    Annotation(Attributes),
}

pub(crate) fn qualify(package: &str, name: &str) -> String {
    if package.is_empty() || name.contains('.') {
        name.replace('.', "/")
    } else {
        format!("{package}/{name}")
    }
}

fn ignored(node: Node<'_>, default: bool) -> Option<bool> {
    match node.view().get_attribute("ignore-annotations").as_deref() {
        None => Some(default),
        Some("false" | "0") => Some(false),
        Some("true" | "1") => Some(true),
        _ => None,
    }
}

fn constraint(node: Node<'_>, ns: &str, package: &str) -> Option<Rule> {
    let name = qualify(package, &node.view().get_attribute("annotation")?);
    Some(Rule {
        name,
        attributes: read_attributes(node, ns, 0)?,
    })
}

fn read_attributes(node: Node<'_>, ns: &str, depth: usize) -> Option<Attributes> {
    if depth >= 128 {
        return None;
    }
    let mut attributes = BTreeMap::new();
    let mut next = if depth == 0 { 0 } else { 3 };
    for item in elements(node, ns)? {
        let tags = ["message", "groups", "payload", "element"];
        let tag = tags.iter().position(|s| item.has_tag_name(s))?;
        if tag < next {
            return None;
        }
        next = (tag + 1).min(3);
        let key = if tag == 3 {
            let key = item.view().get_attribute("name")?;
            if depth == 0 && tags[..3].contains(&key.as_str()) {
                return None;
            }
            key
        } else {
            tags[tag].to_owned()
        };
        let values = if tag == 0 || (tag == 3 && !item.children().any(|n| n.is_element())) {
            if item.children().any(|n| n.is_element()) {
                return None;
            }
            vec![Input::Text(
                item.view().get_content().unwrap_or_default().to_string(),
            )]
        } else {
            let mut values = vec![];
            for child in elements(item, ns)? {
                if tag == 3 && child.has_tag_name("annotation") {
                    values.push(Input::Annotation(read_attributes(child, ns, depth + 1)?));
                } else if child.has_tag_name("value") {
                    if child.children().any(|n| n.is_element()) {
                        return None;
                    }
                    values.push(Input::Text(
                        child.view().get_content().unwrap_or_default().to_string(),
                    ));
                } else {
                    return None;
                }
            }
            values
        };
        if attributes.insert(key, values).is_some() {
            return None;
        }
    }
    Some(attributes)
}

fn site(node: Node<'_>, ns: &str, package: &str, default: bool, class: bool) -> Option<Site> {
    nested_site(node, ns, package, default, class, 0)
}

fn nested_site(
    node: Node<'_>,
    ns: &str,
    package: &str,
    default: bool,
    class: bool,
    depth: usize,
) -> Option<Site> {
    // Generic signatures are bounded to this depth by the classfile reader.
    if depth >= 256 {
        return None;
    }
    let ignore = ignored(node, default)?;
    let mut containers = BTreeMap::new();
    let mut rules = vec![];
    let mut next = if class { 3 } else { 0 };
    for (pos, item) in elements(node, ns)?.into_iter().enumerate() {
        if pos == 0 && node.has_tag_name("class") && item.has_tag_name("group-sequence") {
            // Parsed on the bean, independently of its class constraints.
            continue;
        }
        if item.has_tag_name("constraint") {
            next = 3;
            rules.push(constraint(item, ns, package)?);
        } else if next <= 2 && item.has_tag_name("container-element-type") {
            next = 2;
            let key = item
                .view()
                .get_attribute("type-argument-index")
                .map(|n| n.parse())
                .transpose()
                .ok()?;
            let child = nested_site(item, ns, package, ignore, false, depth + 1)?;
            if containers.insert(key, child).is_some() {
                return None;
            }
        } else if next == 0 && item.has_tag_name("valid") && value(item)?.is_empty() {
            next = 1;
            rules.push(Rule {
                name: "jakarta/validation/Valid".into(),
                attributes: BTreeMap::new(),
            });
        } else if next <= 1 && item.has_tag_name("convert-group") && value(item)?.is_empty() {
            next = 1;
            let mut attributes = BTreeMap::from([(
                "to".into(),
                vec![Input::Text(item.view().get_attribute("to")?)],
            )]);
            if let Some(from) = item.view().get_attribute("from") {
                attributes.insert("from".into(), vec![Input::Text(from)]);
            }
            rules.push(Rule {
                name: "jakarta/validation/groups/ConvertGroup".into(),
                attributes,
            });
        } else {
            return None;
        }
    }
    Some(Site {
        ignore,
        rules,
        containers,
    })
}

fn parameter_type(package: &str, raw: &str) -> Option<String> {
    let mut ty = raw.trim();
    let mut descriptor = String::new();
    while let Some(element) = ty.strip_suffix("[]") {
        descriptor.push('[');
        ty = element;
    }
    descriptor.push_str(match ty {
        "byte" => "B",
        "char" => "C",
        "double" => "D",
        "float" => "F",
        "int" => "I",
        "long" => "J",
        "short" => "S",
        "boolean" => "Z",
        "" | "void" => return None,
        _ if ty.starts_with('[') => return Some(ty.replace('.', "/")),
        _ => return Some(format!("{descriptor}L{};", qualify(package, ty))),
    });
    Some(descriptor)
}

fn executable(node: Node<'_>, ns: &str, bean: &mut Mapping) -> Option<()> {
    let mut key = if node.has_tag_name("constructor") {
        "<init>".to_string()
    } else {
        node.view().get_attribute("name")?
    };
    key.push('(');
    let ignore = ignored(node, bean.ignore)?;
    let mut method = Executable {
        ignore,
        parameters: vec![],
        cross: None,
        result: None,
    };
    for child in elements(node, ns)? {
        if child.has_tag_name("parameter") && method.cross.is_none() && method.result.is_none() {
            key.push_str(&parameter_type(
                &bean.package,
                &child.view().get_attribute("type")?,
            )?);
            method
                .parameters
                .push(site(child, ns, &bean.package, ignore, false)?);
        } else if child.has_tag_name("cross-parameter")
            && method.cross.is_none()
            && method.result.is_none()
        {
            method.cross = Some(site(child, ns, &bean.package, ignore, true)?);
        } else if child.has_tag_name("return-value") && method.result.is_none() {
            method.result = Some(site(child, ns, &bean.package, ignore, false)?);
        } else {
            return None;
        }
    }
    key.push(')');
    if bean.methods.insert(key, method).is_some() {
        return None;
    }
    Some(())
}

#[derive(Clone, PartialEq)]
pub(crate) struct Definition {
    pub include: bool,
    pub validators: Vec<String>,
}

fn definition(node: Node<'_>, ns: &str, package: &str) -> Option<Definition> {
    let children = elements(node, ns)?;
    let [validated] = children.as_slice() else {
        return None;
    };
    if !validated.has_tag_name("validated-by") {
        return None;
    }
    let include = match validated
        .view()
        .get_attribute("include-existing-validators")
        .as_deref()
    {
        None | Some("true" | "1") => true,
        Some("false" | "0") => false,
        _ => return None,
    };
    let mut validators = vec![];
    for item in elements(*validated, ns)? {
        if !item.has_tag_name("value") {
            return None;
        }
        validators.push(qualify(package, &value(item)?));
    }
    Some(Definition {
        include,
        validators,
    })
}

pub(in crate::wasm) fn parse(
    xml: &str,
    beans: &mut BTreeMap<String, Mapping>,
    definitions: &mut BTreeMap<String, Definition>,
) -> Option<()> {
    let doc = Document::parse(xml).ok()?;
    let root = doc.root_element();
    if !root.has_tag_name("constraint-mappings") {
        return None;
    }
    let ns = root.view().get_namespace_uri()?;
    match (ns.as_str(), root.view().get_attribute("version")?.trim()) {
        ("https://jakarta.ee/xml/ns/validation/mapping", "3.0" | "3.1")
        | ("http://xmlns.jcp.org/xml/ns/validation/mapping", "2.0") => {}
        _ => return None,
    }
    let mut package = String::new();
    let mut definitions_started = false;
    for (i, node) in elements(root, &ns)?.into_iter().enumerate() {
        if i == 0 && node.has_tag_name("default-package") {
            package = value(node)?.replace('.', "/");
            continue;
        }
        if node.has_tag_name("constraint-definition") {
            definitions_started = true;
            let name = qualify(&package, &node.view().get_attribute("annotation")?);
            if definitions
                .insert(name, definition(node, &ns, &package)?)
                .is_some()
            {
                return None;
            }
            continue;
        }
        if definitions_started || !node.has_tag_name("bean") {
            return None;
        }
        let name = qualify(&package, &node.view().get_attribute("class")?);
        let mut bean = Mapping {
            package: package.clone(),
            ignore: ignored(node, true)?,
            ..Default::default()
        };
        let mut last = 0;
        for (pos, item) in elements(node, &ns)?.into_iter().enumerate() {
            let tag = ["class", "field", "getter", "constructor", "method"]
                .iter()
                .position(|name| item.has_tag_name(name))?;
            if tag < last {
                return None;
            }
            last = tag;
            if tag >= 3 {
                executable(item, &ns, &mut bean)?;
                continue;
            }
            if pos == 0 && item.has_tag_name("class") {
                if let Some(seq) = elements(item, &ns)?.first()
                    && seq.has_tag_name("group-sequence")
                {
                    let mut order = Vec::new();
                    for group in elements(*seq, &ns)? {
                        if !group.has_tag_name("value") {
                            return None;
                        }
                        order.push(qualify(&package, &value(group)?));
                    }
                    bean.sequence = Some(order);
                }
                bean.class = Some(site(item, &ns, &package, bean.ignore, true)?);
                continue;
            }
            let member = item.view().get_attribute("name")?;
            let entry = site(item, &ns, &package, bean.ignore, false)?;
            let sites = if item.has_tag_name("field") && bean.getters.is_empty() {
                &mut bean.fields
            } else if item.has_tag_name("getter") {
                &mut bean.getters
            } else {
                return None;
            };
            if sites.insert(member, entry).is_some() {
                return None;
            }
        }
        if beans.insert(name, bean).is_some() {
            return None;
        }
    }
    Some(())
}

pub(super) fn read<R: Read + Seek>(
    archive: &mut BinaryArchive<R>,
    paths: &BTreeSet<String>,
    definitions: &mut BTreeMap<String, Definition>,
) -> Result<Option<BTreeMap<String, Mapping>>> {
    let mut beans = BTreeMap::new();
    let mut resources = archive.resource_names();
    for path in paths {
        let key: Vec<_> = path.trim_start_matches('/').encode_utf16().collect();
        let Some(resource) = resources.remove(&key) else {
            return Ok(None);
        };
        let [entry] = resource.entries.as_slice() else {
            return Ok(None);
        };
        let bytes = archive.read_resource(*entry)?.0;
        if std::str::from_utf8(&bytes)
            .ok()
            .and_then(|xml| parse(xml, &mut beans, definitions))
            .is_none()
        {
            return Ok(None);
        }
    }
    Ok(Some(beans))
}

/// Accumulate exactly the same declarations as the link-time parser. The
/// caller discards the entire batch on failure, including duplicate beans.
#[derive(Default, PartialEq)]
pub struct MappingSet {
    beans: BTreeMap<String, Mapping>,
    definitions: BTreeMap<String, Definition>,
}

impl Site {
    // Only substitute integer bounds. All other rules, groups, annotation
    // policy and nested declarations must keep their linked meaning.
    pub(in crate::wasm) fn size_bounds(&self) -> Option<[i32; 2]> {
        let mut rules = self
            .rules
            .iter()
            .filter(|r| r.name == "jakarta/validation/constraints/Size");
        let size = rules.next()?;
        if rules.next().is_some() {
            return None;
        }
        let number = |key: &str, default| match size.attributes.get(key).map(Vec::as_slice) {
            None => Some(default),
            Some([Input::Text(text)]) => text.trim().parse::<i32>().ok(),
            _ => None,
        };
        let min = number("min", 0)?;
        let max = number("max", i32::MAX)?;
        (0 <= min && min <= max).then_some([min, max])
    }

    fn with_other_bounds(&self, other: &Self) -> bool {
        let fixed = |k: &str| !matches!(k, "min" | "max");
        self.ignore == other.ignore
            && self.containers == other.containers
            && self.rules.len() == other.rules.len()
            && self.rules.iter().zip(&other.rules).all(|(a, b)| {
                a == b
                    || (a.name == "jakarta/validation/constraints/Size"
                        && b.name == a.name
                        && a.attributes
                            .iter()
                            .filter(|(k, _)| fixed(k))
                            .eq(b.attributes.iter().filter(|(k, _)| fixed(k))))
            })
    }
}

impl MappingSet {
    pub fn append(&mut self, bytes: &[u8]) -> bool {
        std::str::from_utf8(bytes)
            .ok()
            .and_then(|xml| parse(xml, &mut self.beans, &mut self.definitions))
            .is_some()
    }

    // Candidate resources are independent documents. A caller's actual
    // streams still use append(), which rejects any duplicate bean.
    pub fn append_candidate(&mut self, bytes: &[u8]) -> bool {
        let mut document = Self::default();
        if !document.append(bytes) {
            return false;
        }
        for (key, value) in document.definitions {
            if self.definitions.insert(key, value).is_some() {
                return false;
            }
        }
        for (name, bean) in document.beans {
            if let Some(base) = self.beans.get_mut(&name) {
                if !base.compatible(&bean) {
                    return false;
                }
                base.extend_members(bean);
            } else {
                self.beans.insert(name, bean);
            }
        }
        true
    }

    // Byte positions follow the same sorted binary names as the linker.
    // The mask is local to a factory under construction.
    pub fn select(&self, input: &Self, mask: &mut [u8], active: bool) -> bool {
        // A definition applies across beans. Its flag follows the member
        // choices and is keyed by the annotation's binary name.
        let fixed = self.beans.len()
            + self.definitions.len()
            + self
                .beans
                .values()
                .map(|b| b.fields.len() + b.getters.len() + b.methods.len())
                .sum::<usize>();
        if mask.len() < fixed {
            return false;
        }
        let (mask, values) = mask.split_at_mut(fixed);
        let sizes = !values.is_empty()
            && !self
                .definitions
                .contains_key("jakarta/validation/constraints/Size");
        if values.len() % 8 != 0 {
            return false;
        }
        let mut values = values.chunks_exact_mut(8);
        let Some(split) = mask.len().checked_sub(self.definitions.len()) else {
            return false;
        };
        let (mask, definitions) = mask.split_at_mut(split);
        if (active && !input.definitions.is_empty())
            || input
                .definitions
                .iter()
                .any(|(name, def)| self.definitions.get(name) != Some(def))
            || mask.len() < self.beans.len()
            || input
                .beans
                .keys()
                .any(|name| !self.beans.contains_key(name))
        {
            return false;
        }
        if !active {
            for (flag, name) in definitions.iter_mut().zip(self.definitions.keys()) {
                *flag = u8::from(input.definitions.contains_key(name));
            }
        }
        let mut field = self.beans.len();
        for (index, (name, linked)) in self.beans.iter().enumerate() {
            let getters = field + linked.fields.len();
            let methods = getters + linked.getters.len();
            let end = methods + linked.methods.len();
            if end > mask.len() {
                return false;
            }
            if sizes {
                for (key, site) in &linked.fields {
                    if let Some(default) = site.size_bounds() {
                        let Some(bytes) = values.next() else {
                            return false;
                        };
                        let [min, max] = input
                            .beans
                            .get(name)
                            .and_then(|b| b.fields.get(key))
                            .and_then(Site::size_bounds)
                            .unwrap_or(default);
                        bytes[..4].copy_from_slice(&min.to_le_bytes());
                        bytes[4..].copy_from_slice(&max.to_le_bytes());
                    }
                }
            }
            if let Some(bean) = input.beans.get(name) {
                if mask[index] != 0
                    || !linked.compatible(bean)
                    || !select_members(
                        &mut mask[field..getters],
                        &linked.fields,
                        &linked.alternatives,
                        &bean.fields,
                        |a, b| {
                            sizes
                                && a.size_bounds().is_some()
                                && b.size_bounds().is_some()
                                && a.with_other_bounds(b)
                        },
                    )
                    || !select_members(
                        &mut mask[getters..methods],
                        &linked.getters,
                        &linked.getter_alternatives,
                        &bean.getters,
                        |_, _| false,
                    )
                    || !select_members(
                        &mut mask[methods..end],
                        &linked.methods,
                        &linked.method_alternatives,
                        &bean.methods,
                        |_, _| false,
                    )
                {
                    return false;
                }
                mask[index] = 1;
            }
            field = end;
        }
        field == mask.len() && values.next().is_none()
    }

    pub fn is_empty(&self) -> bool {
        self.beans.is_empty() && self.definitions.is_empty()
    }
}

// Each member has its own byte. Zero omits the XML declaration, one
// selects the first declaration, and subsequent values select alternatives.
fn select_members<T: PartialEq>(
    mask: &mut [u8],
    primary: &BTreeMap<String, T>,
    alternatives: &BTreeMap<String, Vec<T>>,
    input: &BTreeMap<String, T>,
    dynamic: impl Fn(&T, &T) -> bool,
) -> bool {
    if input.keys().any(|key| !primary.contains_key(key)) {
        return false;
    }
    for (flag, (key, first)) in mask.iter_mut().zip(primary) {
        *flag = match input.get(key) {
            None => 0,
            Some(site) if site == first => 1,
            Some(site) => {
                let Some(id) = alternatives
                    .get(key)
                    .and_then(|variants| variants.iter().position(|v| v == site))
                    .and_then(|i| u8::try_from(i + 2).ok())
                    .or_else(|| dynamic(first, site).then_some(1))
                else {
                    return false;
                };
                id
            }
        };
    }
    true
}

fn extend<T: PartialEq>(
    primary: &mut BTreeMap<String, T>,
    alternatives: &mut BTreeMap<String, Vec<T>>,
    input: BTreeMap<String, T>,
) {
    for (key, site) in input {
        if let Some(first) = primary.get(&key) {
            if *first != site {
                let variants = alternatives.entry(key).or_default();
                if !variants.contains(&site) {
                    variants.push(site);
                }
            }
        } else {
            primary.insert(key, site);
        }
    }
}

impl Mapping {
    pub(in crate::wasm) fn compatible(&self, input: &Self) -> bool {
        self.ignore == input.ignore
            && self.package == input.package
            && self.class == input.class
            && self.sequence == input.sequence
    }

    pub(in crate::wasm) fn extend_members(&mut self, input: Self) {
        extend(&mut self.fields, &mut self.alternatives, input.fields);
        extend(
            &mut self.getters,
            &mut self.getter_alternatives,
            input.getters,
        );
        extend(
            &mut self.methods,
            &mut self.method_alternatives,
            input.methods,
        );
    }
}
