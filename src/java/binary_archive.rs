//! Class and resource indexing for JAR, WAR and Spring Boot executable archives.

mod boot;
mod boot_members;
mod class_index;
mod class_path;
mod locales;
mod modules;
mod signatures;
pub(crate) mod session_store;
mod version;

#[doc(hidden)]
pub use boot::{BOOT_PROPERTIES, boot_arguments, boot_launch};
#[doc(hidden)]
pub use boot_members::BootMemberOrder;
pub use class_index::ClassIndex;
pub use locales::LocaleSelection;
pub(crate) use locales::BundleFilter;
pub use modules::{ModuleOptions, ModulePathJar};
pub use version::UnsupportedVersion;

use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap, HashSet},
    fmt, fs,
    io::{Cursor, Read, Seek, Write},
    sync::Arc,
};

use anyhow::{Context, Result, bail, ensure};
use bytes::Bytes;
use zip::ZipArchive;

use super::{JavaVersion, classfile::ModuleDescriptor, manifest::Manifest};

/// Normalize a resource name within an embedded class path directory.
/// A base is either empty or the decoded path of a directory ending in '/'.
#[doc(hidden)]
pub fn directory_entry(base: &str, name: &str) -> Option<String> {
    if name.starts_with('/') {
        return None;
    }
    let mut parts = Vec::new();
    for segment in base.split('/').chain(name.split('/')) {
        match segment {
            "" | "." => (),
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(segment),
        }
    }
    let mut entry = parts.join("/");
    if !entry.is_empty() && matches!(name.rsplit('/').next(), Some("" | "." | "..")) {
        entry.push('/');
    }
    entry.starts_with(base).then_some(entry)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Jar,
    War,
    SpringBootJar,
    SpringBootWar,
}

impl fmt::Display for Kind {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::Jar => "JAR",
            Self::War => "WAR",
            Self::SpringBootJar => "Spring Boot executable JAR",
            Self::SpringBootWar => "Spring Boot executable WAR",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Application,
    Dependency,
    Provided,
    Launcher,
    Extension,
    WebRoot,
}

#[derive(Clone, Debug)]
pub struct Entry {
    /// The effective path relative to this classpath entry.
    pub name: String,
    /// The original member name in the classpath unit, including any release prefix.
    pub archive_name: String,
    pub release: Option<u32>,
    index: usize,
}

impl Entry {
    pub fn is_class(&self) -> bool {
        self.name.ends_with(".class")
    }
}

#[derive(Debug)]
pub struct Unit {
    pub path: String,
    pub scope: Scope,
    index: Arc<UnitIndex>,
    library: Option<usize>,
    malformed_jar_url: bool,
    // Per origin, never shared with the content-addressed UnitIndex.
    pub(crate) archive_modified: i64,
}

/// Immutable class-path view for one Java release. Distinct loader URLs
/// may point to the same JAR without sharing loader identity or position.
#[derive(Clone, Debug)]
pub struct UnitIndex {
    boot_members: Arc<boot_members::Overrides>,
    pub entries: Vec<Entry>,
    // Physical version paths are addressable resources, never extra class definitions.
    version_resources: Vec<Entry>,
    pub(crate) manifest: Arc<Manifest>,
}

impl std::ops::Deref for Unit {
    type Target = UnitIndex;

    fn deref(&self) -> &UnitIndex {
        &self.index
    }
}

/// The JAR lookup ceiling can differ from the VM release. Class file
/// validation, manifest parsing and directory handling keep the VM release.
#[derive(Clone, Copy, Default)]
struct JarView {
    ceiling: Option<u32>,
    disabled: bool,
}

pub const JAR_VERSION: &str = "jdk.util.jar.version";
pub const ENABLE_MULTI_RELEASE: &str = "jdk.util.jar.enableMultiRelease";

impl JarView {
    fn configured(target: JavaVersion, system: &HashMap<String, String>) -> Result<Self> {
        if target == JavaVersion::Java8 {
            return Ok(Self::default());
        }
        let ceiling = system
            .get(JAR_VERSION)
            .map(|s| {
                // JarFile uses Integer.parseInt, which accepts decimal digits
                // one UTF-16 code unit at a time, including non-ASCII digits.
                let value = if s.is_ascii() {
                    Cow::Borrowed(s.as_str())
                } else {
                    Cow::Owned(s.chars().map(|ch| {
                        if ch.is_ascii() || ch.len_utf16() != 1 {
                            return ch;
                        }
                        super::identifier::digit_value(ch as i32, i32::from(target.release()), 10)
                            .and_then(|digit| char::from_digit(digit, 10))
                            .unwrap_or(ch)
                    }).collect())
                };
                value.parse::<i32>()
                    .with_context(|| format!("invalid {JAR_VERSION}: {s:?}"))
            })
            .transpose()?
            .map(|n| n.max(8) as u32);
        Ok(Self {
            ceiling,
            disabled: system
                .get(ENABLE_MULTI_RELEASE)
                .is_some_and(|v| v == "false"),
        })
    }
}

impl UnitIndex {
    fn jar<R: Read + Seek>(
        root: &mut ZipArchive<R>,
        target: JavaVersion,
        view: JarView,
        boot_nested: bool,
    ) -> Result<Arc<Self>> {
        let manifest = manifest(root, target.release())?;
        let (entries, version_resources) = index_for_loader(
            root,
            u32::from(target.release()),
            view,
            boot_nested,
            // Boot ManifestInfo tests for the presence of the attribute.
            // The standard JDK loader requires its value to be true.
            if boot_nested {
                manifest.get("Multi-Release").is_some()
            } else {
                multi_release(&manifest)
            },
            |name| Some(name),
        )?;
        Ok(Arc::new(Self {
            boot_members: Default::default(),
            entries,
            version_resources,
            manifest: Arc::new(manifest),
        }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassVersion {
    pub major: u16,
    pub minor: u16,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(crate) struct ResourceEntry {
    // A slashless URL may still refer to the original directory member.
    pub(crate) directory_alias: bool,
    pub directory_listing: bool,
    pub malformed_jar_url: bool,
    library: Option<usize>,
    index: usize,
}

#[derive(Default)]
pub(crate) struct ResourceNames {
    pub entries: Vec<ResourceEntry>,
    /// The system loader's entries form the prefix inherited by the application loader.
    pub system_count: usize,
    pub extension_count: usize,
}

// Cloning a library shares both the immutable ZIP index and its bytes.
// Each class-path view has an independent seek position.
type Library = ZipArchive<Cursor<Bytes>>;

enum Dependency {
    // A PropertiesLauncher directory is a view of the outer ZIP.
    Prefix,
    ExternalPrefix { prefix: String, archive: Library },
    Jar(Library),
    Directory(class_path::Directory),
}

/// An archive and its distinct classpath units. Entry contents are read on demand.
pub struct BinaryArchive<R> {
    /// Preserve Java assertion bytecode for runtime selection.
    pub keep_assertions: bool,
    /// Class selected by the launcher before application initialization.
    pub(crate) system_loader: Option<String>,
    /// Additional roots for closed-world linking. None keeps the open-world ABI.
    pub(crate) native_classes: Option<Vec<String>>,
    /// Prefer the bundled OpenTelemetry API over identically named application classes.
    pub opentelemetry: bool,
    /// Honor archive-local CDI Full alternative declarations in beans.xml.
    pub cdi_xml_alternatives: bool,
    /// Explicit external Servlet session adapter. Never inferred from dependencies.
    pub session_store: Option<String>,
    /// Explicit WAR Application providers by contract. None enables annotation discovery.
    pub(crate) rest_providers: Option<BTreeMap<String, Vec<String>>>,
    release: u16,
    jar_view: JarView,
    signing: HashMap<Option<usize>, Option<super::jar_signing::Plan>>,
    root: Option<ZipArchive<R>>,
    dependencies: Vec<Dependency>,
    units: Vec<Unit>,
    libraries_before_application: usize,
    kind: Kind,
    main_class: Option<String>,
    launch: boot::Launch,
    start_class: Option<String>,
    manifest_class_path: Vec<String>,
    // Edges between embedded roots, separate from the flattened system path.
    pub(crate) manifest_links: BTreeMap<String, Vec<String>>,
    automatic_module_name: Option<String>,
    pub(crate) bundles: BundleFilter,
    outer_resources: Vec<Entry>,
    // Key by physical index. Duplicate member names and launcher aliases
    // must never substitute a different dependency's contents.
    root_libraries: HashMap<usize, Bytes>,
    named_modules: BTreeMap<usize, ModuleDescriptor>,
    module_reads: HashMap<String, HashSet<String>>,
    resolved_system_modules: Option<HashSet<&'static str>>,
    module_options: ModuleOptions,
}

impl<R: Read + Seek> BinaryArchive<R> {
    /// Record the source file time for the virtual JAR URL at compilation.
    pub fn set_archive_modified(&mut self, modified: std::time::SystemTime) {
        self.units[0].archive_modified = modified_millis(modified);
    }

    /// Read class-path links without indexing classes or selecting a multi-release view.
    pub fn read_class_path_links(input: R, release: u16) -> Result<Vec<String>> {
        let mut root = ZipArchive::new(input).context("invalid class-path JAR")?;
        let attributes = manifest(&mut root, release)?;
        Ok(class_path::entries(&attributes).map(str::to_owned).collect())
    }

    /// Open the root of an ordinary class-path JAR, including its
    /// multi-release view, without expanding nested application libraries.
    pub fn open_class_path(input: R, target: JavaVersion) -> Result<Self> {
        let root = ZipArchive::new(input).context("invalid class-path JAR")?;
        Self::from_class_path(root, target, JarView::default())
    }

    /// Compiler file managers can select intermediate multi-release versions
    /// independently of the runtime's class-file target.
    pub fn open_compiler_path(input: R, target: JavaVersion, feature: u32) -> Result<Self> {
        let root = ZipArchive::new(input).context("invalid compiler class-path JAR")?;
        Self::from_class_path(root, target, JarView {
            ceiling: Some(feature),
            disabled: false,
        })
    }

    pub fn is_multi_release_jar(&self) -> bool {
        self.units.first().is_some_and(|unit| multi_release(&unit.manifest))
    }

    fn from_class_path(
        mut root: ZipArchive<R>,
        target: JavaVersion,
        jar_view: JarView,
    ) -> Result<Self> {
        let index = UnitIndex::jar(&mut root, target, jar_view, false)?;
        let automatic_module_name = index
            .manifest
            .get("Automatic-Module-Name")
            .map(str::to_owned);
        let manifest_class_path = class_path::entries(&index.manifest)
            .map(str::to_owned)
            .collect();
        Ok(Self {
            release: target.release(),
            jar_view,
            signing: HashMap::new(),
            root: Some(root),
            dependencies: Vec::new(),
            units: vec![Unit {
                path: ".".to_owned(),
                scope: Scope::Application,
                index,
                library: None,
                malformed_jar_url: false,
                archive_modified: 0,
            }],
            libraries_before_application: 0,
            kind: Kind::Jar,
            main_class: None,
            launch: boot::Launch::default(),
            start_class: None,
            manifest_class_path,
            manifest_links: BTreeMap::new(),
            automatic_module_name,
            outer_resources: Vec::new(),
            root_libraries: HashMap::new(),
            named_modules: BTreeMap::new(),
            module_reads: HashMap::new(),
            resolved_system_modules: None,
            system_loader: None,
            keep_assertions: false,
            native_classes: None,
            opentelemetry: false,
            session_store: None,
            rest_providers: None,
            cdi_xml_alternatives: false,
            bundles: BundleFilter::default(),
            module_options: ModuleOptions::default(),
        })
    }

    /// Set `war` for an input named .war, including a static-only WAR.
    pub fn open(input: R, target: JavaVersion, war: bool) -> Result<Self> {
        Self::open_with_properties(input, target, war, HashMap::new())
    }

    /// Inspect the configured view without consulting local launcher files.
    pub fn open_with_properties(
        input: R,
        target: JavaVersion,
        war: bool,
        system: HashMap<String, String>,
    ) -> Result<Self> {
        Self::open_input(input, target, war, system, &HashMap::new(), false, None)
    }

    /// Read local PropertiesLauncher configuration when preparing a deployment.
    pub fn open_with_launcher(
        input: R,
        target: JavaVersion,
        war: bool,
        system: HashMap<String, String>,
        environment: &HashMap<String, String>,
    ) -> Result<Self> {
        Self::open_input(input, target, war, system, environment, true, None)
    }

    /// Resolve the system loader before choosing the Boot child class path.
    pub fn open_deployment(
        input: R,
        target: JavaVersion,
        war: bool,
        system: HashMap<String, String>,
        environment: &HashMap<String, String>,
        application: Option<&std::path::Path>,
    ) -> Result<Self> {
        Self::open_input(input, target, war, system, environment, true, application)
    }

    fn open_input(
        input: R,
        target: JavaVersion,
        war: bool,
        system: HashMap<String, String>,
        environment: &HashMap<String, String>,
        local_config: bool,
        application: Option<&std::path::Path>,
    ) -> Result<Self> {
        let mut root = ZipArchive::new(input).context("invalid JAR or WAR")?;
        let manifest = manifest(&mut root, target.release())?;
        // LauncherHelper trims the entry and converts internal names to binary
        // names before loading the launcher. Keep the manifest itself intact.
        let main_class = manifest
            .get("Main-Class")
            .map(|name| name.trim_matches(|c: char| c <= ' ').replace('/', "."));
        let start_class = manifest.get("Start-Class").map(str::to_owned);
        let automatic_module_name = manifest.get("Automatic-Module-Name").map(str::to_owned);
        let manifest_class_path = class_path::entries(&manifest).map(str::to_owned).collect();
        let kind = deployment_kind(&root, main_class.as_deref(), war)?;
        let release = u32::from(target.release());
        let jar_view = JarView::configured(target, &system)?;
        let (prefix, lib_prefix) = match kind {
            Kind::Jar => ("", ""),
            Kind::War | Kind::SpringBootWar => ("WEB-INF/classes/", "WEB-INF/lib/"),
            Kind::SpringBootJar => ("BOOT-INF/classes/", "BOOT-INF/lib/"),
        };
        let boot = matches!(kind, Kind::SpringBootJar | Kind::SpringBootWar);
        let outer_resources = if boot {
            let (mut entries, versions) = index_for_loader(
                &root,
                release,
                jar_view,
                false,
                multi_release(&manifest),
                |name| Some(name),
            )?;
            entries.extend(versions);
            entries.sort_unstable_by(|a, b| a.name.cmp(&b.name));
            entries
        } else {
            Vec::new()
        };
        let mut archives = class_path::Archives::new(jar_view);
        let mut parents = if let Some(path) = application
            && kind != Kind::War
            && class_path::entries(&manifest).next().is_some()
        {
            let scope = if boot {
                Scope::Launcher
            } else {
                Scope::Dependency
            };
            archives.manifest_entries(path, target, &manifest, scope)?
        } else {
            Vec::new()
        };
        let system_loader = system.get("java.system.class.loader").cloned();
        let launch = match main_class.as_deref() {
            Some(
                "org.springframework.boot.loader.launch.PropertiesLauncher"
                | "org.springframework.boot.loader.PropertiesLauncher",
            ) => boot::load(
                &mut root,
                &outer_resources,
                &mut parents,
                &manifest,
                target.release(),
                jar_view,
                system,
                environment,
                local_config,
            )?,
            _ => boot::Launch::with_jar_settings(&system)?,
        };
        let provided = "WEB-INF/lib-provided/";
        let libraries = if kind == Kind::Jar {
            Vec::new()
        } else {
            deployment_paths(&root, lib_prefix, prefix, kind, &launch)?
        };
        let application_directory = boot.then(|| root.index_for_name(prefix)).flatten();
        // A packaged Boot launcher builds its child path from actual ZIP entries.
        // Keep layout-only archives usable as explicit compiler inputs.
        let packaged_boot = boot && main_class.is_some();
        let mut libraries_before_application = 0;
        let (entries, version_resources) = if packaged_boot && application_directory.is_none() {
            (Vec::new(), Vec::new())
        } else {
            index_for_loader(
                &root,
                release,
                jar_view,
                false,
                kind == Kind::Jar && multi_release(&manifest),
                |name| name.strip_prefix(prefix),
            )?
        };
        let mut units = vec![Unit {
            path: if prefix.is_empty() { "." } else { prefix }.into(),
            scope: Scope::Application,
            index: Arc::new(UnitIndex {
                boot_members: Default::default(),
                entries,
                version_resources,
                manifest: Arc::new(manifest),
            }),
            library: None,
            malformed_jar_url: false,
            archive_modified: 0,
        }];
        let mut root_libraries = HashMap::new();
        let mut dependencies = Vec::with_capacity(libraries.len());
        for (index_in_root, path) in libraries {
            if path == prefix {
                libraries_before_application = dependencies.len();
                continue;
            }
            if path.ends_with('/') {
                let (entries, version_resources) =
                    index(&root, release, false, |name| name.strip_prefix(&path))?;
                units.push(Unit {
                    path,
                    index: Arc::new(UnitIndex {
                        boot_members: Default::default(),
                        entries,
                        version_resources,
                        // A directory class path shares the enclosing Boot
                        // manifest, but keeps its own physical entry index.
                        manifest: Arc::clone(&units[0].manifest),
                    }),
                    scope: Scope::Dependency,
                    library: Some(dependencies.len()),
                    malformed_jar_url: false,
                    archive_modified: 0,
                });
                dependencies.push(Dependency::Prefix);
                continue;
            }
            // Boot needs random access to the nested ZIP. Deflated files
            // remain visible as outer resources and in the loader URL list.
            let mut file = root
                .by_index(index_in_root)
                .with_context(|| format!("opening nested JAR {path}"))?;
            if packaged_boot && file.compression() != zip::CompressionMethod::Stored {
                continue;
            }
            let size = file.size();
            let library = match archives.open_reader(&mut file, size) {
                Ok(library) => library,
                // Boot includes non-directory entries regardless of suffix.
                // A plain file contributes no classes or resources to the
                // child loader, but remains visible in the outer archive.
                Err(zip::result::ZipError::InvalidArchive(_)) if boot => continue,
                Err(error) => {
                    return Err(error).with_context(|| format!("invalid nested JAR {path}"));
                }
            };
            let (mut unit, dependency) = library
                .into_loader_unit(target, boot)
                .with_context(|| format!("indexing nested JAR {path}"))?;
            if let Dependency::Jar(jar) = &dependency {
                root_libraries.insert(index_in_root, jar.clone().into_inner().into_inner());
            }
            if path.starts_with(provided) {
                unit.scope = Scope::Provided;
            }
            unit.archive_modified = file.modified_seconds().unwrap_or(0).saturating_mul(1000);
            unit.path = path;
            unit.library = Some(dependencies.len());
            units.push(unit);
            dependencies.push(dependency);
        }
        if kind != Kind::Jar {
            let launcher_mr = boot && multi_release(&units[0].manifest);
            units.push(Unit {
                path: ".".into(),
                scope: if boot {
                    Scope::Launcher
                } else {
                    Scope::WebRoot
                },
                library: None,
                malformed_jar_url: false,
                archive_modified: 0,
                index: Arc::new(UnitIndex {
                    boot_members: Default::default(),
                    entries: index_for_loader(
                        &root,
                        release,
                        jar_view,
                        false,
                        launcher_mr,
                        |name| {
                            (!name.starts_with(prefix)
                                && !library_candidate(name, lib_prefix, kind))
                            .then_some(name)
                        },
                    )?
                    .0,
                    version_resources: Vec::new(),
                    manifest: if boot {
                        units[0].manifest.clone()
                    } else {
                        Arc::default()
                    },
                }),
            });
        }
        let mut archive = Self {
            release: target.release(),
            jar_view,
            signing: HashMap::new(),
            root: Some(root),
            dependencies,
            units,
            libraries_before_application,
            kind,
            main_class,
            launch,
            start_class,
            manifest_class_path,
            manifest_links: BTreeMap::new(),
            automatic_module_name,
            outer_resources,
            root_libraries,
            named_modules: BTreeMap::new(),
            module_reads: HashMap::new(),
            resolved_system_modules: None,
            system_loader,
            keep_assertions: false,
            native_classes: None,
            opentelemetry: false,
            session_store: None,
            rest_providers: None,
            cdi_xml_alternatives: false,
            bundles: BundleFilter::default(),
            module_options: ModuleOptions::default(),
        };
        archive.apply_class_path_options(ModuleOptions::default());
        if application.is_some() {
            archive.resolve_boot_path(target, &mut archives)?;
            archive.manifest_links = archives.manifest_links;
            archive.append_manifest_entries(parents);
        }
        Ok(archive)
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }
    pub fn main_class(&self) -> Option<&str> {
        self.main_class.as_deref()
    }

    /// Check the outer JAR only. Libraries and WARs need no launcher.
    pub fn require_jar_main(&self) -> Result<&str> {
        self.main_class()
            .filter(|name| !name.is_empty())
            .context("JAR requires a non-empty Main-Class in META-INF/MANIFEST.MF")
    }

    pub fn launch_class(&self) -> Option<&str> {
        self.launch.main.as_deref().or(self.start_class())
    }

    pub(crate) fn boot_class_loader(&self) -> Option<&str> {
        self.launch.class_loader.as_deref()
    }

    pub(crate) fn has_external_boot_paths(&self) -> bool {
        !self.launch.external.is_empty()
    }

    pub(crate) fn command_metadata(&self) -> &[u8] {
        &self.launch.command
    }

    pub fn start_class(&self) -> Option<&str> {
        self.start_class.as_deref()
    }
    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// Unit IDs in archive search order. Unit zero always identifies the
    /// application, even if the Boot launcher encounters a library first.
    pub fn unit_order(&self) -> impl Iterator<Item = usize> + use<R> {
        let after = self.libraries_before_application + 1;
        (1..after).chain([0]).chain(after..self.units.len())
    }

    /// The Boot application loader delegates class resolution to the
    /// system loader before checking its own directories and nested JARs.
    /// The outer archive comes first, followed by its manifest class path.
    pub fn class_unit_order(&self) -> impl Iterator<Item = usize> + use<R> {
        let start = self
            .units
            .iter()
            .position(|u| u.scope == Scope::Launcher)
            .unwrap_or(self.units.len());
        let outer = self.units.len() - 1;
        // Keep library IDs stable for resource reads. Installed extensions
        // precede the system loader even when appended after Boot libraries.
        let ext = self
            .units
            .iter()
            .position(|u| u.scope == Scope::Extension)
            .unwrap_or(self.units.len());
        let end = ext
            + self.units[ext..]
                .iter()
                .take_while(|u| u.scope == Scope::Extension)
                .count();
        (ext..end)
            .chain((start <= outer).then_some(outer))
            .chain((start..outer).filter(move |&id| id < ext || id >= end))
            .chain(
                self.unit_order()
                    .filter(move |&id| id < start && (id < ext || id >= end)),
            )
    }

    /// The explicit automatic module name in the root JAR manifest, if present.
    pub fn automatic_module_name(&self) -> Option<&str> {
        self.automatic_module_name.as_deref()
    }

    pub(crate) fn root_names(&self) -> impl Iterator<Item = Result<Cow<'_, str>>> {
        self.root
            .as_ref()
            .expect("root archive")
            .file_names()
            .filter(|name| !name.as_ref().is_ok_and(|path| self.bundles.excludes(path)))
            .map(|name| name.context("reading an archive member name"))
    }

    /// Add compiler-generated classes before the web root or launcher.
    pub(crate) fn add_generated_classes(&mut self, path: &str, classes: BTreeMap<String, Vec<u8>>) -> Result<()> {
        if classes.is_empty() {
            return Ok(());
        }
        let existing = self.class_index();
        let mut jar = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, bytes) in classes {
            ensure!(
                existing.candidates(&name).is_empty(),
                "generated class collision: {name}"
            );
            jar.start_file(format!("{name}.class"), options)?;
            jar.write_all(&bytes)?;
        }
        let jar = ZipArchive::new(Cursor::new(Bytes::from(jar.finish()?.into_inner())))?;
        let (entries, version_resources) =
            index(&jar, self.release.into(), false, |name| Some(name))?;
        let library = self.dependencies.len();
        self.units.insert(
            library + 1,
            Unit {
                path: path.into(),
                scope: Scope::Dependency,
                index: Arc::new(UnitIndex {
                    boot_members: Default::default(),
                    entries,
                    version_resources,
                    manifest: Arc::default(),
                }),
                library: Some(library),
                malformed_jar_url: false,
                archive_modified: 0,
            },
        );
        self.dependencies.push(Dependency::Jar(jar));
        Ok(())
    }

    pub fn contains_classes(&self) -> bool {
        self.units.iter().any(|unit| {
            matches!(
                unit.scope,
                Scope::Application | Scope::Dependency | Scope::Provided
            ) && unit.entries.iter().any(Entry::is_class)
        })
    }

    pub fn manifest_class_path(&self) -> &[String] {
        &self.manifest_class_path
    }

    pub(crate) fn declares_el_provider(&mut self, remap: bool) -> bool {
        if self.named_modules().values().any(|module| {
            module.provides.iter().any(|(service, providers)| {
                service == "jakarta/el/ExpressionFactory" && !providers.is_empty()
            })
        }) {
            return true;
        }
        // Empty descriptors are common in merged libraries. Use ServiceLoader's
        // line rules, but let discovery report invalid names and unreadable files.
        self.has_el_configuration("META-INF/services/jakarta.el.ExpressionFactory")
            || remap && self.has_el_configuration("META-INF/services/javax.el.ExpressionFactory")
    }

    fn has_el_configuration(&mut self, name: &str) -> bool {
        let entries: Vec<_> = self.classpath_members(name).collect();
        for entry in entries {
            let Ok((bytes, _, _)) = self.read_raw_resource(entry) else {
                return true;
            };
            let text = String::from_utf8_lossy(&bytes);
            if super::services::configuration_lines(&text).any(|line| !line.is_empty()) {
                return true;
            }
        }
        false
    }

    pub(crate) fn has_classpath_resource(&self, name: &str) -> bool {
        self.classpath_members(name).next().is_some()
    }

    // Look up a single spelling without indexing all the archive's resources.
    fn classpath_members<'a>(&'a self, name: &'a str) -> impl Iterator<Item = ResourceEntry> + 'a {
        let outer = std::iter::once((self.outer_resources.as_slice(), None, false));
        let units = self.units.iter().enumerate().filter_map(|(index, unit)| {
            (matches!(
                unit.scope,
                Scope::Application
                    | Scope::Dependency
                    | Scope::Provided
                    | Scope::Launcher
                    | Scope::Extension
            ) && !self.named_modules.contains_key(&index))
            .then_some((
                unit.entries.as_slice(),
                unit.library,
                unit.malformed_jar_url,
            ))
        });
        outer
            .chain(units)
            .filter_map(move |(entries, library, malformed_jar_url)| {
                let pos = entries
                    .binary_search_by(|entry| entry.name.as_str().cmp(name))
                    .ok()?;
                Some(ResourceEntry {
                    library,
                    index: entries[pos].index,
                    directory_alias: false,
                    directory_listing: false,
                    malformed_jar_url,
                })
            })
    }

    pub(crate) fn resource_names(&self) -> BTreeMap<Vec<u16>, ResourceNames> {
        self.resource_names_with_namespace(false)
    }

    pub(crate) fn resource_names_with_namespace(
        &self,
        remap: bool,
    ) -> BTreeMap<Vec<u16>, ResourceNames> {
        let mut resources = BTreeMap::<Vec<u16>, ResourceNames>::new();
        let boot = matches!(self.kind, Kind::SpringBootJar | Kind::SpringBootWar);
        // A ZIP can contain a literal name such as "a//b". The same
        // request also resolves "a/b" in each directory. Include those
        // matches while visiting units so delegation order is preserved.
        let mut spellings = HashMap::<String, HashSet<&str>>::new();
        if self
            .dependencies
            .iter()
            .any(|unit| matches!(unit, Dependency::Directory(_)))
        {
            for entry in self.outer_resources.iter().chain(
                self.units
                    .iter()
                    .flat_map(|u| u.entries.iter().chain(&u.version_resources)),
            ) {
                let name = entry.name.as_str();
                if (name.contains("//") || name.split('/').any(|p| matches!(p, "." | "..")))
                    && let Some(key) = directory_entry("", name)
                    && key != name
                {
                    spellings.entry(key).or_default().insert(name);
                }
            }
        }
        let mut add_unit = |entries: &[Entry], library: Option<usize>, system: bool| {
            // Probe only explicit directories. The exact file wins in the
            // same release, but a versioned directory can shadow a base file.
            let mut shadowed = HashSet::new();
            let mut directory_aliases = Vec::new();
            for entry in entries {
                let Some(name) = entry.name.strip_suffix('/') else {
                    continue;
                };
                if name.is_empty() || name.ends_with('/') {
                    continue;
                }
                if let Ok(i) = entries.binary_search_by(|item| item.name.as_str().cmp(name)) {
                    if entries[i].release >= entry.release {
                        continue;
                    }
                    shadowed.insert(entries[i].index);
                }
                directory_aliases.push((name, entry));
            }
            let directory =
                library.is_some_and(|i| matches!(self.dependencies[i], Dependency::Directory(_)));
            let mut insert = |name: &str, index, directory_alias, directory_listing| {
                // ClassLoader resolves both spellings to the same row. Preserve the
                // original ZIP member for byte reads, URLs and signature checks.
                let alias;
                let key = if remap
                    && let Some(class) = name.strip_suffix(".class")
                    && let Some(suffix) = super::classfile::jakarta_suffix(class, '/')
                {
                    alias = format!("jakarta/{suffix}.class");
                    &alias
                } else {
                    name
                };
                let names = resources.entry(key.encode_utf16().collect()).or_default();
                names.entries.push(ResourceEntry {
                    library,
                    index,
                    directory_alias,
                    directory_listing,
                    malformed_jar_url: library.is_some_and(|id| self.units[id + 1].malformed_jar_url),
                });
                names.system_count += usize::from(system);
                names.extension_count += usize::from(
                    library.is_some_and(|id| self.units[id + 1].scope == Scope::Extension),
                );
            };
            let mut add = |name: &str, index, directory_alias, directory_listing| {
                insert(name, index, directory_alias, directory_listing);
                if directory && let Some(alternates) = spellings.get(name) {
                    for alternate in alternates {
                        insert(alternate, index, directory_alias, directory_listing);
                    }
                }
            };
            for entry in entries {
                if !entry.name.ends_with(".java") && !shadowed.contains(&entry.index) {
                    let mut index = entry.index;
                    if !directory
                        && entry.name.split('/').any(|part| matches!(part, "." | ".."))
                        && let Some(key) = directory_entry("", &entry.name)
                        && let Ok(pos) = entries.binary_search_by(|item| item.name.cmp(&key))
                    {
                        index = entries[pos].index;
                    }
                    add(&entry.name, index, false, false);
                }
            }
            for (name, entry) in directory_aliases {
                add(name, entry.index, true, false);
            }
            if let Some(Dependency::Directory(directory)) = library.map(|i| &self.dependencies[i]) {
                for (offset, listing) in directory.listings.iter().enumerate() {
                    let index = entries.len() + offset;
                    add(&listing.path, index, false, true);
                    if let Some(alias) = listing.path.strip_suffix('/') {
                        add(alias, index, true, true);
                    }
                }
            }
        };
        // The launcher is the parent of Spring Boot's application loader.
        let mut outer = Some(self.outer_resources.as_slice());
        for index in self.class_unit_order() {
            let unit = &self.units[index];
            if unit.scope != Scope::Extension
                && let Some(entries) = outer.take()
            {
                add_unit(entries, None, true);
            }
            // The complete outer archive has already been added above.
            if unit.scope == Scope::WebRoot
                || unit.scope == Scope::Launcher && unit.library.is_none()
            {
                continue;
            }
            let system = !boot || matches!(unit.scope, Scope::Launcher | Scope::Extension);
            add_unit(&unit.entries, unit.library, system);
            if !unit.version_resources.is_empty() {
                add_unit(&unit.version_resources, unit.library, system);
            }
        }
        resources
    }

    pub(crate) fn root_library_resource(
        &mut self,
        entry: ResourceEntry,
    ) -> Result<Option<(Bytes, bool, String)>> {
        if entry.library.is_some() || entry.directory_alias || self.bundles.active() {
            return Ok(None);
        }
        let Some(bytes) = self.root_libraries.get(&entry.index).cloned() else {
            return Ok(None);
        };
        let (stored, name) = {
            let file = self
                .root
                .as_mut()
                .expect("root archive")
                .by_index(entry.index)?;
            (
                file.compression() == zip::CompressionMethod::Stored,
                file.name()?.into_owned(),
            )
        };
        // The indexer read through EOF and checked the ZIP CRC. The outer
        // manifest authenticates the original bytes before virtualization.
        self.verify_member(None, &name, &bytes)?;
        Ok(Some((bytes, stored, name)))
    }

    pub(crate) fn read_resource(
        &mut self,
        entry: ResourceEntry,
    ) -> Result<(Vec<u8>, bool, String, Option<&str>)> {
        let (bytes, stored, mut member) = self.read_raw_resource(entry)?;
        let origin = entry
            .library
            .map(|library| self.units[library + 1].path.as_str());
        if let Some(path) = origin.filter(|p| p.ends_with('/') && self.resource_is_zip(entry)) {
            let prefix = match &self.dependencies[entry.library.expect("directory origin")] {
                Dependency::ExternalPrefix { prefix, .. } => prefix.as_str(),
                _ => path,
            };
            member = member
                .strip_prefix(prefix)
                .context("resource outside Boot directory")?
                .to_owned();
        }
        let bytes = resource_bytes(&member, bytes, &self.bundles)?;
        if crate::wasm::split::enabled()
            && let Some(library) = entry.library
        {
            crate::wasm::split::mark_unit(library + 1, unjw_crypto::sha256(&bytes)?);
        }
        // Module readers and multi-release loaders expose the selected
        // member's real name even when the lookup omitted the trailing slash.
        if entry.directory_alias
            && !self.resource_in_named_module(entry)
            && !self.resource_is_multi_release(entry)
        {
            member.pop();
        }
        Ok((bytes, stored, member, origin))
    }

    fn read_raw_resource(&mut self, entry: ResourceEntry) -> Result<(Vec<u8>, bool, String)> {
        let (bytes, stored, name) = if let Some(library) = entry.library {
            // The application unit precedes the dependency units.
            let unit = &self.units[library + 1];
            match &mut self.dependencies[library] {
                Dependency::Jar(jar) => {
                    if let Some(member) = unit.boot_members.get(&entry.index) {
                        let mut input = jar.clone().into_inner();
                        let mut file = member
                            .as_ref()
                            .with_reader(&mut input, Default::default())?;
                        let stored = file.compression() == zip::CompressionMethod::Stored;
                        let name = file.name()?.into_owned();
                        Ok((read_all(&mut file)?, stored, name))
                    } else {
                        read_raw_resource(jar, entry.index)
                    }
                }
                Dependency::ExternalPrefix { archive, .. } => {
                    read_raw_resource(archive, entry.index)
                }
                Dependency::Prefix => {
                    read_raw_resource(self.root.as_mut().expect("root archive"), entry.index)
                }
                Dependency::Directory(directory) => {
                    if let Some(file) = unit.entries.get(entry.index) {
                        let path = directory.member(&file.archive_name);
                        let bytes = fs::read(&path)
                            .with_context(|| format!("reading resource {}", path.display()))?;
                        Ok((bytes, true, file.archive_name.clone()))
                    } else {
                        let listing = &directory.listings[entry.index - unit.entries.len()];
                        Ok((listing.encoded_names(), true, listing.path.clone()))
                    }
                }
            }
        } else {
            read_raw_resource(self.root.as_mut().expect("root archive"), entry.index)
        }?;
        self.verify_member(entry.library, &name, &bytes)?;
        Ok((bytes, stored, name))
    }

    pub(crate) fn pack_bindings(
        &mut self,
        pack: &mut crate::wasm::archive_runtime::resources::Builder,
    ) -> Result<()> {
        let suffix = ".class".encode_utf16().collect::<Vec<_>>();
        let mut members = HashSet::new();
        let mut included = HashSet::new();
        for (name, matches) in self.resource_names() {
            if !name.ends_with(&suffix) {
                continue;
            }
            for entry in matches.entries {
                if entry.directory_alias || !members.insert(entry) {
                    continue;
                }
                let (body, _, _) = self.read_raw_resource(entry)?;
                link_body(pack, &mut included, entry.library, &body)?;
            }
        }
        // Name lookup above picks one copy. JarFile.entries() can also
        // expose earlier declarations, each with its own implementation digest.
        let root = self.root.as_ref().expect("root archive");
        if root.has_duplicate_names() {
            let selected = selected_classes(root)?;
            self.load_signatures(None)?;
            let plan = self.signing.get(&None).and_then(Option::as_ref);
            with_archive_reader(&mut self.root, |input| {
                pack_shadowed_classes(input, &selected, None, plan, pack, &mut included)
            })?;
        }
        for index in 0..self.dependencies.len() {
            if let Dependency::Jar(jar) = &self.dependencies[index]
                && jar.has_duplicate_names()
            {
                let mut selected = selected_classes(jar)?;
                for (&slot, member) in self.units[index + 1].boot_members.iter() {
                    if selected.remove(&jar.by_index_data(slot)?.central_header_start()) {
                        selected.insert(member.central_header_start());
                    }
                }
                let input = jar.clone().into_inner();
                self.load_signatures(Some(index))?;
                let plan = self.signing.get(&Some(index)).and_then(Option::as_ref);
                pack_shadowed_classes(input, &selected, Some(index), plan, pack, &mut included)?;
            }
        }
        Ok(())
    }

    pub(crate) fn linkage_namespace(&mut self) -> Result<[u8; 32]> {
        with_archive_reader(&mut self.root, |input| {
            input.rewind()?;
            let mut digest = unjw_crypto::Sha256::new()?;
            let mut buffer = [0; 16384];
            loop {
                let count = input.read(&mut buffer)?;
                if count == 0 {
                    return Ok(digest.finish()?);
                }
                digest.update(&buffer[..count])?;
            }
        })
        .context("hashing the application archive for Wasm class linkage")
    }

    pub(crate) fn resource_is_multi_release(&self, entry: ResourceEntry) -> bool {
        let unit = &self.units[entry.library.map_or(0, |library| library + 1)];
        self.release >= 9 && !self.jar_view.disabled && multi_release(&unit.manifest)
    }

    // Capture file URL metadata at deployment time. The host may no longer
    // have access to the directory when the Wasm artifact is executed.
    pub(crate) fn directory_metadata(&self, entry: ResourceEntry) -> Option<fs::Metadata> {
        let library = entry.library?;
        let Dependency::Directory(directory) = &self.dependencies[library] else {
            return None;
        };
        let files = &self.units[library + 1].entries;
        let name = if let Some(file) = files.get(entry.index) {
            &file.archive_name
        } else {
            &directory.listings[entry.index - files.len()].path
        };
        fs::metadata(directory.member(name)).ok()
    }

    // The immutable index is shared only after byte-for-byte comparison.
    // Its address is stable while this archive owns every class path unit.
    // Directory aliases can change the member spelling in named modules.
    pub(crate) fn shared_jar_member(&self, entry: ResourceEntry) -> Option<((usize, usize), &str)> {
        let library = entry.library?;
        let unit = &self.units[library + 1];
        if entry.directory_alias
            || Arc::strong_count(&unit.index) < 2
            || !matches!(self.dependencies[library], Dependency::Jar(_))
        {
            return None;
        }
        Some(((Arc::as_ptr(&unit.index) as usize, entry.index), &unit.path))
    }

    pub(crate) fn resource_is_zip(&self, entry: ResourceEntry) -> bool {
        entry.library.is_none_or(|library| {
            matches!(
                self.dependencies[library],
                Dependency::Jar(_) | Dependency::Prefix | Dependency::ExternalPrefix { .. }
            )
        })
    }

    // The launcher exposes even unusable libraries in getURLs(). Only valid
    // archives become units, so retain the physical ordering from the ZIP.
    pub(crate) fn boot_paths(&self) -> Result<Vec<String>> {
        let prefix = match self.kind {
            Kind::SpringBootJar => "BOOT-INF/lib/",
            Kind::SpringBootWar => "WEB-INF/lib/",
            _ => return Ok(Vec::new()),
        };
        let root = self.root.as_ref().expect("root archive");
        let classes = &self.units[0].path;
        let paths = deployment_paths(root, prefix, classes, self.kind, &self.launch)?;
        let mut ordered = self.launch.external.clone();
        ordered.extend(
            paths
                .into_iter()
                .map(|(_, path)| (self.launch.priority(&path).unwrap_or(usize::MAX), path)),
        );
        if !self.launch.external.is_empty() {
            ordered.sort_by_key(|entry| entry.0);
        }
        Ok(ordered.into_iter().map(|(_, path)| path).collect())
    }

    /// Boot exposes the original nested ZIP length even when class bodies
    /// are replaced with smaller declaration stubs in the resource store.
    pub(crate) fn boot_lengths(&mut self) -> Result<Vec<(Option<String>, i64)>> {
        let mut lengths = Vec::new();
        let mut directories = BTreeMap::new();
        for (index, unit) in self.units.iter().enumerate() {
            if unit.path.starts_with("@external/") {
                continue;
            }
            if let Some(bytes) = self.dependency_bytes(index) {
                lengths.push((Some(unit.path.clone()), i64::try_from(bytes.len())?));
            } else if unit.path.ends_with('/') {
                // Each projected directory has its own end-of-central-directory record.
                directories.insert(unit.path.as_bytes(), 22u64);
            }
        }
        if !directories.is_empty() {
            with_archive_reader(&mut self.root, |input| {
                boot_members::directory_lengths(input, &mut directories)
            })?;
            for (path, length) in directories {
                lengths.push((Some(std::str::from_utf8(path)?.to_owned()), i64::try_from(length)?));
            }
        }
        Ok(lengths)
    }

    pub(crate) fn resource_archives(
        &mut self,
        pack: &mut crate::wasm::archive_runtime::resources::Builder,
    ) -> Result<Vec<(Option<String>, i64)>> {
        // Pack each view immediately so the root and all generated directory
        // ZIPs never have to coexist in memory.
        let key = pack
            .root_jar(&mut self.root, &self.bundles)
            .context("building the root JAR resource view")?;
        let mut archives = vec![(None, key)];
        for unit in &self.units {
            if !matches!(self.kind, Kind::SpringBootJar | Kind::SpringBootWar) {
                break;
            }
            let mut external = match unit.library.map(|i| &mut self.dependencies[i]) {
                Some(Dependency::ExternalPrefix { archive, .. }) => Some(archive),
                Some(Dependency::Prefix) => None,
                None if unit.scope == Scope::Application => None,
                _ => continue,
            };
            // JarURLConnection exposes the classes directory as a JAR whose
            // entry names are relative to the application class path root.
            let mut classes = zip::ZipWriter::new(Cursor::new(Vec::new()));
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            // Directory roots do not overlay multi-release entries, but the
            // physical META-INF/versions/... names still resolve via getResources.
            // JarURLConnection must see the same members in central-directory order.
            let mut entries = unit
                .entries
                .iter()
                .chain(&unit.version_resources)
                .collect::<Vec<_>>();
            entries.sort_unstable_by_key(|entry| entry.index);
            for entry in entries {
                let name = entry.name.as_str();
                if name.is_empty() || name.ends_with(".java") {
                    continue;
                }
                if name.ends_with('/') {
                    classes.add_directory(name, options)?;
                } else {
                    let (data, _, _) = match external.as_deref_mut() {
                        Some(jar) => read_raw_resource(jar, entry.index)?,
                        None => read_raw_resource(
                            self.root.as_mut().expect("root archive"),
                            entry.index,
                        )?,
                    };
                    // Class and nested ZIP spans must remain addressable by
                    // the resource packer. Each entry is virtualized once.
                    classes.start_file(name, options)?;
                    classes.write_all(&resource_bytes(name, data, &self.bundles)?)?;
                }
            }
            archives.push((
                Some(unit.path.clone()),
                pack.virtual_jar(&classes.finish()?.into_inner())?,
            ));
        }
        for (index, dependency) in self.dependencies.iter().enumerate() {
            if let Dependency::Jar(jar) = dependency {
                let name = self.units[index + 1].path.clone();
                let bytes = jar.clone().into_inner().into_inner();
                archives.push((Some(name), pack.dependency_jar(&bytes, &self.bundles)?));
            }
        }
        Ok(archives)
    }

    /// Bytes of the exact dependency selected by class-path resolution.
    pub(crate) fn dependency_bytes(&self, unit: usize) -> Option<Bytes> {
        match self.dependencies.get(self.units.get(unit)?.library?)? {
            Dependency::Jar(jar) => Some(jar.clone().into_inner().into_inner()),
            _ => None,
        }
    }

    pub fn read_entry(&mut self, unit: usize, entry: usize) -> Result<Vec<u8>> {
        let bytes = self.with_entry(unit, entry, read_all)?;
        self.verify_entry(unit, entry, &bytes)?;
        Ok(bytes)
    }

    /// Reads an exact member name without multi-release classpath selection.
    pub fn read_member(&mut self, unit: usize, archive_name: &str) -> Result<Vec<u8>> {
        self.read_member_with_modified(unit, archive_name)
            .map(|(bytes, _)| bytes)
    }

    pub(crate) fn target_release(&self) -> u16 {
        self.release
    }

    pub(crate) fn read_member_with_modified(
        &mut self,
        unit: usize,
        archive_name: &str,
    ) -> Result<(Vec<u8>, Option<i64>)> {
        let (bytes, modified) = self.with_member(unit, archive_name, |entry| {
            let bytes = read_all(entry)?;
            Ok((bytes, entry.modified_seconds()))
        })?;
        self.verify_member(self.units[unit].library, archive_name, &bytes)?;
        Ok((bytes, modified))
    }

    fn with_member<T>(
        &mut self,
        unit: usize,
        archive_name: &str,
        read_entry: impl FnOnce(&mut dyn ArchiveMember) -> Result<T>,
    ) -> Result<T> {
        let unit = self
            .units
            .get(unit)
            .context("archive unit index out of bounds")?;
        let read = || -> String { format!("reading {archive_name} in {}", unit.path) };
        match unit.library.map(|library| &mut self.dependencies[library]) {
            Some(Dependency::ExternalPrefix { archive, .. }) => {
                read_entry(&mut archive.by_name(archive_name).with_context(read)?)
            }
            Some(Dependency::Jar(jar)) => {
                if let Some(member) = jar
                    .index_for_name(archive_name)
                    .and_then(|slot| unit.boot_members.get(&slot))
                {
                    let mut input = jar.clone().into_inner();
                    return read_entry(
                        &mut member
                            .as_ref()
                            .with_reader(&mut input, Default::default())?,
                    );
                }
                read_entry(&mut jar.by_name(archive_name).with_context(read)?)
            }
            Some(Dependency::Directory(directory)) => {
                ensure!(
                    unit.entries
                        .binary_search_by(|entry| entry.name.as_str().cmp(archive_name))
                        .is_ok(),
                    "member {archive_name} is absent from {}",
                    unit.path,
                );
                let mut file = fs::File::open(directory.member(archive_name)).with_context(read)?;
                read_entry(&mut file)
            }
            Some(Dependency::Prefix) | None => read_entry(
                &mut self
                    .root
                    .as_mut()
                    .expect("root archive")
                    .by_name(archive_name)
                    .with_context(read)?,
            ),
        }
        .with_context(read)
    }

    /// Reads the classfile header for reporting the major and minor version.
    pub fn class_version(&mut self, unit: usize, entry: usize) -> Result<ClassVersion> {
        self.with_entry(unit, entry, |file| {
            let mut header = [0; 8];
            file.read_exact(&mut header)?;
            ensure!(
                header[..4] == [0xca, 0xfe, 0xba, 0xbe],
                "invalid classfile magic"
            );
            Ok(ClassVersion {
                minor: u16::from_be_bytes([header[4], header[5]]),
                major: u16::from_be_bytes([header[6], header[7]]),
            })
        })
    }

    fn with_entry<T>(
        &mut self,
        unit: usize,
        entry: usize,
        load: impl FnOnce(&mut dyn Read) -> Result<T>,
    ) -> Result<T> {
        let unit = self
            .units
            .get(unit)
            .context("archive unit index out of bounds")?;
        let entry = unit
            .entries
            .get(entry)
            .context("archive entry index out of bounds")?;
        let read = || format!("reading {} in {}", entry.archive_name, unit.path);
        match unit.library.map(|library| &mut self.dependencies[library]) {
            Some(Dependency::ExternalPrefix { archive, .. }) => {
                load(&mut archive.by_index(entry.index).with_context(read)?)
            }
            Some(Dependency::Jar(jar)) => {
                if let Some(member) = unit.boot_members.get(&entry.index) {
                    let mut input = jar.clone().into_inner();
                    return load(
                        &mut member
                            .as_ref()
                            .with_reader(&mut input, Default::default())?,
                    );
                }
                load(&mut jar.by_index(entry.index).with_context(read)?)
            }
            Some(Dependency::Directory(directory)) => load(
                &mut fs::File::open(directory.member(&entry.archive_name)).with_context(read)?,
            ),
            Some(Dependency::Prefix) | None => load(
                &mut self
                    .root
                    .as_mut()
                    .expect("root archive")
                    .by_index(entry.index)
                    .with_context(read)?,
            ),
        }
        .with_context(read)
    }
}

fn deployment_kind<R: Read + Seek>(
    archive: &ZipArchive<R>,
    main: Option<&str>,
    war: bool,
) -> Result<Kind> {
    // A launcher selects its own class path even if the application bundles
    // resources or templates that resemble a different deployment layout.
    let launcher = main
        .and_then(|name| name.strip_prefix("org.springframework.boot.loader."))
        .map(|name| name.strip_prefix("launch.").unwrap_or(name));
    match launcher {
        Some("JarLauncher" | "PropertiesLauncher") => return Ok(Kind::SpringBootJar),
        Some("WarLauncher") => return Ok(Kind::SpringBootWar),
        Some(name) if war && name.ends_with("Launcher") => return Ok(Kind::SpringBootWar),
        _ if war => return Ok(Kind::War),
        _ if main.is_some() && !launcher.is_some_and(|name| name.ends_with("Launcher")) => {
            return Ok(Kind::Jar);
        }
        _ => {}
    }

    // Preserve layout inference for archives without a main class and for
    // other Boot launchers whose names don't identify a JAR or WAR.
    let mut web_layout = false;
    for name in archive.file_names() {
        let name = name.context("reading an archive member name")?;
        if name.starts_with("BOOT-INF/classes/") || name.starts_with("BOOT-INF/lib/") {
            return Ok(Kind::SpringBootJar);
        }
        web_layout |= name.starts_with("WEB-INF/");
    }
    Ok(match (web_layout, launcher) {
        (true, Some(_)) => Kind::SpringBootWar,
        (true, None) => Kind::War,
        (false, _) => Kind::Jar,
    })
}

fn manifest<R: Read + Seek>(archive: &mut ZipArchive<R>, release: u16) -> Result<Manifest> {
    match manifest_bytes(archive, release)? {
        Some(bytes) => Manifest::parse(&bytes, release),
        None => Ok(Manifest::default()),
    }
}

fn manifest_bytes<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    release: u16,
) -> Result<Option<Bytes>> {
    use crate::wasm::archive_runtime::jar_manifest::ManifestIndex;
    let mut index = ManifestIndex::default();
    for (position, name) in archive.file_names_raw().enumerate() {
        if name.eq_ignore_ascii_case(ManifestIndex::PATH) {
            let entry = archive.by_index_data(position)?;
            index.observe(name, position, entry.central_header_start());
        }
    }
    index
        .selected(release)
        .map(|i| read(archive, i).map(Bytes::from))
        .transpose()
}

fn multi_release(manifest: &Manifest) -> bool {
    manifest
        .get("Multi-Release")
        .is_some_and(|value| value.eq_ignore_ascii_case("true"))
}

fn deployment_paths<R: Read + Seek>(
    archive: &ZipArchive<R>,
    prefix: &str,
    classes: &str,
    kind: Kind,
    launch: &boot::Launch,
) -> Result<Vec<(usize, String)>> {
    // Boot uses classpath.idx only for exploded deployments. In a packaged
    // archive, the central directory determines class and resource precedence.
    let mut candidates = Vec::new();
    for (index, name) in archive.file_names().enumerate() {
        let name = name.context("reading a nested JAR member name")?;
        let priority = launch.priority(&name);
        if priority.is_some()
            || (kind != Kind::War && name == classes)
            || library_candidate(&name, prefix, kind)
        {
            candidates.push((priority.unwrap_or(usize::MAX), index, name.into_owned()));
        }
    }
    // Assign each path to its first matching prefix. Stable sorting retains
    // central-directory order within a prefix and across the default path.
    if !launch.paths.is_empty() {
        candidates.sort_by_key(|item| item.0);
    }
    Ok(candidates
        .into_iter()
        .map(|(_, index, path)| (index, path))
        .collect())
}

// Servlet class loading and web fragment discovery use the same immediate
// children of WEB-INF/lib. The Boot launcher has its own class path rules.
pub(crate) fn war_library_name(path: &str) -> Option<&str> {
    path.strip_prefix("WEB-INF/lib/")
        .filter(|name| !name.contains('/') && name.ends_with(".jar"))
}

fn library_candidate(name: &str, prefix: &str, kind: Kind) -> bool {
    match kind {
        Kind::Jar => false,
        Kind::War => war_library_name(name).is_some(),
        Kind::SpringBootJar | Kind::SpringBootWar => {
            !name.ends_with('/')
                && (name.starts_with(prefix)
                    || kind == Kind::SpringBootWar && name.starts_with("WEB-INF/lib-provided/"))
        }
    }
}

use crate::wasm::archive_runtime::jar_manifest::{BASE_FEATURE, VersionedDirectories, overlay_feature};

fn index<R: Read + Seek>(
    archive: &ZipArchive<R>,
    target: u32,
    mr: bool,
    select: impl for<'a> Fn(&'a str) -> Option<&'a str>,
) -> Result<(Vec<Entry>, Vec<Entry>)> {
    index_for_loader(archive, target, JarView::default(), false, mr, select)
}

fn index_for_loader<R: Read + Seek>(
    archive: &ZipArchive<R>,
    target: u32,
    view: JarView,
    boot_nested: bool,
    mr: bool,
    select: impl for<'a> Fn(&'a str) -> Option<&'a str>,
) -> Result<(Vec<Entry>, Vec<Entry>)> {
    let directories = VersionedDirectories::for_loader(target, boot_nested);
    let target = target.min(view.ceiling.unwrap_or(target));
    let mr = mr && (!view.disabled || boot_nested);
    let mut versions = Vec::new();
    let mut selected = Vec::new();
    let mut file_versions = HashSet::new();
    for (index, archive_name) in archive.file_names().enumerate() {
        let archive_name = archive_name.context("reading an archive member name")?;
        let Some(path) = select(&archive_name).filter(|path| !path.is_empty()) else {
            continue;
        };
        // Explicit version paths bypass release selection, including on Java 8.
        let entries = if let Some(rest) = path.strip_prefix("META-INF/versions/") {
            if mr
                && directories == VersionedDirectories::WithFiles
                && !path.ends_with('/')
                && let Some((number, _)) = rest.split_once('/')
                && !file_versions.contains(number)
            {
                file_versions.insert(number.to_owned());
            }
            &mut versions
        } else {
            &mut selected
        };
        entries.push(Entry {
            name: path.to_owned(),
            archive_name: archive_name.into_owned(),
            release: None,
            index,
        });
    }
    sort_entries(&mut versions);
    // Boot and OpenJDK 17/21 discover releases from files, not directories.
    // Select after reading the central directory so member order is irrelevant.
    if mr && target > BASE_FEATURE as u32 {
        let mut overrides = HashMap::new();
        for entry in &versions {
            let Some((name, release)) =
                effective_path(&entry.name, target, directories, &file_versions)
            else {
                continue;
            };
            let current = overrides.entry(name).or_insert((release, entry));
            if current.0 < release {
                *current = (release, entry);
            }
        }
        selected.extend(overrides.into_iter().map(|(name, (release, entry))| Entry {
            name: name.to_owned(),
            archive_name: entry.archive_name.clone(),
            release: Some(release),
            index: entry.index,
        }));
    }
    sort_entries(&mut selected);
    Ok((selected, versions))
}

// Sort directly on the entry strings instead of allocating another copy of
// every name as a tree key. Prefer the version override, then the first
// physical occurrence, and leave the result ready for binary search.
fn sort_entries(entries: &mut Vec<Entry>) {
    entries.sort_unstable_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| b.release.cmp(&a.release))
            .then_with(|| a.index.cmp(&b.index))
    });
    entries.dedup_by(|a, b| a.name == b.name);
    entries.shrink_to_fit();
}

fn effective_path<'a>(
    path: &'a str,
    target: u32,
    directories: VersionedDirectories,
    file_versions: &HashSet<String>,
) -> Option<(&'a str, u32)> {
    let (number, name) = path.strip_prefix("META-INF/versions/")?.split_once('/')?;
    let release = overlay_feature(number)? as u32;
    if release > target
        || name.is_empty()
        || name.starts_with("META-INF/")
        || (name.ends_with('/')
            && match directories {
                VersionedDirectories::All => false,
                VersionedDirectories::WithFiles => !file_versions.contains(number),
                VersionedDirectories::None => true,
            })
    {
        return None;
    }
    Some((name, release))
}

// ZipArchive owns its reader. Restore the name index even when processing
// the physical records fails so the caller can still use the deployment.
pub(crate) fn with_archive_reader<R: Read + Seek, T>(
    root: &mut Option<ZipArchive<R>>,
    visit: impl FnOnce(&mut R) -> Result<T>,
) -> Result<T> {
    let mut input = root.take().expect("root archive").into_inner();
    let result = visit(&mut input);
    *root = Some(ZipArchive::new(input).context("reopening the application archive")?);
    result
}

fn selected_classes<R: Read + Seek>(jar: &ZipArchive<R>) -> Result<HashSet<u64>> {
    let mut offsets = HashSet::new();
    for (index, name) in jar.file_names_raw().enumerate() {
        if name.ends_with(b".class") {
            offsets.insert(jar.by_index_data(index)?.central_header_start());
        }
    }
    Ok(offsets)
}

fn pack_shadowed_classes<R: Read + Seek>(
    input: R,
    selected: &HashSet<u64>,
    library: Option<usize>,
    plan: Option<&super::jar_signing::Plan>,
    pack: &mut crate::wasm::archive_runtime::resources::Builder,
    included: &mut HashSet<[u8; 32]>,
) -> Result<()> {
    let mut archive = zip::unstable::read::ZipIterable::try_new(input, Default::default())?;
    let files = archive.files()?;
    while let Some(entry) = files.next() {
        let entry = entry?;
        if !entry.name_raw().ends_with(b".class")
            || selected.contains(&entry.central_header_start())
        {
            continue;
        }
        let name = entry.name()?.into_owned();
        let mut file = entry.with_reader(files.reader_mut(), zip::ZipReadOptions::new())?;
        let body = read_all(&mut file)?;
        signatures::verify_member_bytes(plan, &name, &body)?;
        link_body(pack, included, library, &body)?;
    }
    Ok(())
}

fn link_body(
    pack: &mut crate::wasm::archive_runtime::resources::Builder,
    included: &mut HashSet<[u8; 32]>,
    library: Option<usize>,
    body: &[u8],
) -> Result<()> {
    let digest = unjw_crypto::sha256(body)?;
    if let Some(library) = library {
        crate::wasm::split::mark_unit(library + 1, digest);
    }
    if included.insert(digest)
        && let Err(error) = pack.link(&digest, body, true)
    {
        // No class can bind a header-only resource. Keep image encoder
        // failures visible for all complete declarations.
        if super::classfile::bound_declaration_stub(body)?.len() > 8 {
            return Err(error);
        }
    }
    Ok(())
}

fn read<R: Read + Seek>(archive: &mut ZipArchive<R>, index: usize) -> Result<Vec<u8>> {
    read_all(&mut archive.by_index(index)?)
}

fn read_raw_resource<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    index: usize,
) -> Result<(Vec<u8>, bool, String)> {
    let mut file = archive.by_index(index)?;
    let stored = file.compression() == zip::CompressionMethod::Stored;
    let name = file.name().context("reading a resource name")?.into_owned();
    let bytes = read_all(&mut file).with_context(|| format!("reading resource {name}"))?;
    Ok((bytes, stored, name))
}

pub(crate) fn resource_bytes(name: &str, bytes: Vec<u8>, bundles: &BundleFilter) -> Result<Vec<u8>> {
    if name.ends_with(".class") {
        super::classfile::bound_declaration_stub(&bytes)
            .with_context(|| format!("building a virtual class for {name}"))
    } else if crate::wasm::archive_runtime::resources::is_archive(name, &bytes) {
        crate::wasm::archive_runtime::resources::virtualize(name, bytes, bundles)
    } else {
        Ok(bytes)
    }
}

fn modified_millis(modified: std::time::SystemTime) -> i64 {
    match modified.duration_since(std::time::UNIX_EPOCH) {
        Ok(time) => time.as_millis().try_into().unwrap_or(0),
        Err(error) => -i64::try_from(error.duration().as_millis()).unwrap_or(0),
    }
}

pub(crate) trait ArchiveMember: Read {
    /// Modification time in Unix seconds.
    fn modified_seconds(&self) -> Option<i64>;
}

impl ArchiveMember for fs::File {
    fn modified_seconds(&self) -> Option<i64> {
        self.metadata()
            .ok()?
            .modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_secs()
            .try_into()
            .ok()
    }
}

impl<R: Read> ArchiveMember for zip::read::ZipFile<'_, R> {
    fn modified_seconds(&self) -> Option<i64> {
        // DOS timestamps have no time zone. Treat them as UTC in the deployment.
        let date = self.last_modified()?;
        let date = jiff::civil::DateTime::new(
            i16::try_from(date.year()).ok()?,
            date.month() as i8,
            date.day() as i8,
            date.hour() as i8,
            date.minute() as i8,
            date.second() as i8,
            0,
        )
        .ok()?;
        Some(
            date.to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .ok()?
                .timestamp()
                .as_second(),
        )
    }
}

fn read_all(entry: &mut dyn Read) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    // Run each fixture in its own process so peak RSS belongs to one deployment.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "requires a fixture from tests/measure-{archive-copies,boot-index}.sh"]
    fn measure_archive_index() -> anyhow::Result<()> {
        let path = std::path::PathBuf::from(std::env::var("UNJW_MEASURE_ARCHIVE")?);
        let archive = BinaryArchive::open_deployment(
            std::fs::File::open(&path)?,
            JavaVersion::default(),
            path.extension().is_some_and(|ext| ext == "war"),
            Default::default(),
            &Default::default(),
            Some(&path),
        )?;
        if let Ok(count) = std::env::var("UNJW_EXPECT_DEPENDENCIES") {
            let dependencies = archive.units().iter().filter(|u| u.scope == Scope::Dependency);
            assert_eq!(dependencies.count(), count.parse::<usize>()?);
        }
        std::hint::black_box(archive.class_index());
        let status = std::fs::read_to_string("/proc/self/status")?;
        let peak = status.lines().find(|line| line.starts_with("VmHWM:")).unwrap();
        println!("{} {peak}", path.display());
        Ok(())
    }

    #[test]
    fn derives_automatic_module_names_and_reads_service_configurations() {
        let jar = zip(&[
            (
                "META-INF/MANIFEST.MF",
                b"Manifest-Version: 1.0\r\nAutomatic-Module-Name: example.providers\r\n\r\n",
            ),
            ("providers/First.class", b""),
            ("providers/Second.class", b""),
            (
                "META-INF/services/api.Service",
                b" # comment\r\n providers.Second # second\r providers.First\n",
            ),
            ("META-INF/services/bad/name", b"ignored\n"),
        ]);
        let target = JavaVersion::Java11;
        let mut archive = BinaryArchive::open_class_path(Cursor::new(jar), target).unwrap();
        let name = archive
            .automatic_name("unrelated-name-1.0.jar", target)
            .unwrap();
        let descriptor = archive.read_automatic_module(name, target, false).unwrap();
        assert_eq!(descriptor.name, "example.providers");
        assert!(descriptor.automatic);
        assert_eq!(descriptor.exports, vec![("providers".into(), Vec::new())]);
        assert_eq!(
            descriptor.provides,
            vec![(
                "api/Service".into(),
                vec!["providers/Second".into(), "providers/First".into()]
            )]
        );

        let plain_jar = zip(&[("providers/First.class", b"")]);
        let plain = BinaryArchive::open_class_path(Cursor::new(plain_jar), target).unwrap();
        assert_eq!(
            plain
                .automatic_name("..example--providers-1.0-SNAPSHOT.jar", target)
                .unwrap(),
            "example.providers"
        );
        assert!(plain.automatic_name("example-2x.jar", target).is_err());
    }

    #[test]
    fn java8_extensions_precede_boot_and_war_without_reassigning_library_ids() {
        let dirs = tempfile::tempdir().unwrap();
        let first = dirs.path().join("first");
        let last = dirs.path().join("last");
        for folder in [&first, &last] {
            std::fs::create_dir(folder).unwrap();
        }
        let jar = |value: &'static [u8]| zip(&[("order", value), ("pkg/Choice.class", value)]);
        std::fs::write(first.join("z.jar"), jar(b"first")).unwrap();
        std::fs::write(first.join("meta-index"), jar(b"ignored")).unwrap();
        std::fs::write(last.join("a.zip"), jar(b"last")).unwrap();
        std::fs::write(last.join("readme"), b"not a zip").unwrap();
        let dirs = std::env::join_paths([&first, &last, &first]).unwrap();
        let nested = jar(b"nested");
        for (war, lib, classes) in [
            (false, "BOOT-INF/lib/lib.jar", "BOOT-INF/classes/"),
            (true, "WEB-INF/lib/lib.jar", "WEB-INF/classes/"),
        ] {
            let bytes = zip(&[
                ("order", b"outer"),
                (classes, b""),
                (&format!("{classes}order"), b"app"),
                (lib, &nested),
            ]);
            let mut archive =
                BinaryArchive::open(Cursor::new(bytes), JavaVersion::Java8, war).unwrap();
            archive.install_extensions(dirs.to_str().unwrap()).unwrap();
            assert_eq!(archive.units()[1].path, lib);
            assert_eq!(
                archive.class_index().candidates("pkg/Choice"),
                &[(2, 1), (3, 1), (1, 1)]
            );
            let names = archive.resource_names();
            let rows = &names[&"order".encode_utf16().collect::<Vec<_>>()];
            assert_eq!(rows.extension_count, 2);
            let values: Vec<_> = rows
                .entries
                .iter()
                .map(|&entry| archive.read_resource(entry).unwrap().0)
                .collect();
            let mut expected = vec![b"first".as_slice(), b"last"];
            if !war {
                expected.push(b"outer");
            }
            expected.extend([b"app".as_slice(), b"nested"]);
            assert_eq!(values, expected);
        }
    }

    #[test]
    fn boot_classpath_follows_directory_position_and_keeps_unit_ids() {
        let first = zip(&[("order", b"first")]);
        let last = zip(&[("order", b"last")]);
        let fat = zip(&[
            ("BOOT-INF/lib/z.jar", &first),
            ("BOOT-INF/classes/", b""),
            ("BOOT-INF/classes/order", b"app"),
            ("BOOT-INF/lib/a.jar", &last),
            ("BOOT-INF/classpath.idx", b"ignored in a packaged archive"),
        ]);
        let mut archive =
            BinaryArchive::open(Cursor::new(fat), JavaVersion::Java25, false).unwrap();
        assert_eq!(archive.unit_order().collect::<Vec<_>>(), [1, 0, 2, 3]);
        assert_eq!(archive.read_entry(0, 0).unwrap(), b"app");
        let names = archive.resource_names();
        let order = &names[&"order".encode_utf16().collect::<Vec<_>>()];
        let values: Vec<_> = order
            .entries
            .iter()
            .map(|&entry| archive.read_resource(entry).unwrap().0)
            .collect();
        assert_eq!(values, [b"first".as_slice(), b"app", b"last"]);
    }

    #[test]
    fn boot_and_standard_loaders_index_the_same_bytes_independently() {
        let library = zip(&[
            (
                "META-INF/MANIFEST.MF",
                b"Manifest-Version: 1.0\r\nMulti-Release: false\r\n\r\n",
            ),
            ("demo/C.class", b"base"),
            ("META-INF/versions/21/demo/C.class", b"twenty-one"),
        ]);
        for first in [false, true] {
            let mut archives = class_path::Archives::default();
            let bytes = Bytes::from(library.clone());
            for boot in [first, !first, first] {
                let (unit, _) = archives
                    .open_bytes(bytes.clone())
                    .unwrap()
                    .into_loader_unit(JavaVersion::Java25, boot)
                    .unwrap();
                let entry = unit
                    .entries
                    .iter()
                    .find(|e| e.name == "demo/C.class")
                    .unwrap();
                assert_eq!(entry.release, boot.then_some(21));
            }
        }
    }

    #[test]
    fn shared_library_index_preserves_origins_and_release_selection() {
        let library = zip(&[
            (
                "META-INF/MANIFEST.MF",
                b"Manifest-Version: 1.0\r\nMulti-Release: true\r\n\r\n",
            ),
            ("demo/C.class", b"base"),
            ("META-INF/versions/17/demo/C.class", b"seventeen"),
        ]);
        let mut archives = class_path::Archives::default();
        let a = archives.open_bytes(Bytes::from(library.clone())).unwrap();
        let b = archives.open_bytes(Bytes::from(library.clone())).unwrap();
        let (first, _) = a.clone().into_unit(JavaVersion::Java17).unwrap();
        let (second, _) = b.into_unit(JavaVersion::Java17).unwrap();
        assert!(Arc::ptr_eq(&first.index, &second.index));
        let (legacy, _) = a.into_unit(JavaVersion::Java8).unwrap();
        assert!(!Arc::ptr_eq(&first.index, &legacy.index));
        assert_eq!(legacy.entries.last().unwrap().release, None);
        assert_eq!(first.entries.last().unwrap().release, Some(17));
        assert_eq!(first.version_resources.len(), 1);

        let war = zip(&[
            ("WEB-INF/lib/a.jar", &library),
            ("WEB-INF/lib/b.jar", &library),
        ]);
        let mut archive = BinaryArchive::open(Cursor::new(war), JavaVersion::Java17, true).unwrap();
        let units = archive.units();
        assert!(Arc::ptr_eq(&units[1].index, &units[2].index));
        assert_ne!(units[1].path, units[2].path);
        let index = archive.class_index();
        let candidates = index.candidates("demo/C");
        assert_eq!(candidates.len(), 2);
        assert_ne!(candidates[0].0, candidates[1].0);
        for &(unit, entry) in candidates {
            assert_eq!(archive.read_entry(unit, entry).unwrap(), b"seventeen");
        }
    }

    #[test]
    fn boot_libraries_share_bytes_across_views_and_loaders() {
        let dir = tempfile::tempdir().unwrap();
        let target = JavaVersion::Java25;
        let inner = zip(&[("choice", b"nested")]);
        let outer = zip(&[
            ("lib/", b""),
            ("lib/inner.jar", &inner),
            ("choice", b"external"),
        ]);
        let file = dir.path().join("tools.jar");
        fs::write(&file, &outer).unwrap();
        let app = zip(&[
            ("META-INF/MANIFEST.MF", b"Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher\r\nClass-Path: tools.jar\r\n\r\n"),
            ("BOOT-INF/classes/", b""),
        ]);
        let open = || {
            let mut archive = BinaryArchive::open_with_launcher(
                Cursor::new(app.clone()),
                target,
                false,
                HashMap::from([
                    (
                        "loader.home".into(),
                        dir.path().to_str().unwrap().to_owned(),
                    ),
                    ("loader.path".into(), "tools.jar!/lib,tools.jar".into()),
                ]),
                &HashMap::new(),
            )?;
            archive.resolve_manifest_class_path(&dir.path().join("app.jar"), target)?;
            Ok::<_, anyhow::Error>(archive)
        };
        let mut archive = open().unwrap();
        let mut views = Vec::new();
        for dep in &archive.dependencies {
            let jar = match dep {
                Dependency::Jar(jar) | Dependency::ExternalPrefix { archive: jar, .. } => jar,
                _ => unreachable!(),
            };
            views.push(jar.clone().into_inner().into_inner());
        }
        // A directory view, the inner library, the child URL and the parent URL.
        assert_eq!(views.len(), 4);
        let units = archive.units();
        assert!(Arc::ptr_eq(&units[3].index, &units[4].index));
        assert!(!Arc::ptr_eq(&units[1].index, &units[3].index));
        assert_eq!(views[0].as_ptr(), views[2].as_ptr());
        assert_eq!(views[0].as_ptr(), views[3].as_ptr());
        assert!(views[0].as_ptr_range().contains(&views[1].as_ptr()));
        assert_eq!(views[1].as_ref(), inner);
        let mut pack = crate::wasm::archive_runtime::resources::Builder::default();
        let exposed = archive.resource_archives(&mut pack).unwrap();
        let mut store = crate::wasm::archive_runtime::resources::Store::default();
        store.register(&pack.finish().unwrap().unwrap()).unwrap();
        let inner_key = exposed
            .iter()
            .find(|(path, _)| {
                path.as_deref()
                    .is_some_and(|path| path.ends_with("inner.jar"))
            })
            .unwrap()
            .1;
        assert_eq!(store.read(inner_key, 0, inner.len()).unwrap(), inner);
        let keys: Vec<_> = exposed
            .iter()
            .filter(|(path, _)| {
                path.as_deref()
                    .is_some_and(|path| path.ends_with("tools.jar"))
            })
            .map(|(_, key)| *key)
            .collect();
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[0], keys[1]);

        // A new deployment must reopen the file and reject a corrupt STORED entry.
        let mut damaged = outer;
        let start = damaged
            .windows(inner.len())
            .position(|w| w == inner)
            .unwrap();
        damaged[start + 1] ^= 1;
        fs::write(file, damaged).unwrap();
        let failure = open().err().expect("corrupt nested library");
        assert!(format!("{failure:#}").contains("checksum"));
    }

    #[test]
    fn boot_parent_path_precedes_nested_units_without_changing_their_ids() {
        let directory = tempfile::tempdir().unwrap();
        let target = JavaVersion::Java21;
        let path = directory.path().join("app.jar");
        let manifest = "META-INF/MANIFEST.MF";
        let external = zip(&[
            (
                manifest,
                b"Class-Path: app.jar\r\nMulti-Release: true\r\n\r\n",
            ),
            ("order", b"base"),
            ("META-INF/versions/21/order", b"external"),
        ]);
        std::fs::write(directory.path().join("external.jar"), external).unwrap();
        let nested = zip(&[("order", b"nested")]);
        let fat = zip(&[
            (manifest, b"Class-Path: external.jar external.jar\r\n\r\n"),
            ("order", b"outer"),
            ("BOOT-INF/lib/nested.jar", &nested),
            ("BOOT-INF/classes/", b""),
            ("BOOT-INF/classes/order", b"app"),
        ]);
        std::fs::write(&path, &fat).unwrap();
        let mut archive = BinaryArchive::open(Cursor::new(fat), target, false).unwrap();
        archive.resolve_manifest_class_path(&path, target).unwrap();
        assert_eq!(archive.class_unit_order().collect::<Vec<_>>(), [3, 2, 1, 0]);
        assert_eq!(archive.units()[1].path, "BOOT-INF/lib/nested.jar");
        let names = archive.resource_names();
        let order = &names[&"order".encode_utf16().collect::<Vec<_>>()];
        assert_eq!(order.system_count, 2);
        let values: Vec<_> = order
            .entries
            .iter()
            .map(|&entry| archive.read_resource(entry).unwrap().0)
            .collect();
        assert_eq!(
            values,
            [b"outer".as_slice(), b"external", b"nested", b"app"]
        );
        assert!(archive.resolve_manifest_class_path(&path, target).is_err());
    }

    #[test]
    fn war_class_index_skips_web_root_and_preserves_all_candidates() {
        let lib = zip(&[
            ("demo/Shared.class", b"library"),
            ("module-info.class", b"descriptor"),
        ]);
        let war = zip(&[
            ("demo/Shared.class", b"web resource"),
            ("WEB-INF/classes/demo/Shared.class", b"app"),
            ("WEB-INF/lib/z.jar", &lib),
            ("WEB-INF/lib/sub/nested.jar", &lib),
            ("WEB-INF/lib/upper.JAR", &lib),
            ("WEB-INF/lib-provided/extra.jar", &lib),
            ("WEB-INF/lib/other.zip", &lib),
            ("WEB-INF/lib/a.jar", &lib),
        ]);
        let archive = BinaryArchive::open(Cursor::new(war), JavaVersion::Java25, true).unwrap();
        let index = archive.class_index();
        assert_eq!(index.names(), ["demo/Shared"]);
        assert!(index.candidates("missing").is_empty());
        let entries = [(0, 0), (1, 0), (2, 0)];
        assert_eq!(index.candidates("demo/Shared"), entries);
        assert_eq!(index.duplicates(), [("demo/Shared", entries.as_slice())]);
    }

    #[test]
    fn indexes_binary_deployments_and_preserves_resource_origins() {
        let java8 = b"\xca\xfe\xba\xbe\0\0\0\x34";
        let java17 = b"\xca\xfe\xba\xbe\0\0\0\x3d";
        let java21 = b"\xca\xfe\xba\xbe\0\0\0\x41";
        let multi = zip(&[
            (
                "META-INF/MANIFEST.MF",
                b"Manifest-Version: 1.0\r\nMulti-Release: TRUE\r\n\r\n",
            ),
            ("demo/Version.class", java8),
            ("META-INF/versions/17/demo/Version.class", java17),
            ("META-INF/versions/21/demo/Version.class", java21),
            ("META-INF/versions/17/version.txt", b"17"),
            ("version.txt", b"8"),
        ]);
        let other = zip(&[("version.txt", b"other")]);
        let fat = zip(&[
            ("META-INF/MANIFEST.MF", b"Manifest-Version: 1.0\r\nMain-Class: org.springframework.boot.loader.launch.JarLauncher\r\nstart-class: demo.\r\n App\r\n\r\nName: ignored\r\nStart-Class: Wrong\r\n"),
            ("BOOT-INF/classes/", b""),
            ("BOOT-INF/classes/demo/App.class", java17),
            ("BOOT-INF/classes/settings.bin", b"\x00\xff"),
            ("version.txt", b"parent"),
            ("ignored.java", b"source"),
            ("BOOT-INF/lib/multi.jar", &multi),
            ("BOOT-INF/lib/other.jar", &other),
            ("BOOT-INF/classpath.idx", b"- \"BOOT-INF/lib/other.jar\"\r\n- \"BOOT-INF/lib/multi.jar\"\r\n"),
        ]);
        let mut archive =
            BinaryArchive::open(Cursor::new(fat), JavaVersion::Java17, false).unwrap();
        assert_eq!(archive.kind(), Kind::SpringBootJar);
        assert_eq!(archive.start_class(), Some("demo.App"));
        assert_eq!(archive.units()[0].entries[0].name, "demo/App.class");
        assert_eq!(archive.read_entry(0, 1).unwrap(), b"\x00\xff");
        assert_eq!(archive.units()[1].path, "BOOT-INF/lib/multi.jar");
        assert_eq!(archive.units()[2].path, "BOOT-INF/lib/other.jar");
        assert_eq!(archive.read_entry(2, 0).unwrap(), b"other");
        assert_eq!(archive.read_entry(1, 2).unwrap(), b"17");
        let names = archive.resource_names();
        assert!(!names.contains_key(&"ignored.java".encode_utf16().collect::<Vec<_>>()));
        let versions = &names[&"version.txt".encode_utf16().collect::<Vec<_>>()];
        assert_eq!(versions.system_count, 1);
        let physical = &names[&"META-INF/versions/17/version.txt"
            .encode_utf16()
            .collect::<Vec<_>>()];
        assert_eq!(physical.system_count, 0);
        assert!(physical.entries.as_slice() == &versions.entries[1..2]);
        let future = &names[&"META-INF/versions/21/demo/Version.class"
            .encode_utf16()
            .collect::<Vec<_>>()];
        assert_eq!(future.entries.len(), 1);
        assert_eq!(
            archive.read_raw_resource(future.entries[0]).unwrap().0,
            java21
        );
        assert_eq!(
            archive.units()[1]
                .entries
                .iter()
                .filter(|entry| entry.is_class())
                .count(),
            1
        );
        let matches: Vec<_> = versions
            .entries
            .iter()
            .map(|&entry| {
                let (bytes, _, member, library) = archive.read_resource(entry).unwrap();
                (bytes, member, library.map(str::to_owned))
            })
            .collect();
        assert_eq!(
            matches,
            [
                (b"parent".to_vec(), "version.txt".into(), None),
                (
                    b"17".to_vec(),
                    "META-INF/versions/17/version.txt".into(),
                    Some("BOOT-INF/lib/multi.jar".into())
                ),
                (
                    b"other".to_vec(),
                    "version.txt".into(),
                    Some("BOOT-INF/lib/other.jar".into())
                ),
            ]
        );
        assert_eq!(
            archive.class_version(1, 1).unwrap(),
            ClassVersion {
                major: 61,
                minor: 0
            }
        );
        assert_eq!(
            archive
                .read_member(1, "META-INF/versions/21/demo/Version.class")
                .unwrap(),
            java21
        );

        let war = zip(&[
            ("WEB-INF/classes/demo/App.class", java17),
            ("WEB-INF/lib/multi.jar", &multi),
            ("WEB-INF/lib-provided/other.jar", &other),
            ("WEB-INF/web.xml", b"<web-app/>"),
            ("index.html", b"Hello"),
        ]);
        let mut archive = BinaryArchive::open(Cursor::new(war), JavaVersion::Java8, true).unwrap();
        assert_eq!(archive.kind(), Kind::War);
        assert_eq!(archive.units()[2].scope, Scope::WebRoot);
        assert_eq!(archive.class_version(1, 1).unwrap().major, 52);
        assert!(
            archive.units()[2]
                .entries
                .iter()
                .any(|entry| entry.name == "index.html")
        );

        let war = zip(&[
            (
                "META-INF/MANIFEST.MF",
                b"Main-Class: org.springframework.boot.loader.WarLauncher\nStart-Class: demo.App\n",
            ),
            ("WEB-INF/classes/", b""),
            ("WEB-INF/classes/demo/App.class", java17),
            ("WEB-INF/lib-provided/other.jar", &other),
        ]);
        let archive = BinaryArchive::open(Cursor::new(war), JavaVersion::Java21, true).unwrap();
        assert_eq!(archive.kind(), Kind::SpringBootWar);
        assert_eq!(archive.units()[1].scope, Scope::Provided);

        let mut jar = BinaryArchive::open(Cursor::new(multi), JavaVersion::Java25, false).unwrap();
        assert_eq!(jar.kind(), Kind::Jar);
        assert_eq!(jar.class_version(0, 1).unwrap().major, 65);
    }

    #[cfg(unix)]
    #[test]
    fn manifest_file_query_is_part_of_the_local_filename() {
        let base = class_path::LoaderUrl::new(url::Url::parse("file:///lib/app.jar").unwrap());
        for (entry, expected, directory) in [
            ("a.jar?x+y%20z#ignored", "/lib/a.jar?x+y z", false),
            ("a.jar?", "/lib/a.jar?", false),
            ("a.jar?%E6%97%A5", "/lib/a.jar?日", false),
            ("dir?rev=2/", "/lib/dir?rev=2/", true),
            ("dir/?rev=2", "/lib/dir/?rev=2", false),
        ] {
            let url = base.join(entry).unwrap();
            let (path, is_directory) = class_path::local_path(&url).unwrap();
            assert_eq!(path.as_os_str(), expected);
            assert_eq!(is_directory, directory);
        }
        for entry in ["a.jar?%", "a.jar?%zz", "a.jar?%ff"] {
            assert!(class_path::local_path(&base.join(entry).unwrap()).is_none());
        }
    }

    #[test]
    fn resolves_local_manifest_class_path_in_java_loader_order() {
        let directory = tempfile::tempdir().unwrap();
        let deployment = directory.path();
        std::fs::create_dir(deployment.join("lib")).unwrap();
        let manifest = "META-INF/MANIFEST.MF";
        let resource = "deployment.txt";
        let root = zip(&[
            (manifest, b"Class-Path: missing.jar corrupt.jar lib/first%20jar.jar last.zip middle.jar lib https://example.invalid/remote.jar\r\n\r\n"),
            (resource, b"root"),
        ]);
        let first = zip(&[
            (manifest, b"Class-Path: ../middle.jar ../app.jar\r\n\r\n"),
            (resource, b"first"),
        ]);
        let middle = zip(&[
            (
                manifest,
                b"Multi-Release: true\r\nClass-Path: lib/first%20jar.jar#unused\r\n\r\n",
            ),
            (resource, b"middle base"),
            ("META-INF/versions/17/deployment.txt", b"middle 17"),
        ]);
        let last = zip(&[(resource, b"last")]);
        for (name, content) in [
            ("app.jar", root),
            ("lib/first jar.jar", first),
            ("middle.jar", middle),
            ("last.zip", last),
            ("corrupt.jar", b"invalid ZIP".to_vec()),
        ] {
            std::fs::write(deployment.join(name), content).unwrap();
        }
        let path = deployment.join("app.jar");
        for (target, version) in [
            (JavaVersion::Java8, b"middle base".as_slice()),
            (JavaVersion::Java17, b"middle 17".as_slice()),
        ] {
            let file = std::fs::File::open(&path).unwrap();
            let mut archive = BinaryArchive::open(file, target, false).unwrap();
            archive.resolve_manifest_class_path(&path, target).unwrap();
            let order: Vec<_> = archive
                .units
                .iter()
                .map(|unit| unit.path.as_str())
                .collect();
            let first_path = std::path::Path::new("lib").join("first jar.jar");
            let first_name = first_path.to_str().unwrap();
            assert_eq!(
                archive.manifest_links["."],
                [first_name, "last.zip", "middle.jar"]
            );
            assert_eq!(archive.manifest_links[first_name], ["middle.jar", "."]);
            if target.release() >= 17 {
                assert_eq!(archive.manifest_links["middle.jar"], [first_name]);
            } else {
                assert!(!archive.manifest_links.contains_key("middle.jar"));
            }
            assert_eq!(
                order,
                [".", first_path.to_str().unwrap(), "middle.jar", "last.zip"]
            );
            let name: Vec<_> = resource.encode_utf16().collect();
            let names = archive.resource_names();
            assert_eq!(names[&name].system_count, 4);
            let physical = &names[&"META-INF/versions/17/deployment.txt"
                .encode_utf16()
                .collect::<Vec<_>>()];
            assert_eq!(physical.system_count, 1);
            assert_eq!(
                archive.read_resource(physical.entries[0]).unwrap().0,
                b"middle 17"
            );
            let contents: Vec<_> = names[&name]
                .entries
                .iter()
                .map(|&entry| archive.read_resource(entry).unwrap().0)
                .collect();
            assert_eq!(contents, [b"root".as_slice(), b"first", version, b"last"]);
        }
    }

    #[test]
    fn indexes_manifest_class_path_directories_as_separate_units() {
        let deployment = tempfile::tempdir().unwrap();
        let root = deployment.path();
        let directory = root.join("class files");
        let manifest = "META-INF/MANIFEST.MF";
        let resource = "settings/choice.txt";
        for path in ["settings", "META-INF/versions/17/settings", "demo"] {
            std::fs::create_dir_all(directory.join(path)).unwrap();
        }
        let path = root.join("app.jar");
        std::fs::write(
            &path,
            zip(&[(
                manifest,
                b"Class-Path: class%20files/ tail.jar class%20files/\r\n\r\n",
            )]),
        )
        .unwrap();
        std::fs::write(root.join("tail.jar"), zip(&[(resource, b"jar")])).unwrap();
        std::fs::write(root.join("ignored.jar"), zip(&[(resource, b"ignored")])).unwrap();
        for (name, contents) in [
            (
                manifest,
                b"Class-Path: ignored.jar\r\nMulti-Release: true\r\n\r\n".as_slice(),
            ),
            (resource, b"directory"),
            ("META-INF/versions/17/settings/choice.txt", b"raw"),
            ("demo/DirectoryClass.class", b"\xca\xfe\xba\xbe\0\0\0\x34"),
        ] {
            std::fs::write(directory.join(name), contents).unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(&directory, directory.join("cycle")).unwrap();

        let target = JavaVersion::Java25;
        let file = std::fs::File::open(&path).unwrap();
        let mut archive = BinaryArchive::open(file, target, false).unwrap();
        archive.resolve_manifest_class_path(&path, target).unwrap();
        let units: Vec<_> = archive
            .units
            .iter()
            .map(|unit| unit.path.as_str())
            .collect();
        assert_eq!(units, [".", "class files/", "tail.jar"]);
        assert_eq!(archive.class_index().names(), ["demo/DirectoryClass"]);
        assert_eq!(archive.class_version(1, 2).unwrap().major, 52);
        assert_eq!(
            archive
                .read_member(1, "META-INF/versions/17/settings/choice.txt")
                .unwrap(),
            b"raw"
        );
        assert!(archive.read_member(1, "../tail.jar").is_err());
        let resources = archive.resource_names();
        let cycle: Vec<_> = "cycle/settings/choice.txt".encode_utf16().collect();
        assert!(!resources.contains_key(&cycle));
        let name: Vec<_> = resource.encode_utf16().collect();
        let names = &resources[&name];
        assert_eq!(names.system_count, 2);
        let directory = archive.read_resource(names.entries[0]).unwrap();
        assert_eq!(
            directory,
            (
                b"directory".to_vec(),
                true,
                resource.into(),
                Some("class files/")
            )
        );
        assert_eq!(archive.read_resource(names.entries[1]).unwrap().0, b"jar");
    }

    fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        use zip::write::SimpleFileOptions;

        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for &(name, contents) in files {
            let options = SimpleFileOptions::default();
            let options = if name.ends_with(".jar") {
                options.compression_method(zip::CompressionMethod::Stored)
            } else {
                options
            };
            writer.start_file(name, options).unwrap();
            writer.write_all(contents).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }
}
