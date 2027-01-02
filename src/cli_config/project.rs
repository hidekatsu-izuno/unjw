//! Project settings shared by init, dependency resolution and CLI defaults.
mod builder;
mod clean;
pub(crate) use clean::clean;
pub(crate) use clean::record;
mod publish;
pub(crate) use publish::publish;
mod incremental;
mod init;
pub(crate) use init::init;
mod install;
pub(crate) use install::install;
mod resolver;
mod tester;
pub(crate) use builder::build;
pub(crate) use tester::test;

use serde::{
    Deserialize, Deserializer,
    de::{self, MapAccess, Visitor},
};
use std::{collections::HashSet, fmt, path::PathBuf};

const FILE: &str = "unjw.config.json";

pub(super) fn default_config() -> PathBuf {
    FILE.into()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Project {
    pub name: String,
    pub group_id: Option<String>,
    pub artifact_id: Option<String>,
    pub version: Option<String>,
    pub main_class: Option<String>,
    pub pom: Option<publish::Pom>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Build {
    pub args: Vec<String>,
    #[serde(deserialize_with = "super::command_args")]
    pub wasm: Vec<String>,
    pub output_dir: Option<PathBuf>,
    pub targets: Option<Vec<Target>>,
    pub repositories: Option<Vec<String>>,
}

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Target {
    Jar,
    Wasm,
    Native,
}

#[derive(Clone, Copy, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Scope {
    #[default]
    Compile,
    Provided,
    Runtime,
    Test,
}

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Dependency {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub scope: Scope,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub classifier: Option<String>,
    #[serde(default)]
    pub exclusions: Vec<String>,
}

// MapAccess preserves declaration order, including duplicate keys which a
// round trip through serde_json::Value would otherwise silently overwrite.
#[derive(Clone, Default)]
pub(super) struct Dependencies(pub Vec<(String, Dependency)>);

impl super::Config {
    // Class names determine invocation order independently of the Maven
    // declaration order, which remains the tie breaker for version conflicts.
    pub(super) fn validate_processors(&self) -> Result<(), String> {
        if !self.processors.is_empty() && self.build_dependencies.0.is_empty() {
            return Err("processors requires buildDependencies".into());
        }
        for (key, dep) in &self.build_dependencies.0 {
            if dep.scope == Scope::Test {
                return Err(format!("test dependency {key} belongs in devDependencies"));
            }
        }
        let mut names = HashSet::new();
        for name in &self.processors {
            if !class_name(name) || !names.insert(name) {
                return Err(format!("invalid or duplicate annotation processor {name}"));
            }
        }
        Ok(())
    }

    // Apply project-wide exclusions before separating the application, test
    // and processor graphs. The resolver propagates root exclusions to children.
    pub(super) fn apply_exclusions(&mut self) {
        let mut sections = [
            &mut self.dependencies,
            &mut self.peer_dependencies,
            &mut self.dev_dependencies,
            &mut self.build_dependencies,
            &mut self.management,
        ];
        for section in &sections {
            for (key, dep) in &section.0 {
                if dep.version == "exclude" {
                    self.excluded.insert(key.clone());
                }
            }
        }
        if self.excluded.is_empty() {
            return;
        }
        for section in &mut sections {
            section.0.retain(|(key, _)| !self.excluded.contains(key));
        }
        for section in [
            &mut self.dependencies,
            &mut self.peer_dependencies,
            &mut self.dev_dependencies,
            &mut self.build_dependencies,
        ] {
            for (_, dep) in &mut section.0 {
                dep.exclusions.extend(self.excluded.iter().cloned());
            }
        }
    }
}

impl Dependencies {
    pub(super) fn add_peers(&mut self, peers: Self) -> Result<(), String> {
        if peers.0.is_empty() {
            return Ok(());
        }
        let declared: HashSet<_> = self.0.iter().map(|(key, dep)| dep.identity(key)).collect();
        for (key, mut dep) in peers.0 {
            if declared.contains(&dep.identity(&key)) {
                return Err(format!(
                    "{key} appears in both dependencies and peerDependencies"
                ));
            }
            if !matches!(dep.scope, Scope::Compile | Scope::Provided)
            {
                return Err(format!(
                    "peerDependencies requires provided scope for {key}"
                ));
            }
            dep.scope = Scope::Provided;
            self.0.push((key, dep));
        }
        Ok(())
    }
}

fn component(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
}

fn class_name(s: &str) -> bool {
    s.split('.').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
    })
}

fn coordinate(s: &str) -> bool {
    s.split_once(':')
        .is_some_and(|(group, name)| group.split('.').all(component) && component(name))
}

fn exclusion(s: &str) -> bool {
    s.split_once(':').is_some_and(|(group, name)| {
        (group == "*" || group.split('.').all(component)) && (name == "*" || component(name))
    })
}

impl<'de> Deserialize<'de> for Dependencies {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entries;
        impl<'de> Visitor<'de> for Entries {
            type Value = Dependencies;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("an object keyed by groupId:artifactId")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                use de::Error;
                #[derive(Deserialize)]
                #[serde(untagged)]
                enum Spec {
                    Version(String),
                    Detailed(Dependency),
                    Variants(Vec<Dependency>),
                }
                let mut keys = HashSet::new();
                let mut result = Dependencies::default();
                while let Some(key) = map.next_key::<String>()? {
                    if !coordinate(&key) || !keys.insert(key.clone()) {
                        return Err(M::Error::custom(format!(
                            "invalid or duplicate dependency {key}"
                        )));
                    }
                    let specs = match map.next_value::<Spec>()? {
                        Spec::Version(version) => vec![Dependency {
                            version,
                            ..Default::default()
                        }],
                        Spec::Detailed(d) => vec![d],
                        Spec::Variants(v) if !v.is_empty() => v,
                        _ => return Err(M::Error::custom(format!("empty dependency {key}"))),
                    };
                    let mut variants = HashSet::new();
                    for dep in specs {
                        let kind = dep.kind.as_deref().unwrap_or("jar");
                        if (!dep.version.is_empty() && dep.version.trim().is_empty())
                            || !component(kind)
                            || dep.classifier.as_deref().is_some_and(|v| !component(v))
                            || !dep.exclusions.iter().all(|v| exclusion(v))
                            || !variants.insert((kind.to_owned(), dep.classifier.clone()))
                        {
                            return Err(M::Error::custom(format!(
                                "invalid or duplicate variant of {key}"
                            )));
                        }
                        result.0.push((key.clone(), dep));
                    }
                }
                Ok(result)
            }
        }
        deserializer.deserialize_map(Entries)
    }
}

fn build_dependencies(
    mut application: Dependencies,
    mut tools: Dependencies,
) -> (Dependencies, Dependencies) {
    for (key, dep) in &mut tools.0 {
        // A processor may also supply the annotations used by project sources.
        if dep.scope == Scope::Provided {
            application.0.push((key.clone(), dep.clone()));
        }
        dep.scope = Scope::Runtime;
    }
    (application, tools)
}

fn test_dependencies(
    mut dependencies: Dependencies,
    mut dev: Dependencies,
    tools: &Dependencies,
) -> (Dependencies, bool) {
    let mut has_dev = !dev.0.is_empty();
    for (_, dep) in &mut dependencies.0 {
        if matches!(dep.scope, Scope::Test | Scope::Provided) {
            dep.scope = Scope::Compile;
            has_dev = true;
        }
    }
    for (_, dep) in &mut dev.0 {
        if !matches!(dep.scope, Scope::Runtime | Scope::Provided) {
            dep.scope = Scope::Compile;
        }
    }
    dependencies.0.extend(dev.0);
    // Keep combined processors compile-only even when test dependencies
    // require a separate resolution of the application class path.
    dependencies.0.extend(tools.0.iter().filter(|(_, dep)| dep.scope == Scope::Provided).cloned());
    (dependencies, has_dev)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_creates_one_valid_project_and_never_truncates() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("sample");
        std::fs::create_dir(&root).unwrap();
        init::create(&root, None, false).unwrap();
        let file = root.join(FILE);
        let cfg: super::super::Config =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(cfg.project.unwrap().name, "sample");
        assert!(cfg.dependencies.0.is_empty());
        assert!(cfg.build.targets.unwrap() == [Target::Wasm]);
        std::fs::write(&file, "keep").unwrap();
        assert!(init::create(&root, None, false).is_err());
        assert_eq!(std::fs::read_to_string(file).unwrap(), "keep");
    }

    #[test]
    fn preserves_declaration_order_and_classifier_variants() {
        let deps: Dependencies = serde_json::from_str(
            r#"{
            "z:a":"1",
            "a:b":[{"version":"2"},{"version":"3","classifier":"tests","scope":"test"}]
        }"#,
        )
        .unwrap();
        assert_eq!(deps.0.len(), 3);
        assert_eq!(deps.0[0].0, "z:a");
        assert_eq!(deps.0[2].1.classifier.as_deref(), Some("tests"));
        assert!(deps.0[2].1.scope == Scope::Test);
    }

    #[test]
    fn rejects_invalid_and_duplicate_coordinates() {
        for text in [
            r#"{"a:b":"1","a:b":"2"}"#,
            r#"{"a:b":[{"version":"1"},{"version":"2","type":"jar"}]}"#,
            r#"{"a:../b":"1"}"#,
            r#"{"a:b":{"version":"1","unknown":"foo"}}"#,
            r#"{"a:b":{"version":"1","scope":"invalid"}}"#,
            r#"{"a:b":[]}"#,
        ] {
            assert!(
                serde_json::from_str::<Dependencies>(text).is_err(),
                "{text}"
            );
        }
    }
}
