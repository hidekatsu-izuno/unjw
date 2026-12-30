use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    path::Path,
};

use crate::java::{
    classfile::{ClassFile, jakarta_suffix},
    platform::{self, SystemModules},
    services::{CONFIGURATIONS, configuration_lines},
    source_version::NameQuery,
};

use super::*;

mod options;

pub use options::ModuleOptions;

struct ModuleJar {
    path: String,
    archive: BinaryArchive<Cursor<Bytes>>,
}

pub struct ModulePathJar {
    /// Index of the module path entry. All JARs from one directory use its index.
    pub path_entry: usize,
    pub path: String,
    pub bytes: Vec<u8>,
}

impl<R: Read + Seek> BinaryArchive<R> {
    /// Resolve the executable JAR as a named module, binding providers for its
    /// services and those used by other modules resolved from the module path.
    pub fn resolve_module_path(
        &mut self,
        jars: impl IntoIterator<Item = Result<(String, Vec<u8>)>>,
        target: JavaVersion,
        preview: bool,
        remap: bool,
    ) -> Result<()> {
        self.resolve_module_path_entries(
            None,
            jars.into_iter().map(|jar| {
                let (path, bytes) = jar?;
                Ok(ModulePathJar {
                    path_entry: 0,
                    path,
                    bytes,
                })
            }),
            target,
            preview,
            remap,
            ModuleOptions::default(),
        )
        .map(|_| ())
    }

    /// Resolve the executable JAR and JARs from an ordered module path.
    /// The application file name is used if the executable JAR is automatic.
    pub fn resolve_module_path_for_jar(
        &mut self,
        application_file: &str,
        jars: impl IntoIterator<Item = Result<ModulePathJar>>,
        target: JavaVersion,
        preview: bool,
        remap: bool,
    ) -> Result<()> {
        self.resolve_module_launch(
            application_file,
            jars,
            target,
            preview,
            remap,
            ModuleOptions::default(),
        )
        .map(|_| ())
    }

    /// Resolve a named launch and apply the launcher module options.
    pub fn resolve_module_launch(
        &mut self,
        application_file: &str,
        jars: impl IntoIterator<Item = Result<ModulePathJar>>,
        target: JavaVersion,
        preview: bool,
        remap: bool,
        options: ModuleOptions,
    ) -> Result<Vec<String>> {
        self.resolve_module_path_entries(
            Some(application_file),
            jars,
            target,
            preview,
            remap,
            options,
        )
    }

    pub(crate) fn launcher_agent(&self) -> Option<&str> {
        self.launch_attribute(9, "Launcher-Agent-Class")
            .map(|name| name.trim_matches(|c: char| c <= ' '))
    }

    pub(crate) fn native_access_manifest(&self) -> Option<&str> {
        self.launch_attribute(25, "Enable-Native-Access")
    }

    fn launch_attribute(&self, since: u16, key: &str) -> Option<&str> {
        if self.release >= since
            && self.named_modules.is_empty()
            && self.main_class.is_some()
            && self.kind != Kind::War
        {
            self.units[0].manifest.get(key)
        } else {
            None
        }
    }

    pub(super) fn apply_class_path_options(&mut self, mut options: ModuleOptions) {
        // Only the executable archive contributes launcher attributes. A
        // named module launch replaces these options during module resolution.
        let manifest = &self.units[0].manifest;
        if self.main_class.is_some()
            && self.kind != Kind::War
            && (manifest.get("Add-Exports").is_some() || manifest.get("Add-Opens").is_some())
            && let Some(system) = platform::system_modules(self.release)
        {
            let resolved = self
                .resolved_system_modules
                .as_ref()
                .unwrap_or(&system.default_modules);
            options.add_manifest_access(manifest, resolved, system);
        }
        self.module_options = options;
    }

    /// Configure the system modules for a class-path launch.
    pub fn configure_class_path_modules(
        &mut self,
        target: JavaVersion,
        options: ModuleOptions,
    ) -> Result<Vec<String>> {
        ensure!(
            self.named_modules.is_empty(),
            "the archive is configured for a named module launch"
        );
        #[cfg(feature = "native-access")]
        ensure!(target.release() >= 24 || options.illegal_native_access.is_none(),
            "--illegal-native-access requires Java 24 or later");
        ensure!(
            target.release() >= 17 || !options.has_native_access_option(),
            "--enable-native-access requires Java 17 or later"
        );
        if options.is_empty() {
            self.resolved_system_modules = None;
            self.module_reads.clear();
            self.apply_class_path_options(options);
            return Ok(Vec::new());
        }
        let system = platform::system_modules(target.release())
            .context("module options require Java 11 or later")?;
        let resolved = resolve(&[], system, &options.roots)?;
        let warnings = launch_warnings(
            &options,
            &resolved.system,
            &HashSet::new(),
            &HashMap::new(),
            target,
        );
        self.module_reads =
            platform::readability(resolved.system.iter().map(|name| &system.descriptors[name]));
        self.resolved_system_modules = Some(resolved.system);
        self.apply_class_path_options(options);
        Ok(warnings)
    }

    fn resolve_module_path_entries(
        &mut self,
        application_file: Option<&str>,
        jars: impl IntoIterator<Item = Result<ModulePathJar>>,
        target: JavaVersion,
        preview: bool,
        remap: bool,
        options: ModuleOptions,
    ) -> Result<Vec<String>> {
        ensure!(
            target.release() >= 9,
            "a module path requires Java 11 or later"
        );
        ensure!(
            self.kind == Kind::Jar,
            "a module path requires an ordinary JAR"
        );
        ensure!(
            self.named_modules.is_empty(),
            "module path is already resolved"
        );
        #[cfg(feature = "native-access")]
        ensure!(target.release() >= 24 || options.illegal_native_access.is_none(),
            "--illegal-native-access requires Java 24 or later");
        ensure!(
            target.release() >= 17 || !options.has_native_access_option(),
            "--enable-native-access requires Java 17 or later"
        );
        let root = self.read_module(application_file, target, preview, remap)?;
        let mut selected_names = HashSet::from([root.name.clone()]);
        let mut entry_names = HashSet::new();
        if application_file.is_none() {
            entry_names.insert((0, root.name.clone()));
        }
        let mut descriptors = vec![root];
        let mut dependencies = Vec::new();
        for jar in jars {
            let ModulePathJar {
                path_entry,
                path,
                bytes,
            } = jar?;
            let mut archive = BinaryArchive::from_class_path(
                zip::ZipArchive::new(Cursor::new(Bytes::from(bytes)))?,
                target,
                self.jar_view,
            )
            .with_context(|| path.clone())?;
            let file = Path::new(&path)
                .file_name()
                .context("missing module JAR name")?
                .to_string_lossy();
            let descriptor = archive
                .read_module(Some(&file), target, preview, remap)
                .with_context(|| path.clone())?;
            ensure!(
                entry_names.insert((path_entry, descriptor.name.clone())),
                "duplicate module {} in module path entry containing {path}",
                descriptor.name
            );
            if !selected_names.insert(descriptor.name.clone()) {
                continue;
            }
            descriptors.push(descriptor);
            dependencies.push(ModuleJar { path, archive });
        }

        let system = platform::system_modules(target.release())
            .expect("module path target has system modules");
        if remap {
            let units = std::iter::once(&self.units[0])
                .chain(dependencies.iter().map(|jar| &jar.archive.units[0]));
            remap_module_services(&mut descriptors, units, system);
        }
        let resolved = resolve(&descriptors, system, &options.roots)?;
        let mut packages = HashMap::<String, &str>::new();
        for (_, module) in descriptors
            .iter()
            .enumerate()
            .filter(|(index, _)| resolved.archives.contains(index))
        {
            for package in &module.packages {
                if let Some(previous) = packages.insert(package.clone(), &module.name) {
                    bail!(
                        "package {package} is in both {} and {}",
                        previous,
                        module.name
                    );
                }
            }
        }
        let archive_names = resolved
            .archives
            .iter()
            .map(|&unit| descriptors[unit].name.as_str())
            .collect();
        let warnings = launch_warnings(
            &options,
            &resolved.system,
            &archive_names,
            &packages,
            target,
        );
        let mut names = BTreeMap::from([(0, descriptors.remove(0))]);
        for (index, (module, jar)) in descriptors.into_iter().zip(dependencies).enumerate() {
            if !resolved.archives.contains(&(index + 1)) {
                continue;
            }
            let unit = jar.archive.units.into_iter().next().expect("JAR unit");
            names.insert(self.units.len(), module);
            self.units.push(Unit {
                path: jar.path,
                scope: Scope::Dependency,
                library: Some(self.dependencies.len()),
                ..unit
            });
            self.dependencies
                .push(Dependency::Jar(jar.archive.root.expect("root archive")));
        }
        let system_descriptors = resolved.system.iter().map(|name| &system.descriptors[name]);
        self.module_reads = platform::readability(names.values().chain(system_descriptors));
        self.resolved_system_modules = Some(resolved.system);
        self.named_modules = names;
        self.module_options = options;
        Ok(warnings)
    }

    /// Read an external module without applying application namespace aliases.
    pub fn runtime_module(
        &mut self,
        file: &str,
        target: JavaVersion,
        preview: bool,
    ) -> Result<crate::java::module_descriptor::ParsedModule> {
        use crate::java::module_descriptor::ParsedModule;

        if let Ok(index) = self.units[0]
            .entries
            .binary_search_by(|e| e.name.as_str().cmp("module-info.class"))
        {
            let (module, _) = ParsedModule::read(&self.read_entry(0, index)?, target, preview)?;
            if module.has_package_list() {
                return Ok(module);
            }
            return module.with_packages(module_packages(&self.units[0], target, false)?.0);
        }
        self.automatic_module_from_jar(file, target, false)
            .map(ParsedModule)
    }

    /// Keep the descriptor exposed by a linked module consistent with a JAR
    /// discovered later through ModuleFinder, even after the file is gone.
    fn automatic_module_from_jar(
        &mut self,
        file: &str,
        target: JavaVersion,
        remap: bool,
    ) -> Result<ModuleDescriptor> {
        use crate::java::module_descriptor::version::Version;

        let name = self.automatic_name(file, target)?;
        let mut descriptor = self.read_automatic_module(name, target, remap)?;
        // The filename supplies the version even with Automatic-Module-Name.
        if let (_, Some(version)) = automatic_parts(file)
            && Version::parse(&version.encode_utf16().collect::<Vec<_>>()).is_ok()
        {
            descriptor.file.version = Some(version.to_owned());
        }
        if let Some(main) = self.units[0].manifest.get("Main-Class") {
            let main = main.replace('/', ".");
            let mapped = binary_name(&main, remap);
            if let Some((package, _)) = mapped.rsplit_once('/')
                && descriptor.packages.contains(&package.replace('/', "."))
                && valid_name(&main, target)
            {
                descriptor.file.main_class = Some(mapped);
            }
        }
        Ok(descriptor)
    }

    pub(crate) fn read_module(
        &mut self,
        file: Option<&str>,
        target: JavaVersion,
        preview: bool,
        remap: bool,
    ) -> Result<ModuleDescriptor> {
        let Ok(index) = self.units[0]
            .entries
            .binary_search_by(|entry| entry.name.as_str().cmp("module-info.class"))
        else {
            return self.automatic_module_from_jar(
                file.context("named module requires module-info.class")?,
                target,
                remap,
            );
        };
        let bytes = self.read_entry(0, index)?;
        let mut descriptor =
            ClassFile::read_with_servlet_namespace(&bytes, target, preview, remap)?
                .module
                .context("module-info.class has no module descriptor")?;
        let (packages, migrated) = module_packages(&self.units[0], target, remap)?;
        remap_package_access(&mut descriptor, &packages, migrated);
        descriptor.packages.extend(packages);
        Ok(descriptor)
    }

    /// Determine the automatic module name from its manifest or JAR file name.
    pub fn automatic_name(&self, file: &str, target: JavaVersion) -> Result<String> {
        let name = self
            .automatic_module_name()
            .map_or_else(|| name_from_file(file), str::to_owned);
        ensure!(
            valid_name(&name, target),
            "invalid automatic module name {name:?}"
        );
        Ok(name)
    }

    pub(crate) fn read_automatic_module(
        &mut self,
        name: String,
        target: JavaVersion,
        remap: bool,
    ) -> Result<ModuleDescriptor> {
        ensure!(
            valid_name(&name, target),
            "invalid automatic module name {name:?}"
        );
        let (packages, _) = module_packages(&self.units[0], target, remap)?;
        let mut provides = Vec::new();
        for index in 0..self.units[0].entries.len() {
            let entry = &self.units[0].entries[index].name;
            let Some(service) = entry.strip_prefix(CONFIGURATIONS) else {
                continue;
            };
            if entry.ends_with(".class") || !valid_name(service, target) {
                continue;
            }
            let qualified = service.contains('.');
            let service = binary_name(service, remap);
            let bytes = self.read_entry(0, index)?;
            let text = String::from_utf8_lossy(&bytes);
            let mut providers = Vec::new();
            for provider in configuration_lines(&text).filter(|line| !line.is_empty()) {
                let mut mapped = binary_name(provider, remap);
                // Automatic modules validate the provider package before
                // service binding. Resolve local implementation aliases here.
                if remap
                    && mapped.starts_with("javax/")
                    && let Some(system) = platform::system_modules(target.release())
                {
                    infer_service_alias(&mut mapped, system, |name| {
                        self.units[0]
                            .entries
                            .iter()
                            .any(|entry| entry.name.strip_suffix(".class") == Some(name))
                    });
                }
                let package = mapped
                    .rsplit_once('/')
                    .map_or("", |(package, _)| package)
                    .replace('/', ".");
                ensure!(
                    packages.contains(&package),
                    "provider class {provider} not in module {name}"
                );
                ensure!(
                    valid_name(provider, target),
                    "invalid provider class name {provider:?} in module {name}"
                );
                providers.push(mapped);
            }
            if !providers.is_empty() {
                ensure!(
                    qualified,
                    "service type {service:?} is in an unnamed package"
                );
                provides.push((service, providers));
            }
        }
        Ok(ModuleDescriptor {
            name,
            automatic: true,
            requires: vec![("java.base".into(), false)],
            exports: packages
                .iter()
                .map(|package| (package.clone(), Vec::new()))
                .collect(),
            packages,
            provides,
            ..ModuleDescriptor::default()
        })
    }

    pub(crate) fn named_modules(&self) -> &BTreeMap<usize, ModuleDescriptor> {
        &self.named_modules
    }

    pub(crate) fn module_reads(&self, from: usize, target: &str) -> bool {
        self.named_modules.get(&from).is_some_and(|module| {
            self.selected_module_reads(&self.module_reads, &module.name, Some(target))
        })
    }

    pub(crate) fn reads_named_module(
        &self,
        system: &SystemModules,
        from: &str,
        target: Option<&str>,
    ) -> bool {
        self.selected_module_reads(self.readability_graph(system), from, target)
    }

    pub(crate) fn readability_graph<'a>(
        &'a self,
        system: &'a SystemModules,
    ) -> &'a HashMap<String, HashSet<String>> {
        if self.resolved_system_modules.is_some() {
            &self.module_reads
        } else {
            &system.default_reads
        }
    }

    fn selected_module_reads(
        &self,
        graph: &HashMap<String, HashSet<String>>,
        from: &str,
        target: Option<&str>,
    ) -> bool {
        target.is_some_and(|name| graph.get(from).is_some_and(|reads| reads.contains(name)))
            || self.module_options.reads(from, target)
    }

    pub(crate) fn system_module_resolved(&self, target: &str, system: &SystemModules) -> bool {
        self.resolved_system_modules
            .as_ref()
            .unwrap_or(&system.default_modules)
            .contains(target)
    }

    pub(crate) fn module_options(&self) -> &ModuleOptions {
        &self.module_options
    }

    pub(crate) fn resource_in_named_module(&self, resource: ResourceEntry) -> bool {
        self.resource_module(resource).is_some()
    }

    pub(crate) fn resource_module(&self, resource: ResourceEntry) -> Option<&ModuleDescriptor> {
        self.named_modules
            .get(&resource.library.map_or(0, |index| index + 1))
    }
}

fn launch_warnings(
    options: &ModuleOptions,
    system: &HashSet<&str>,
    archive_names: &HashSet<&str>,
    archives: &HashMap<String, &str>,
    target: JavaVersion,
) -> Vec<String> {
    if !options.has_access_overrides() {
        return Vec::new();
    }
    let system_packages: HashMap<_, _> = platform::module_packages(target.release())
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let package = fields.next()?;
            if package.is_empty() {
                return None;
            }
            Some((package.replace('/', "."), fields.next()?))
        })
        .collect();
    options.warnings(
        |module| system.contains(module) || archive_names.contains(module),
        |module, package| {
            archives
                .get(package)
                .or_else(|| system_packages.get(package))
                .is_some_and(|&owner| owner == module)
        },
    )
}

fn automatic_parts(file: &str) -> (&str, Option<&str>) {
    let stem = file
        .rsplit_once('.')
        .filter(|(_, extension)| extension.eq_ignore_ascii_case("jar"))
        .map_or(file, |(stem, _)| stem);
    stem.match_indices('-')
        .find_map(|(index, _)| {
            let suffix = &stem[index + 1..];
            let version = suffix.trim_start_matches(|character: char| character.is_ascii_digit());
            (version.len() != suffix.len() && (version.is_empty() || version.starts_with('.')))
                .then_some((&stem[..index], Some(suffix)))
        })
        .unwrap_or((stem, None))
}

fn name_from_file(file: &str) -> String {
    let (stem, _) = automatic_parts(file);
    stem.split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(".")
}

fn valid_name(name: &str, target: JavaVersion) -> bool {
    let release = i32::from(target.release());
    NameQuery::Qualified.check(&name.encode_utf16().collect::<Vec<_>>(), release, release)
        == Some(true)
}

fn binary_name(name: &str, remap: bool) -> String {
    if remap && let Some(suffix) = jakarta_suffix(name, '.') {
        format!("jakarta.{suffix}").replace('.', "/")
    } else {
        name.replace('.', "/")
    }
}

// Service binding selects additional modules, so inferred aliases must be
// applied before resolution, while the provider JARs are still candidates.
fn remap_module_services<'a>(
    descriptors: &mut [ModuleDescriptor],
    units: impl Iterator<Item = &'a Unit>,
    system: &SystemModules,
) {
    let mut classes = HashSet::new();
    for entry in units.flat_map(|unit| &unit.entries) {
        if let Some(name) = entry.name.strip_suffix(".class")
            && (name.starts_with("jakarta/") || name.starts_with("javax/"))
        {
            classes.insert(name);
        }
    }
    let translate = |name: &mut String| {
        infer_service_alias(name, system, |candidate| classes.contains(candidate));
    };
    for module in descriptors {
        for service in &mut module.uses {
            translate(service);
        }
        for (service, providers) in &mut module.provides {
            translate(service);
            for provider in providers {
                translate(provider);
            }
        }
    }
}

fn infer_service_alias(name: &mut String, system: &SystemModules, contains: impl Fn(&str) -> bool) {
    let Some(suffix) = name.strip_prefix("javax/") else {
        return;
    };
    let modern = format!("jakarta/{suffix}");
    if !contains(modern.as_str()) || contains(name.as_str()) {
        return;
    }
    let package = name.rsplit_once('/').unwrap().0.replace('/', ".");
    if !system
        .descriptors
        .values()
        .any(|module| module.packages.contains(&package))
    {
        *name = modern;
    }
}

// Base access rules on the selected classes. A package such as javax.annotation
// can contain both migrated annotations and unrelated types that stay in place.
fn remap_package_access(
    descriptor: &mut ModuleDescriptor,
    packages: &BTreeSet<String>,
    migrated: Vec<String>,
) {
    for legacy in migrated {
        let package = legacy.replacen("javax.", "jakarta.", 1);
        let split = packages.contains(&legacy);
        if !split {
            descriptor.packages.remove(&legacy);
        }
        for (rules, flags) in [
            (&mut descriptor.exports, &mut descriptor.file.exports_flags),
            (&mut descriptor.opens, &mut descriptor.file.opens_flags),
        ] {
            if rules.iter().any(|(name, _)| name == &package) {
                continue;
            }
            if let Some((name, targets)) = rules.iter_mut().find(|(name, _)| name == &legacy) {
                if split {
                    let targets = targets.clone();
                    rules.push((package.clone(), targets));
                } else {
                    *name = package.clone();
                }
                if let Some(&value) = flags.get(&legacy) {
                    flags.insert(package.clone(), value);
                    if !split {
                        flags.remove(&legacy);
                    }
                }
            }
        }
    }
}

fn module_packages(
    unit: &Unit,
    target: JavaVersion,
    remap: bool,
) -> Result<(BTreeSet<String>, Vec<String>)> {
    let mut packages = BTreeSet::new();
    for entry in unit.entries.iter().filter(|entry| {
        entry.is_class()
            && entry.name != "module-info.class"
            && !entry.name.starts_with("META-INF/")
    }) {
        let (package, _) = entry
            .name
            .rsplit_once('/')
            .with_context(|| format!("{} is in an unnamed package", entry.name))?;
        let class = entry.name.strip_suffix(".class").unwrap();
        let mapped = remap && jakarta_suffix(class, '/').is_some();
        packages.insert((package, mapped));
    }
    let mut selected = BTreeSet::new();
    let mut migrated = Vec::new();
    for (package, mapped) in packages {
        let name = package.replace('/', ".");
        if !valid_name(&name, target) {
            continue;
        }
        if mapped {
            selected.insert(name.replacen("javax.", "jakarta.", 1));
            migrated.push(name);
        } else {
            selected.insert(name);
        }
    }
    Ok((selected, migrated))
}

#[derive(Debug)]
struct Resolution {
    archives: HashSet<usize>,
    system: HashSet<&'static str>,
}

fn resolve(
    modules: &[ModuleDescriptor],
    system: &SystemModules,
    roots: &[String],
) -> Result<Resolution> {
    let mut by_name = HashMap::new();
    let mut providers = HashMap::<&str, Vec<&str>>::new();
    for module in system.descriptors.values().chain(modules) {
        ensure!(
            by_name.insert(module.name.as_str(), module).is_none(),
            "duplicate module {} or conflict with a system module",
            module.name
        );
        for (service, _) in &module.provides {
            providers.entry(service).or_default().push(&module.name);
        }
    }
    let mut resolved = HashSet::new();
    let mut pending = vec!["java.base"];
    if let Some(application) = modules.first() {
        pending.push(application.name.as_str());
    } else {
        pending.extend(system.default_modules.iter().copied());
    }
    for root in roots {
        match root.as_str() {
            "ALL-DEFAULT" => pending.extend(system.default_modules.iter().copied()),
            "ALL-SYSTEM" => pending.extend(system.descriptors.keys().copied()),
            "ALL-MODULE-PATH" => pending.extend(modules.iter().map(|module| module.name.as_str())),
            name => {
                ensure!(by_name.contains_key(name), "module {name} not found");
                pending.push(name);
            }
        }
    }
    let mut added_automatic_modules = false;
    while let Some(name) = pending.pop() {
        if !resolved.insert(name) {
            continue;
        }
        let module = by_name[name];
        if module.automatic && !added_automatic_modules {
            pending.extend(
                modules
                    .iter()
                    .filter_map(|module| module.automatic.then_some(module.name.as_str())),
            );
            added_automatic_modules = true;
        }
        for (name, _) in &module.requires {
            if module.static_requires.contains(name) {
                continue;
            }
            ensure!(
                by_name.contains_key(name.as_str()),
                "module {} requires {name}, which was not found",
                module.name
            );
            pending.push(name);
        }
        for service in &module.uses {
            if let Some(providers) = providers.get(service.as_str()) {
                pending.extend(providers);
            }
        }
    }
    Ok(Resolution {
        archives: modules
            .iter()
            .enumerate()
            .filter_map(|(index, module)| resolved.contains(module.name.as_str()).then_some(index))
            .collect(),
        system: system
            .descriptors
            .keys()
            .copied()
            .filter(|name| resolved.contains(name))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_selected_direct_and_transitive_dependencies() {
        let descriptors = BTreeMap::from([
            (
                0,
                ModuleDescriptor {
                    name: "app".into(),
                    requires: vec![
                        ("bridge".into(), false),
                        ("present".into(), false),
                        ("absent".into(), false),
                    ],
                    static_requires: HashSet::from(["present".into(), "absent".into()]),
                    ..Default::default()
                },
            ),
            (
                1,
                ModuleDescriptor {
                    name: "bridge".into(),
                    requires: vec![
                        ("first.auto".into(), true),
                        ("implementation".into(), false),
                    ],
                    ..Default::default()
                },
            ),
            (
                2,
                ModuleDescriptor {
                    name: "present".into(),
                    ..Default::default()
                },
            ),
            (
                3,
                ModuleDescriptor {
                    name: "first.auto".into(),
                    automatic: true,
                    ..Default::default()
                },
            ),
            (
                4,
                ModuleDescriptor {
                    name: "second.auto".into(),
                    automatic: true,
                    ..Default::default()
                },
            ),
            (
                5,
                ModuleDescriptor {
                    name: "implementation".into(),
                    ..Default::default()
                },
            ),
        ]);
        let reads = platform::readability(descriptors.values());
        let names = |module: &str| {
            reads[module]
                .iter()
                .map(String::as_str)
                .collect::<HashSet<_>>()
        };
        assert_eq!(
            names("app"),
            HashSet::from(["app", "bridge", "present", "first.auto", "second.auto"])
        );
        assert_eq!(
            names("bridge"),
            HashSet::from(["bridge", "first.auto", "second.auto", "implementation"])
        );
        assert_eq!(
            names("first.auto"),
            HashSet::from([
                "app",
                "bridge",
                "present",
                "first.auto",
                "second.auto",
                "implementation"
            ])
        );
    }

    #[test]
    fn resolves_other_automatic_modules_when_one_is_selected() {
        let modules = [
            ModuleDescriptor {
                name: "app".into(),
                uses: vec!["api/Service".into()],
                ..Default::default()
            },
            ModuleDescriptor {
                name: "provider".into(),
                automatic: true,
                provides: vec![("api/Service".into(), vec!["provider/Impl".into()])],
                ..Default::default()
            },
            ModuleDescriptor {
                name: "helper".into(),
                automatic: true,
                ..Default::default()
            },
            ModuleDescriptor {
                name: "unrelated".into(),
                ..Default::default()
            },
        ];
        assert_eq!(
            resolve(&modules, platform::system_modules(25).unwrap(), &[])
                .unwrap()
                .archives,
            HashSet::from([0, 1, 2])
        );
    }

    #[test]
    fn distinguishes_selected_system_modules_from_readable_system_modules() {
        let system = platform::system_modules(25).unwrap();
        let application = ModuleDescriptor {
            name: "app".into(),
            requires: vec![("java.sql".into(), false), ("java.net.http".into(), false)],
            static_requires: HashSet::from(["java.net.http".into()]),
            ..Default::default()
        };
        let resolved = resolve(std::slice::from_ref(&application), system, &[]).unwrap();
        assert!(resolved.system.contains("java.logging"));
        assert!(!resolved.system.contains("java.net.http"));
        let active = resolved.system.iter().map(|name| &system.descriptors[name]);
        let reads = platform::readability(std::iter::once(&application).chain(active));
        assert!(reads["app"].contains("java.logging"));
        assert!(!reads["app"].contains("jdk.charsets"));
        assert!(resolved.system.contains("jdk.charsets"));
    }

    #[test]
    fn binds_dependencies_and_services_of_each_resolved_module() {
        let modules = [
            ModuleDescriptor {
                name: "app".into(),
                requires: vec![("java.base".into(), false), ("optional".into(), false)],
                static_requires: HashSet::from(["optional".into()]),
                uses: vec!["api/Primary".into()],
                ..Default::default()
            },
            ModuleDescriptor {
                name: "primary".into(),
                requires: vec![("api".into(), false)],
                uses: vec!["api/Secondary".into()],
                provides: vec![("api/Primary".into(), vec!["primary/Provider".into()])],
                ..Default::default()
            },
            ModuleDescriptor {
                name: "api".into(),
                ..Default::default()
            },
            ModuleDescriptor {
                name: "secondary".into(),
                provides: vec![("api/Secondary".into(), vec!["secondary/Provider".into()])],
                ..Default::default()
            },
            ModuleDescriptor {
                name: "optional".into(),
                ..Default::default()
            },
        ];
        assert_eq!(
            resolve(&modules, platform::system_modules(25).unwrap(), &[])
                .unwrap()
                .archives,
            HashSet::from([0, 1, 2, 3])
        );
        let error = resolve(
            &[modules[0].clone(), modules[1].clone()],
            platform::system_modules(25).unwrap(),
            &[],
        )
        .unwrap_err();
        assert!(error.to_string().contains("module primary requires api"));
    }
}
