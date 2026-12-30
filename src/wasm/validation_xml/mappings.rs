//! Parse classpath mapping documents without loading application classes.
//! Resolve annotation element types later, against the same classes as the validator.
use super::*;
mod combine;
pub(crate) mod scalars;
pub use scalars::CUSTOM_SCALARS;
use scalars::Scalars;
#[cfg(test)]
mod definition_tests;

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Mapping {
    pub ignore: bool,
    pub class: Option<Site>,
    pub class_primary: Option<usize>,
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
    class_site: bool,
    pub ignore: bool,
    pub rules: Vec<Rule>,
    pub containers: BTreeMap<Option<u8>, Site>,
}

#[derive(Clone, PartialEq)]
pub(crate) struct Rule {
    pub name: String,
    // Only unresolved Class-valued attributes need the source document's
    // package. Two mappings for the same bean may use different defaults.
    pub package: Box<str>,
    pub attributes: Attributes,
}

pub(crate) type Attributes = BTreeMap<String, Vec<Input>>;
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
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

// Groups, payload and conversion targets are always class names. Resolve
// these before matching declarations so that a fully qualified reference
// can also select an equivalent declaration using a default package.
// Keep dotted names for the Java attribute binder.
fn class_attribute(package: &str, raw: &str) -> String {
    let name = raw.trim();
    if package.is_empty() || name.contains('.') {
        name.to_owned()
    } else {
        format!("{}.{name}", package.replace('/', "."))
    }
}

fn constraint(node: Node<'_>, ns: &str, package: &str) -> Option<Rule> {
    let name = qualify(package, &node.view().get_attribute("annotation")?);
    let standard = name.starts_with("jakarta/validation/constraints/");
    let mut attributes = read_attributes(node, ns, 0, !standard)?;
    let mut needs_package = false;
    for (key, values) in &mut attributes {
        match key.as_str() {
            "groups" | "payload" => {
                for value in values {
                    let Input::Text(text) = value else {
                        return None;
                    };
                    if text.trim() != text || (!package.is_empty() && !text.contains('.')) {
                        *text = class_attribute(package, text);
                    }
                }
            }
            "message" => {}
            _ => needs_package |= !standard,
        }
    }
    Some(Rule {
        name,
        package: if needs_package {
            package.into()
        } else {
            Box::default()
        },
        attributes,
    })
}

fn read_attributes(node: Node<'_>, ns: &str, depth: usize, custom: bool) -> Option<Attributes> {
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
            let value = item.view().get_content().unwrap_or_default().to_string();
            // An empty element represents zero array entries. A <value/>
            // child, on the other hand, is one explicit empty string.
            if tag == 3 && custom && value.is_empty() {
                Vec::new()
            } else {
                vec![Input::Text(value)]
            }
        } else {
            let mut values = vec![];
            for child in elements(item, ns)? {
                if tag == 3 && child.has_tag_name("annotation") {
                    values.push(Input::Annotation(read_attributes(
                        child,
                        ns,
                        depth + 1,
                        true,
                    )?));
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
            if ns == "http://jboss.org/xml/ns/javax/validation/mapping" {
                return None;
            }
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
                package: Box::default(),
                attributes: BTreeMap::new(),
            });
        } else if next <= 1 && item.has_tag_name("convert-group") && value(item)?.is_empty() {
            next = 1;
            let mut attributes = BTreeMap::from([(
                "to".into(),
                vec![Input::Text(class_attribute(
                    package,
                    &item.view().get_attribute("to")?,
                ))],
            )]);
            if let Some(from) = item.view().get_attribute("from") {
                attributes.insert(
                    "from".into(),
                    vec![Input::Text(class_attribute(package, &from))],
                );
            } else if ns == "http://jboss.org/xml/ns/javax/validation/mapping" {
                return None;
            }
            rules.push(Rule {
                name: "jakarta/validation/groups/ConvertGroup".into(),
                package: Box::default(),
                attributes,
            });
        } else {
            return None;
        }
    }
    Some(Site {
        class_site: node.has_tag_name("class"),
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

fn executable(node: Node<'_>, ns: &str, package: &str, bean: &mut Mapping) -> Option<()> {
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
                package,
                &child.view().get_attribute("type")?,
            )?);
            method
                .parameters
                .push(site(child, ns, package, ignore, false)?);
        } else if child.has_tag_name("cross-parameter")
            && method.cross.is_none()
            && method.result.is_none()
        {
            method.cross = Some(site(child, ns, package, ignore, true)?);
        } else if child.has_tag_name("return-value") && method.result.is_none() {
            method.result = Some(site(child, ns, package, ignore, false)?);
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
    parse_document(xml, beans, definitions, false)
}

fn parse_document(
    xml: &str,
    beans: &mut BTreeMap<String, Mapping>,
    definitions: &mut BTreeMap<String, Definition>,
    supplied: bool,
) -> Option<()> {
    let doc = Document::parse(xml).ok()?;
    let root = doc.root_element();
    if !root.has_tag_name("constraint-mappings") {
        return None;
    }
    let ns = root.view().get_namespace_uri()?;
    let version = schema(
        &ns,
        "mapping",
        root.view().get_attribute("version").as_deref(),
    )?;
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
            ignore: ignored(node, true)?,
            ..Default::default()
        };
        let mut last = 0;
        for (pos, item) in elements(node, &ns)?.into_iter().enumerate() {
            let tag = ["class", "field", "getter", "constructor", "method"]
                .iter()
                .position(|name| item.has_tag_name(name))?;
            if tag < last || (version == Schema::V10 && tag >= 3) {
                return None;
            }
            last = tag;
            if tag >= 3 {
                executable(item, &ns, &package, &mut bean)?;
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
            if version == Schema::V10
                && entry
                    .rules
                    .iter()
                    .any(|r| r.name == "jakarta/validation/groups/ConvertGroup")
            {
                return None;
            }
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
        if supplied {
            for site in bean
                .fields
                .values_mut()
                .chain(bean.getters.values_mut())
                .chain(bean.methods.values_mut().flat_map(|method| {
                    method.parameters.iter_mut().chain(method.result.iter_mut())
                }))
            {
                site.deduplicate_constraints();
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
        if decode_descriptor(&bytes, archive.target_release())
            .as_deref()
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
    scalars: Scalars,
    beans: BTreeMap<String, Mapping>,
    definitions: BTreeMap<String, Definition>,
    choices: DefinitionChoices,
}

// New modules also pass packed attributes to replacement validators via
// factory-specific descriptors. Keep the original layout for older modules.
#[derive(Clone, Copy, Default)]
pub(crate) struct BoundKinds<'a> {
    scalars: Option<&'a Scalars>,
    optional_class: bool,
    extended_sites: bool,
    flags: bool,
    inclusive: bool,
    pattern: bool,
    email: bool,
    decimal_min: bool,
    decimal_max: bool,
    size: bool,
    digits: bool,
    min: bool,
    max: bool,
}

// Bit 11 reserves factory-specific argument slots even for a standard
// annotation whose validator list is supplied by a constraint-definition.
pub(crate) const VALIDATOR_BOUNDS: i32 = 1 << 11;

impl<'a> BoundKinds<'a> {
    pub(crate) fn with_scalars(mut self, schema: &'a Scalars) -> Self {
        if !schema.is_empty() {
            self.scalars = Some(schema);
        }
        self
    }
    // Older modules reserve only Size and Digits. Never insert newer
    // attributes into that layout or shift any following rule flags.
    fn for_module(definitions: &BTreeMap<String, Definition>, features: i32) -> Self {
        let mut kinds = Self::layout((features & VALIDATOR_BOUNDS == 0).then_some(definitions));
        kinds.optional_class = features & 512 != 0;
        kinds.extended_sites = features & 256 != 0;
        kinds.flags = features & 128 != 0;
        kinds.inclusive = features & 64 != 0;
        kinds.min &= features & 2 != 0;
        kinds.max &= features & 2 != 0;
        kinds.decimal_min &= features & 16 != 0;
        kinds.decimal_max &= features & 16 != 0;
        kinds.pattern &= features & 32 != 0;
        kinds.email &= features & 32 != 0;
        kinds
    }

    pub(crate) fn new() -> Self {
        Self::layout(None)
    }

    fn layout(legacy: Option<&BTreeMap<String, Definition>>) -> Self {
        let enabled = |name: &str| legacy.is_none_or(|definitions| !definitions.contains_key(name));
        Self {
            scalars: None,
            optional_class: true,
            extended_sites: true,
            flags: true,
            inclusive: true,
            pattern: enabled("jakarta/validation/constraints/Pattern"),
            email: enabled("jakarta/validation/constraints/Email"),
            decimal_min: enabled("jakarta/validation/constraints/DecimalMin"),
            decimal_max: enabled("jakarta/validation/constraints/DecimalMax"),
            size: enabled("jakarta/validation/constraints/Size"),
            min: enabled("jakarta/validation/constraints/Min"),
            max: enabled("jakarta/validation/constraints/Max"),
            digits: enabled("jakarta/validation/constraints/Digits"),
        }
    }
}

pub(crate) const PATTERN_FLAGS: &[&str] = &[
    "UNIX_LINES",
    "CASE_INSENSITIVE",
    "COMMENTS",
    "MULTILINE",
    "DOTALL",
    "UNICODE_CASE",
    "CANON_EQ",
];

pub(crate) fn pattern_flag(name: &str) -> Option<(u8, u8)> {
    let ordinal = PATTERN_FLAGS.iter().position(|&s| s == name)? as u8;
    // Jakarta omits java.util.regex.Pattern.LITERAL.
    Some((ordinal, 1 << (ordinal + u8::from(ordinal >= 4))))
}

fn flag_input(input: &Input) -> Option<(u8, u8)> {
    let Input::Text(name) = input else {
        return None;
    };
    pattern_flag(name.trim())
}

pub(crate) enum BoundValue<'a> {
    Array(scalars::Kind, &'a [Input], bool, &'a str),
    Class(String),
    Nested {
        array: bool,
        records: Vec<Vec<Option<BoundValue<'a>>>>,
    },
    Pair([i32; 2]),
    Text {
        value: &'a str,
        exclusive: bool,
        flags: &'a [Input],
    },
}

type ClassSlots = BTreeMap<String, [i32; 2]>;

impl BoundValue<'_> {
    fn pack(self, base: usize, text: &mut Vec<u8>, classes: &mut ClassSlots) -> Option<[i32; 2]> {
        let (value, exclusive, flags) = match self {
            Self::Pair(pair) => return Some(pair),
            Self::Nested { array, records } => {
                return scalars::pack_nested(array, records, base, text, classes);
            }
            Self::Class(name) => {
                if let Some(pair) = classes.get(&name) {
                    return Some(*pair);
                }
                let pair = BoundValue::Text {
                    value: &name,
                    exclusive: false,
                    flags: &[],
                }
                .pack(base, text, classes)?;
                classes.insert(name, pair);
                return Some(pair);
            }
            Self::Array(kind, values, is_enum, package) => {
                return scalars::pack_array(kind, values, is_enum, package, classes, base, text);
            }
            Self::Text {
                value,
                exclusive,
                flags,
            } => (value, exclusive, flags),
        };
        let header = if flags.is_empty() {
            0
        } else {
            flags.len().checked_add(5)?
        };
        let offset = base.checked_add(text.len())?.checked_add(header)?;
        i32::try_from(offset.checked_add(value.len())?).ok()?;
        if !flags.is_empty() {
            // Keep array order and duplicates for flags(). Matching only
            // reads the combined bits at the byte just before the regexp.
            let mut mask = 0;
            for flag in flags {
                let (ordinal, bit) = flag_input(flag)?;
                text.push(ordinal);
                mask |= bit;
            }
            text.extend_from_slice(&(flags.len() as i32).to_le_bytes());
            text.push(mask);
        }
        text.extend_from_slice(value.as_bytes());
        // A Java array length has a spare high bit. The linked rule
        // determines if it indicates an exclusive limit or a flag header.
        let marker = if exclusive || !flags.is_empty() {
            i32::MIN
        } else {
            0
        };
        Some([offset as i32, value.len() as i32 | marker])
    }
}

impl Rule {
    fn keys(&self, kinds: BoundKinds) -> Option<&'static [&'static str]> {
        match self.name.as_str() {
            "jakarta/validation/constraints/Size" if kinds.size => Some(&["min", "max"]),
            "jakarta/validation/constraints/Pattern" if kinds.pattern => Some(if kinds.flags {
                &["regexp", "flags"]
            } else {
                &["regexp"]
            }),
            "jakarta/validation/constraints/Email" if kinds.email => Some(if kinds.flags {
                &["regexp", "flags"]
            } else {
                &["regexp"]
            }),
            "jakarta/validation/constraints/DecimalMin" if kinds.decimal_min => {
                Some(if kinds.inclusive {
                    &["value", "inclusive"]
                } else {
                    &["value"]
                })
            }
            "jakarta/validation/constraints/DecimalMax" if kinds.decimal_max => {
                Some(if kinds.inclusive {
                    &["value", "inclusive"]
                } else {
                    &["value"]
                })
            }
            "jakarta/validation/constraints/Min" if kinds.min => Some(&["value"]),
            "jakarta/validation/constraints/Max" if kinds.max => Some(&["value"]),
            "jakarta/validation/constraints/Digits" if kinds.digits => {
                Some(&["integer", "fraction"])
            }
            _ => None,
        }
    }

    fn bounds(&self, kinds: BoundKinds) -> Option<BoundValue<'_>> {
        let keys = self.keys(kinds)?;
        if keys.first() == Some(&"regexp") {
            let value = match self.attributes.get("regexp").map(Vec::as_slice) {
                Some([Input::Text(text)]) => text.as_str(),
                None if self.name.ends_with("/Email") => ".*",
                _ => return None,
            };
            let flags = self
                .attributes
                .get("flags")
                .filter(|_| kinds.flags)
                .map(Vec::as_slice)
                .unwrap_or_default();
            if !flags.iter().all(|f| flag_input(f).is_some()) {
                return None;
            }
            return Some(BoundValue::Text {
                value,
                exclusive: false,
                flags,
            });
        }
        if keys.first() == Some(&"value") {
            let [Input::Text(text)] = self.attributes.get("value")?.as_slice() else {
                return None;
            };
            if self
                .name
                .starts_with("jakarta/validation/constraints/Decimal")
            {
                // Keep the original scale and exponent for annotation access.
                // BigDecimal validates the actual syntax when used.
                let exclusive = if kinds.inclusive {
                    match self.attributes.get("inclusive").map(Vec::as_slice) {
                        None => false,
                        Some([Input::Text(raw)]) => !raw.trim().eq_ignore_ascii_case("true"),
                        _ => return None,
                    }
                } else {
                    false
                };
                return Some(BoundValue::Text {
                    value: text,
                    exclusive,
                    flags: &[],
                });
            }
            let n = text.trim().parse::<i64>().ok()?;
            return Some(BoundValue::Pair([n as i32, (n >> 32) as i32]));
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
        (x >= 0 && y >= 0 && (a != "min" || x <= y)).then_some(BoundValue::Pair([x, y]))
    }

    fn matches_bounds(&self, other: &Self, kinds: BoundKinds) -> bool {
        if self == other {
            return true;
        }
        if self.name != other.name || self.package != other.package {
            return false;
        }
        if let Some(schema) = kinds.scalars
            && let Some(fields) = schema.get(&self.name)
        {
            return self.attributes.keys().eq(other.attributes.keys())
                && fields.accepts(self, schema)
                && fields.accepts(other, schema)
                && self.attributes.iter().all(|(key, value)| {
                    fields.members.contains_key(key) || other.attributes.get(key) == Some(value)
                });
        }
        let Some(keys) = self.keys(kinds) else {
            return false;
        };
        self.bounds(kinds).is_some()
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
    // With inherited annotation handling and no remaining declarations,
    // selecting the bean and omitting just this member has the same effect.
    fn redundant(&self, inherited: bool) -> bool {
        self.ignore == inherited && self.rules.is_empty() && self.containers.is_empty()
    }

    // Keep the same order as declared() uses when resolving type arguments.
    // Only ordinary constraints are optional. A cascade and its conversions
    // stay together. An empty site would also change the descriptor tree.
    fn walk(
        &self,
        supplied: &Site,
        kinds: BoundKinds,
        partial: bool,
        mut visit: impl FnMut(Option<usize>, usize, Option<BoundValue<'_>>, Option<bool>),
    ) -> bool {
        let mut emit = |site: &Site, input: &Site, target| {
            let optional_class = kinds.optional_class && site.class_site;
            if site.ignore != input.ignore
                || site.containers.len() != input.containers.len()
                || input.rules.len() > site.rules.len()
                || (site.rules.len() != input.rules.len()
                    && (!partial || (!optional_class && input.rules.is_empty())))
            {
                return false;
            }
            // In-order declarations need no index or per-rule allocations.
            let mut remaining = input.rules.iter().peekable();
            let ordered = std::ptr::eq(site, input)
                || site.rules.iter().all(|rule| {
                    remaining
                        .next_if(|other| rule.matches_bounds(other, kinds))
                        .is_some()
                        || (partial && !rule.fixed())
                }) && remaining.next().is_none();
            let aligned = if !ordered {
                if !partial || site.rules.len() < 2 {
                    return false;
                }
                let Some(slots) = combine::align(&site.rules, &input.rules, kinds) else {
                    return false;
                };
                Some(slots)
            } else {
                None
            };
            let mut selected_rules = input.rules.iter().peekable();
            for (i, rule) in site.rules.iter().enumerate() {
                let optional = (optional_class || site.rules.len() > 1) && !rule.fixed();
                let selected = if let Some(slots) = &aligned {
                    slots[i]
                } else if site.rules.len() == input.rules.len() {
                    // The ordered pass consumed every input rule. Equal
                    // lengths imply no skips, including for repeated bounds.
                    Some(&input.rules[i])
                } else {
                    selected_rules.next_if(|other| {
                        std::ptr::eq(rule, *other) || rule.matches_bounds(other, kinds)
                    })
                };
                if selected.is_none() && !(partial && optional) {
                    return false;
                }
                let value = selected.unwrap_or(rule);
                let mut flag = optional.then_some(selected.is_some());
                if let Some(pairs) = value.scalar_values(kinds) {
                    for pair in pairs {
                        visit(target, i, Some(pair), flag.take());
                    }
                } else {
                    visit(target, i, value.bounds(kinds), flag);
                }
            }
            true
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
        visit: impl FnMut(Option<usize>, usize, Option<BoundValue<'_>>, Option<bool>),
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
    Class,
    Field,
    Getter,
    Parameter(usize),
    Cross,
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
            Self::Class => bean.class.as_ref().filter(|_| choice != 0),
            Self::Field => pick(&bean.fields, &bean.alternatives, key, choice),
            Self::Getter => pick(&bean.getters, &bean.getter_alternatives, key, choice),
            Self::Parameter(i) => pick(&bean.methods, &bean.method_alternatives, key, choice)?
                .parameters
                .get(i),
            Self::Cross => pick(&bean.methods, &bean.method_alternatives, key, choice)?
                .cross
                .as_ref(),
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
        // Class declarations use the bean's own selection byte.
        if kinds.extended_sites
            && let Some(site) = &self.class
        {
            slots(BoundTarget::Class, "", 0, site.counts(kinds));
        }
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
            if kinds.extended_sites {
                let counts = choices()
                    .filter_map(|m| m.cross.as_ref())
                    .map(|site| site.counts(kinds))
                    .fold((0, 0), largest);
                slots(BoundTarget::Cross, key, member, counts);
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
            && match (&self.cross, &other.cross) {
                (Some(a), Some(b)) if kinds.extended_sites => a.matches(b, kinds, partial),
                (a, b) => a == b,
            }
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

// The primary definition is always choice 1, including deployment defaults.
// Keep only distinct additional lists in document order. A factory selects
// exactly one list per annotation, independently of all other annotations.
#[derive(Default, PartialEq)]
pub(crate) struct DefinitionChoices(BTreeMap<String, Vec<Definition>>);

impl DefinitionChoices {
    pub(crate) fn alternatives(&self, key: &str) -> &[Definition] {
        self.0.get(key).map_or(&[], Vec::as_slice)
    }

    fn choice(&self, key: &str, primary: &Definition, value: &Definition) -> Option<u8> {
        if primary == value {
            return Some(1);
        }
        self.alternatives(key)
            .iter()
            .position(|d| d == value)
            .map(|i| (i + 2) as u8)
    }

    pub(crate) fn merge(
        &mut self,
        primary: &mut BTreeMap<String, Definition>,
        document: BTreeMap<String, Definition>,
    ) -> bool {
        // Reject a document before changing any other annotation's choices.
        if document.iter().any(|(key, value)| {
            self.alternatives(key).len() >= usize::from(u8::MAX) - 1
                && self.choice(key, &primary[key], value).is_none()
        }) {
            return false;
        }
        for (key, value) in document {
            if let Some(first) = primary.get(&key) {
                if self.choice(&key, first, &value).is_none() {
                    self.0.entry(key).or_default().push(value);
                }
            } else {
                primary.insert(key, value);
            }
        }
        true
    }
}

impl Site {
    // Compare full attribute values, not the shape used for dynamic slots.
    // Identical linker placeholders may receive different values at runtime.
    fn deduplicate_constraints(&mut self) {
        if self.rules.len() <= 4 {
            // Most sites have only one or two constraints. Keep their order
            // without allocating a lookup table.
            for i in (1..self.rules.len()).rev() {
                if !self.rules[i].fixed() && self.rules[..i].contains(&self.rules[i]) {
                    self.rules.remove(i);
                }
            }
        } else {
            let mut seen = BTreeSet::new();
            let keep: Vec<_> = self
                .rules
                .iter()
                .map(|rule| {
                    rule.fixed() || seen.insert((&rule.name, &rule.package, &rule.attributes))
                })
                .collect();
            let mut keep = keep.into_iter();
            self.rules.retain(|_| keep.next().unwrap());
        }
        for child in self.containers.values_mut() {
            child.deduplicate_constraints();
        }
    }
}

impl MappingSet {
    pub fn append(&mut self, bytes: &[u8]) -> bool {
        self.append_for_release(bytes, 25, false)
    }

    pub fn append_for_release(&mut self, bytes: &[u8], release: u16, candidate: bool) -> bool {
        let Some(xml) = decode_descriptor(bytes, release) else {
            return false;
        };
        if candidate {
            self.merge_candidate(&xml)
        } else {
            parse_document(&xml, &mut self.beans, &mut self.definitions, true).is_some()
        }
    }

    // Legacy modules could require an exact list for class and cross-
    // parameter declarations. Only normalize the supplied stream when
    // those sites have their own selection flags. Keep candidates intact.
    pub fn normalize_extended_sites(&mut self, features: i32) {
        if features & 256 == 0 {
            return;
        }
        for bean in self.beans.values_mut() {
            if let Some(site) = &mut bean.class {
                site.deduplicate_constraints();
            }
            for method in bean.methods.values_mut() {
                if let Some(site) = &mut method.cross {
                    site.deduplicate_constraints();
                }
            }
        }
    }

    // Candidate resources are independent documents. A caller's actual
    // streams still use append(), which rejects any duplicate bean.
    pub fn append_candidate(&mut self, bytes: &[u8]) -> bool {
        self.append_for_release(bytes, 25, true)
    }

    fn merge_candidate(&mut self, xml: &str) -> bool {
        let mut document = Self::default();
        if parse_document(xml, &mut document.beans, &mut document.definitions, false).is_none() {
            return false;
        }
        if !self
            .choices
            .merge(&mut self.definitions, document.definitions)
        {
            return false;
        }
        for (name, bean) in document.beans {
            if let Some(base) = self.beans.get_mut(&name) {
                if !base.compatible_candidate(&bean) {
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
        let kinds = BoundKinds::for_module(&self.definitions, if long_bounds { 2 } else { 0 });
        self.select_slots(input, mask, active, kinds, &mut Vec::new())
    }

    // Diagnose only a failed selection. A successful registration should
    // not walk the member index a second time. Older guests recognize -2
    // only and would otherwise continue without applying the declaration.
    pub fn selection_failure(&self, input: &Self, features: i32) -> i32 {
        if features & 1024 != 0 {
            for (name, bean) in &input.beans {
                let Some(linked) = self.beans.get(name) else {
                    return -3;
                };
                if bean.fields.keys().any(|k| !linked.fields.contains_key(k))
                    || bean.getters.keys().any(|k| !linked.getters.contains_key(k))
                    || bean.methods.keys().any(|k| !linked.methods.contains_key(k))
                {
                    return -4;
                }
            }
        }
        -2
    }

    // Parse the module's feature bits only once. Candidate compaction and
    // selection must agree on the identity and width of every attribute.
    pub fn select_factory(
        &mut self,
        input: &Self,
        mask: &mut [u8],
        features: i32,
        text: &mut Vec<u8>,
    ) -> bool {
        let mut kinds = BoundKinds::for_module(&self.definitions, features);
        if features & CUSTOM_SCALARS != 0 {
            kinds = kinds.with_scalars(&self.scalars);
        }
        if features & 4 != 0 {
            for bean in self.beans.values_mut() {
                bean.combine(kinds, features & 8 != 0);
            }
        }
        text.clear();
        self.select_slots(input, mask, features & 1 != 0, kinds, text)
    }

    fn select_slots(
        &self,
        input: &Self,
        mask: &mut [u8],
        active: bool,
        kinds: BoundKinds,
        text: &mut Vec<u8>,
    ) -> bool {
        let base = mask.len();
        let mut classes = ClassSlots::new();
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
        if input
            .definitions
            .keys()
            .any(|name| !self.definitions.contains_key(name))
            || mask.len() < self.beans.len()
            || input
                .beans
                .keys()
                .any(|name| !self.beans.contains_key(name))
        {
            return false;
        }
        for (flag, (name, primary)) in definitions.iter_mut().zip(&self.definitions) {
            if let Some(value) = input.definitions.get(name) {
                let Some(choice) = self.choices.choice(name, primary, value) else {
                    return false;
                };
                if active && *flag != 0 {
                    return false;
                }
                *flag = choice;
            } else if !active {
                *flag = 0;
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
                    || !linked.compatible_input(bean, kinds, dynamic, partial)
                    || !select_members(
                        &mut mask[field..getters],
                        &linked.fields,
                        &linked.alternatives,
                        &bean.fields,
                        |site| site.redundant(bean.ignore),
                        |a, b, subset| {
                            dynamic && (!subset || partial) && a.matches(b, kinds, subset)
                        },
                    )
                    || !select_members(
                        &mut mask[getters..methods],
                        &linked.getters,
                        &linked.getter_alternatives,
                        &bean.getters,
                        |site| site.redundant(bean.ignore),
                        |a, b, subset| {
                            dynamic && (!subset || partial) && a.matches(b, kinds, subset)
                        },
                    )
                    || !select_members(
                        &mut mask[methods..end],
                        &linked.methods,
                        &linked.method_alternatives,
                        &bean.methods,
                        |method| {
                            method.ignore == bean.ignore
                                && method
                                    .parameters
                                    .iter()
                                    .chain(&method.cross)
                                    .chain(&method.result)
                                    .all(|site| site.redundant(bean.ignore))
                        },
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
                    let choice = match target {
                        BoundTarget::Class => mask[index],
                        _ => mask[field + member],
                    };
                    if let Some(site) = target.site(linked, key, choice) {
                        let supplied = input
                            .beans
                            .get(name)
                            .and_then(|b| target.site(b, key, 1))
                            .unwrap_or(site);
                        let primary = if matches!(target, BoundTarget::Class) {
                            match input.beans.get(name) {
                                None => linked.class_primary,
                                Some(b) if b.class.is_none() => Some(0),
                                Some(_) => None,
                            }
                        } else {
                            None
                        };
                        let matched = site.walk(supplied, kinds, partial, |_, i, pair, flag| {
                            if let Some(value) = pair {
                                let Some([first, second]) = value.pack(base, text, &mut classes)
                                else {
                                    complete = false;
                                    return;
                                };
                                if let Some(bytes) = pairs.next() {
                                    bytes[..4].copy_from_slice(&first.to_le_bytes());
                                    bytes[4..].copy_from_slice(&second.to_le_bytes());
                                } else {
                                    complete = false;
                                }
                            }
                            if partial && let Some(active) = flag {
                                if let Some(byte) = enabled.next() {
                                    *byte = u8::from(active && primary.is_none_or(|n| i < n));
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
        // Only class-aware modules read this trailer. Resolve selected names
        // before publishing the factory without exporting a class catalogue.
        if !text.is_empty()
            && kinds
                .scalars
                .is_some_and(|s| s.values().any(scalars::Fields::uses_classes))
        {
            if (i32::MAX as usize).saturating_sub(base + text.len()) < 4 + classes.len() * 8 {
                return false;
            }
            for &[off, len] in classes.values() {
                text.extend_from_slice(&off.to_le_bytes());
                text.extend_from_slice(&len.to_le_bytes());
            }
            text.extend_from_slice(&(classes.len() as i32).to_le_bytes());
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
    redundant: impl Fn(&T) -> bool,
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
                let id = choices()
                    .position(|v| v == site)
                    .or_else(|| choices().position(|v| dynamic(v, site, false)))
                    .or_else(|| choices().position(|v| dynamic(v, site, true)));
                match id {
                    Some(i) if i < usize::from(u8::MAX) => (i + 1) as u8,
                    None if redundant(site) => 0,
                    _ => return false,
                }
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
    fn compatible_input(
        &self,
        input: &Self,
        kinds: BoundKinds,
        dynamic: bool,
        partial: bool,
    ) -> bool {
        if !kinds.extended_sites || (!dynamic && !kinds.optional_class) {
            return self.compatible(input);
        }
        self.ignore == input.ignore
            && self.sequence == input.sequence
            && match (&self.class, &input.class) {
                (Some(a), Some(b)) if dynamic => a.matches(b, kinds, partial),
                (Some(a), None) if kinds.optional_class => {
                    a.redundant(self.ignore) || (partial && a.ignore == self.ignore)
                }
                (None, Some(b)) if kinds.optional_class => b.redundant(self.ignore),
                (a, b) => a == b,
            }
    }

    pub(in crate::wasm) fn compatible(&self, input: &Self) -> bool {
        self.ignore == input.ignore && self.class == input.class && self.sequence == input.sequence
    }

    pub(in crate::wasm) fn extend_members(&mut self, input: Self) {
        self.include_class(input.class.as_ref());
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
