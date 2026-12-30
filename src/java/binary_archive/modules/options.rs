use anyhow::{Result, ensure};

const ALL_UNNAMED: &str = "ALL-UNNAMED";

#[derive(Clone, Default)]
pub struct ModuleOptions {
    pub(super) roots: Vec<String>,
    access: Vec<AccessOverride>,
    native: std::collections::BTreeSet<String>,
    #[cfg(feature = "native-access")]
    pub(crate) illegal_native_access: Option<&'static str>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_qualified_and_unnamed_overrides_without_equating_exports_with_opens() {
        let mut options = ModuleOptions::default();
        options
            .add("--add-reads", "main=dependency,ALL-UNNAMED")
            .unwrap();
        options
            .add("--add-exports", "dep/pkg=main,ALL-UNNAMED")
            .unwrap();
        options.add("--add-opens", "dep/pkg=reflection").unwrap();
        assert!(options.reads("main", Some("dependency")));
        assert!(options.reads("main", None));
        assert!(!options.reads("dependency", Some("main")));
        assert!(options.package_access("dep", "pkg", None, false));
        assert!(!options.package_access("dep", "pkg", Some("main"), true));
        assert!(options.package_access("dep", "pkg", Some("reflection"), true));
        assert!(options.package_access("dep", "pkg", Some("reflection"), false));
        assert!(options.add("--add-opens", "dep=main").is_err());
    }
}

#[derive(Clone)]
struct AccessOverride {
    option: &'static str,
    source: String,
    package: Option<String>,
    targets: Vec<String>,
}

impl ModuleOptions {
    /// The JAR launcher grants access to all unnamed modules. Unlike command
    /// line overrides, unknown module/package pairs are silently ignored.
    pub(super) fn add_manifest_access(
        &mut self,
        manifest: &crate::java::manifest::Manifest,
        resolved: &std::collections::HashSet<&str>,
        system: &crate::java::platform::SystemModules,
    ) {
        for (attribute, option) in [
            ("Add-Exports", "--add-exports"),
            ("Add-Opens", "--add-opens"),
        ] {
            let Some(value) = manifest.get(attribute) else {
                continue;
            };
            for token in value.split(' ') {
                let Some((source, package)) = token.split_once('/') else {
                    continue;
                };
                if resolved.contains(source)
                    && system
                        .descriptors
                        .get(source)
                        .is_some_and(|m| m.packages.contains(package))
                    && !self.package_access(source, package, None, option == "--add-opens")
                {
                    self.access.push(AccessOverride {
                        option,
                        source: source.to_owned(),
                        package: Some(package.to_owned()),
                        targets: vec![ALL_UNNAMED.to_owned()],
                    });
                }
            }
        }
    }

    pub fn recognizes(option: &str) -> bool {
        #[cfg(feature = "native-access")]
        if option == "--illegal-native-access" {
            return true;
        }
        matches!(
            option,
            "--add-modules"
                | "--add-reads"
                | "--add-exports"
                | "--add-opens"
                | "--enable-native-access"
        )
    }

    pub fn is_empty(&self) -> bool {
        #[cfg(feature = "native-access")]
        if self.illegal_native_access.is_some() {
            return false;
        }
        self.roots.is_empty() && self.access.is_empty() && self.native.is_empty()
    }

    pub(super) fn has_native_access_option(&self) -> bool {
        !self.native.is_empty()
    }

    pub(crate) fn native_access(&self, name: Option<&str>) -> bool {
        self.native.contains(name.unwrap_or(ALL_UNNAMED))
    }

    pub(super) fn has_access_overrides(&self) -> bool {
        !self.access.is_empty() || !self.native.is_empty()
    }

    pub fn add(&mut self, option: &str, value: &str) -> Result<()> {
        let active = |names: &str| {
            names
                .split(',')
                .all(|name| !name.is_empty() && !name.contains('='))
        };
        #[cfg(feature = "native-access")]
        if option == "--illegal-native-access" {
            self.illegal_native_access = Some(match value {
                "allow" => "allow",
                "warn" => "warn",
                "deny" => "deny",
                _ => anyhow::bail!("--illegal-native-access requires allow, warn or deny"),
            });
            return Ok(());
        }
        if option == "--enable-native-access" {
            ensure!(
                active(value),
                "{option} requires a comma-separated module list"
            );
            self.native.extend(value.split(',').map(str::to_owned));
            return Ok(());
        }
        if option == "--add-modules" {
            ensure!(
                active(value),
                "{option} requires a comma-separated module list"
            );
            self.roots.extend(value.split(',').map(str::to_owned));
            return Ok(());
        }
        let option = match option {
            "--add-reads" => "--add-reads",
            "--add-exports" => "--add-exports",
            "--add-opens" => "--add-opens",
            _ => anyhow::bail!("unknown module option {option}"),
        };
        let syntax = if option == "--add-reads" {
            "MODULE=TARGETS"
        } else {
            "MODULE/PACKAGE=TARGETS"
        };
        let invalid = || format!("{option} requires {syntax}");
        let (source, targets) = value
            .split_once('=')
            .ok_or_else(|| anyhow::anyhow!(invalid()))?;
        ensure!(!source.is_empty() && active(targets), "{}", invalid());
        let (source, package) = if option == "--add-reads" {
            ensure!(!source.contains('/'), "{}", invalid());
            (source, None)
        } else {
            let (module, package) = source
                .split_once('/')
                .ok_or_else(|| anyhow::anyhow!(invalid()))?;
            ensure!(
                !module.is_empty() && !package.is_empty() && !package.contains('/'),
                "{}",
                invalid()
            );
            (module, Some(package.to_owned()))
        };
        self.access.push(AccessOverride {
            option,
            source: source.to_owned(),
            package,
            targets: targets.split(',').map(str::to_owned).collect(),
        });
        Ok(())
    }

    pub(crate) fn reads(&self, from: &str, target: Option<&str>) -> bool {
        self.grants(from, None, target, false)
    }

    pub(crate) fn package_access(
        &self,
        module: &str,
        package: &str,
        target: Option<&str>,
        open: bool,
    ) -> bool {
        self.grants(module, Some(package), target, open)
    }

    fn grants(
        &self,
        source: &str,
        package: Option<&str>,
        target: Option<&str>,
        open: bool,
    ) -> bool {
        let target = target.unwrap_or(ALL_UNNAMED);
        self.access.iter().any(|rule| {
            rule.source == source
                && rule.package.as_deref() == package
                && (!open || rule.option == "--add-opens")
                && rule.targets.iter().any(|name| name == target)
        })
    }

    pub(super) fn warnings(
        &self,
        module_exists: impl Fn(&str) -> bool,
        package_exists: impl Fn(&str, &str) -> bool,
    ) -> Vec<String> {
        let mut warnings = Vec::new();
        for rule in &self.access {
            if !module_exists(&rule.source) {
                warnings.push(format!(
                    "Unknown module: {} specified to {}",
                    rule.source, rule.option
                ));
                continue;
            }
            if let Some(package) = &rule.package
                && !package_exists(&rule.source, package)
            {
                warnings.push(format!("package {package} not in {}", rule.source));
                continue;
            }
            for target in &rule.targets {
                if target != ALL_UNNAMED && !module_exists(target) {
                    warnings.push(format!(
                        "Unknown module: {target} specified to {}",
                        rule.option
                    ));
                }
            }
        }
        for name in &self.native {
            if name != ALL_UNNAMED && !module_exists(name) {
                warnings.push(format!(
                    "Unknown module: {name} specified to --enable-native-access"
                ));
            }
        }
        warnings
    }
}
