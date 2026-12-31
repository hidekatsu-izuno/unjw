use super::*;
use fastxml::{Parser, XmlRoNode as Node};

#[derive(Clone, Default)]
pub(super) struct Model {
    props: HashMap<String, String>,
    pub(super) managed: HashMap<String, String>,
    pub(super) dependencies: Vec<(String, Dependency)>,
}

pub(in crate::cli_config::project) fn child(node: &Node, name: &str) -> Option<Node> {
    node.get_child_elements()
        .into_iter()
        .find(|n| n.get_name() == name)
}

pub(in crate::cli_config::project) fn text(node: &Node, name: &str) -> Option<String> {
    child(node, name)?
        .get_content()
        .map(|s| s.trim().to_owned())
}

impl Model {
    fn expand(&self, value: &str) -> Result<String> {
        let mut remaining = value;
        let mut result = String::new();
        while let Some((prefix, tail)) = remaining.split_once("${") {
            result.push_str(prefix);
            let (name, rest) = tail.split_once('}').context("unfinished POM property")?;
            let replacement = self
                .props
                .get(name)
                .with_context(|| format!("unknown POM property {name}"))?;
            ensure!(
                !replacement.contains("${"),
                "unresolved POM property {name}"
            );
            result.push_str(replacement);
            remaining = rest;
        }
        result.push_str(remaining);
        Ok(result)
    }

    fn key(&self, node: &Node) -> Result<String> {
        self.expand(&format!(
            "{}:{}",
            text(node, "groupId").context("missing groupId")?,
            text(node, "artifactId").context("missing artifactId")?
        ))
    }

    fn identity(&self, node: &Node, key: &str) -> Result<String> {
        let kind = text(node, "type").unwrap_or_else(|| "jar".to_owned());
        let classifier = text(node, "classifier").unwrap_or_default();
        self.expand(&format!("{key}:{kind}:{classifier}"))
    }

    fn version(&self, node: &Node, key: &str) -> Result<String> {
        let identity = self.identity(node, key)?;
        let version = text(node, "version")
            .or_else(|| self.managed.get(&identity).cloned())
            .with_context(|| format!("missing version for {key}"))?;
        self.expand(&version)
    }
}

impl Resolver {
    pub(super) fn model(&mut self, key: &str, version: &str) -> Result<Model> {
        let resolved = self.version(key, version)?;
        let version = resolved.as_str();
        let path = self.artifact(key, version, None, "pom")?;
        if let Some(model) = self.models.get(&path) {
            return Ok(model.clone());
        }
        ensure!(self.active.insert(path.clone()), "POM cycle at {path}");
        let xml = fs::read_to_string(self.fetch(&path)?)?;
        ensure!(!xml.contains("<!DOCTYPE"), "DTD forbidden in {path}");
        let doc = Parser::from_reader(xml.as_bytes()).parse()?;
        let root = doc.get_root_element_ro()?;
        ensure!(
            root.get_name() == "project",
            "expected a Maven project in {path}"
        );
        let mut model = Model::default();
        if let Some(parent) = child(&root, "parent") {
            let parent_key = model.key(&parent)?;
            let parent_version = model.version(&parent, &parent_key)?;
            model = self.model(&parent_key, &parent_version)?;
            for alias in ["parent.version", "project.parent.version"] {
                model.props.insert(alias.into(), parent_version.clone());
            }
        }
        let (group, name) = key.split_once(':').unwrap();
        for (name, value) in [
            ("groupId", group),
            ("artifactId", name),
            ("version", version),
        ] {
            for prefix in ["project.", "pom.", ""] {
                model
                    .props
                    .insert(format!("{prefix}{name}"), value.to_owned());
            }
        }
        if let Some(props) = child(&root, "properties") {
            for property in props.get_child_elements() {
                model.props.insert(
                    property.get_name(),
                    property.get_content().unwrap_or_default().trim().to_owned(),
                );
            }
            // Resolve nested references in dependency order. Unused Maven
            // plugin properties do not require a build environment.
            loop {
                let resolved: Vec<_> = model
                    .props
                    .iter()
                    .filter(|(_, v)| v.contains("${"))
                    .filter_map(|(k, v)| {
                        model
                            .expand(v)
                            .ok()
                            .filter(|s| !s.contains("${"))
                            .map(|s| (k.clone(), s))
                    })
                    .collect();
                if resolved.is_empty() {
                    break;
                }
                model.props.extend(resolved);
            }
        }
        if let Some(management) =
            child(&root, "dependencyManagement").and_then(|n| child(&n, "dependencies"))
        {
            let mut imports = HashMap::new();
            for item in management.get_child_elements() {
                let key = model.key(&item)?;
                if text(&item, "scope").as_deref() == Some("import") {
                    let bom = self.model(&key, &model.version(&item, &key)?)?;
                    for (k, v) in bom.managed {
                        imports.entry(k).or_insert(v);
                    }
                } else if let Some(version) = text(&item, "version") {
                    model.managed.insert(model.identity(&item, &key)?, version);
                }
            }
            for (k, v) in imports {
                model.managed.entry(k).or_insert(v);
            }
        }
        if let Some(dependencies) = child(&root, "dependencies") {
            let mut inherited = std::mem::take(&mut model.dependencies);
            for item in dependencies.get_child_elements() {
                let scope = model.expand(text(&item, "scope").as_deref().unwrap_or("compile"))?;
                let scope = match scope.as_str() {
                    "compile" => Scope::Compile,
                    "runtime" => Scope::Runtime,
                    "test" | "provided" => continue,
                    other => bail!("unsupported dependency scope {other} in {path}"),
                };
                if model
                    .expand(text(&item, "optional").as_deref().unwrap_or("false"))?
                    .eq_ignore_ascii_case("true")
                {
                    continue;
                }
                let key = model.key(&item)?;
                let mut exclusions = vec![];
                if let Some(excluded) = child(&item, "exclusions") {
                    for entry in excluded.get_child_elements() {
                        let rule = model.key(&entry)?;
                        ensure!(
                            super::super::exclusion(&rule),
                            "invalid exclusion {rule} in {path}"
                        );
                        exclusions.push(rule);
                    }
                }
                let dep = Dependency {
                    version: model.version(&item, &key)?,
                    scope,
                    kind: text(&item, "type").map(|s| model.expand(&s)).transpose()?,
                    classifier: text(&item, "classifier")
                        .map(|s| model.expand(&s))
                        .transpose()?,
                    exclusions,
                };
                let identity = dep.identity(&key);
                inherited.retain(|(k, d)| d.identity(k) != identity);
                model.dependencies.push((key, dep));
            }
            model.dependencies.extend(inherited);
        }
        for (id, version) in std::mem::take(&mut model.managed) {
            let expanded = model.expand(&version).unwrap_or(version);
            model.managed.insert(id, expanded);
        }
        self.active.remove(&path);
        self.models.insert(path, model.clone());
        Ok(model)
    }
}
