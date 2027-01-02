//! Classpath lookup and the WasmGC layout of loaded classes.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fmt,
    io::{Read, Seek},
    rc::Rc,
    sync::LazyLock,
};

use anyhow::{Context, Result, ensure};
use wasm_encoder::{
    ArrayType, BlockType, CompositeInnerType, CompositeType, FieldType, HeapType, Instruction as W,
    RefType, StorageType, StructType, SubType, TypeSection, ValType,
};

use crate::java::{
    JavaVersion,
    binary_archive::{BinaryArchive, ClassIndex, Kind, ResourceEntry, ResourceNames, Scope},
    classfile::{
        ABSTRACT, ClassFile, ClassNesting, FINAL, INTERFACE, JakartaAliases, MethodRef, ModuleDescriptor,
        PRIVATE, PROTECTED, PUBLIC, RuntimeAnnotation, STATIC, jakarta_suffix,
        map_descriptor_names,
    },
    platform::system_modules,
};
use crate::wasm::dynamic_class::{
    BuiltinAbi, CLASS_ID_BASE, LinkedClass, LinkedNames, ResolutionRequests, SHARED_MIRROR_BASE,
    TypeIdentity,
};

use super::{
    Body, Value,
    arrays::Component,
    boxing::Primitive,
    exceptions::{
        Builtin, BuiltinMethod, DefinitionError, LinkageFailure, PAYLOAD, THROWABLE_FIELDS,
    },
};

pub(super) const OBJECT: u32 = 0;
const OBJECT_NAME: &str = "java/lang/Object";

#[derive(Debug)]
pub(super) struct MissingRuntimeClass(pub(super) String);

impl fmt::Display for MissingRuntimeClass {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            output,
            "{} requires the Java standard library runtime",
            self.0
        )
    }
}

impl std::error::Error for MissingRuntimeClass {}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct NestHostFailure {
    pub member: String,
    pub host: String,
    pub missing: String,
}

impl fmt::Display for NestHostFailure {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            output,
            "Unable to load nest-host class ({}) of {}",
            self.host,
            self.member.replace('/', ".")
        )
    }
}

struct VerificationType {
    name: String,
    missing_dependency: String,
}

struct Layout {
    file: Option<Rc<ClassFile>>,
    builtin: Option<Builtin>,
    hidden: Option<(u32, String)>,
    verification_type: Option<Box<VerificationType>>,
    parent: Option<u32>,
    interfaces: Vec<u32>,
    superinterfaces: BTreeSet<u32>,
    fields: Vec<FieldType>,
    array: Option<(String, Component)>,
}

#[derive(Clone, Copy)]
pub(super) struct ReflectedType {
    package: usize,
    module: i32,
    caller_module: i32,
    in_archive: bool,
    launcher: bool,
    public: bool,
    available: bool,
    exported_to_unnamed: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum TypeAccess {
    Reference,
    Service,
    Superclass,
    Superinterface,
}

impl TypeAccess {
    fn denied(self, message: String) -> anyhow::Error {
        match self {
            Self::Superclass | Self::Superinterface => {
                LinkageFailure::definition(DefinitionError::Access, format_args!("{message}"))
            }
            _ => {
                LinkageFailure::with_message(Builtin::IllegalAccessError, format_args!("{message}"))
            }
        }
        .into()
    }
}

struct BootLoaderType {
    id: u32,
    methods: Vec<(u16, MethodRef)>,
    nest_members: Vec<String>,
    name: String,
    modifiers: u16,
}

struct ProxyMetadata {
    access: u16,
    lambda_name: Option<String>,
}

enum ProviderParents {
    Open,
    Closed(HashSet<String>),
}

pub(super) struct Classes<R> {
    provider_parents: Option<ProviderParents>,
    archive: BinaryArchive<R>,
    boot_loader_types: Vec<BootLoaderType>,
    // Only application images have a live boot graph for definition checks.
    pub(super) live_hierarchy: bool,
    hierarchy_access: HashMap<u32, Vec<(u32, u32)>>,
    pub(super) validation_catalog: Option<Rc<crate::wasm::validation_xml::MappingCatalog>>,
    validation_xml: Option<Option<Rc<crate::wasm::validation_xml::Settings>>>,
    pub(super) validation_getters: Option<Rc<super::bean_validation::GetterIndex>>,
    pub(super) stripped_assertions: bool,
    class_sources: Option<ClassIndex>,
    compiler_bindings: HashMap<&'static str, Vec<u8>>,
    module_names: Vec<String>,
    origins: HashMap<String, (usize, usize)>,
    split_packages: HashSet<String>,
    reflected_types: Vec<Option<ReflectedType>>,
    reflected_package_ids: HashMap<String, usize>,
    reflected_packages: Vec<String>,
    reflected_exports: HashMap<(i32, i32, usize), bool>,
    nest_hosts: HashMap<u32, u32>,
    missing_nest_dependencies: HashMap<String, String>,
    final_methods: HashMap<u32, Vec<(String, String, bool)>>,
    target: JavaVersion,
    preview: bool,
    remap_servlet: bool,
    pub(super) jakarta_aliases: Option<JakartaAliases>,
    el_provider_declared: Option<bool>,
    json_provider_declared: Option<bool>,
    rest_multipart_possible: Option<bool>,
    json_provider_possible: Option<bool>,
    indices: HashMap<String, u32>,
    verification_types: HashMap<String, u32>,
    layouts: Vec<Layout>,
    shared_prefix: usize,
    throwable_prefix: usize,
    defined: HashMap<String, TypeIdentity>,
    pub(super) trace_root: Option<i32>,
    linked_names: LinkedNames,
    archive_namespace: Option<[u8; 32]>,
    archive_keys: BTreeMap<String, [u8; 32]>,
    linkage_requester: Option<String>,
    linkage_requests: Option<Rc<ResolutionRequests>>,
    defined_types: HashSet<u32>,
    type_markers: HashSet<u32>,
    builtin_abi: BuiltinAbi,
    nominal_groups: HashSet<u32>,
    marker_error: Option<std::io::Error>,
    proxies: HashMap<u32, ProxyMetadata>,
    reference_array: Option<u32>,
    dynamic_array: Option<u32>,
}

impl<R: Read + Seek> Classes<R> {
    pub(super) fn into_archive(self) -> BinaryArchive<R> {
        self.archive
    }

    pub fn new(archive: BinaryArchive<R>, target: JavaVersion, preview: bool) -> Self {
        let mut module_names: Vec<_> = system_modules(target.release())
            .into_iter()
            .flat_map(|system| system.descriptors.keys().copied())
            .chain(
                archive
                    .named_modules()
                    .values()
                    .map(|module| module.name.as_str()),
            )
            .map(str::to_owned)
            .collect();
        module_names.sort_unstable();
        let mut split_packages = HashSet::new();
        if archive.units().len() > 1 {
            let mut packages = HashMap::new();
            for (index, unit) in archive.units().iter().enumerate() {
                if !matches!(
                    unit.scope,
                    Scope::Application
                        | Scope::Dependency
                        | Scope::Provided
                        | Scope::Launcher
                        | Scope::Extension
                ) || archive.named_modules().contains_key(&index)
                {
                    continue;
                }
                for entry in unit.entries.iter().filter(|entry| entry.is_class()) {
                    if let Some((name, _)) = entry.name.rsplit_once('/')
                        && *packages.entry(name).or_insert(index) != index
                    {
                        split_packages.insert(name.to_owned());
                    }
                }
            }
        }
        let mut classes = Self {
            archive,
            boot_loader_types: Vec::new(),
            live_hierarchy: false,
            hierarchy_access: HashMap::new(),
            validation_xml: None,
            validation_catalog: None,
            validation_getters: None,
            stripped_assertions: false,
            class_sources: None,
            compiler_bindings: HashMap::new(),
            module_names,
            origins: HashMap::new(),
            split_packages,
            reflected_types: Vec::new(),
            reflected_package_ids: HashMap::new(),
            reflected_packages: Vec::new(),
            reflected_exports: HashMap::new(),
            nest_hosts: HashMap::new(),
            missing_nest_dependencies: HashMap::new(),
            final_methods: HashMap::new(),
            target,
            preview,
            remap_servlet: false,
            jakarta_aliases: None,
            el_provider_declared: None,
            json_provider_declared: None,
            provider_parents: None,
            rest_multipart_possible: None,
            json_provider_possible: None,
            indices: HashMap::from([(OBJECT_NAME.to_owned(), OBJECT)]),
            verification_types: HashMap::new(),
            proxies: HashMap::new(),
            layouts: vec![Layout {
                file: None,
                builtin: Some(Builtin::Object),
                hidden: None,
                verification_type: None,
                parent: None,
                interfaces: Vec::new(),
                superinterfaces: BTreeSet::new(),
                fields: Vec::new(),
                array: None,
            }],
            shared_prefix: 0,
            throwable_prefix: 0,
            defined: HashMap::new(),
            trace_root: None,
            linked_names: LinkedNames::default(),
            archive_namespace: None,
            archive_keys: BTreeMap::new(),
            linkage_requester: None,
            linkage_requests: None,
            defined_types: HashSet::new(),
            type_markers: HashSet::new(),
            builtin_abi: BuiltinAbi::Legacy,
            nominal_groups: HashSet::new(),
            marker_error: None,
            reference_array: None,
            dynamic_array: None,
        };
        classes.share_bootstrap_types();
        // The prelinked child loader replaces the loader supplied by the
        // outer archive. Bind its mirror only for the matching Boot layout.
        if classes.separate_application_loader()
            && let Some(launcher) = classes.boot_launcher()
        {
            let name = if launcher.starts_with("org/springframework/boot/loader/launch/") {
                "org/springframework/boot/loader/launch/LaunchedClassLoader"
            } else {
                "org/springframework/boot/loader/LaunchedURLClassLoader"
            };
            if let Some((file, origin)) = classes.launcher_definition(name) {
                const JAR_LOADER: &str =
                    "org/springframework/boot/loader/net/protocol/jar/JarUrlClassLoader";
                if file.super_class.as_deref() == Some(JAR_LOADER)
                    && let Some((parent, source)) = classes.launcher_definition(JAR_LOADER)
                    && parent.super_class.as_deref() == Some(Builtin::UrlClassLoader.name())
                    && parent.access & (FINAL | INTERFACE) == 0
                {
                    classes.bind_boot_loader(Builtin::BootJarUrlClassLoader, parent, source);
                }
                classes.bind_boot_loader(Builtin::BootClassLoader, file, origin);
            }
        }
        classes
    }

    fn bind_boot_loader(&mut self, builtin: Builtin, file: ClassFile, origin: (usize, usize)) {
        let id = self.load_builtin(builtin);
        self.indices.insert(file.name.clone(), id);
        self.origins.insert(file.name.clone(), origin);
        // Keep the packaged loader's names and modifiers for reflection.
        // Only expose operations backed by this version of the runtime.
        let methods = file.methods.iter().filter_map(|method| {
            let implementation = builtin.method(&method.name, &method.descriptor)?;
            implementation.available(self.target_release()).then(|| (
                method.access,
                MethodRef {
                    class: file.name.clone(),
                    name: method.name.clone(),
                    descriptor: method.descriptor.clone(),
                },
            ))
        }).collect();
        self.boot_loader_types.push(BootLoaderType {
            id,
            methods,
            modifiers: file.reflected_class_modifiers(),
            nest_members: file.nest_members,
            name: file.name,
        });
    }

    fn share_bootstrap_types(&mut self) {
        for builtin in [
            Builtin::String,
            Builtin::StringBuilder,
            Builtin::StringBuffer,
            Builtin::Class,
            Builtin::ClassLoader,
            Builtin::RuntimeException,
            Builtin::Error,
        ] {
            self.load_builtin(builtin);
        }
        for primitive in super::boxing::Primitive::VALUES {
            self.load_builtin(Builtin::Wrapper(primitive));
        }
        for array in [
            "[Z",
            "[B",
            "[C",
            "[S",
            "[I",
            "[J",
            "[F",
            "[D",
            "[Ljava/lang/Object;",
            "[Ljava/lang/String;",
            "[Ljava/lang/Class;",
        ] {
            self.load(array).expect("supported bootstrap array");
        }
        self.shared_prefix = self.layouts.len();
        let release = self.target.release();
        for builtin in Builtin::all().filter(|class| class.available(release)) {
            if std::iter::successors(Some(builtin), |class| class.parent())
                .any(|class| class == Builtin::Throwable)
            {
                self.load_builtin(builtin);
            }
        }
        self.throwable_prefix = self.layouts.len();
        // A dedicated recursion group gives all images the same registered
        // reference array type without merging it with an ordinary array.
        self.define_type_marker([StorageType::I8, StorageType::I16].into_iter());
        self.define_dynamic_array()
            .expect("supported reference array");
        self.load_builtin(Builtin::Field);
    }

    pub fn shared_receivers(&self) -> impl Iterator<Item = u32> + '_ {
        (0..=self.indices[Builtin::Field.name()]).filter(|&class| {
            self.builtin(class).is_some() && self.access(class) & (ABSTRACT | INTERFACE) == 0
        })
    }

    pub fn define_runtime_types(&mut self, hierarchy: &[LinkedClass<'_>], names: &LinkedNames) {
        self.defined.extend(
            hierarchy
                .iter()
                .map(|entry| (names.class(entry).into(), entry.identity)),
        );
        self.linked_names = names.clone();
    }

    pub fn defined_identity(&self, class: u32) -> Option<TypeIdentity> {
        self.defined.get(self.name(class)).copied()
    }

    // A dynamically resolved class literal does not itself emit Task::Mirror.
    // Keep the already linked declaration visible to reflection, respecting
    // loader-specific aliases without requesting any new class resolutions.
    pub(super) fn linked_archive_literal(&self, owner: u32, name: &str) -> Option<u32> {
        let linked = self.linked_names.sources.get(self.name(owner))
            .and_then(|names| names.get(name))
            .map_or(name, String::as_str);
        let class = self.loaded(linked)?;
        self.defined_identity(class)?.archive?;
        Some(class)
    }

    pub(super) fn has_runtime_definitions(&self) -> bool {
        !self.defined.is_empty()
    }

    pub fn has_linked_archive_types(&self) -> bool {
        self.defined
            .values()
            .any(|identity| identity.archive.is_some())
    }

    pub(super) fn native_classes(&self) -> Option<&[String]> {
        self.archive.native_classes.as_deref()
    }

    pub fn enable_archive_linkage(&mut self) -> Result<()> {
        self.archive_namespace = Some(self.archive.linkage_namespace()?);
        Ok(())
    }

    pub fn archive_linkage_enabled(&self) -> bool {
        self.archive_namespace.is_some()
    }

    pub fn set_builtin_abi(&mut self, abi: BuiltinAbi) {
        // The main archive already carries the build option. Late-linked
        // images start with an empty archive and inherit the caller's choice.
        self.archive.opentelemetry |= abi == BuiltinAbi::SharedStateWithTelemetry;
        self.builtin_abi = abi;
    }

    pub fn track_linkage_requests(&mut self, requests: Option<Rc<ResolutionRequests>>) {
        self.linkage_requests = requests;
    }

    pub fn tracks_linkage_requests(&self) -> bool {
        self.linkage_requests.is_some()
    }

    pub fn set_linkage_requester(&mut self, class: Option<String>) {
        self.linkage_requester = class;
    }

    pub fn archive_key(&self, class: u32) -> Option<[u8; 32]> {
        self.archive_keys.get(self.name(class)).copied()
    }

    pub fn pack_linkage(
        &mut self,
        pack: &mut crate::wasm::archive_runtime::resources::Builder,
    ) -> Result<()> {
        for (name, key) in &self.archive_keys {
            let &(unit, entry) = self
                .origins
                .get(name)
                .context("archive class source missing")?;
            let bytes = self.archive.read_entry(unit, entry)?;
            if crate::wasm::split::enabled() {
                crate::wasm::split::mark_unit(unit, unjw_crypto::sha256(&bytes)?);
            }
            pack.link(key, &bytes, false)?;
        }
        Ok(())
    }

    pub fn has_defined_types(&self) -> bool {
        !self.defined_types.is_empty()
    }

    pub fn extension_class(&self, name: &str) -> bool {
        self.target_release() == 8
            && self
                .origins
                .get(name)
                .is_some_and(|&(unit, _)| self.archive.units()[unit].scope == Scope::Extension)
    }

    pub(super) fn trace_definition(&self, name: &str) -> Option<i32> {
        if self.target_release() < 9 {
            return None;
        }
        self.defined.get(name).map(|identity| identity.id).or(self.trace_root)
    }

    pub(super) fn trace_app_loader(&self, name: &str) -> bool {
        self.target_release() >= 9 && self.launcher_class(name)
    }

    pub fn launcher_class(&self, name: &str) -> bool {
        self.separate_application_loader()
            && self
                .origins
                .get(name)
                .is_some_and(|&(unit, _)| self.archive.units()[unit].scope == Scope::Launcher)
    }

    pub fn same_defining_loader(&self, left: &str, right: &str) -> bool {
        self.defined.get(left).map(|class| class.loader)
            == self.defined.get(right).map(|class| class.loader)
            && self.launcher_class(left) == self.launcher_class(right)
            && self.extension_class(left) == self.extension_class(right)
    }

    pub(super) fn has_external_boot_paths(&self) -> bool {
        self.archive.has_external_boot_paths()
    }

    pub(super) fn boot_launcher(&self) -> Option<String> {
        self.archive
            .main_class()
            .filter(|s| s.starts_with("org.springframework.boot.loader."))
            .map(|s| s.replace('.', "/"))
    }

    pub(super) fn launcher_file(&mut self, name: &str) -> Option<ClassFile> {
        self.launcher_definition(name).map(|(file, _)| file)
    }

    fn launcher_definition(&mut self, name: &str) -> Option<(ClassFile, (usize, usize))> {
        if self.runtime_class(name).is_some() {
            return None;
        }
        let &(unit, index) = self
            .class_sources
            .get_or_insert_with(|| self.archive.class_index_with_namespace(self.remap_servlet))
            .candidates(name)
            .first()?;
        if self.archive.units()[unit].scope != Scope::Launcher {
            return None;
        }
        let bytes = self.archive.read_entry(unit, index).ok()?;
        ClassFile::read(&bytes, self.target, self.preview)
            .ok()
            .filter(|file| file.name == name)
            .map(|file| (file, (unit, index)))
    }

    pub fn boot_classes_path(&self) -> Option<&str> {
        self.separate_application_loader()
            .then(|| self.archive.units()[0].path.as_str())
    }

    pub(super) fn boot_versioned_paths(&self) -> std::collections::HashSet<&str> {
        self.archive
            .units()
            .iter()
            .filter(|unit| {
                !unit.path.ends_with('/') && unit.manifest.get("Multi-Release").is_some()
            })
            .map(|unit| unit.path.as_str())
            .collect()
    }

    pub(super) fn boot_container_versioned(&self, path: &str) -> bool {
        self.archive.boot_container_versioned(path)
    }

    pub(super) fn boot_directory_manifests(&mut self) -> Result<Vec<(String, bytes::Bytes)>> {
        self.archive.boot_directory_manifests()
    }

    pub fn boot_paths(&self) -> Result<Vec<String>> {
        self.archive.boot_paths()
    }

    pub(super) fn has_launcher_agent(&self) -> bool {
        self.archive.launcher_agent().is_some()
    }

    pub(super) fn boot_class_loader(&self) -> Option<&str> {
        self.archive.boot_class_loader()
    }

    pub(super) fn system_loader(&self) -> Option<&str> {
        self.archive.system_loader.as_deref()
    }

    pub fn separate_application_loader(&self) -> bool {
        matches!(
            self.archive.kind(),
            Kind::SpringBootJar | Kind::SpringBootWar
        )
    }

    pub fn target_release(&self) -> u16 {
        self.target.release()
    }

    pub fn bundled_opentelemetry(&self) -> bool {
        self.archive.opentelemetry
    }

    pub fn keep_assertions(&self) -> bool {
        self.archive.keep_assertions
    }

    pub fn preview_enabled(&self) -> bool {
        self.preview
    }

    pub fn archive_unit(&self, class: u32) -> Option<usize> {
        self.class_source_unit(self.name(class))
    }

    pub(super) fn class_source_unit(&self, name: &str) -> Option<usize> {
        self.origins.get(name).map(|&(unit, _)| unit)
    }

    pub(super) fn generated_jsp(&self, owner: u32) -> bool {
        self.archive_unit(owner).is_some_and(|unit| {
            self.archive.units()[unit].path == "unjw-generated-pages.jar"
        })
    }

    pub fn archive_signer_chains(&self, class: u32) -> Option<&[crate::java::jar_signing::Signer]> {
        let &(unit, entry) = self.origins.get(self.name(class))?;
        self.archive.entry_signer_chains(unit, entry)
    }

    pub fn package_attribute(&self, unit: usize, section: &str, name: &str) -> Option<&str> {
        self.archive.units()[unit]
            .manifest
            .package_attribute(section, name)
    }

    fn packaged_boot_loader(&mut self) -> bool {
        // A BOOT-INF layout alone is also accepted as an explicit compiler
        // input. Only apply the packaged loader's rules if it is present.
        const LOADER: &str = "org/springframework/boot/loader/net/protocol/jar/JarUrlClassLoader$NestedOnlyOptimizedLoader";
        self.separate_application_loader()
            && self
                .archive
                .main_class()
                .is_some_and(|name| name.starts_with("org.springframework.boot.loader."))
            && self
                .class_sources
                .get_or_insert_with(|| self.archive.class_index_with_namespace(self.remap_servlet))
                .candidates(LOADER)
                .first()
                .is_some_and(|&(id, _)| self.archive.units()[id].scope == Scope::Launcher)
    }

    pub(super) fn boot_nested_package(&mut self, unit: usize) -> bool {
        use crate::wasm::archive_runtime::web::boot_nested_archive;

        let source = &self.archive.units()[unit];
        source.scope != Scope::Launcher
            && boot_nested_archive(&source.path)
            && self.packaged_boot_loader()
    }

    pub(super) fn boot_package_predefinition(&mut self, class: u32, unit: usize) -> Option<usize> {
        use crate::wasm::archive_runtime::web::boot_nested_archive;

        // With mixed file and nested URLs, JarUrlClassLoader first scans
        // jar: URLs for the requested class and its package manifest. An
        // earlier file URL can then supply the actual bytecode.
        if !self.has_external_boot_paths()
            || boot_nested_archive(&self.archive.units()[unit].path)
            || !self.packaged_boot_loader()
        {
            return None;
        }
        let sources = self.class_sources.as_ref()?;
        sources
            .candidates(self.name(class))
            .iter()
            .find_map(|&(id, _)| {
                let candidate = &self.archive.units()[id];
                (candidate.scope != Scope::Launcher
                    && boot_nested_archive(&candidate.path)
                    && candidate.manifest.get("Manifest-Version").is_some())
                .then_some(id)
            })
    }

    pub(super) fn manifest_links(&self) -> &std::collections::BTreeMap<String, Vec<String>> {
        &self.archive.manifest_links
    }

    pub fn archive_location(&self, unit: usize) -> String {
        crate::wasm::archive_runtime::web::deployment_address(Some(
            &self.archive.units()[unit].path,
        ))
    }

    pub(super) fn has_split_packages(&self) -> bool {
        !self.split_packages.is_empty()
    }

    pub fn split_package(&self, name: &str) -> bool {
        self.split_packages.contains(name)
    }

    pub fn archive_module(&self, class: u32) -> Option<usize> {
        self.archive_module_of(self.name(class))
    }

    fn archive_module_of(&self, name: &str) -> Option<usize> {
        let &(unit, _) = self.origins.get(name)?;
        self.archive
            .named_modules()
            .contains_key(&unit)
            .then_some(unit)
    }

    pub fn archive_modules(&self) -> &std::collections::BTreeMap<usize, ModuleDescriptor> {
        self.archive.named_modules()
    }

    pub fn archive_annotations(
        &mut self,
        unit: usize,
        class: &str,
    ) -> Result<Option<Vec<RuntimeAnnotation>>> {
        let name = format!("{class}.class");
        let Ok(entry) = self.archive.units()[unit]
            .entries
            .binary_search_by(|entry| entry.name.cmp(&name))
        else {
            return Ok(None);
        };
        let bytes = self.archive.read_entry(unit, entry)?;
        let file = ClassFile::read_linked(
            &bytes,
            self.target,
            self.preview,
            self.remap_servlet,
            self.jakarta_aliases.clone(),
            None,
            None,
        )?;
        ensure!(file.name == class, "{name} declares class {}", file.name);
        Ok(Some(file.runtime_annotations(|_| true)?))
    }

    pub fn classpath_annotations(&mut self, class: &str) -> Result<Vec<RuntimeAnnotation>> {
        if let Some(builtin) = self.runtime_class(class) {
            return Ok(super::annotation::presence::builtin_annotations(builtin, self.target.release())
                .unwrap_or_default());
        }
        for unit in self.archive.class_unit_order() {
            let scope = self.archive.units()[unit].scope;
            if matches!(
                scope,
                Scope::Application
                    | Scope::Dependency
                    | Scope::Provided
                    | Scope::Launcher
                    | Scope::Extension
            ) && !self.archive.named_modules().contains_key(&unit)
                && let Some(annotations) = self.archive_annotations(unit, class)?
            {
                return Ok(annotations);
            }
        }
        Ok(Vec::new())
    }

    pub fn module_id(&self, name: &str) -> i32 {
        1 + self
            .module_names
            .binary_search_by(|key| key.as_str().cmp(name))
            .expect("known module name") as i32
    }

    pub fn module_names(&self) -> impl Iterator<Item = &str> {
        self.module_names.iter().map(String::as_str)
    }

    pub fn system_module_names(&self) -> impl Iterator<Item = &str> {
        let system = system_modules(self.target.release());
        self.module_names().filter(move |name| {
            system.is_some_and(|modules| modules.descriptors.contains_key(name))
        })
    }

    pub fn boot_module_names(&self) -> impl Iterator<Item = &str> {
        self.module_names.iter().map(String::as_str).filter(|name| {
            if let Some(system) = system_modules(self.target.release())
                .filter(|system| system.descriptors.contains_key(name))
            {
                self.archive.system_module_resolved(name, system)
            } else {
                true
            }
        })
    }

    pub fn module_descriptor(&self, name: &str) -> Option<&ModuleDescriptor> {
        system_modules(self.target.release())
            .and_then(|system| system.descriptors.get(name))
            .or_else(|| {
                self.archive_modules()
                    .values()
                    .find(|module| module.name == name)
            })
    }

    pub fn resolved_module_location(&self, name: &str) -> String {
        if let Some((&unit, _)) = self
            .archive_modules()
            .iter()
            .find(|(_, module)| module.name == name)
        {
            self.archive_location(unit)
        } else {
            format!("jrt:/{name}")
        }
    }

    pub fn module_can_read(&self, from: &str, to: Option<&str>) -> bool {
        if to == Some(from) {
            return true;
        }
        if to.is_none()
            && self
                .module_descriptor(from)
                .is_some_and(|module| module.automatic)
        {
            return true;
        }
        let system = system_modules(self.target.release()).expect("module query target");
        self.archive.reads_named_module(system, from, to)
    }

    pub fn resolved_reads(&self, from: &str) -> impl Iterator<Item = &str> {
        let system = system_modules(self.target.release()).expect("module query target");
        self.archive
            .readability_graph(system)
            .get(from)
            .into_iter()
            .flatten()
            .map(String::as_str)
            .filter(move |name| *name != from)
    }

    #[cfg(feature = "native-access")]
    pub fn illegal_native_access(&self) -> &'static str {
        self.archive.module_options().illegal_native_access.unwrap_or("warn")
    }

    pub fn module_native_access(&self, name: Option<&str>) -> bool {
        let release = self.target.release();
        self.archive.module_options().native_access(name)
            || match name {
                None => self.archive.native_access_manifest() == Some("ALL-UNNAMED"),
                Some(name) => super::platform::module_named(release, name)
                    .is_some_and(|module| module.native_access(release)),
            }
    }

    pub fn module_package_access(
        &self,
        from: &str,
        package: &str,
        to: Option<&str>,
        open: bool,
    ) -> bool {
        let Some(descriptor) = self.module_descriptor(from) else {
            return false;
        };
        if !descriptor.packages.contains(package) {
            return false;
        }
        if to == Some(from)
            || self
                .archive
                .module_options()
                .package_access(from, package, to, open)
        {
            return true;
        }
        if let Some(system) = system_modules(self.target.release())
            .filter(|system| system.descriptors.contains_key(from))
        {
            if open {
                system.opens_at_runtime(from, package, to)
            } else {
                system.exports_at_runtime(from, package, to)
            }
        } else if open {
            descriptor.opens_at_runtime(package, to.unwrap_or_default())
        } else {
            descriptor.exports_at_runtime(package, to.unwrap_or_default())
        }
    }

    pub(super) fn module_access_catalogue(
        &self,
    ) -> crate::wasm::archive_runtime::module_access::Catalogue {
        use crate::wasm::archive_runtime::module_access::{Catalogue, Package, Targets};

        let modules: Vec<_> = self.boot_module_names().collect();
        let mut result = Catalogue::new();
        for &owner in &modules {
            let Some(descriptor) = self.module_descriptor(owner) else {
                continue;
            };
            let mut packages = BTreeMap::new();
            for package in &descriptor.packages {
                let targets = |open| {
                    if self.module_package_access(owner, package, Some(""), open) {
                        return Targets {
                            all: true,
                            ..Targets::default()
                        };
                    }
                    Targets {
                        all: false,
                        unnamed: self.module_package_access(owner, package, None, open),
                        named: modules
                            .iter()
                            .copied()
                            .filter(|&target| {
                                target != owner
                                    && self.module_package_access(
                                        owner,
                                        package,
                                        Some(target),
                                        open,
                                    )
                            })
                            .map(str::to_owned)
                            .collect(),
                    }
                };
                let exports = targets(false);
                let opens = targets(true);
                // A module has access to its own packages, including those
                // with no grants. Keep them distinct from absent packages.
                packages.insert(package.clone(), Package { exports, opens });
            }
            if !packages.is_empty() {
                result.insert(owner.to_owned(), packages);
            }
        }
        result
    }

    pub(super) fn module_readability(
        &self,
    ) -> crate::wasm::archive_runtime::module_access::Readability {
        use crate::wasm::archive_runtime::module_access::Targets;

        let modules: Vec<_> = self.boot_module_names().collect();
        modules
            .iter()
            .map(|&owner| {
                let targets = Targets {
                    all: false,
                    unnamed: self.module_can_read(owner, None),
                    named: modules
                        .iter()
                        .copied()
                        .filter(|&target| self.module_can_read(owner, Some(target)))
                        .map(str::to_owned)
                        .collect(),
                };
                (owner.to_owned(), targets)
            })
            .collect()
    }

    fn system_module(&self, class: u32) -> Option<super::platform::NamedModule> {
        self.builtin(class)?;
        super::platform::module_of(self.target.release(), package(self.name(class)))
    }

    pub(super) fn module_name(&self, class: u32) -> Option<&str> {
        self.archive_module(class)
            .map(|unit| self.archive_modules()[&unit].name.as_str())
            .or_else(|| self.system_module(class).map(|module| module.name))
    }

    pub fn system_type_available(&self, class: u32) -> bool {
        self.system_module(class).is_none_or(|module| {
            let system = system_modules(self.target.release())
                .expect("system module data for selected release");
            self.archive.system_module_resolved(module.name, system)
        })
    }

    pub fn reads_type_module(&self, from: usize, target: u32) -> bool {
        self.module_name(target)
            .is_none_or(|module| self.archive.module_reads(from, module))
    }

    fn reflected_type(&mut self, class: u32) -> ReflectedType {
        if let Some(Some(info)) = self.reflected_types.get(class as usize) {
            return *info;
        }
        let package_name = package(self.name(class));
        let package = if let Some(&id) = self.reflected_package_ids.get(package_name) {
            id
        } else {
            let id = self.reflected_packages.len();
            let dotted = package_name.replace('/', ".");
            let slash = package_name.to_owned();
            self.reflected_packages.push(dotted);
            self.reflected_package_ids.insert(slash, id);
            id
        };
        let archive_unit = self.archive_unit(class);
        let caller_module = archive_unit
            .and_then(|unit| self.archive_modules().get(&unit))
            .map_or(0, |module| self.module_id(&module.name));
        let module = self
            .module_name(class)
            .map_or(0, |name| self.module_id(name));
        let public = self.access(class) & PUBLIC != 0;
        let info = ReflectedType {
            package,
            module,
            caller_module,
            in_archive: archive_unit.is_some(),
            launcher: self.launcher_class(self.name(class)),
            public,
            available: self.system_type_available(class),
            exported_to_unnamed: module == 0
                || public && self.reflected_exported(module, package, 0),
        };
        if self.reflected_types.len() <= class as usize {
            self.reflected_types.resize(self.count() as usize, None);
        }
        self.reflected_types[class as usize] = Some(info);
        info
    }

    pub fn reflected_caller(&mut self, class: u32) -> ReflectedType {
        self.reflected_type(self.defining_class(class))
    }

    // Module exports and package identity are common to all members declared
    // in a type. Keep the small package/module cache separate from the per-caller
    // member table and from bytecode's additional module readability check.
    pub fn reflect_type_access(&mut self, source: ReflectedType, target: u32) -> (bool, bool) {
        let target = self.reflected_type(target);
        let same_package = source.package == target.package && source.launcher == target.launcher;
        let allowed = if source.in_archive && !target.available {
            false
        } else if !target.public {
            same_package
        } else if !source.in_archive || target.module == 0 || source.caller_module == target.module
        {
            true
        } else if source.caller_module == 0 {
            target.exported_to_unnamed
        } else {
            self.reflected_exported(target.module, target.package, source.caller_module)
        };
        (allowed, same_package)
    }

    fn reflected_exported(&mut self, module: i32, package: usize, to: i32) -> bool {
        let key = (module, to, package);
        if let Some(&allowed) = self.reflected_exports.get(&key) {
            return allowed;
        }
        let target = (to != 0).then(|| self.module_names[(to - 1) as usize].as_str());
        let module = &self.module_names[(module - 1) as usize];
        let allowed =
            self.module_package_access(module, &self.reflected_packages[package], target, false);
        self.reflected_exports.insert(key, allowed);
        allowed
    }

    fn access_context(
        &self,
        first: &str,
        left: Option<&str>,
        second: &str,
        right: Option<&str>,
    ) -> String {
        let location = |module: Option<&str>| {
            let label =
                module.map_or_else(|| "unnamed module".into(), |name| format!("module {name}"));
            let loader = match module
                .and_then(|name| super::platform::module_named(self.target_release(), name))
                .map(|m| m.loader)
            {
                Some(0) => "'bootstrap'",
                Some(super::resource::PLATFORM) => "'platform'",
                _ => "'app'",
            };
            format!("{label} of loader {loader}")
        };
        if left == right {
            format!(" ({first} and {second} are in {})", location(left))
        } else {
            format!(
                " ({first} is in {}; {second} is in {})",
                location(left),
                location(right)
            )
        }
    }

    pub fn member_access_context(&self, caller: u32, owner: u32) -> String {
        self.access_context(
            &self.binary_name(caller),
            self.module_name(caller),
            &self.binary_name(owner),
            self.module_name(owner),
        )
    }

    pub(super) fn hierarchy_checks(&self, class: u32) -> &[(u32, u32)] {
        self.array_element_class(class)
            .and_then(|id| self.hierarchy_access.get(&id))
            .map_or(&[], Vec::as_slice)
    }

    pub fn check_type_access(&self, from: &str, target: u32, access: TypeAccess) -> Result<()> {
        let target_name = self.name(target);
        let from_unit = self.origins.get(from).map(|&(unit, _)| unit);
        // A class defined by the outer archive cannot link against a class
        // that exists only in the child application loader.
        if self.archive_unit(target).is_some()
            && !self.extension_class(target_name)
            && (self.extension_class(from)
                || (self.launcher_class(from) && !self.launcher_class(target_name)))
        {
            return Err(LinkageFailure::missing_class(target_name).into());
        }
        if from_unit.is_some() && !self.system_type_available(target) {
            return Err(LinkageFailure::missing_class(target_name).into());
        }
        if self.access(target) & PUBLIC == 0 {
            if package(from) != package(target_name)
                || !self.same_defining_loader(from, target_name)
            {
                if std::env::var_os("UNJW_TRACE_OPTIMIZATIONS").is_some() && target_name == "unjw/internal/OpenSslCertificate" {
                    eprintln!("{}", std::backtrace::Backtrace::force_capture());
                }
                let from_module = self
                    .archive_module_of(from)
                    .map(|unit| self.archive_modules()[&unit].name.as_str());
                let target_module = self.module_name(target);
                let from = from.replace('/', ".");
                let target_name = target_name.replace('/', ".");
                let (mut message, first, second, left, right) = match access {
                    TypeAccess::Superclass | TypeAccess::Superinterface => {
                        let kind = if access == TypeAccess::Superclass {
                            "superclass"
                        } else {
                            "superinterface"
                        };
                        (
                            format!("class {from} cannot access its {kind} {target_name}"),
                            &from,
                            &target_name,
                            from_module,
                            target_module,
                        )
                    }
                    _ if self.target_release() == 8 => {
                        return Err(access.denied(format!(
                            "tried to access class {target_name} from class {from}"
                        )));
                    }
                    _ => (
                        format!("failed to access class {target_name} from class {from}"),
                        &target_name,
                        &from,
                        target_module,
                        from_module,
                    ),
                };
                if self.target_release() >= 9 {
                    message.push_str(&self.access_context(first, left, second, right));
                }
                return Err(access.denied(message));
            }
            return Ok(());
        }
        // Intrinsics also link Java implementation classes. Their calls use
        // runtime owners instead of a class from the application archive.
        let Some(from_unit) = from_unit else {
            return Ok(());
        };
        let from_module = self
            .archive_modules()
            .get(&from_unit)
            .map(|module| module.name.as_str());
        let Some(target_module) = self.module_name(target) else {
            return Ok(());
        };
        if from_module == Some(target_module) {
            return Ok(());
        }
        let lacks_readability = access != TypeAccess::Service
            && from_module.is_some()
            && !self.archive.module_reads(from_unit, target_module);
        let package = package(target_name).replace('/', ".");
        if !lacks_readability
            && self.module_package_access(target_module, &package, from_module, false)
        {
            return Ok(());
        }
        let from_module_label =
            from_module.map_or_else(|| "unnamed module".into(), |name| format!("module {name}"));
        let reason = if lacks_readability {
            format!("{from_module_label} does not read module {target_module}")
        } else {
            format!("module {target_module} does not export {package} to {from_module_label}")
        };
        let from = from.replace('/', ".");
        let target_name = target_name.replace('/', ".");
        let prefix = match access {
            TypeAccess::Superclass => "superclass access check failed: ",
            TypeAccess::Superinterface => "superinterface check failed: ",
            _ => "",
        };
        Err(access.denied(format!(
            "{prefix}class {from} (in {from_module_label}) cannot access class {target_name} (in module {target_module}) because {reason}"
        )))
    }

    pub fn can_override_member_access(&self, caller: u32, owner: u32, flags: u16) -> bool {
        let caller = self.defining_class(caller);
        let caller_module = self.module_name(caller);
        let Some(module) = self.module_name(owner) else {
            return true;
        };
        if caller_module == Some("java.base") || caller_module == Some(module) {
            return true;
        }
        let package = package(self.name(owner)).replace('/', ".");
        if self.module_package_access(module, &package, caller_module, true) {
            return true;
        }
        self.access(owner) & PUBLIC != 0
            && self.module_package_access(module, &package, caller_module, false)
            && (flags & PUBLIC != 0
                || flags & (PROTECTED | STATIC) == (PROTECTED | STATIC)
                    && self.is_subclass(caller, owner))
    }

    pub fn can_access_service(&self, caller: u32, service: u32) -> bool {
        let Some(service) = self.array_element_class(service) else {
            return true;
        };
        if caller == service {
            return true;
        }
        let caller_name = self.name(caller);
        let service_name = self.name(service);
        if self
            .check_type_access(caller_name, service, TypeAccess::Service)
            .is_err()
        {
            return false;
        }
        let same_package = package(caller_name) == package(service_name)
            && self.module_name(caller) == self.module_name(service);
        if self.access(service) & PUBLIC == 0 && !same_package {
            return false;
        }
        let modifiers = self
            .file(service)
            .and_then(|file| match file.nesting {
                ClassNesting::Member { access, .. } => Some(access),
                _ => None,
            })
            .unwrap_or_else(|| self.access(service));
        if modifiers & PRIVATE != 0 {
            return self.loaded_nest_host(caller) == self.loaded_nest_host(service);
        }
        modifiers & PUBLIC != 0
            || same_package
            || modifiers & PROTECTED != 0 && self.is_subclass(caller, service)
    }

    pub fn resource_in_named_module(&self, entry: ResourceEntry) -> bool {
        self.archive.resource_in_named_module(entry)
    }

    pub fn loaded(&self, name: &str) -> Option<u32> {
        self.indices.get(name).copied()
    }

    pub fn remap_servlet_namespace(&mut self, remap: bool) {
        if self.remap_servlet != remap {
            self.class_sources = None;
        }
        self.remap_servlet = remap;
        self.jakarta_aliases = if remap {
            // Discover additional Jakarta APIs from the selected deployment.
            // Never shadow a real javax class or a Java SE package.
            let mut aliases = BTreeMap::new();
            let release = self.target.release().max(11);
            for unit in self.archive.class_unit_order() {
                let unit = &self.archive.units()[unit];
                if unit.scope == Scope::WebRoot {
                    continue;
                }
                for entry in &unit.entries {
                    let Some(name) = entry.name.strip_suffix(".class") else {
                        continue;
                    };
                    let Some(suffix) = name.strip_prefix("jakarta/") else {
                        continue;
                    };
                    let legacy = format!("javax/{suffix}");
                    if jakarta_suffix(&legacy, '/').is_some()
                        || super::platform::module_of(release, package(&legacy)).is_some()
                    {
                        continue;
                    }
                    aliases.insert(legacy, name.to_owned());
                }
            }
            if !aliases.is_empty() {
                let index = self
                    .class_sources
                    .get_or_insert_with(|| self.archive.class_index_with_namespace(true));
                aliases.retain(|legacy, _| index.candidates(legacy).is_empty());
            }
            (!aliases.is_empty()).then(|| aliases.into())
        } else {
            None
        };
        self.el_provider_declared = None;
        self.json_provider_declared = None;
        self.provider_parents = None;
        self.rest_multipart_possible = None;
        self.json_provider_possible = None;
    }

    // Entry points and proxy metadata do not pass through the class file reader.
    pub fn canonical_archive_name(&self, name: String) -> String {
        if self.remap_servlet && name.starts_with("javax/") {
            if let Some(suffix) = jakarta_suffix(&name, '/') {
                return format!("jakarta/{suffix}");
            }
            if let Some(mapped) = self.jakarta_aliases.as_ref().and_then(|a| a.get(&name)) {
                return mapped.clone();
            }
        }
        name
    }

    pub(super) fn servlet_registrations(
        &mut self,
        entry: Option<&str>,
    ) -> anyhow::Result<crate::wasm::http::BinaryDeployment> {
        // JSP translation can append classes after alias discovery built the index.
        self.class_sources = None;
        self.provider_parents = None;
        super::servlet::deployment::registrations(
            &mut self.archive,
            entry,
            crate::java::classfile::JakartaNamespace {
                enabled: self.remap_servlet,
                aliases: self.jakarta_aliases.as_ref(),
            },
            self.target.release(),
        )
    }

    pub fn servlet_namespace_remapped(&self) -> bool {
        self.remap_servlet
    }

    pub(super) fn declares_bundle_control_provider(&self) -> bool {
        if self.target_release() == 8 {
            return self.archive.units().iter().any(|unit| {
                unit.scope == Scope::Extension
                    && unit
                        .entries
                        .binary_search_by(|entry| {
                            entry.name.as_str().cmp(
                                "META-INF/services/java.util.spi.ResourceBundleControlProvider",
                            )
                        })
                        .is_ok()
            });
        }
        self.archive
            .has_classpath_resource("META-INF/services/java.util.spi.ResourceBundleControlProvider")
            || self.archive.named_modules().values().any(|module| {
                module
                    .provides
                    .iter()
                    .any(|(name, _)| name == "java/util/spi/ResourceBundleControlProvider")
            })
    }

    pub(super) fn declares_service(&self, service: Builtin) -> bool {
        self.declares_named_service(service.name())
    }

    pub(super) fn declares_named_service(&self, name: &str) -> bool {
        self.archive
            .has_classpath_resource(&format!("META-INF/services/{}", name.replace('/', ".")))
            || self
                .archive
                .named_modules()
                .values()
                .any(|module| module.provides.iter().any(|(provided, _)| provided == name))
    }

    pub(super) fn declares_charset_provider(&self) -> bool {
        self.archive
            .has_classpath_resource("META-INF/services/java.nio.charset.spi.CharsetProvider")
            || self.archive.named_modules().values().any(|module| {
                module
                    .provides
                    .iter()
                    .any(|(name, _)| name == "java/nio/charset/spi/CharsetProvider")
            })
    }

    pub(super) fn declares_xml_reader(&self) -> bool {
        self.archive
            .has_classpath_resource("META-INF/services/org.xml.sax.XMLReader")
            || self.archive.named_modules().values().any(|module| {
                module
                    .provides
                    .iter()
                    .any(|(name, _)| name == "org/xml/sax/XMLReader")
            })
    }

    pub(super) fn declares_el_provider(&mut self) -> bool {
        *self.el_provider_declared.get_or_insert_with(|| {
            self.archive.declares_el_provider(self.remap_servlet)
        })
    }

    pub(super) fn declares_json_provider(&mut self) -> bool {
        *self.json_provider_declared.get_or_insert_with(|| {
            self.archive.named_modules().values().any(|module| {
                module
                    .provides
                    .iter()
                    .any(|(service, _)| service == "jakarta/json/spi/JsonProvider")
            }) || self
                .archive
                .has_classpath_resource("META-INF/services/jakarta.json.spi.JsonProvider")
                || self.remap_servlet
                    && self
                        .archive
                        .has_classpath_resource("META-INF/services/javax.json.spi.JsonProvider")
        })
    }

    /// Only runtime definitions can produce a hidden *member* class.
    /// Generated lambdas and proxies never have both nesting flags.
    pub(super) fn may_define_hidden_member(&mut self) -> bool {
        self.closed_parents().is_none()
    }

    fn dynamic_lookup(file: &ClassFile) -> bool {
        matches!(
            file.super_class.as_deref(),
            Some(
                "java/lang/ClassLoader"
                    | "java/security/SecureClassLoader"
                    | "java/net/URLClassLoader"
            )
        ) || file.may_define_classes()
    }

    // All SPI checks ask about direct superclass or interface edges. Inspect
    // each small, closed deployment once, without retaining classfile bodies.
    fn scan_parents(&mut self) -> ProviderParents {
        let names = self.classpath_class_names();
        if names.is_empty() || names.len() > 128 {
            return ProviderParents::Open;
        }
        let mut parents = HashSet::new();
        for name in names {
            if self.runtime_class(&name).is_some() {
                continue;
            }
            let Some(file) = self.bean_file(&name) else {
                return ProviderParents::Open;
            };
            if Self::dynamic_lookup(&file) {
                return ProviderParents::Open;
            }
            for ty in file.super_class.iter().chain(&file.interfaces) {
                if !parents.contains(ty) {
                    parents.insert(ty.clone());
                }
            }
        }
        ProviderParents::Closed(parents)
    }

    fn closed_parents(&mut self) -> Option<&HashSet<String>> {
        if !self.archive_linkage_enabled() || crate::wasm::split::enabled() {
            return None;
        }
        if self.provider_parents.is_none() {
            self.provider_parents = Some(self.scan_parents());
        }
        match self.provider_parents.as_ref()? {
            ProviderParents::Open => None,
            ProviderParents::Closed(parents) => Some(parents),
        }
    }

    pub(super) fn may_supply_spi(&mut self, spi: &str) -> bool {
        self.closed_parents()
            .is_none_or(|parents| parents.contains(spi))
    }

    pub(super) fn rest_providers(&self) -> Option<&BTreeMap<String, Vec<String>>> {
        self.archive.rest_providers.as_ref()
    }

    // Avoid linking the EntityPart builder for simple REST applications.
    pub(super) fn may_use_rest_multipart(&mut self) -> bool {
        if let Some(possible) = self.rest_multipart_possible {
            return possible;
        }
        if !self.archive_linkage_enabled() || crate::wasm::split::enabled() {
            return true;
        }
        let names = self.classpath_class_names();
        let possible = names.is_empty()
            || names.len() > 128
            || names.into_iter().any(|name| {
                self.bean_file(&name)
                    .is_none_or(|f| f.references_entity_parts())
            });
        self.rest_multipart_possible = Some(possible);
        possible
    }

    pub(super) fn can_configure_json_provider(&mut self) -> bool {
        if let Some(possible) = self.json_provider_possible {
            return possible;
        }
        let possible = self.declares_json_provider()
            || self.classpath_class_names().into_iter().any(|name| {
                const SPI: &str = "jakarta/json/spi/JsonProvider";
                self.runtime_class(&name).is_none()
                    && self.bean_file(&name).is_none_or(|file| {
                        file.super_class.as_deref() == Some(SPI)
                            || file.interfaces.iter().any(|i| i == SPI)
                            || Self::dynamic_lookup(&file)
                    })
            });
        self.json_provider_possible = Some(possible);
        possible
    }

    pub fn classpath_class_names(&mut self) -> Vec<String> {
        self.class_sources
            .get_or_insert_with(|| self.archive.class_index_with_namespace(self.remap_servlet))
            .names()
    }

    // WEB-INF/beans.xml belongs to WEB-INF/classes, even though the archive
    // reader stores web resources in a separate unit from application classes.
    pub fn bean_descriptors(
        &mut self,
        mut read: impl FnMut(usize, &[u8]) -> Result<()>,
    ) -> Result<()> {
        for unit in 0..self.archive.units().len() {
            let source = &self.archive.units()[unit];
            let (owner, name) = match source.scope {
                Scope::WebRoot | Scope::Launcher
                    if matches!(self.archive.kind(), Kind::War | Kind::SpringBootWar) =>
                {
                    (0, "WEB-INF/beans.xml")
                }
                Scope::Application | Scope::Dependency | Scope::Provided => {
                    (unit, "META-INF/beans.xml")
                }
                _ => continue,
            };
            if let Ok(index) = source
                .entries
                .binary_search_by(|e| e.name.as_str().cmp(name))
            {
                let location = format!("{}!/{name}", source.path);
                let bytes = self.archive.read_entry(unit, index)?;
                read(owner, &bytes).with_context(|| location)?;
            }
        }
        Ok(())
    }

    pub(super) fn bean_file(&mut self, name: &str) -> Option<Rc<ClassFile>> {
        self.loaded(name)
            .and_then(|class| self.file(class))
            .or_else(|| self.read(name).ok().map(Rc::new))
    }

    // Resolve inherited generic bindings without linking or initializing the provider.
    pub(super) fn contract_argument(
        &mut self,
        file: &Rc<ClassFile>,
        contract: &str,
        api_prefix: &str,
    ) -> Result<String> {
        use crate::java::compiler::emit::rest::mapper;
        let mut ancestors = std::collections::BTreeMap::new();
        let mut todo = vec![file.clone()];
        while let Some(base) = todo.pop() {
            for ty in base.super_class.iter().chain(&base.interfaces) {
                if ty.starts_with("java/")
                    || ty.starts_with(api_prefix)
                    || ancestors.contains_key(ty)
                {
                    continue;
                }
                if let Some(parent) = self.bean_file(ty) {
                    todo.push(parent.clone());
                    ancestors.insert(ty.clone(), parent);
                }
            }
        }
        mapper::argument(file, ancestors.values().map(|f| f.as_ref()), contract)
    }

    // Index classfile edges without linking every unrelated dependency in a WAR.
    pub fn bean_subtypes(
        &mut self,
        mut observe: impl FnMut(&ClassFile),
    ) -> HashMap<String, Vec<String>> {
        let mut children = HashMap::<String, Vec<String>>::new();
        for name in self.classpath_class_names() {
            let Some(file) = self.bean_file(&name) else {
                continue;
            };
            observe(&file);
            for parent in file.super_class.iter().chain(&file.interfaces) {
                children
                    .entry(parent.clone())
                    .or_default()
                    .push(name.clone());
            }
        }
        children
    }

    pub fn bundle_class_names(&mut self) -> Vec<String> {
        let mut children = HashMap::<String, Vec<String>>::new();
        for name in self.classpath_class_names() {
            let parent = if let Some(file) = self.loaded(&name).and_then(|class| self.file(class)) {
                file.super_class.clone()
            } else {
                self.read(&name).ok().and_then(|file| file.super_class)
            };
            if let Some(parent) = parent {
                children.entry(parent).or_default().push(name);
            }
        }
        let mut pending = vec![
            "java/util/ResourceBundle".into(),
            "java/util/ListResourceBundle".into(),
            "java/util/PropertyResourceBundle".into(),
        ];
        let mut candidates = Vec::new();
        while let Some(parent) = pending.pop() {
            if let Some(names) = children.remove(&parent) {
                pending.extend(names.iter().cloned());
                candidates.extend(names);
            }
        }
        #[cfg(feature = "swing")]
        candidates.extend(unjw_swing::api::bundles::names());
        candidates.sort_unstable();
        candidates.dedup();
        candidates
    }

    pub(super) fn runtime_class(&self, name: &str) -> Option<Builtin> {
        Builtin::provided(name, self.target.release(), self.archive.opentelemetry)
    }

    pub fn load_runtime_classes(&mut self) {
        for builtin in Builtin::all() {
            if builtin.enabled(self.archive.opentelemetry)
                && builtin.available(self.target.release())
                && !builtin.name().starts_with("unjw/internal/")
            {
                self.load_builtin(builtin);
            }
        }
    }

    pub(super) fn has_validation_xml(&self) -> bool {
        self.archive.has_classpath_resource(crate::wasm::validation_xml::PATH)
    }

    pub(super) fn validation_xml(&mut self) -> Result<Option<Rc<crate::wasm::validation_xml::Settings>>> {
        if let Some(cached) = &self.validation_xml {
            return Ok(cached.clone());
        }
        let settings = crate::wasm::validation_xml::read(&mut self.archive)?.map(Rc::new);
        self.validation_xml = Some(settings.clone());
        Ok(settings)
    }

    pub fn resource_names(&self) -> std::collections::BTreeMap<Vec<u16>, ResourceNames> {
        self.archive
            .resource_names_with_namespace(self.remap_servlet)
    }

    pub fn resource_is_multi_release(&self, entry: ResourceEntry) -> bool {
        self.archive.resource_is_multi_release(entry)
    }

    pub fn directory_metadata(&self, entry: ResourceEntry) -> Option<std::fs::Metadata> {
        self.archive.directory_metadata(entry)
    }

    pub fn shared_jar_member(&self, entry: ResourceEntry) -> Option<((usize, usize), &str)> {
        self.archive.shared_jar_member(entry)
    }

    pub fn resource_is_zip(&self, entry: ResourceEntry) -> bool {
        self.archive.resource_is_zip(entry)
    }

    pub fn resource_module(&self, entry: ResourceEntry) -> Option<&ModuleDescriptor> {
        self.archive.resource_module(entry)
    }

    pub fn class_module_id(&self, class: u32) -> i32 {
        self.module_name(self.defining_class(class))
            .map_or(0, |name| self.module_id(name))
    }

    pub fn root_library_resource(
        &mut self,
        entry: ResourceEntry,
    ) -> Result<Option<(bytes::Bytes, bool, String)>> {
        self.archive.root_library_resource(entry)
    }

    pub fn read_resource(
        &mut self,
        entry: ResourceEntry,
    ) -> Result<(Vec<u8>, bool, String, Option<&str>)> {
        self.archive.read_resource(entry)
    }

    pub(super) fn boot_lengths(&mut self) -> Result<Vec<(Option<String>, i64)>> {
        self.archive.boot_lengths()
    }

    pub(super) fn deployment_modified(&self) -> i64 {
        self.archive.units()[0].archive_modified
    }

    pub(super) fn archive_times(&self) -> Vec<(Option<String>, i64)> {
        let units = self.archive.units();
        let mut times = vec![(None, units[0].archive_modified)];
        times.extend(units.iter().skip(1).filter(|unit| unit.archive_modified != 0)
            .map(|unit| (Some(unit.path.clone()), unit.archive_modified)));
        times
    }

    pub(super) fn resource_archives(
        &mut self,
        pack: &mut crate::wasm::archive_runtime::resources::Builder,
    ) -> Result<Vec<(Option<String>, i64)>> {
        self.archive.resource_archives(pack)
    }

    pub(super) fn pack_bindings(
        &mut self,
        pack: &mut crate::wasm::archive_runtime::resources::Builder,
    ) -> Result<()> {
        self.archive.pack_bindings(pack)
    }

    pub fn load(&mut self, class: &str) -> Result<u32> {
        let mapped = self.linkage_requester.as_ref().and_then(|requester| {
            let names = self.linked_names.sources.get(requester)?;
            if class.starts_with('[') {
                let leaf = class.trim_start_matches('[');
                let name = leaf.strip_prefix('L')?.strip_suffix(';')?;
                names
                    .get(name)
                    .map(|alias| format!("{}L{alias};", &class[..class.len() - leaf.len()]))
            } else {
                names.get(class).cloned()
            }
        });
        let class = mapped.as_deref().unwrap_or(class);
        if let (Some(requests), Some(requester)) = (&self.linkage_requests, &self.linkage_requester)
        {
            let leaf = class.trim_start_matches('[');
            let name = if leaf.len() != class.len() {
                leaf.strip_prefix('L')
                    .and_then(|leaf| leaf.strip_suffix(';'))
            } else {
                Some(class)
            };
            if let Some(name) = name
                && name != requester
                && self.defined.contains_key(name)
                && !self.linked_names.originals.contains_key(name)
                && let Some(owner) = self.defined.get(requester)
            {
                requests.names.borrow_mut().insert((owner.id, name.into()));
            }
        }
        if let Some(&id) = self.indices.get(class) {
            return Ok(id);
        }
        if class.starts_with('[') {
            return self.load_array(class);
        }
        enum Load {
            Visit(String),
            Define(ClassFile),
        }
        // Active definitions are the ancestors of the failed lookup. Pending
        // sibling interfaces must not contribute to its loader stack.
        let trace = |mut error: anyhow::Error, active: &HashSet<String>, classes: &Self| {
            if let Some(failure) = error.downcast_mut::<LinkageFailure>() {
                for name in active {
                    if failure.message.as_deref() == Some(name)
                        && failure.definitions.direct.is_none()
                    {
                        continue;
                    }
                    if classes.launcher_class(name) {
                        failure.definitions.system += 1;
                    } else {
                        failure.definitions.application += 1;
                    }
                }
            }
            error
        };
        let mut pending = vec![Load::Visit(class.to_owned())];
        let mut visiting = HashSet::new();
        while let Some(step) = pending.pop() {
            match step {
                Load::Visit(name) => {
                    if self.indices.contains_key(&name) {
                        continue;
                    }
                    if let Some(builtin) = self.runtime_class(&name) {
                        self.load_builtin(builtin);
                        continue;
                    }
                    // A later JDK may supply a class that was application-defined
                    // on this release. Only java.* cannot come from the archive.
                    if name.starts_with("java/") && Builtin::by_name(&name).is_some() {
                        return Err(trace(
                            LinkageFailure::missing_class(&name).into(),
                            &visiting,
                            self,
                        ));
                    }
                    ensure!(!name.starts_with('['), "invalid class hierarchy at {name}");
                    if !visiting.insert(name.clone()) {
                        return Err(trace(
                            LinkageFailure::definition(
                                DefinitionError::Circular,
                                format_args!("{name}"),
                            )
                            .into(),
                            &visiting,
                            self,
                        ));
                    }
                    let file = self
                        .read(&name)
                        .map_err(|error| trace(error, &visiting, self))?;
                    let parent = file.super_class.clone().context("missing superclass")?;
                    ensure!(
                        file.access & INTERFACE == 0 || parent == OBJECT_NAME,
                        "interface {name} must specify Object as its superclass"
                    );
                    let interfaces = file.interfaces.clone();
                    pending.push(Load::Define(file));
                    pending.extend(interfaces.into_iter().rev().map(Load::Visit));
                    pending.push(Load::Visit(parent));
                }
                Load::Define(file) => {
                    let name = file.name.clone();
                    self.define(file)
                        .map_err(|error| trace(error, &visiting, self))?;
                    visiting.remove(&name);
                }
            }
        }
        Ok(self.indices[class])
    }

    pub fn verification_type(&mut self, name: &str) -> Result<u32> {
        self.verification_operand(name).map(|(class, _)| class)
    }

    pub(super) fn nominal_verification_type(&mut self, name: &str) -> Result<u32> {
        let requests = self.linkage_requests.take();
        let result = self.verification_type(name);
        self.linkage_requests = requests;
        result
    }

    pub fn verification_operand(&mut self, name: &str) -> Result<(u32, Option<anyhow::Error>)> {
        match self.load(name) {
            Ok(class) => Ok((class, None)),
            Err(error) => match self.absent_verification_type(name, &error) {
                Some(class) => Ok((class, Some(error))),
                None => Err(error),
            },
        }
    }

    fn absent_verification_type(&mut self, name: &str, error: &anyhow::Error) -> Option<u32> {
        let failure = error.downcast_ref::<LinkageFailure>()?;
        if failure.class != Builtin::NoClassDefFoundError && failure.definitions.direct.is_none() {
            return None;
        }
        let missing_dependency = failure.message.as_deref()?;
        if let Some(&class) = self.verification_types.get(name) {
            return Some(class);
        }
        // Verification can compare the nominal type in a descriptor before the
        // JVM resolves a class reference. This identity has no runtime mirror or
        // allocation path and is deliberately absent from the loader's index.
        if let Some(component) = name.strip_prefix('[') {
            let component = if component.starts_with('[') {
                component
            } else {
                component.strip_prefix('L')?.strip_suffix(';')?
            };
            let component = self.absent_verification_type(component, error)?;
            return Some(self.define_array_layouts(
                name,
                1,
                Component::Reference(component),
                Some(missing_dependency),
            ));
        }
        let class = self.count();
        self.layouts.push(Layout {
            file: None,
            builtin: None,
            hidden: None,
            verification_type: Some(Box::new(VerificationType {
                name: name.to_owned(),
                missing_dependency: missing_dependency.to_owned(),
            })),
            parent: Some(OBJECT),
            interfaces: Vec::new(),
            superinterfaces: BTreeSet::new(),
            fields: self.layouts[OBJECT as usize].fields.clone(),
            array: None,
        });
        self.verification_types.insert(name.to_owned(), class);
        Some(class)
    }

    pub fn missing_verification_dependency(&self, class: u32) -> Option<&str> {
        self.layouts[class as usize]
            .verification_type
            .as_ref()
            .map(|kind| kind.missing_dependency.as_str())
    }

    pub fn declared_final_methods(&self, owner: u32) -> Vec<(String, String, bool)> {
        use crate::wasm::dynamic_class::required_override_package;
        let release = self.target_release();
        if let Some(file) = self.file(owner) {
            file.methods
                .iter()
                .filter_map(|method| {
                    let package = required_override_package(method.access, &method.name)?;
                    Some((method.name.clone(), method.descriptor.clone(), package))
                })
                .collect::<Vec<_>>()
        } else if let Some(builtin) = self.builtin(owner) {
            super::reflection::builtin_signatures(builtin)
                .into_iter()
                .filter_map(|(name, descriptor)| {
                    let method = self.builtin_method(owner, &name, &descriptor)?;
                    let package = required_override_package(method.access(release), &name)?;
                    Some((name, descriptor, package))
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    // An illegal override fails class definition even if the method is never
    // invoked. Inspect all ancestors, including package methods hidden by an
    // intermediate class in another runtime package.
    fn check_final_overrides(&mut self, file: &ClassFile, parent: u32) -> Result<()> {
        use crate::wasm::dynamic_class::{can_override, final_override_message};
        let mut candidates = file
            .methods
            .iter()
            .filter(|m| can_override(m.access, &m.name))
            .peekable();
        if candidates.peek().is_none() {
            return Ok(());
        }
        let mut current = Some(parent);
        while let Some(owner) = current {
            if !self.final_methods.contains_key(&owner) {
                let methods = self.declared_final_methods(owner);
                self.final_methods.insert(owner, methods);
            }
            let methods = &self.final_methods[&owner];
            if !methods.is_empty() {
                let base = self.name(owner);
                let same_package = package(base) == package(&file.name)
                    && self.same_defining_loader(base, &file.name);
                for method in candidates.clone() {
                    if methods.iter().any(|(name, descriptor, local)| {
                        (!local || same_package)
                            && name == &method.name
                            && descriptor == &method.descriptor
                    }) {
                        let release = self.target_release();
                        let message = final_override_message(
                            release,
                            &file.name,
                            base,
                            &method.name,
                            &method.descriptor,
                        );
                        let kind = if release < 17 {
                            DefinitionError::Verify
                        } else {
                            DefinitionError::Incompatible
                        };
                        return Err(
                            LinkageFailure::definition(kind, format_args!("{message}")).into()
                        );
                    }
                }
            }
            current = self.parent(owner);
        }
        Ok(())
    }

    fn define(&mut self, file: ClassFile) -> Result<()> {
        let parent = self.indices[file.super_class.as_deref().context("missing superclass")?];
        let release = self.target.release();
        if self.is_interface(parent) {
            return Err(LinkageFailure::definition(
                DefinitionError::Incompatible,
                format_args!(
                    "class {} has interface {} as super class",
                    file.name.replace('/', "."),
                    self.binary_name(parent)
                ),
            )
            .into());
        }
        if self.access(parent) & FINAL != 0 {
            if release <= 11 {
                return Err(LinkageFailure::definition(
                    DefinitionError::Verify,
                    format_args!("Cannot inherit from final class"),
                )
                .into());
            }
            return Err(LinkageFailure::definition(
                DefinitionError::Incompatible,
                format_args!(
                    "class {} cannot inherit from final class {}",
                    file.name.replace('/', "."),
                    self.binary_name(parent)
                ),
            )
            .into());
        }
        let interfaces: Vec<_> = file
            .interfaces
            .iter()
            .map(|name| self.indices[name])
            .collect();
        let mut unique = HashSet::new();
        for &interface in &interfaces {
            if !self.is_interface(interface) {
                let message = if release == 8 {
                    "Implementing class".into()
                } else {
                    let name = self.binary_name(interface);
                    let module = self
                        .module_name(interface)
                        .map_or_else(|| "unnamed module".into(), |name| format!("module {name}"));
                    let loader = match self.system_module(interface).map(|m| m.loader) {
                        Some(0) => "'bootstrap'",
                        Some(super::resource::PLATFORM) => "'platform'",
                        _ => "'app'",
                    };
                    format!(
                        "class {} can not implement {name}, because it is not an interface ({name} is in {module} of loader {loader})",
                        file.name.replace('/', ".")
                    )
                };
                return Err(LinkageFailure::definition(
                    DefinitionError::Incompatible,
                    format_args!("{message}"),
                )
                .into());
            }
            ensure!(
                unique.insert(interface),
                "{} has invalid or duplicate superinterface {}",
                file.name,
                self.name(interface)
            );
        }
        let mut inherited = Vec::new();
        let mut conditional = Vec::new();
        for dependency in std::iter::once(parent).chain(interfaces.iter().copied()) {
            for &edge in self.hierarchy_checks(dependency) {
                if !inherited.contains(&edge) {
                    inherited.push(edge);
                }
            }
            let access = if dependency == parent {
                TypeAccess::Superclass
            } else {
                TypeAccess::Superinterface
            };
            if let Err(error) = self.check_type_access(&file.name, dependency, access) {
                // Only readability and exports of a public type can change.
                // Loader visibility and package-private access remain structural.
                if !self.live_hierarchy
                    || !self.shared_builtin_state()
                    || !self.origins.contains_key(&file.name)
                    || self.module_name(dependency).is_none()
                    || self.access(dependency) & PUBLIC == 0
                    || !error.downcast_ref::<LinkageFailure>()
                        .is_some_and(|e| e.class == Builtin::IllegalAccessError)
                {
                    return Err(error);
                }
                conditional.push(dependency);
            }
            if self.is_sealed(dependency) {
                // Built-in permitted implementations are linked by the runtime.
                // Only archive parents can permit a class defined here.
                let listed = self.layouts[dependency as usize]
                    .file
                    .as_ref()
                    .and_then(|parent| parent.permitted_subclasses.as_ref())
                    .is_some_and(|names| names.contains(&file.name));
                if listed
                    && self.archive_module_of(&file.name) == self.archive_module(dependency)
                    && (file.access & PUBLIC != 0
                        || package(&file.name) == package(self.name(dependency)))
                {
                    continue;
                }
                let name = file.name.replace('/', ".");
                let base = self.binary_name(dependency);
                let message = if release >= 25 && !listed {
                    format!(
                        "Failed listed permitted subclass check: class {name} is not a permitted subclass of {base}"
                    )
                } else if self.is_interface(dependency) {
                    format!("class {name} cannot implement sealed interface {base}")
                } else {
                    format!("class {name} cannot inherit from sealed class {base}")
                };
                return Err(LinkageFailure::definition(
                    DefinitionError::Incompatible,
                    format_args!("{message}"),
                )
                .into());
            }
        }
        self.check_final_overrides(&file, parent)?;
        let mut fields = self.layouts[parent as usize].fields.clone();
        for field in file
            .fields
            .iter()
            .filter(|field| field.access & STATIC == 0)
        {
            ensure!(
                file.access & INTERFACE == 0,
                "interface fields must be static"
            );
            fields.push(FieldType {
                element_type: StorageType::Val(storage_type(&field.descriptor)?),
                mutable: true,
            });
        }
        let superinterfaces = self.collect_superinterfaces(parent, &interfaces);
        let linked = self.defined.get(&file.name).copied();
        let archive = self
            .archive_keys
            .get(&file.name)
            .copied()
            .or_else(|| linked.and_then(|identity| identity.archive));
        if linked.is_some() || archive.is_some() {
            let marker = if let Some(key) = archive {
                self.define_type_marker(key.into_iter().flat_map(|byte| {
                    (0..4).map(move |i| match (byte >> (i * 2)) & 3 {
                        0 => StorageType::I8,
                        1 => StorageType::I16,
                        2 => StorageType::Val(ValType::I32),
                        _ => StorageType::Val(ValType::I64),
                    })
                }))
            } else {
                let identity = linked.expect("runtime-defined class identity").id;
                self.define_type_marker((0..31).map(|bit| {
                    StorageType::Val(if identity & (1 << bit) == 0 {
                        ValType::I32
                    } else {
                        ValType::I64
                    })
                }))
            };
            fields.push(FieldType {
                element_type: StorageType::Val(ValType::Ref(RefType {
                    nullable: true,
                    heap_type: HeapType::Concrete(marker),
                })),
                mutable: false,
            });
            self.defined_types.insert(self.count());
        }
        // Swing interfaces with no native methods also need a nominal
        // identity. Array type markers refer to the component class.
        #[cfg(feature = "swing")]
        if linked.is_none() && archive.is_none() && file.swing_declaration() {
            self.define_nominal_type_marker(&file.name);
        }
        let class = self.count();
        inherited.extend(conditional.into_iter().map(|dependency| (class, dependency)));
        if !inherited.is_empty() {
            self.hierarchy_access.insert(class, inherited);
        }
        self.indices.insert(file.name.clone(), class);
        self.layouts.push(Layout {
            file: Some(Rc::new(file)),
            builtin: None,
            hidden: None,
            verification_type: None,
            parent: Some(parent),
            interfaces,
            superinterfaces,
            fields,
            array: None,
        });
        Ok(())
    }

    pub fn define_lambda(&mut self, owner: u32, interfaces: Vec<u32>, captures: &[Value]) -> u32 {
        if self.shared_builtin_state() {
            // Capture storage alone cannot distinguish unrelated lambda sites.
            let identity = format!("{}#lambda#{}", self.name(owner), self.count());
            self.define_nominal_type_marker(&identity);
        }
        self.define_hidden(owner, "Lambda", interfaces, captures)
    }

    pub fn define_hidden(
        &mut self,
        owner: u32,
        kind: &str,
        interfaces: Vec<u32>,
        captures: &[Value],
    ) -> u32 {
        let id = self.count();
        let name = format!("{}$${kind}${id}", self.name(owner));
        let superinterfaces = self.collect_superinterfaces(OBJECT, &interfaces);
        self.layouts.push(Layout {
            file: None,
            builtin: None,
            hidden: Some((owner, name)),
            verification_type: None,
            parent: Some(OBJECT),
            interfaces,
            superinterfaces,
            fields: captures
                .iter()
                .map(|value| FieldType {
                    element_type: StorageType::Val(value.wasm()),
                    mutable: false,
                })
                .collect(),
            array: None,
        });
        id
    }

    /// A CDI client proxy is assignable to the concrete bean as well as
    /// its interfaces. Only forwarded methods access contextual state.
    pub fn define_product_holder(&mut self, owner: u32, with_context: bool) -> u32 {
        if self.shared_builtin_state() {
            self.define_nominal_type_marker(&format!(
                "{}#product#{}",
                self.name(owner),
                self.count()
            ));
        }
        let fields = [Value::Ref(OBJECT); 2];
        let count = if with_context { 2 } else { 1 };
        let class = self.define_hidden(owner, "ProductContext", vec![], &fields[..count]);
        for field in &mut self.layouts[class as usize].fields {
            field.mutable = true;
        }
        class
    }

    // Keep the inherited field offsets. A decorator stores its delegate,
    // while a decorated pseudo-scoped bean owns one slot per decorator.
    pub fn define_decorator(&mut self, parent: u32, count: usize) -> u32 {
        self.define_hidden_subclass(parent, "Decorator", count)
    }

    pub fn define_hidden_subclass(&mut self, parent: u32, kind: &str, count: usize) -> u32 {
        if self.shared_builtin_state() {
            self.define_nominal_type_marker(&format!("{}#{kind}#{}", self.name(parent), self.count()));
        }
        let class = self.define_hidden(parent, kind, vec![], &[]);
        let mut fields = self.layouts[parent as usize].fields.clone();
        fields.extend((0..count).map(|_| FieldType {
            element_type: StorageType::Val(Value::Ref(OBJECT).wasm()),
            mutable: true,
        }));
        let interfaces = self.superinterfaces(parent).clone();
        let layout = &mut self.layouts[class as usize];
        layout.parent = Some(parent);
        layout.fields = fields;
        layout.superinterfaces = interfaces;
        class
    }

    pub fn define_intercepted_bean(&mut self, parent: u32, count: usize) -> u32 {
        let class = self.define_client_proxy(parent);
        self.layouts[class as usize]
            .fields
            .extend((0..count).map(|_| FieldType {
                element_type: StorageType::Val(Value::Ref(OBJECT).wasm()),
                mutable: true,
            }));
        class
    }

    pub fn define_client_proxy(&mut self, parent: u32) -> u32 {
        if self.shared_builtin_state() {
            self.define_nominal_type_marker(&format!(
                "{}#client#{}",
                self.name(parent),
                self.count()
            ));
        }
        // A normal-scoped reference is passivation capable independently
        // of the contextual target's class.
        let serializable = self.load_builtin(Builtin::Serializable);
        if self.is_interface(parent) {
            return self.define_hidden(parent, "ClientProxy", vec![parent, serializable], &[]);
        }
        let class = self.define_hidden(parent, "ClientProxy", vec![serializable], &[]);
        let fields = self.layouts[parent as usize].fields.clone();
        let interfaces = self.collect_superinterfaces(parent, &[serializable]);
        let layout = &mut self.layouts[class as usize];
        layout.parent = Some(parent);
        layout.fields = fields;
        layout.superinterfaces = interfaces;
        class
    }

    pub fn define_proxy(
        &mut self,
        owner: u32,
        parent: u32,
        interfaces: &[u32],
        ordinal: usize,
        lambda_owner: Option<&str>,
    ) -> u32 {
        let public = interfaces
            .iter()
            .all(|&interface| self.reflected_modifiers(interface) & PUBLIC != 0);
        let package = if public {
            if self.target.release() >= 9 {
                "jdk/proxy1"
            } else {
                "com/sun/proxy"
            }
        } else {
            package(self.name(owner))
        };
        let name = if let Some(owner) = lambda_owner {
            format!("{owner}$$Lambda${ordinal}")
        } else if package.is_empty() {
            format!("$Proxy{ordinal}")
        } else {
            format!("{package}/$Proxy{ordinal}")
        };
        if self.shared_builtin_state() {
            let identity = format!("{}#proxy#{name}", self.name(owner));
            self.define_nominal_type_marker(&identity);
        }
        let id = self.count();
        let superinterfaces = self.collect_superinterfaces(parent, interfaces);
        let mut fields = self.layouts[parent as usize].fields.clone();
        if self.shared_builtin_state() {
            fields.push(FieldType {
                element_type: StorageType::Val(PAYLOAD),
                mutable: true,
            });
        }
        self.layouts.push(Layout {
            file: None,
            builtin: None,
            hidden: Some((owner, name.clone())),
            verification_type: None,
            parent: Some(parent),
            interfaces: interfaces.to_vec(),
            superinterfaces,
            fields,
            array: None,
        });
        self.indices.insert(name, id);
        let lambda_name = lambda_owner.map(|owner| {
            let owner = owner.replace('/', ".");
            if self.target.release() >= 21 {
                format!("{owner}$$Lambda/0x{ordinal:x}")
            } else {
                format!("{owner}$$Lambda${ordinal}/0x{ordinal:x}")
            }
        });
        let access = if lambda_name.is_some() {
            FINAL | 0x1000 // ACC_SYNTHETIC
        } else {
            FINAL | if public { PUBLIC } else { 0 }
        };
        self.proxies.insert(id, ProxyMetadata { access, lambda_name });
        id
    }

    fn load_array(&mut self, descriptor: &str) -> Result<u32> {
        let rank = descriptor.bytes().take_while(|&byte| byte == b'[').count();
        ensure!((1..=255).contains(&rank), "invalid array rank");
        let leaf = &descriptor[rank..];
        let component = if let Some(name) = leaf
            .strip_prefix('L')
            .and_then(|name| name.strip_suffix(';'))
        {
            ensure!(
                !name.is_empty() && !name.contains([';', '[']),
                "invalid array component in {descriptor}"
            );
            Component::Reference(self.load(name)?)
        } else {
            let &[byte] = leaf.as_bytes() else {
                anyhow::bail!("invalid array descriptor {descriptor}");
            };
            Value::from_descriptor(byte)?;
            Component::Primitive(byte)
        };
        Ok(self.define_array_layouts(descriptor, rank, component, None))
    }

    fn define_array_layouts(
        &mut self,
        descriptor: &str,
        rank: usize,
        mut component: Component,
        missing_dependency: Option<&str>,
    ) -> u32 {
        let interfaces = vec![
            self.load_builtin(Builtin::Cloneable),
            self.load_builtin(Builtin::Serializable),
        ];
        for index in (0..rank).rev() {
            let name = &descriptor[index..];
            let existing = if missing_dependency.is_some() {
                self.verification_types.get(name)
            } else {
                self.indices.get(name)
            };
            let id = if let Some(&id) = existing {
                id
            } else {
                if matches!(component, Component::Reference(_)) && self.reference_array.is_none() {
                    self.reference_array = Some(self.layouts.len() as u32);
                    self.layouts.push(Layout {
                        file: None,
                        builtin: None,
                        hidden: None,
                        verification_type: None,
                        parent: None,
                        interfaces: Vec::new(),
                        superinterfaces: BTreeSet::new(),
                        fields: Vec::new(),
                        array: None,
                    });
                }
                if (self.shared_mirrors() || cfg!(feature = "swing"))
                    && let Component::Reference(element) = component
                {
                    // Reference arrays have uniform element storage. Include
                    // the nominal component layout in the recursion group to
                    // keep unrelated Java array classes distinct in WasmGC.
                    let marker = self.define_type_marker(std::iter::once(StorageType::Val(
                        ValType::Ref(RefType {
                            nullable: true,
                            heap_type: HeapType::Concrete(element),
                        }),
                    )));
                    self.nominal_groups.insert(marker);
                }
                let id = self.layouts.len() as u32;
                self.layouts.push(Layout {
                    file: None,
                    builtin: None,
                    hidden: None,
                    verification_type: missing_dependency.map(|dependency| {
                        Box::new(VerificationType {
                            name: name.to_owned(),
                            missing_dependency: dependency.to_owned(),
                        })
                    }),
                    parent: Some(OBJECT),
                    interfaces: interfaces.clone(),
                    superinterfaces: interfaces.iter().copied().collect(),
                    fields: Vec::new(),
                    array: Some((name.into(), component)),
                });
                if missing_dependency.is_some() {
                    self.verification_types.insert(name.into(), id);
                } else {
                    self.indices.insert(name.into(), id);
                }
                id
            };
            component = Component::Reference(id);
        }
        let Component::Reference(class) = component else {
            unreachable!("at least one array dimension")
        };
        class
    }

    /// Runtime-defined array classes share this distinct reference-array type.
    pub fn define_dynamic_array(&mut self) -> Result<u32> {
        if let Some(id) = self.dynamic_array {
            return Ok(id);
        }
        let object_array = self.load("[Ljava/lang/Object;")?;
        let id = self.count();
        self.layouts.push(Layout {
            file: None,
            builtin: None,
            hidden: None,
            verification_type: None,
            parent: Some(OBJECT),
            interfaces: self.interfaces(object_array).to_vec(),
            superinterfaces: self.superinterfaces(object_array).clone(),
            fields: Vec::new(),
            array: Some((
                "unjw/internal/DynamicReferenceArray".into(),
                Component::Reference(OBJECT),
            )),
        });
        self.dynamic_array = Some(id);
        Ok(id)
    }

    pub(super) fn load_compiler_model(&mut self) -> Result<u32> {
        use crate::java::compiler::emit::processing;
        if self.compiler_bindings.is_empty() {
            let bindings = processing::bindings(&[], &[], false)?;
            for (name, bytes) in bindings.classes {
                ensure!(self.loaded(name).is_none(), "compiler binding name conflict: {name}");
                self.compiler_bindings.insert(name, bytes);
            }
        }
        self.load(processing::MODEL)
    }

    fn read(&mut self, class: &str) -> Result<ClassFile> {
        if let Some(bytes) = self.compiler_bindings.get(class) {
            return ClassFile::read(bytes, crate::java::JavaVersion::Java25, false);
        }
        // Metadata scans (CDI, bundles and provider discovery) can read a
        // classfile directly, before load() has selected its runtime definition.
        ensure!(
            !class.starts_with("java/") && self.runtime_class(class).is_none(),
            MissingRuntimeClass(class.to_owned())
        );
        let sources = self
            .class_sources
            .get_or_insert_with(|| self.archive.class_index_with_namespace(self.remap_servlet));
        let selected = sources.candidates(class);
        #[cfg(feature = "swing")]
        if selected.is_empty() && class.starts_with("javax/swing/")
            && let Some(declaration) = crate::java::classfile::swing::declaration(class, self.target.release())
        {
            return Ok(declaration);
        }
        #[cfg(not(feature = "remote-rmi"))]
        if selected.is_empty() && class == "unjw/management/RemoteJmxServer" {
            anyhow::bail!("RemoteJmxServer requires a build with --features remote-rmi");
        }
        #[cfg(feature = "remote-rmi")]
        if selected.is_empty() && class.starts_with("unjw/management/RemoteJmxServer")
            && let Some(declaration) = crate::java::classfile::remote_rmi::declaration(class)
        {
            return Ok(declaration);
        }
        let mut declarations: Vec<ClassFile> = Vec::new();
        for &(unit, index) in selected {
            let bytes = self.archive.read_entry(unit, index)?;
            let hidden_name = self
                .defined
                .get(class)
                .filter(|identity| self.linked_names.is_hidden(identity.id))
                .map(|_| class);
            let parsed = ClassFile::read_linked(
                &bytes,
                self.target,
                self.preview,
                self.remap_servlet,
                self.jakarta_aliases.clone(),
                self.linked_names.sources.get(class).cloned(),
                hidden_name,
            )
            .map_err(|error| {
                if let Some(version) =
                    error.downcast_ref::<crate::java::binary_archive::UnsupportedVersion>()
                {
                    let message = version.message(Some(class));
                    error.context(LinkageFailure::definition(
                        DefinitionError::Version,
                        format_args!("{message}"),
                    ))
                } else if let Some(format) = error.downcast_ref::<crate::java::ClassFormatFailure>()
                {
                    let message = format.message(Some(class));
                    error.context(LinkageFailure::definition(
                        DefinitionError::Format,
                        format_args!("{message}"),
                    ))
                } else {
                    error
                }
            })
            .with_context(|| format!("{}/{class}.class", self.archive.units()[unit].path))?;
            if parsed.name != class {
                let message = crate::wasm::dynamic_class::wrong_name_message(
                    self.target,
                    class,
                    &parsed.name,
                );
                return Err(LinkageFailure::definition(
                    DefinitionError::WrongName,
                    format_args!("{message}"),
                )
                .into());
            }
            // A shadowed API class can ship private helpers that access its
            // private fields. They cannot be linked against the runtime layout.
            // Require an actual private member and its owner in the same unit:
            // neither a '$' in a binary name nor a shared package is enough.
            if let ClassNesting::Member { owner, access } = &parsed.nesting
                && access & PRIVATE != 0
                && Builtin::provided(owner, self.target.release(), self.archive.opentelemetry)
                    .is_some()
                && sources.candidates(owner).iter().any(|&(source, _)| source == unit)
            {
                continue;
            }
            if parsed.runtime_binding {
                declarations.push(parsed);
                continue;
            }
            ensure!(
                declarations
                    .iter()
                    .all(|declaration| declaration.matches_declaration(&parsed)),
                "unjw implementation does not match the virtual class declaration for {class}"
            );
            if let Some(namespace) = self.archive_namespace {
                let mut digest = unjw_crypto::Sha256::new()?;
                digest.update(&namespace)?;
                digest.update(&self.target.release().to_le_bytes())?;
                digest.update(&[
                    u8::from(self.remap_servlet),
                    u8::from(self.preview),
                    u8::from(self.archive.opentelemetry),
                ])?;
                digest.update(&bytes)?;
                self.archive_keys.insert(class.to_owned(), digest.finish()?);
            }
            if self.origins.get(class) != Some(&(unit, index)) {
                self.origins.insert(class.to_owned(), (unit, index));
                if let Some(id) = self.loaded(class)
                    && let Some(info) = self.reflected_types.get_mut(id as usize)
                {
                    *info = None;
                }
            }
            return Ok(parsed);
        }
        if declarations.is_empty() {
            let mut failure = LinkageFailure::missing_class(class);
            if let (Some(requests), Some(requester)) =
                (&self.linkage_requests, &self.linkage_requester)
                && let Some(owner) = self.defined.get(requester)
            {
                if requests
                    .failures
                    .get(&owner.id)
                    .is_some_and(|names| names.contains(class))
                {
                    failure.loader_owner = self.indices.get(requester).copied();
                } else {
                    requests
                        .names
                        .borrow_mut()
                        .insert((owner.id, class.to_owned()));
                }
            }
            return Err(failure.into());
        }
        anyhow::bail!(
            "{class} is a virtual class declaration and requires its linked unjw implementation"
        )
    }

    pub fn nest_host(&mut self, class: u32) -> u32 {
        self.resolve_nest_host(class).unwrap_or(class)
    }

    pub fn resolve_nest_host(&mut self, class: u32) -> Result<u32, NestHostFailure> {
        if let Some(host) = self.hidden_nest_host(class) {
            return Ok(host);
        }
        if let Some(&host) = self.nest_hosts.get(&class) {
            return Ok(host);
        }
        let Some(member) = self.file(class) else {
            return Ok(class);
        };
        if let Some(name) = member.nest_host.as_deref()
            && package(name) == package(&member.name)
            && self.same_defining_loader(name, &member.name)
            && self.loaded(name).is_none()
        {
            if let Some(missing) = self
                .missing_nest_dependencies
                .get(name)
                .filter(|missing| self.loaded(missing).is_none())
            {
                return self.missing_nest_host(class, &member.name, name, missing);
            }
            self.missing_nest_dependencies.remove(name);
            if let Err(error) = self.load(name)
                && self.loaded(name).is_none()
            {
                // A known missing dependency can only become available if a later link step
                // defines it. Other failures can come from an archive read, so retry those.
                let missing = error
                    .downcast_ref::<MissingRuntimeClass>()
                    .map(|failure| failure.0.as_str())
                    .or_else(|| {
                        error
                            .downcast_ref::<LinkageFailure>()
                            .filter(|failure| failure.class == Builtin::NoClassDefFoundError)
                            .and_then(|failure| failure.message.as_deref())
                    });
                if let Some(missing) = missing
                    && self.loaded(missing).is_none()
                    // A manifest classpath may contain mutable exploded classes.
                    && self.archive.manifest_class_path().is_empty()
                {
                    self.missing_nest_dependencies
                        .insert(name.to_owned(), missing.to_owned());
                }
                return match missing {
                    Some(missing) => self.missing_nest_host(class, &member.name, name, missing),
                    None => Ok(class),
                };
            }
        }
        let host = self.loaded_nest_host(class);
        self.nest_hosts.insert(class, host);
        Ok(host)
    }

    fn missing_nest_host(
        &self,
        class: u32,
        member: &str,
        host: &str,
        missing: &str,
    ) -> Result<u32, NestHostFailure> {
        if self.target == JavaVersion::Java11 {
            return Err(NestHostFailure {
                member: member.to_owned(),
                host: host.to_owned(),
                missing: missing.to_owned(),
            });
        }
        Ok(class)
    }

    pub(super) fn loaded_nest_host(&self, class: u32) -> u32 {
        if let Some(host) = self.hidden_nest_host(class) {
            return host;
        }
        let Some(member) = self.file(class) else {
            return class;
        };
        let Some(name) = &member.nest_host else {
            return class;
        };
        if package(name) == package(&member.name)
            && self.same_defining_loader(name, &member.name)
            && let Some(host) = self.loaded(name)
            // A launcher type backed by the built-in URL loader retains
            // its original nest declaration for private helper access.
            && self.file(host).as_ref().map(|file| &file.nest_members)
                .or_else(|| self.boot_loader_type(host).map(|ty| &ty.nest_members))
                .is_some_and(|members| members.contains(&member.name))
        {
            host
        } else {
            class
        }
    }

    fn hidden_nest_host(&self, class: u32) -> Option<u32> {
        let identity = self.defined_identity(class)?;
        if !self.linked_names.is_hidden(identity.id) {
            return None;
        }
        Some(
            identity
                .hidden_nest_host
                .and_then(|host| {
                    self.defined
                        .iter()
                        .find_map(|(name, identity)| (identity.id == host).then_some(name))
                })
                .and_then(|name| self.loaded(name))
                .unwrap_or(class),
        )
    }
}

impl<R> Classes<R> {
    pub fn original_descriptor<'a>(&self, descriptor: &'a str) -> std::borrow::Cow<'a, str> {
        if self.linked_names.originals.is_empty() {
            std::borrow::Cow::Borrowed(descriptor)
        } else {
            std::borrow::Cow::Owned(map_descriptor_names(
                descriptor,
                &self.linked_names.originals,
            ))
        }
    }

    /// Allocates a shallow copy of the receiver with the same concrete layout.
    pub fn clone_body(
        &self,
        cloneable: u32,
        array_clone: u32,
        mut code: Vec<W<'static>>,
        failure: Vec<W<'static>>,
    ) -> Body {
        code.extend([
            W::LocalGet(0),
            W::RefTestNonNull(super::arrays::ARRAY_HEAP),
            W::If(BlockType::Empty),
            W::LocalGet(0),
            W::Call(array_clone),
            W::Return,
            W::End,
        ]);
        // The loader lays out every superclass before its subclasses. Test the
        // most derived layouts first because WasmGC reference tests accept subtypes.
        for class in (0..self.count())
            .rev()
            .filter(|&class| self.is_assignable(class, cloneable))
        {
            if self.component(class).is_some() || self.access(class) & (ABSTRACT | INTERFACE) != 0 {
                continue;
            }
            let heap = HeapType::Concrete(class);
            code.extend([
                W::LocalGet(0),
                W::RefTestNonNull(heap),
                W::If(BlockType::Empty),
            ]);
            code.extend([W::LocalGet(0), W::RefCastNonNull(heap), W::LocalSet(1)]);
            for (index, field) in self.layouts[class as usize].fields.iter().enumerate() {
                let field_index = index as u32;
                code.extend([
                    W::LocalGet(1),
                    W::RefCastNonNull(heap),
                    match field.element_type {
                        StorageType::Val(_) => W::StructGet {
                            struct_type_index: class,
                            field_index,
                        },
                        _ => W::StructGetU {
                            struct_type_index: class,
                            field_index,
                        },
                    },
                ]);
            }
            code.extend([W::StructNew(class), W::Return, W::End]);
        }
        code.extend(failure);
        code.push(W::End);
        Body::new([PAYLOAD], code)
    }
}

impl<R> Classes<R> {
    pub(super) fn boot_loader_methods(&self, class: u32) -> Option<&[(u16, MethodRef)]> {
        self.boot_loader_type(class).map(|ty| ty.methods.as_slice())
    }

    fn boot_loader_type(&self, class: u32) -> Option<&BootLoaderType> {
        self.boot_loader_types.iter().find(|ty| ty.id == class)
    }

    fn define_nominal_type_marker(&mut self, identity: &str) {
        // Builtin creation is infallible. Reject the entire type section
        // before emission if its nominal identities could not be computed.
        let digest = match unjw_crypto::sha256(identity.as_bytes()) {
            Ok(value) => value,
            Err(error) => {
                self.marker_error = Some(error);
                return;
            }
        };
        let marker = self.define_type_marker(digest.into_iter().take(16).flat_map(|byte| {
            (0..4).map(move |shift| match (byte >> (2 * shift)) & 3 {
                0 => StorageType::I8,
                1 => StorageType::I16,
                2 => StorageType::Val(ValType::I32),
                _ => StorageType::Val(ValType::I64),
            })
        }));
        self.nominal_groups.insert(marker);
    }

    fn define_type_marker(&mut self, shape: impl Iterator<Item = StorageType>) -> u32 {
        // The nullable marker has no instances. Encode the class identity in its
        // shape so independent modules derive the same nominal WasmGC subtype.
        let id = self.count();
        self.type_markers.insert(id);
        self.layouts.push(Layout {
            file: None,
            builtin: None,
            hidden: None,
            verification_type: None,
            parent: None,
            interfaces: Vec::new(),
            superinterfaces: BTreeSet::new(),
            fields: shape
                .map(|element_type| FieldType {
                    element_type,
                    mutable: false,
                })
                .collect(),
            array: None,
        });
        id
    }

    pub fn load_builtin(&mut self, builtin: Builtin) -> u32 {
        use super::language::Class::{Module, ModuleLayer, RuntimeVersion};
        if let Some(&id) = self.indices.get(builtin.name()) {
            return id;
        }
        // Use the intermediate URL loader only for a matching archive.
        let parent = if builtin == Builtin::BootClassLoader
            && let Some(ty) = self
                .boot_loader_types
                .iter()
                .find(|ty| self.builtin(ty.id) == Some(Builtin::BootJarUrlClassLoader))
        {
            ty.id
        } else {
            self.load_builtin(builtin.parent().expect("Object is registered first"))
        };
        let interfaces: Vec<_> = super::declarations::interfaces(builtin, self.target.release())
            .into_iter()
            .map(|interface| self.load_builtin(interface))
            .collect();
        let superinterfaces = self.collect_superinterfaces(parent, &interfaces);
        let mut fields = self.layouts[parent as usize].fields.clone();
        let extra: &[_] = match builtin {
            Builtin::Throwable => THROWABLE_FIELDS,
            Builtin::UnsupportedCharsetException | Builtin::IllegalCharsetNameException => {
                &[PAYLOAD]
            }
            Builtin::LoggingLevel => super::logging::FIELDS,
            Builtin::Rest(class) => class.fields(),
            Builtin::Logging(class) => class.fields(),
            Builtin::SystemLogging(class) => class.fields(),
            Builtin::Reference(class) => class.fields(),
            Builtin::Text(class) => class.fields(),
            Builtin::MissingResourceException => &[PAYLOAD, PAYLOAD],
            Builtin::StackTraceElement => super::stack_trace::ELEMENT_FIELDS,
            Builtin::TracePrintVisit => &[PAYLOAD, PAYLOAD],
            Builtin::MonitorEntry => super::monitor::FIELDS,
            Builtin::MonitorAcquisition => super::monitor::ACQUISITION_FIELDS,
            Builtin::String => &[PAYLOAD],
            Builtin::Thread => super::threads::FIELDS,
            Builtin::ThreadGroup => super::threads::group::FIELDS,
            Builtin::ThreadBuilder(class) => class.fields(),
            Builtin::Proxy => super::proxy::FIELDS,
            Builtin::ThreadLocal(class) => class.fields(),
            Builtin::File => &[PAYLOAD, PAYLOAD],
            Builtin::NioPath(class) => class.fields(),
            Builtin::CommandLine(class) => class.fields(),
            Builtin::IoException(class) => class.fields(),
            Builtin::AbstractStringBuilder => &[PAYLOAD, ValType::I32, ValType::I32],
            Builtin::StringJoiner => super::joiner::FIELDS,
            Builtin::Class => &[
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
            ],
            Builtin::RecordComponent => super::reflection::RECORD_COMPONENT_FIELDS,
            Builtin::Date => super::date::FIELDS,
            Builtin::Instant => super::instant::FIELDS,
            Builtin::Period => super::period::FIELDS,
            Builtin::DateTimeParseException => super::temporal::PARSE_FIELDS,
            Builtin::Calendar(class) => class.fields(),
            Builtin::ClassFileApi(class) => class.fields(),
            Builtin::LegacyTimeZone(class) => class.fields(),
            Builtin::LocalDate(class) => class.fields(),
            Builtin::LocalTime => super::local_time::FIELDS,
            Builtin::ChronoField => super::chrono::FIELD_FIELDS,
            Builtin::ChronoUnit => super::chrono::UNIT_FIELDS,
            Builtin::ValueRange => super::chrono::RANGE_FIELDS,
            Builtin::WeekFields => super::chrono::week_fields::FIELDS,
            Builtin::IsoField => super::chrono::iso_field::FIELDS,
            Builtin::JulianField => super::chrono::julian::FIELDS,
            Builtin::ComputedWeekField => super::chrono::week_field::FIELDS,
            Builtin::IsoDateUnit => super::chrono::week_unit::FIELDS,
            Builtin::TemporalAdjusterValue => super::chrono::adjusters::FIELDS,
            Builtin::LocalDateTime => super::local_date_time::FIELDS,
            Builtin::ZonedDateTime(class) => class.fields(),
            Builtin::Annotation(class) => class.fields(),
            Builtin::Generic(class) => class.fields(),
            Builtin::Compiler(class) => class.fields(),
            Builtin::FormatError(crate::wasm::archive_runtime::formatter::Error::Format) => {
                &[ValType::I32, PAYLOAD]
            }
            Builtin::AccessibleObject => &[ValType::I32, ValType::I32],
            Builtin::Field => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32],
            Builtin::Executable => &[PAYLOAD],
            Builtin::ReflectParameter => super::reflection::parameters::FIELDS,
            Builtin::Method | Builtin::ReflectConstructor => &[
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
            ],
            Builtin::Enum => &[PAYLOAD, ValType::I32],
            Builtin::Language(super::language::Class::HexFormat) => {
                &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]
            }
            Builtin::Language(super::language::Class::Package) => &super::language::package::FIELDS,
            Builtin::Language(super::language::Class::Management(class)) => class.fields(),
            super::language::lookup::BUILTIN => &super::language::lookup::FIELDS,
            Builtin::Language(
                super::language::Class::TemplateImpl | super::language::Class::SimpleTemplate,
            ) => &[PAYLOAD; 2],
            Builtin::Language(super::language::Class::FormatProcessor) => &[PAYLOAD],
            Builtin::Language(super::language::Class::TemplateProcessorImpl) => {
                &[ValType::I32, PAYLOAD]
            }
            Builtin::Language(super::language::Class::Walker) => &[ValType::I32],
            Builtin::Language(super::language::Class::FrameImpl) => {
                &[PAYLOAD, PAYLOAD, ValType::I32, ValType::I32, PAYLOAD]
            }
            Builtin::Language(super::language::Class::ScopedValue) => &[ValType::I32; 2],
            Builtin::Language(super::language::Class::ScopedCarrier) => {
                &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]
            }
            Builtin::Language(
                super::language::Class::CharacterSubset | super::language::Class::ClassValue,
            ) => &[PAYLOAD],
            super::language::instrumentation::IMPLEMENTATION => &[PAYLOAD],
            Builtin::Language(super::language::Class::ClassDefinition) => &[PAYLOAD; 2],
            super::language::call_site::SWITCH_POINT => &[ValType::I32],
            super::language::call_site::BASE => &[PAYLOAD],
            Builtin::Language(super::language::Class::ConstantCallSite) => &[ValType::I32],
            super::language::lambda_metafactory::HANDLER => super::language::lambda_metafactory::HANDLER_FIELDS,
            super::language::mh_proxies::HANDLER => super::language::mh_proxies::HANDLER_FIELDS,
            super::language::method_handle::HANDLE => super::language::method_handle::FIELDS,
            super::language::method_handle::info::IMPL => {
                super::language::method_handle::info::FIELDS
            }
            super::language::method_type::BUILTIN => &super::language::method_type::FIELDS,
            Builtin::Language(super::language::Class::VarHandle) => &[ValType::I32; 3],
            super::language::var_handle::adapt::ADAPTED => super::language::var_handle::adapt::FIELDS,
            Builtin::Language(super::language::Class::ArrayVarHandle) => &[PAYLOAD; 2],
            Builtin::Language(super::language::Class::SegmentVarHandle) => {
                &[PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD, ValType::I32]
            }
            Builtin::Language(super::language::Class::FieldVarHandle) => {
                super::language::var_handle::fields::FIELDS
            }
            Builtin::Language(Module) => &[
                PAYLOAD, PAYLOAD, ValType::I32, // name, loader, platform ID
                PAYLOAD, PAYLOAD, // defining layer and resolved module
                PAYLOAD, PAYLOAD, PAYLOAD, // reads, exports, opens
                ValType::I32, // native access granted by a layer controller
            ],
            Builtin::Language(super::language::Class::LayerController) => &[PAYLOAD],
            Builtin::Language(ModuleLayer | super::language::Class::Configuration) => {
                &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD]
            }
            Builtin::Language(super::language::Class::ResolvedModule) => {
                super::language::configuration::RESOLVED_FIELDS
            }
            Builtin::Language(super::language::Class::ModuleBuilder) => super::language::module_metadata::DESCRIPTOR_FIELDS,
            Builtin::Language(super::language::Class::ModuleDescriptor) => {
                super::language::module_metadata::DESCRIPTOR_FIELDS
            }
            Builtin::Language(super::language::Class::ModuleDirective(_)) => {
                super::language::module_metadata::DIRECTIVE_FIELDS
            }
            Builtin::Language(super::language::Class::ModuleVersion) => &[PAYLOAD],
            Builtin::Language(super::language::Class::ModuleReference) => &[PAYLOAD, PAYLOAD],
            Builtin::Language(super::language::Class::ModuleReferenceImpl) => &[ValType::I32, ValType::EXTERNREF],
            Builtin::Language(super::language::Class::PathModuleFinder) => &[PAYLOAD, PAYLOAD, ValType::I32],
            Builtin::Language(super::language::Class::ComposedModuleFinder) => &[PAYLOAD; 3],
            Builtin::Language(super::language::Class::SystemModuleFinder) => &[PAYLOAD],
            Builtin::Language(super::language::Class::ArchiveModuleReader) => &[ValType::I32, ValType::I32, ValType::EXTERNREF],
            Builtin::Language(RuntimeVersion) => &[PAYLOAD, PAYLOAD],
            Builtin::Language(super::language::Class::KeyComparator) => {
                &[ValType::I32, PAYLOAD, PAYLOAD]
            }
            Builtin::Language(super::language::Class::ChainedComparator) => &[PAYLOAD, PAYLOAD],
            Builtin::Language(super::language::Class::NullComparator) => &[ValType::I32, PAYLOAD],
            Builtin::Language(super::language::Class::FunctionAdapter(kind)) => kind.fields(),
            Builtin::Language(super::language::Class::PredicateAdapter(_)) => {
                super::language::predicate::FIELDS
            }
            Builtin::Language(super::language::Class::OrderComparator(
                super::language::comparator::order::Kind::Wrapper,
            )) => &[PAYLOAD],
            Builtin::ClassLoader => super::resource::LOADER_FIELDS,
            Builtin::SecureClassLoader => super::resource::url_loader::SECURE_FIELDS,
            Builtin::LayerClassLoader => &[PAYLOAD; 2], // remote package loaders, local modules
            Builtin::UrlClassLoader => super::resource::url_loader::FIELDS,
            Builtin::BootJarUrlClassLoader | Builtin::BootClassLoader => &[PAYLOAD],
            Builtin::UrlLoaderResources => super::resource::url_loader::RESOURCE_CURSOR_FIELDS,
            Builtin::FilterOutputStream => super::resource::output::FILTER_FIELDS,
            Builtin::BufferedOutputStream => super::resource::output::BUFFER_FIELDS,
            Builtin::PrintStream => super::print_stream::FIELDS,
            Builtin::Formatter(class) => class.fields(),
            Builtin::Url => &[ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD],
            Builtin::SecurityDomain(class) => class.fields(),
            Builtin::UrlConnection => super::resource::URL_CONNECTION_FIELDS,
            Builtin::HttpUrlConnection => super::resource::HTTP_URL_CONNECTION_FIELDS,
            Builtin::HttpRetryException => super::resource::HTTP_RETRY_FIELDS,
            Builtin::JarUrlConnection => &[PAYLOAD, PAYLOAD, PAYLOAD],
            Builtin::ArchiveJarUrlConnection => &[PAYLOAD, PAYLOAD, PAYLOAD, ValType::I64],
            Builtin::DefaultFileNameMap if self.target.release() == 8 => &[PAYLOAD, ValType::I32],
            Builtin::LiveHttpUrlConnection => &[
                ValType::Ref(wasm_encoder::RefType::EXTERNREF),
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ],
            Builtin::HttpUrlRequestOutputStream => {
                &[ValType::Ref(wasm_encoder::RefType::EXTERNREF)]
            }
            Builtin::FileUrlConnection => &[PAYLOAD, ValType::I32],
            Builtin::ArchiveInputStream => &[
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I64,
            ],
            Builtin::ByteArrayInputStream => &[PAYLOAD, ValType::I32, ValType::I32, ValType::I32],
            Builtin::FilterInputStream => &[PAYLOAD],
            Builtin::SequenceInputStream => super::resource::sequence::FIELDS,
            Builtin::DataInputStream => super::resource::data_input::FIELDS,
            Builtin::DataOutputStream => super::resource::data_output::FIELDS,
            Builtin::ObjectInputStream => super::resource::object_input::FIELDS,
            Builtin::ObjectOutputStream => super::resource::object_output::FIELDS,
            Builtin::Process(class) => class.fields(),
            Builtin::ObjectBlockOutputStream => super::resource::object_output::block::FIELDS,
            Builtin::Serialization(class) => class.fields(),
            Builtin::ObjectBlockInputStream => super::resource::object_input::block::FIELDS,
            Builtin::PushbackInputStream => super::resource::data_input::pushback::FIELDS,
            Builtin::BufferedInputStream => super::resource::buffered::FIELDS,
            Builtin::NullInputStream | Builtin::NullOutputStream | Builtin::WasiInputStream => {
                &[ValType::I32]
            }
            Builtin::DecodedInput => super::resource::decoded_input::FIELDS,
            Builtin::DigestInputStream | Builtin::DigestOutputStream => &[PAYLOAD, ValType::I32],
            Builtin::Collections(class) => class.fields(),
            Builtin::Streams(class) => class.fields(),
            Builtin::Base64(class) => class.fields(),
            Builtin::Naming(class) => class.fields(),
            Builtin::Unsupported(class) => class.fields(),
            Builtin::Prefs(class) => class.fields(),
            Builtin::Beans(class) => class.fields(),
            Builtin::Sql(class) => class.fields(),
            builtin if builtin.is_standard_package() => builtin.standard_fields().unwrap(),
            Builtin::WebSocket(class) => class.fields(),
            Builtin::WebSocketServer(class) => class.fields(),
            Builtin::Jaxb(class) => class.fields(),
            Builtin::BeanValidation(class) => class.fields(),
            Builtin::Foreign(class) => class.fields(),
            Builtin::Desktop(class) => class.fields(),
            Builtin::ZipReader(class) => class.fields(),
            Builtin::Services(class) => class.fields(),
            Builtin::Http(class) => class.fields(),
            Builtin::Concurrent(super::concurrent::Class::Scope) if self.target.release() == 21 => {
                super::concurrent::structured::LEGACY_FIELDS
            }
            Builtin::Concurrent(class) => class.fields(),
            Builtin::Servlet(class) => class.fields(),
            Builtin::Document(class) => class.fields(),
            Builtin::Writer(class) => class.fields(self.target.release()),
            Builtin::Crypto(class) => class.fields(),
            Builtin::Nio(class) => class.fields(),
            _ => &[],
        };
        fields.extend(extra.iter().map(|&ty| FieldType {
            element_type: StorageType::Val(ty),
            mutable: true,
        }));
        if let Builtin::Wrapper(primitive) = builtin
            && let Some(value) = primitive.value()
        {
            fields.push(FieldType {
                element_type: StorageType::Val(value.wasm()),
                mutable: true,
            });
        }
        if self.portable_builtins() {
            // Use a nominal recursion group without changing payload field offsets.
            // Its identity depends on the binary name and the canonical parent type.
            self.define_nominal_type_marker(builtin.name());
        }
        let id = self.layouts.len() as u32;
        self.layouts.push(Layout {
            file: None,
            builtin: Some(builtin),
            hidden: None,
            verification_type: None,
            parent: Some(parent),
            interfaces,
            superinterfaces,
            fields,
            array: None,
        });
        self.indices.insert(builtin.name().into(), id);
        id
    }

    pub fn builtin(&self, class: u32) -> Option<Builtin> {
        self.layouts[class as usize].builtin
    }

    pub fn portable_builtins(&self) -> bool {
        self.builtin_abi != BuiltinAbi::Legacy
    }

    pub fn shared_mirrors(&self) -> bool {
        matches!(
            self.builtin_abi,
            BuiltinAbi::SharedMirrors | BuiltinAbi::SharedState | BuiltinAbi::SharedStateWithTelemetry
        )
    }

    pub fn shared_builtin_state(&self) -> bool {
        matches!(self.builtin_abi, BuiltinAbi::SharedState | BuiltinAbi::SharedStateWithTelemetry)
    }

    /// Class metadata read by the host must use the ID stored in the mirror.
    pub fn mirror_id(&self, class: u32) -> i32 {
        self.shared_mirror_id(class).unwrap_or(class as i32)
    }

    pub fn shared_mirror_id(&self, mut class: u32) -> Option<i32> {
        if !self.shared_mirrors()
            || Some(class) == self.dynamic_array
            || self.layouts[class as usize].verification_type.is_some()
        {
            return None;
        }
        // The low byte is the array rank. Keep the first nine class slots
        // for primitive array roots, using the existing primitive mirror IDs.
        static BUILTIN_IDS: LazyLock<HashMap<&'static str, i32>> = LazyLock::new(|| {
            let mut ids = HashMap::new();
            for (ordinal, class) in Builtin::all().enumerate() {
                let id = SHARED_MIRROR_BASE + ((ordinal as i32 + 10) << 8);
                assert!(id < CLASS_ID_BASE);
                ids.entry(class.name()).or_insert(id);
            }
            ids
        });
        let mut rank = 0;
        while let Some(component) = self.component(class) {
            rank += 1;
            match component {
                Component::Reference(element) => class = element,
                Component::Primitive(descriptor) => {
                    let primitive = Primitive::of(descriptor).expect("primitive array component");
                    return Some(SHARED_MIRROR_BASE + (-primitive.mirror_id() << 8) + rank);
                }
            }
        }
        BUILTIN_IDS
            .get(self.builtin(class)?.name())
            .map(|id| id + rank)
    }

    pub fn builtin_method(
        &self,
        class: u32,
        name: &str,
        descriptor: &str,
    ) -> Option<BuiltinMethod> {
        let method = self.builtin(class)?.method(name, descriptor)?;
        method.available(self.target.release()).then_some(method)
    }

    pub fn count(&self) -> u32 {
        self.layouts.len() as u32
    }

    pub fn file(&self, class: u32) -> Option<Rc<ClassFile>> {
        self.layouts[class as usize].file.clone()
    }

    pub fn name(&self, class: u32) -> &str {
        let layout = &self.layouts[class as usize];
        if let Some(ty) = self.boot_loader_type(class) {
            return &ty.name;
        }
        if let Some(kind) = &layout.verification_type {
            return &kind.name;
        }
        if let Some((_, name)) = &layout.hidden {
            return name;
        }
        if let Some((name, _)) = &layout.array {
            return name;
        }
        layout.file.as_ref().map_or_else(
            || self.builtin(class).map_or(OBJECT_NAME, Builtin::name),
            |file| &file.name,
        )
    }

    pub fn defining_class(&self, class: u32) -> u32 {
        self.layouts[class as usize]
            .hidden
            .as_ref()
            .map_or(class, |(owner, _)| *owner)
    }

    pub fn binary_name(&self, class: u32) -> String {
        let name = self.name(class);
        // Resolve hidden identity before descriptor rewriting removes the
        // private linker alias. Java diagnostics must match Class.getName().
        if !self.defined.is_empty() {
            let mut leaf = class;
            let mut rank = 0;
            while let Some(Component::Reference(component)) = self.component(leaf) {
                leaf = component;
                rank += 1;
            }
            if let Some(identity) = self.defined.get(self.name(leaf))
                && self.linked_names.is_hidden(identity.id)
            {
                let original = &self.linked_names.originals[self.name(leaf)];
                let hidden = crate::wasm::dynamic_class::hidden_binary_name(original, identity.id);
                return if rank == 0 {
                    hidden
                } else {
                    format!("{}L{hidden};", &name[..rank])
                };
            }
        }
        let mut name = if name.starts_with('[') {
            self.original_descriptor(name).replace('/', ".")
        } else {
            self.linked_names
                .originals
                .get(name)
                .map_or(name, String::as_str)
                .replace('/', ".")
        };
        if let Some(proxy) = self.proxies.get(&class) {
            return proxy.lambda_name.clone().unwrap_or(name);
        }
        if self.defining_class(class) != class {
            name.push_str(&format!("/0x{class:x}"));
        }
        name
    }

    pub fn is_lambda_class(&self, class: u32) -> bool {
        self.defining_class(class) != class
            && self.proxies.get(&class).is_none_or(|proxy| proxy.lambda_name.is_some())
    }

    pub fn is_linked_proxy(&self, class: u32) -> bool {
        self.proxies.contains_key(&class)
    }

    pub fn simple_name(&self, class: u32) -> String {
        let component = match self.component(class) {
            Some(Component::Reference(component)) => Some(self.simple_name(component)),
            Some(Component::Primitive(descriptor)) => Some(
                super::boxing::Primitive::of(descriptor)
                    .expect("primitive array component")
                    .name()
                    .to_owned(),
            ),
            None => None,
        };
        if let Some(component) = component {
            return format!("{component}[]");
        }
        if let Some(file) = self.file(class) {
            return file.simple_name.clone();
        }
        if self.defining_class(class) != class {
            let name = self.binary_name(class);
            return name.rsplit('.').next().unwrap_or(&name).to_owned();
        }
        let binary = self.name(class).rsplit('/').next().unwrap_or(OBJECT_NAME);
        let simple = binary.rsplit('$').next().unwrap_or(binary);
        if simple.bytes().all(|name| name.is_ascii_digit()) {
            String::new()
        } else {
            simple.to_owned()
        }
    }

    pub fn access(&self, class: u32) -> u16 {
        if let Some(ty) = self.boot_loader_type(class) {
            return ty.modifiers;
        }
        if let Some(builtin) = self.builtin(class) {
            return super::declarations::access(builtin, self.target.release());
        }
        if let Some(proxy) = self.proxies.get(&class) {
            return proxy.access;
        }
        if self.layouts[class as usize].hidden.is_some() {
            return FINAL | 0x1000;
        }
        if let Some(component) = self.component(class) {
            let access = match component {
                Component::Primitive(_) => PUBLIC,
                Component::Reference(component) => self.access(component) & PUBLIC,
            };
            return access | FINAL;
        }
        self.layouts[class as usize]
            .file
            .as_ref()
            .map_or(PUBLIC, |file| file.access)
    }

    pub fn reflected_modifiers(&self, class: u32) -> u16 {
        if let Some(ty) = self.boot_loader_type(class) {
            return ty.modifiers;
        }
        use super::resource::class_type::{
            ARRAY_ACCESS_MODIFIERS, ARRAY_MODIFIERS, PRIMITIVE_MODIFIERS,
        };

        if let Some(component) = self.component(class) {
            let flags = match component {
                Component::Reference(component) => self.reflected_modifiers(component),
                Component::Primitive(_) => PRIMITIVE_MODIFIERS,
            };
            return flags & ARRAY_ACCESS_MODIFIERS | ARRAY_MODIFIERS;
        }
        if let Some(file) = self.file(class) {
            return file.reflected_class_modifiers();
        }
        self.builtin(class).map_or_else(
            || self.access(class),
            |builtin| {
                super::declarations::reflected_class_modifiers(builtin, self.target.release())
            },
        )
    }

    pub fn parent(&self, class: u32) -> Option<u32> {
        self.layouts[class as usize].parent
    }

    pub fn ancestors(&self, class: u32) -> impl Iterator<Item = u32> {
        std::iter::successors(Some(class), |&current| self.parent(current))
    }

    pub fn is_subclass(&self, class: u32, base: u32) -> bool {
        self.ancestors(class).any(|ancestor| ancestor == base)
    }

    pub fn component(&self, class: u32) -> Option<Component> {
        self.layouts[class as usize]
            .array
            .as_ref()
            .map(|(_, component)| *component)
    }

    pub fn reference_array(&self) -> Option<u32> {
        self.reference_array
    }

    pub(super) fn linked_class_count(&self) -> i64 {
        self.layouts
            .iter()
            .filter(|layout| {
                layout.array.is_none()
                    && layout.verification_type.is_none()
                    && (layout.file.is_some()
                        || layout.builtin.is_some()
                        || layout.hidden.is_some())
            })
            .count() as i64
    }

    pub fn java_types(&self) -> impl Iterator<Item = u32> {
        (0..self.count()).filter(move |&class| {
            Some(class) != self.reference_array
                && Some(class) != self.dynamic_array
                && !self.type_markers.contains(&class)
                && self.layouts[class as usize].verification_type.is_none()
                && !self.is_interface(class)
        })
    }

    pub fn is_sealed(&self, class: u32) -> bool {
        let layout = &self.layouts[class as usize];
        layout.builtin == Some(Builtin::Language(super::language::Class::TemplateLinkage))
            || layout
                .file
                .as_ref()
                .is_some_and(|file| file.permitted_subclasses.is_some())
    }

    pub fn is_interface(&self, class: u32) -> bool {
        let layout = &self.layouts[class as usize];
        if self.target.release() == 21
            && layout.builtin == Some(Builtin::Concurrent(super::concurrent::Class::Scope))
        {
            return false;
        }
        layout.builtin.is_some_and(Builtin::is_interface)
            || layout
                .file
                .as_ref()
                .is_some_and(|file| file.access & INTERFACE != 0)
    }

    pub fn interfaces(&self, class: u32) -> &[u32] {
        &self.layouts[class as usize].interfaces
    }

    pub fn superinterfaces(&self, class: u32) -> &BTreeSet<u32> {
        &self.layouts[class as usize].superinterfaces
    }

    fn collect_superinterfaces(&self, parent: u32, interfaces: &[u32]) -> BTreeSet<u32> {
        let mut all = self.superinterfaces(parent).clone();
        for &interface in interfaces {
            all.insert(interface);
            all.extend(self.superinterfaces(interface));
        }
        all
    }

    pub fn is_assignable(&self, class: u32, target: u32) -> bool {
        if self.is_interface(target) {
            return class == target || self.superinterfaces(class).contains(&target);
        }
        match (self.component(class), self.component(target)) {
            (Some(Component::Reference(actual)), Some(Component::Reference(expected))) => {
                self.is_assignable(actual, expected)
            }
            (Some(actual), Some(expected)) => actual == expected,
            _ => self.is_subclass(class, target),
        }
    }

    pub fn verification_assignable(&self, class: u32, target: u32) -> bool {
        match (self.component(class), self.component(target)) {
            (Some(Component::Reference(actual)), Some(Component::Reference(expected))) => {
                self.verification_assignable(actual, expected)
            }
            (None, None) if self.is_interface(target) => true,
            _ => self.is_assignable(class, target),
        }
    }

    pub fn array_element_class(&self, mut class: u32) -> Option<u32> {
        while let Some(component) = self.component(class) {
            match component {
                Component::Primitive(_) => return None,
                Component::Reference(element) => class = element,
            }
        }
        Some(class)
    }

    pub fn allocate(&self, class: u32) -> Result<()> {
        ensure!(
            self.component(class).is_none(),
            "new cannot allocate an array class"
        );
        ensure!(
            self.access(class) & (ABSTRACT | INTERFACE) == 0,
            "cannot allocate abstract class {}",
            self.name(class)
        );
        Ok(())
    }

    pub fn field_index(&self, class: u32, local: usize) -> u32 {
        let inherited = self
            .parent(class)
            .map_or(0, |parent| self.layouts[parent as usize].fields.len());
        (inherited + local) as u32
    }

    pub fn field_types(&self, class: u32) -> impl Iterator<Item = ValType> + '_ {
        self.layouts[class as usize]
            .fields
            .iter()
            .map(|field| match field.element_type {
                StorageType::Val(ty) => ty,
                StorageType::I8 | StorageType::I16 => ValType::I32,
            })
    }

    pub fn emit(&self, types: &mut TypeSection, identity: bool) -> Result<()> {
        if let Some(error) = &self.marker_error {
            anyhow::bail!("could not compute nominal type identity: {error}");
        }
        // Fixed positions in the bootstrap group preserve the identity of
        // shared JVM types across separately compiled Wasm modules. Classes
        // whose layout depends on the archive remain in a distinct group.
        let encode = |(index, layout): (usize, &Layout)| {
            let class = index as u32;
            let reference_storage = Some(class) == self.reference_array;
            let (inner, parent) = if let Some((_, component)) = layout.array.as_ref() {
                (
                    CompositeInnerType::Array(ArrayType(FieldType {
                        element_type: component.storage(),
                        mutable: true,
                    })),
                    matches!(component, Component::Reference(_))
                        .then_some(self.reference_array)
                        .flatten(),
                )
            } else if reference_storage {
                (
                    CompositeInnerType::Array(ArrayType(FieldType {
                        element_type: StorageType::Val(ValType::Ref(RefType::EQREF)),
                        mutable: true,
                    })),
                    None,
                )
            } else {
                (
                    CompositeInnerType::Struct(StructType {
                        fields: identity
                            .then_some(FieldType {
                                element_type: StorageType::Val(super::identity::HEADER_TYPE),
                                mutable: true,
                            })
                            .into_iter()
                            .chain(layout.fields.iter().copied())
                            .collect(),
                    }),
                    layout.parent,
                )
            };
            SubType {
                is_final: !reference_storage && self.access(class) & FINAL != 0,
                supertype_idxs: parent.into_iter().collect(),
                composite_type: CompositeType {
                    inner,
                    shared: false,
                    descriptor: None,
                    describes: None,
                },
            }
        };
        let mut layouts = self.layouts.iter().enumerate();
        types
            .ty()
            .rec(layouts.by_ref().take(self.shared_prefix).map(&encode));
        // Exception handlers in dynamically compiled images must recognize
        // the specific throwable subtype created by the archive instance.
        types.ty().rec(
            layouts
                .by_ref()
                .take(self.throwable_prefix - self.shared_prefix)
                .map(&encode),
        );
        types.ty().rec(layouts.by_ref().take(2).map(&encode));
        // A Field found in the archive can be passed to a dynamically compiled
        // method. Keep its type and base classes in a stable recursion group.
        let field_end = self.indices[Builtin::Field.name()] as usize + 1;
        types.ty().rec(
            layouts
                .by_ref()
                .take(field_end - self.throwable_prefix - 2)
                .map(&encode),
        );
        if self.defined_types.is_empty() && self.nominal_groups.is_empty() && layouts.len() != 0 {
            types.ty().rec(layouts.map(encode));
        } else {
            let mut pending = Vec::new();
            while let Some((index, layout)) = layouts.next() {
                if self.type_markers.contains(&(index as u32))
                    || self.defined_types.contains(&(index as u32))
                {
                    if !pending.is_empty() {
                        types.ty().rec(pending.drain(..));
                    }
                    let marker = encode((index, layout));
                    if self.nominal_groups.contains(&(index as u32)) {
                        let nominal = layouts.next().expect("nominal type after its marker");
                        types.ty().rec([marker, encode(nominal)]);
                    } else {
                        types.ty().rec([marker]);
                    }
                } else {
                    pending.push(encode((index, layout)));
                }
            }
            if !pending.is_empty() {
                types.ty().rec(pending);
            }
        }
        Ok(())
    }
}

fn storage_type(descriptor: &str) -> Result<ValType> {
    if descriptor.starts_with(['L', '[']) {
        return Ok(ValType::Ref(RefType::EQREF));
    }
    let &[primitive] = descriptor.as_bytes() else {
        anyhow::bail!("invalid field descriptor {descriptor}");
    };
    Ok(Value::from_descriptor(primitive)?.wasm())
}

pub(super) fn package(class: &str) -> &str {
    class.rsplit_once('/').map_or("", |(package, _)| package)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use wasm_encoder::{
        CodeSection, ExportKind, ExportSection, Function, FunctionSection, HeapType,
        Instruction as W, Module,
    };

    use super::*;

    #[test]
    fn provider_parents_preserve_open_and_closed_lookup() {
        let make = |parent: &str, malformed: bool| {
            let mut bytes = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 55, 0, 7];
            for name in ["example/Provider", parent, "example/Contract"] {
                bytes.push(1);
                bytes.extend_from_slice(&(name.len() as u16).to_be_bytes());
                bytes.extend_from_slice(name.as_bytes());
            }
            bytes.extend([7, 0, 1, 7, 0, 2, 7, 0, 3]);
            for value in [PUBLIC, 4, 5, 1, 6, 0, 0, 0] {
                bytes.extend_from_slice(&value.to_be_bytes());
            }
            if malformed {
                bytes.truncate(8);
            }
            let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
            zip.start_file(
                "example/Provider.class",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.write_all(&bytes).unwrap();
            let archive =
                BinaryArchive::open(zip.finish().unwrap(), JavaVersion::Java11, false).unwrap();
            Classes::new(archive, JavaVersion::Java11, false)
        };
        let mut classes = make("example/Base", false);
        assert!(classes.may_supply_spi("example/Other"));
        classes.enable_archive_linkage().unwrap();
        if !crate::wasm::split::enabled() {
            assert!(!classes.may_define_hidden_member());
            assert!(classes.may_supply_spi("example/Base"));
            assert!(classes.may_supply_spi("example/Contract"));
            assert!(!classes.may_supply_spi("example/Other"));
            assert!(matches!(
                classes.provider_parents,
                Some(ProviderParents::Closed(_))
            ));
            classes.remap_servlet_namespace(true);
            assert!(classes.provider_parents.is_none());
        }
        for mut classes in [
            make("java/lang/ClassLoader", false),
            make("example/Base", true),
        ] {
            assert!(matches!(classes.scan_parents(), ProviderParents::Open));
        }
    }

    #[test]
    fn retries_nest_host_after_its_missing_dependency_is_linked() {
        fn class(name: &str, parent: &str, peer: &str, host: bool) -> Vec<u8> {
            let attribute = if host { "NestMembers" } else { "NestHost" };
            let mut bytes = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 55, 0, 8];
            for text in [name, parent, peer, attribute] {
                bytes.push(1);
                bytes.extend_from_slice(&(text.len() as u16).to_be_bytes());
                bytes.extend_from_slice(text.as_bytes());
            }
            bytes.extend([7, 0, 1, 7, 0, 2, 7, 0, 3]);
            for value in [PUBLIC, 5, 6, 0, 0, 0, 1, 4] {
                bytes.extend_from_slice(&value.to_be_bytes());
            }
            if host {
                bytes.extend([0, 0, 0, 4, 0, 1, 0, 7]);
            } else {
                bytes.extend([0, 0, 0, 2, 0, 7]);
            }
            bytes
        }

        let host = "example/Outer";
        let member = "example/Outer$Member";
        let missing = "java/example/Missing";
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in [
            (host, class(host, missing, member, true)),
            (member, class(member, OBJECT_NAME, host, false)),
        ] {
            zip.start_file(
                format!("{name}.class"),
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.write_all(&bytes).unwrap();
        }
        let archive =
            BinaryArchive::open(zip.finish().unwrap(), JavaVersion::Java11, false).unwrap();
        let mut classes = Classes::new(archive, JavaVersion::Java11, false);
        let member = classes.load(member).unwrap();
        let failure = classes.resolve_nest_host(member).unwrap_err();
        assert_eq!(failure.member, "example/Outer$Member");
        assert_eq!(failure.host, host);
        assert_eq!(failure.missing, missing);
        assert_eq!(classes.nest_host(member), member);
        assert_eq!(classes.missing_nest_dependencies[host], missing);
        assert_eq!(
            classes.load(host).unwrap_err().to_string(),
            "java/example/Missing requires the Java standard library runtime"
        );

        classes.indices.insert(missing.into(), OBJECT);
        let resolved = classes.nest_host(member);
        assert_eq!(classes.loaded(host), Some(resolved));
        assert_eq!(classes.nest_host(member), resolved);
    }

    #[test]
    fn distinguishes_gc_classes_with_identical_fields() {
        let zip = zip::ZipWriter::new(Cursor::new(Vec::new()))
            .finish()
            .unwrap();
        let archive = BinaryArchive::open(zip, JavaVersion::Java8, false).unwrap();
        let mut classes = Classes::new(archive, JavaVersion::Java8, false);
        let first = classes.count();
        for _ in 0..2 {
            classes.layouts.push(Layout {
                file: None,
                builtin: None,
                hidden: None,
                verification_type: None,
                parent: Some(OBJECT),
                interfaces: Vec::new(),
                superinterfaces: BTreeSet::new(),
                fields: Vec::new(),
                array: None,
            });
        }
        let mut types = TypeSection::new();
        classes.emit(&mut types, false).unwrap();
        types.ty().function([], [ValType::I32; 3]);
        let mut functions = FunctionSection::new();
        functions.function(classes.count());
        let mut body = Function::new([]);
        for candidate in [first, first + 1, OBJECT] {
            body.instruction(&W::StructNewDefault(first));
            body.instruction(&W::RefTestNonNull(HeapType::Concrete(candidate)));
        }
        body.instruction(&W::End);
        let mut code = CodeSection::new();
        code.function(&body);
        let mut exports = ExportSection::new();
        exports.export("test", ExportKind::Func, 0);
        let mut module = Module::new();
        module
            .section(&types)
            .section(&functions)
            .section(&exports)
            .section(&code);
        let engine = wasmtime::Engine::default();
        let module = wasmtime::Module::new(&engine, module.finish()).unwrap();
        let mut store = wasmtime::Store::new(&engine, ());
        let instance = wasmtime::Instance::new(&mut store, &module, &[]).unwrap();
        let test = instance
            .get_typed_func::<(), (i32, i32, i32)>(&mut store, "test")
            .unwrap();
        assert_eq!(test.call(&mut store, ()).unwrap(), (1, 0, 1));
    }
}
