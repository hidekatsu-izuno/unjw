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

// Only built-in validators can consume the packed integer pairs. A
// constraint-definition replacement must still match its linked declaration.
#[derive(Clone, Copy)]
pub(crate) struct BoundKinds {
    size: bool,
    digits: bool,
    min: bool,
    max: bool,
}

impl BoundKinds {
    pub(crate) fn new(definitions: &BTreeMap<String, Definition>) -> Self {
        Self {
            size: !definitions.contains_key("jakarta/validation/constraints/Size"),
            min: !definitions.contains_key("jakarta/validation/constraints/Min"),
            max: !definitions.contains_key("jakarta/validation/constraints/Max"),
            digits: !definitions.contains_key("jakarta/validation/constraints/Digits"),
        }
    }
}

impl Rule {
    fn keys(&self, kinds: BoundKinds) -> Option<&'static [&'static str]> {
        match self.name.as_str() {
            "jakarta/validation/constraints/Size" if kinds.size => Some(&["min", "max"]),
            "jakarta/validation/constraints/Min" if kinds.min => Some(&["value"]),
            "jakarta/validation/constraints/Max" if kinds.max => Some(&["value"]),
            "jakarta/validation/constraints/Digits" if kinds.digits => {
                Some(&["integer", "fraction"])
            }
            _ => None,
        }
    }

    fn bounds(&self, kinds: BoundKinds) -> Option<[i32; 2]> {
        let keys = self.keys(kinds)?;
        if keys == ["value"] {
            let [Input::Text(text)] = self.attributes.get("value")?.as_slice() else {
                return None;
            };
            let n = text.trim().parse::<i64>().ok()?;
            return Some([n as i32, (n >> 32) as i32]);
        }
        let &[a, b] = keys else { return None };
        let number = |key: &str| match self.attributes.get(key).map(Vec::as_slice) {
            None if key == "min" => Some(0),
            None if key == "max" => Some(i32::MAX),
            Some([Input::Text(text)]) => text.trim().parse::<i32>().ok(),
            _ => None,
        };
        let x = number(a)?;
        let y = number(b)?;
        (x >= 0 && y >= 0 && (a != "min" || x <= y)).then_some([x, y])
    }

    fn matches_bounds(&self, other: &Self, kinds: BoundKinds) -> bool {
        if self == other {
            return true;
        }
        let Some(keys) = self.keys(kinds) else {
            return false;
        };
        self.name == other.name
            && self.bounds(kinds).is_some()
            && other.bounds(kinds).is_some()
            && self
                .attributes
                .iter()
                .filter(|(k, _)| !keys.contains(&k.as_str()))
                .eq(other
                    .attributes
                    .iter()
                    .filter(|(k, _)| !keys.contains(&k.as_str())))
    }
}

impl Site {
    // Keep the same order as declared() uses when resolving type arguments.
    // Only ordinary constraints are optional. A cascade and its conversions
    // stay together. An empty site would also change the descriptor tree.
    fn walk(
        &self,
        supplied: &Site,
        kinds: BoundKinds,
        partial: bool,
        mut visit: impl FnMut(Option<usize>, usize, Option<[i32; 2]>, Option<bool>),
    ) -> bool {
        let mut emit = |site: &Site, input: &Site, target| {
            if site.ignore != input.ignore
                || site.containers.len() != input.containers.len()
                || (site.rules.len() != input.rules.len() && (!partial || input.rules.is_empty()))
            {
                return false;
            }
            let mut selected = input.rules.iter().peekable();
            for (i, rule) in site.rules.iter().enumerate() {
                let optional = site.rules.len() > 1
                    && !matches!(
                        rule.name.as_str(),
                        "jakarta/validation/Valid" | "jakarta/validation/groups/ConvertGroup"
                    );
                let enabled = selected.peek().is_some_and(|other| {
                    std::ptr::eq(rule, *other) || rule.matches_bounds(other, kinds)
                });
                if !enabled && !(partial && optional) {
                    return false;
                }
                let value = if enabled {
                    selected.next().unwrap()
                } else {
                    rule
                };
                visit(target, i, value.bounds(kinds), optional.then_some(enabled));
            }
            selected.next().is_none()
        };
        if !emit(self, supplied, None) {
            return false;
        }
        if self.containers.is_empty() {
            return true;
        }
        let mut todo = vec![(self, supplied)];
        let mut target = 0;
        while let Some((parent, actual)) = todo.pop() {
            for ((key, child), (other, input)) in parent.containers.iter().zip(&actual.containers) {
                if key != other || !emit(child, input, Some(target)) {
                    return false;
                }
                if !child.rules.is_empty() {
                    target += 1;
                }
                if !child.containers.is_empty() {
                    todo.push((child, input));
                }
            }
        }
        true
    }

    pub(in crate::wasm) fn layout(
        &self,
        kinds: BoundKinds,
        visit: impl FnMut(Option<usize>, usize, Option<[i32; 2]>, Option<bool>),
    ) {
        let valid = self.walk(self, kinds, false, visit);
        debug_assert!(valid);
    }

    fn counts(&self, kinds: BoundKinds) -> (usize, usize) {
        let mut counts = (0, 0);
        self.layout(kinds, |_, _, pair, flag| {
            counts.0 += usize::from(pair.is_some());
            counts.1 += usize::from(flag.is_some());
        });
        counts
    }

    fn matches(&self, other: &Self, kinds: BoundKinds, partial: bool) -> bool {
        self.walk(other, kinds, partial, |_, _, _, _| {})
    }
}

#[derive(Clone, Copy)]
pub(crate) enum BoundTarget {
    Field,
    Getter,
    Parameter(usize),
    Result,
}

impl BoundTarget {
    fn site<'a>(self, bean: &'a Mapping, key: &str, choice: u8) -> Option<&'a Site> {
        fn pick<'a, T>(
            main: &'a BTreeMap<String, T>,
            variants: &'a BTreeMap<String, Vec<T>>,
            key: &str,
            choice: u8,
        ) -> Option<&'a T> {
            match choice {
                0 => None,
                1 => main.get(key),
                n => variants.get(key)?.get(n as usize - 2),
            }
        }
        match self {
            Self::Field => pick(&bean.fields, &bean.alternatives, key, choice),
            Self::Getter => pick(&bean.getters, &bean.getter_alternatives, key, choice),
            Self::Parameter(i) => pick(&bean.methods, &bean.method_alternatives, key, choice)?
                .parameters
                .get(i),
            Self::Result => pick(&bean.methods, &bean.method_alternatives, key, choice)?
                .result
                .as_ref(),
        }
    }
}

impl Mapping {
    // Reserve the maximum occupancy, independently for bounds and flags.
    pub(crate) fn visit_slots(
        &self,
        kinds: BoundKinds,
        mut visit: impl FnMut(BoundTarget, &str, usize, usize, usize),
    ) {
        let mut member = 0;
        let mut slots = |target, key: &str, member, (bounds, flags)| {
            if bounds > 0 || flags > 0 {
                visit(target, key, member, bounds, flags);
            }
        };
        let largest = |(a, b): (usize, usize), (c, d): (usize, usize)| (a.max(c), b.max(d));
        for (target, sites, alternatives) in [
            (BoundTarget::Field, &self.fields, &self.alternatives),
            (
                BoundTarget::Getter,
                &self.getters,
                &self.getter_alternatives,
            ),
        ] {
            for (key, site) in sites {
                let counts = std::iter::once(site)
                    .chain(alternatives.get(key).into_iter().flatten())
                    .map(|site| site.counts(kinds))
                    .fold((0, 0), largest);
                slots(target, key, member, counts);
                member += 1;
            }
        }
        for (key, method) in &self.methods {
            let choices = || {
                std::iter::once(method)
                    .chain(self.method_alternatives.get(key).into_iter().flatten())
            };
            for i in 0..method.parameters.len() {
                let counts = choices()
                    .filter_map(|m| m.parameters.get(i))
                    .map(|site| site.counts(kinds))
                    .fold((0, 0), largest);
                slots(BoundTarget::Parameter(i), key, member, counts);
            }
            let counts = choices()
                .filter_map(|m| m.result.as_ref())
                .map(|site| site.counts(kinds))
                .fold((0, 0), largest);
            slots(BoundTarget::Result, key, member, counts);
            member += 1;
        }
    }
}

impl Executable {
    fn matches(&self, other: &Self, kinds: BoundKinds, partial: bool) -> bool {
        self.ignore == other.ignore
            && self.cross == other.cross
            && self.parameters.len() == other.parameters.len()
            && self
                .parameters
                .iter()
                .zip(&other.parameters)
                .all(|(a, b)| a.matches(b, kinds, partial))
            && match (&self.result, &other.result) {
                (Some(a), Some(b)) => a.matches(b, kinds, partial),
                (None, None) => true,
                _ => false,
            }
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
    pub fn select(&self, input: &Self, mask: &mut [u8], active: bool, long_bounds: bool) -> bool {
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
        let mut kinds = BoundKinds::new(&self.definitions);
        // Earlier Wasm modules pack only Size and Digits. Counting a long
        // there would shift all later values or misread per-rule flags.
        if !long_bounds {
            kinds.min = false;
            kinds.max = false;
        }
        let dynamic = !values.is_empty();
        let mut bound_bytes = 0;
        let mut rule_bytes = 0;
        if dynamic {
            for linked in self.beans.values() {
                linked.visit_slots(kinds, |_, _, _, bounds, flags| {
                    bound_bytes += 8 * bounds;
                    rule_bytes += flags;
                });
            }
        }
        // Older modules have no per-rule flags. Never select a partial
        // declaration unless the compiled code can observe that selection.
        let partial = values.len() > bound_bytes;
        if values.len() != bound_bytes + if partial { rule_bytes } else { 0 } {
            return false;
        }
        let (values, flags) = values.split_at_mut(bound_bytes);
        let mut values = values.chunks_exact_mut(8);
        let mut flags = flags.iter_mut();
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
            if let Some(bean) = input.beans.get(name) {
                if mask[index] != 0
                    || !linked.compatible(bean)
                    || !select_members(
                        &mut mask[field..getters],
                        &linked.fields,
                        &linked.alternatives,
                        &bean.fields,
                        |a, b, subset| {
                            dynamic && (!subset || partial) && a.matches(b, kinds, subset)
                        },
                    )
                    || !select_members(
                        &mut mask[getters..methods],
                        &linked.getters,
                        &linked.getter_alternatives,
                        &bean.getters,
                        |a, b, subset| {
                            dynamic && (!subset || partial) && a.matches(b, kinds, subset)
                        },
                    )
                    || !select_members(
                        &mut mask[methods..end],
                        &linked.methods,
                        &linked.method_alternatives,
                        &bean.methods,
                        |a, b, subset| {
                            dynamic && (!subset || partial) && a.matches(b, kinds, subset)
                        },
                    )
                {
                    return false;
                }
                mask[index] = 1;
            }
            if dynamic {
                let mut complete = true;
                linked.visit_slots(kinds, |target, key, member, count, choices| {
                    let mut pairs = values.by_ref().take(count);
                    let mut enabled = flags.by_ref().take(choices);
                    let choice = mask[field + member];
                    if let Some(site) = target.site(linked, key, choice) {
                        let supplied = input
                            .beans
                            .get(name)
                            .and_then(|b| target.site(b, key, 1))
                            .unwrap_or(site);
                        let matched = site.walk(supplied, kinds, partial, |_, _, pair, flag| {
                            if let Some([first, second]) = pair {
                                if let Some(bytes) = pairs.next() {
                                    bytes[..4].copy_from_slice(&first.to_le_bytes());
                                    bytes[4..].copy_from_slice(&second.to_le_bytes());
                                } else {
                                    complete = false;
                                }
                            }
                            if partial && let Some(active) = flag {
                                if let Some(byte) = enabled.next() {
                                    *byte = u8::from(active);
                                } else {
                                    complete = false;
                                }
                            }
                        });
                        complete &= matched;
                    }
                    // Consume the unused space of a shorter alternative.
                    pairs.for_each(drop);
                    enabled.for_each(drop);
                });
                if !complete {
                    return false;
                }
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
    dynamic: impl Fn(&T, &T, bool) -> bool,
) -> bool {
    if input.keys().any(|key| !primary.contains_key(key)) {
        return false;
    }
    for (flag, (key, first)) in mask.iter_mut().zip(primary) {
        *flag = match input.get(key) {
            None => 0,
            Some(site) if site == first => 1,
            Some(site) => {
                let choices =
                    || std::iter::once(first).chain(alternatives.get(key).into_iter().flatten());
                let Some(id) = choices()
                    .position(|v| v == site)
                    .or_else(|| choices().position(|v| dynamic(v, site, false)))
                    .or_else(|| choices().position(|v| dynamic(v, site, true)))
                    .and_then(|i| u8::try_from(i + 1).ok())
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
