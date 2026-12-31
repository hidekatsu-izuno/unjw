//! Class and module names from the compilation task's binary libraries.
pub mod services;
pub mod processing;

use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    io::{Read, Seek},
    sync::OnceLock,
};

use anyhow::{Context, Result, ensure};

use crate::java::{
    binary_archive::{BinaryArchive, Scope},
    classfile::{
        ANNOTATION, ClassFile, ClassNesting, FINAL, INTERFACE, ModuleDescriptor, RecordComponent,
        RuntimeAnnotation,
    },
    platform::{SystemModules, system_modules},
};

use super::{
    JavaVersion,
    constants::Constant,
    enter::package_prefixes,
    signature::{self, Argument, ClassSignature, MethodSignature, Type},
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BinaryTypeId(usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Location {
    ClassPath,
    ModulePath,
}

fn platform_class_signature(
    release: u16,
    name: &str,
    parent: Option<&str>,
    interfaces: &[&str],
) -> Option<ClassSignature> {
    if let Some(signature) = crate::wasm::platform_class_signature(name, release) {
        return signature::class(signature);
    }
    fn single_type_parameter(name: &str) -> bool {
        matches!(
            name,
            "java/lang/Comparable" | "java/lang/Enum" | "java/lang/Class"
        )
    }

    let (parameters, bound): (&[&str], Option<&str>) = match name {
        "java/lang/reflect/Constructor" => (&["T"], None),
        "java/lang/reflect/TypeVariable" => (&["D"], Some("java/lang/reflect/GenericDeclaration")),
        _ if single_type_parameter(name) => (&["E"], None),
        _ => (functional_parameters(name), None),
    };
    let self_comparable = matches!(
        name,
        "java/lang/Boolean"
            | "java/lang/Byte"
            | "java/lang/Character"
            | "java/lang/Short"
            | "java/lang/Integer"
            | "java/lang/Long"
            | "java/lang/Float"
            | "java/lang/Double"
            | "java/lang/String"
            | "java/io/File"
            | "java/util/Date"
            | "java/util/Calendar"
    );
    (!parameters.is_empty() || self_comparable).then(|| ClassSignature {
        parameters: parameters
            .iter()
            .map(|name| signature::TypeParameter {
                name: (*name).into(),
                bounds: bound.into_iter().map(Type::class).collect(),
            })
            .collect(),
        parents: parent
            .into_iter()
            .chain(interfaces.iter().copied())
            .map(|parent| Type::Class {
                owner: None,
                name: parent.into(),
                arguments: if !parameters.is_empty() && single_type_parameter(parent) {
                    vec![Argument::Exact(Type::Variable("E".into()))]
                } else if matches!(
                    name,
                    "java/util/function/UnaryOperator" | "java/util/function/BinaryOperator"
                ) && matches!(
                    parent,
                    "java/util/function/Function" | "java/util/function/BiFunction"
                ) {
                    functional_parameters(parent)
                        .iter()
                        .map(|_| Argument::Exact(Type::Variable("E".into())))
                        .collect()
                } else if self_comparable && parent == "java/lang/Comparable" {
                    vec![Argument::Exact(Type::class(name))]
                } else {
                    Vec::new()
                },
            })
            .collect(),
    })
}

fn functional_parameters(name: &str) -> &'static [&'static str] {
    if matches!(
        name,
        "java/util/concurrent/Callable" | "java/security/PrivilegedAction"
    ) {
        return &["E"];
    }
    match name.strip_prefix("java/util/function/").unwrap_or_default() {
        "Supplier" | "Consumer" | "Predicate" | "UnaryOperator" | "BinaryOperator"
        | "IntFunction" | "LongFunction" | "DoubleFunction" | "ToIntFunction"
        | "ToLongFunction" | "ToDoubleFunction" | "ObjIntConsumer" | "ObjLongConsumer"
        | "ObjDoubleConsumer" => &["E"],
        "Function" | "BiConsumer" | "BiPredicate" | "ToIntBiFunction" | "ToLongBiFunction"
        | "ToDoubleBiFunction" => &["E", "U"],
        "BiFunction" => &["E", "U", "R"],
        _ => &[],
    }
}

fn functional_signature(name: &str, method: &str, descriptor: &str) -> Option<&'static str> {
    let interface = name.strip_prefix("java/util/function/").unwrap_or(name);
    match (interface, method, descriptor) {
        ("Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;") => Some("(TE;)TU;"),
        ("BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => {
            Some("(TE;TU;)TR;")
        }
        ("BiConsumer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V") => Some("(TE;TU;)V"),
        ("BiPredicate", "test", "(Ljava/lang/Object;Ljava/lang/Object;)Z") => Some("(TE;TU;)Z"),
        ("java/util/concurrent/Callable", "call", "()Ljava/lang/Object;")
        | ("java/security/PrivilegedAction", "run", "()Ljava/lang/Object;") => Some("()TE;"),
        ("IntFunction", "apply", "(I)Ljava/lang/Object;") => Some("(I)TE;"),
        ("LongFunction", "apply", "(J)Ljava/lang/Object;") => Some("(J)TE;"),
        ("DoubleFunction", "apply", "(D)Ljava/lang/Object;") => Some("(D)TE;"),
        ("ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I") => Some("(TE;)I"),
        ("ToLongFunction", "applyAsLong", "(Ljava/lang/Object;)J") => Some("(TE;)J"),
        ("ToDoubleFunction", "applyAsDouble", "(Ljava/lang/Object;)D") => Some("(TE;)D"),
        ("ToIntBiFunction", "applyAsInt", "(Ljava/lang/Object;Ljava/lang/Object;)I") => {
            Some("(TE;TU;)I")
        }
        ("ToLongBiFunction", "applyAsLong", "(Ljava/lang/Object;Ljava/lang/Object;)J") => {
            Some("(TE;TU;)J")
        }
        ("ToDoubleBiFunction", "applyAsDouble", "(Ljava/lang/Object;Ljava/lang/Object;)D") => {
            Some("(TE;TU;)D")
        }
        ("ObjIntConsumer", "accept", "(Ljava/lang/Object;I)V") => Some("(TE;I)V"),
        ("ObjLongConsumer", "accept", "(Ljava/lang/Object;J)V") => Some("(TE;J)V"),
        ("ObjDoubleConsumer", "accept", "(Ljava/lang/Object;D)V") => Some("(TE;D)V"),
        _ => None,
    }
}

pub(super) struct BinaryType {
    pub name: String,
    pub module: String,
    pub application_fallback: bool,
    pub access: u16,
    pub owner: Option<String>,
    pub super_class: Option<String>,
    pub interfaces: Vec<String>,
    pub fields: Vec<BinaryField>,
    pub methods: Vec<BinaryMethod>,
    pub record: Option<Vec<RecordComponent>>,
    pub permitted_subclasses: Option<Vec<String>>,
    pub signature: Option<ClassSignature>,
    pub annotation: Option<BinaryAnnotation>,
}

pub(super) struct BinaryAnnotation {
    pub meta: Vec<RuntimeAnnotation>,
    pub defaults: std::collections::BTreeMap<String, crate::java::classfile::AnnotationValue>,
}

pub(super) struct BinaryMethod {
    pub deprecated: bool,
    pub name: String,
    pub descriptor: String,
    pub access: u16,
    pub generic: bool,
    pub signature: Option<MethodSignature>,
    pub exceptions: Vec<String>,
}

pub(super) struct BinaryField {
    pub name: String,
    pub descriptor: String,
    pub access: u16,
    pub signature: Option<Type>,
    pub constant: Option<Constant>,
}

#[derive(Default)]
struct Namespace {
    packages: HashSet<String>,
    top_level: HashMap<String, BinaryTypeId>,
    sources: HashMap<String, usize>,
    members: HashMap<String, HashMap<String, BinaryTypeId>>,
    binary: HashMap<String, BinaryTypeId>,
}

fn platform_name(internal: &str) -> (Option<String>, Option<String>) {
    let (package, binary) = internal.rsplit_once('/').unwrap_or(("", internal));
    match binary.rsplit_once('$') {
        Some((owner, name)) => (
            (!name.starts_with(|ch: char| ch.is_ascii_digit())).then(|| name.to_owned()),
            Some(format!("{}.{}", package.replace('/', "."), owner)),
        ),
        None => (Some(binary.into()), None),
    }
}

// The name index must include every platform type, including nested classes.
// Construct signatures and member tables only for types used by this task.
enum TypeEntry {
    Library(BinaryType),
    Platform(crate::wasm::PlatformType, OnceLock<BinaryType>),
}

impl TypeEntry {
    fn get(&self) -> &BinaryType {
        match self {
            Self::Library(ty) => ty,
            Self::Platform(class, slot) => {
                slot.get_or_init(|| BinaryType::platform(class.declaration(), class.release))
            }
        }
    }
}

impl BinaryType {
    fn platform(class: crate::wasm::PlatformClass, release: u16) -> Self {
        let signature =
            platform_class_signature(release, class.name, class.parent, &class.interfaces);
        let annotation = (class.access & ANNOTATION != 0).then(|| BinaryAnnotation {
            meta: class.annotations,
            defaults: class.annotation_defaults,
        });
        BinaryType {
            name: class.name.replace('/', "."),
            module: class.module.into(),
            application_fallback: class.application,
            access: class.access,
            owner: platform_name(class.name).1,
            super_class: class.parent.map(|name| name.replace('/', ".")),
            interfaces: class
                .interfaces
                .into_iter()
                .map(|name| name.replace('/', "."))
                .collect(),
            fields: class
                .fields
                .into_iter()
                .map(|field| {
                    let reference = field.reference;
                    let constant = field.constant.and_then(|literal| {
                        Constant::from_classfile(literal, &reference.descriptor)
                    });
                    BinaryField {
                        access: field.access,
                        name: reference.name,
                        descriptor: reference.descriptor,
                        signature: None,
                        constant,
                    }
                })
                .collect(),
            methods: class
                .methods
                .into_iter()
                .map(|(access, method)| {
                    // Use the same type variable names as the platform class signature.
                    let signature = crate::wasm::platform_method_signature(
                        class.name,
                        &method.name,
                        &method.descriptor,
                        release,
                    )
                    .or_else(|| {
                        match (class.name, method.name.as_str(), method.descriptor.as_str()) {
                            ("java/lang/Class", "getConstructor" | "getDeclaredConstructor",
                                "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;") => {
                                Some("([Ljava/lang/Class<*>;)Ljava/lang/reflect/Constructor<TE;>;")
                            }
                            ("java/lang/reflect/Constructor", "newInstance",
                                "([Ljava/lang/Object;)Ljava/lang/Object;") => {
                                Some("([Ljava/lang/Object;)TT;")
                            }
                            ("java/lang/Class", "cast", "(Ljava/lang/Object;)Ljava/lang/Object;") => {
                                Some("(Ljava/lang/Object;)TE;")
                            }
                            ("java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I") => {
                                Some("(TE;)I")
                            }
                            ("java/util/function/Supplier", "get", "()Ljava/lang/Object;") => {
                                Some("()TE;")
                            }
                            ("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V") => {
                                Some("(TE;)V")
                            }
                            ("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z") => {
                                Some("(TE;)Z")
                            }
                            _ => functional_signature(class.name, &method.name, &method.descriptor),
                        }
                    })
                    .and_then(signature::method);
                    let access = match (class.name, method.name.as_str()) {
                        ("java/lang/Class", "getConstructor" | "getDeclaredConstructor"
                            | "getMethod" | "getDeclaredMethod")
                        | ("java/lang/reflect/Constructor", "newInstance")
                        | ("java/lang/reflect/Method", "invoke") => {
                            access | crate::java::classfile::VARARGS
                        }
                        _ => access,
                    };
                    BinaryMethod {
                        deprecated: false,
                        exceptions: crate::wasm::platform_method_exceptions(
                            class.name,
                            &method.name,
                            &method.descriptor,
                            release,
                        )
                        .iter()
                        .map(|name| (*name).to_owned())
                        .collect(),
                        access,
                        name: method.name,
                        descriptor: method.descriptor,
                        generic: signature
                            .as_ref()
                            .is_some_and(|value| !value.parameters.is_empty()),
                        signature,
                    }
                })
                .collect(),
            record: None,
            permitted_subclasses: None,
            signature,
            annotation,
        }
    }
}

#[derive(Default)]
pub struct ClassPath {
    pub(super) modules: HashMap<String, ModuleDescriptor>,
    pub(super) module_roots: Option<Vec<String>>,
    pub(super) platform: Option<&'static SystemModules>,
    namespaces: HashMap<String, Namespace>,
    application_fallback: Namespace,
    types: Vec<TypeEntry>,
    processing: Option<HashMap<String, processing::Metadata>>,
    requested_sources: std::sync::Mutex<std::collections::BTreeSet<usize>>,
}

impl ClassPath {
    /// Create a class path with the selected Rust runtime's Java declarations.
    pub fn with_platform(target: JavaVersion) -> Self {
        let release = target.release();
        let mut class_path = Self {
            platform: system_modules(release),
            ..Self::default()
        };
        for class in crate::wasm::platform_types(release) {
            let (name, owner) = platform_name(class.name());
            if class_path.register_name(
                name,
                &class.name().replace('/', "."),
                owner.as_deref(),
                class.module,
                class.application(),
            ) {
                class_path
                    .types
                    .push(TypeEntry::Platform(class, OnceLock::new()));
            }
        }
        // The compiler also sees the JFR API when the runtime has no recorder.
        if release >= 11 {
            let internal = "jdk.internal.event.Event";
            if release >= 12 {
                class_path.register_event("java.base", internal, "java.lang.Object");
            }
            let parent = if release >= 12 { internal } else { "java.lang.Object" };
            class_path.register_event("jdk.jfr", "jdk.jfr.Event", parent);
        }
        class_path
    }

    fn register_event(&mut self, module: &str, name: &str, parent: &str) {
        use crate::java::classfile::{ABSTRACT, PROTECTED, PUBLIC};

        let access = if module == "jdk.jfr" { PUBLIC | FINAL } else { PUBLIC };
        let methods = [
            (PROTECTED, "<init>", "()V"),
            (access, "begin", "()V"),
            (access, "end", "()V"),
            (access, "commit", "()V"),
            (access, "isEnabled", "()Z"),
            (access, "shouldCommit", "()Z"),
            (access, "set", "(ILjava/lang/Object;)V"),
        ]
        .into_iter()
        .map(|(access, method, descriptor)| BinaryMethod {
            deprecated: false,
            name: method.into(),
            descriptor: descriptor.into(),
            access,
            generic: false,
            signature: None,
            exceptions: vec![],
        })
        .collect();
        self.register(
            Some(name.into()),
            BinaryType {
                name: name.into(),
                module: module.into(),
                application_fallback: false,
                access: PUBLIC | ABSTRACT,
                owner: None,
                super_class: Some(parent.into()),
                interfaces: vec![],
                fields: vec![],
                methods,
                record: None,
                permitted_subclasses: None,
                signature: None,
                annotation: None,
            },
        );
    }

    pub fn has_module(&self, name: &str) -> bool {
        self.modules.contains_key(name)
            || self
                .platform
                .is_some_and(|system| system.descriptors.contains_key(name))
    }

    /// Select the explicitly resolved module roots for an unnamed compilation.
    pub fn set_module_roots(&mut self, requested: &[&str], release: JavaVersion) -> Result<()> {
        let mut roots = Vec::new();
        for &name in requested {
            if name == "ALL-MODULE-PATH" {
                roots.extend(self.modules.keys().cloned());
            } else {
                ensure!(
                    self.has_module(name)
                        || crate::java::platform::has_module(release.release(), name),
                    "module not found: {name}"
                );
                roots.push(name.to_owned());
            }
        }
        roots.sort();
        roots.dedup();
        self.module_roots = Some(roots);
        Ok(())
    }
    /// Read the declared name of a compiled module descriptor.
    pub fn module_name(bytes: &[u8], release: JavaVersion) -> Result<String> {
        Ok(Self::read_module(bytes, release, false)?.name)
    }

    fn read_module(bytes: &[u8], target: JavaVersion, preview: bool) -> Result<ModuleDescriptor> {
        ClassFile::read(bytes, target, preview)?
            .module
            .context("module-info.class has no module descriptor")
    }

    /// Add a library selected for the given Java release. Class-path entries
    /// are searched in insertion order. A module-path library has a descriptor.
    pub fn add_archive<R: Read + Seek>(
        &mut self,
        mut archive: BinaryArchive<R>,
        location: Location,
        target: JavaVersion,
        preview: bool,
    ) -> Result<()> {
        let descriptor = if location == Location::ModulePath {
            let entry = archive.units()[0]
                .entries
                .iter()
                .position(|entry| entry.name == "module-info.class")
                .context("module-path archive has no module-info.class")?;
            let descriptor = Self::read_module(&archive.read_entry(0, entry)?, target, preview)?;
            ensure!(
                !self.modules.contains_key(&descriptor.name),
                "duplicate module {}",
                descriptor.name
            );
            Some(descriptor)
        } else {
            None
        };
        self.add_archive_classes(archive, descriptor, target, preview)
    }

    /// Load an ordinary JAR on the module path. The discovered automatic name
    /// applies when the selected archive view has no module descriptor.
    pub fn add_module_archive<R: Read + Seek>(
        &mut self,
        mut archive: BinaryArchive<R>,
        automatic_name: &str,
        target: JavaVersion,
    ) -> Result<()> {
        if archive.units()[0]
            .entries
            .iter()
            .any(|entry| entry.name == "module-info.class")
        {
            return self.add_archive(archive, Location::ModulePath, target, false);
        }
        let descriptor = archive.read_automatic_module(automatic_name.to_owned(), target, false)?;
        self.add_archive_classes(archive, Some(descriptor), target, false)
    }

    fn add_archive_classes<R: Read + Seek>(
        &mut self,
        mut archive: BinaryArchive<R>,
        descriptor: Option<ModuleDescriptor>,
        target: JavaVersion,
        preview: bool,
    ) -> Result<()> {
        let module = descriptor
            .as_ref()
            .map_or("", |descriptor| descriptor.name.as_str());
        ensure!(
            module.is_empty() || !self.has_module(module),
            "duplicate module {module}"
        );
        let mut pending = Vec::new();
        for unit in archive.unit_order() {
            if !matches!(
                archive.units()[unit].scope,
                Scope::Application | Scope::Dependency | Scope::Provided
            ) {
                continue;
            }
            for entry in 0..archive.units()[unit].entries.len() {
                let path = &archive.units()[unit].entries[entry].name;
                let Some(class) = path
                    .strip_suffix(".class")
                    .filter(|name| *name != "module-info" && !name.starts_with("META-INF/"))
                else {
                    continue;
                };
                let class = class.to_owned();
                pending.push(self.read_class(
                    &class,
                    &archive.read_entry(unit, entry)?,
                    module,
                    target,
                    preview,
                )?);
            }
        }
        for (name, ty) in pending {
            self.register(name, ty);
        }
        if let Some(descriptor) = descriptor {
            self.modules.insert(descriptor.name.clone(), descriptor);
        }
        Ok(())
    }

    /// Add classfiles indexed by their paths relative to a class-path directory.
    pub fn add_class_directory(
        &mut self,
        files: &[(String, Vec<u8>)],
        target: JavaVersion,
        preview: bool,
    ) -> Result<()> {
        self.add_directory(files, "", target, preview)
    }

    /// Register patches before the module itself. The first class found wins
    /// and only the original descriptor contributes exports and dependencies.
    pub fn add_module_patch(
        &mut self,
        name: &str,
        files: &[(String, Vec<u8>)],
        target: JavaVersion,
    ) -> Result<()> {
        ensure!(!name.is_empty(), "module patch requires a module name");
        self.add_directory(files, name, target, false)
    }

    /// Load the descriptor and classes of an exploded module.
    pub fn add_module_directory(
        &mut self,
        descriptor: &[u8],
        files: &[(String, Vec<u8>)],
        target: JavaVersion,
    ) -> Result<()> {
        let descriptor = Self::read_module(descriptor, target, false)?;
        ensure!(
            !self.has_module(&descriptor.name),
            "duplicate module {}",
            descriptor.name
        );
        self.add_directory(files, &descriptor.name, target, false)?;
        self.modules.insert(descriptor.name.clone(), descriptor);
        Ok(())
    }

    fn add_directory(
        &mut self,
        files: &[(String, Vec<u8>)],
        module: &str,
        target: JavaVersion,
        preview: bool,
    ) -> Result<()> {
        let pending = files
            .iter()
            .filter_map(|(path, bytes)| {
                let class = path
                    .strip_suffix(".class")
                    .filter(|&name| name != "module-info")?;
                Some(self.read_class(class, bytes, module, target, preview))
            })
            .collect::<Result<Vec<_>>>()?;
        for (name, ty) in pending {
            self.register(name, ty);
        }
        Ok(())
    }

    fn read_class(
        &mut self,
        name: &str,
        bytes: &[u8],
        module: &str,
        target: JavaVersion,
        preview: bool,
    ) -> Result<(Option<String>, BinaryType)> {
        let file = if let Some(meta) = &mut self.processing {
            let (file, attributes) = ClassFile::read_for_processing(bytes, target, preview)
                .with_context(|| format!("reading class-path type {name}"))?;
            meta.entry(format!("{module}/{}", file.name.replace('/', ".")))
                .or_insert(processing::Metadata::read(&file, attributes));
            file
        } else {
            ClassFile::read(bytes, target, preview)
                .with_context(|| format!("reading class-path type {name}"))?
        };
        ensure!(file.name == name, "{name}.class declares {}", file.name);
        Self::summarize(file, module)
    }

    /// The dotted JVM binary name of a type returned by name resolution.
    pub fn binary_name(&self, id: BinaryTypeId) -> &str {
        &self.ty(id).name
    }

    pub(super) fn ty(&self, id: BinaryTypeId) -> &BinaryType {
        self.types[id.0].get()
    }

    pub(super) fn binary_type(&self, module: &str, name: &str) -> Option<BinaryTypeId> {
        self.lookup_type(module, |namespace| namespace.binary.get(name).copied())
    }

    /// Associate a candidate file with its conventional top-level name.
    /// Merely listing a package must not parse unrelated source files.
    pub fn index_source(&mut self, module: &str, name: String, index: usize) {
        let namespace = self.namespaces.entry(module.to_owned()).or_default();
        if let Some((package, _)) = name.rsplit_once('.') {
            namespace.packages.extend(package_prefixes(package).map(str::to_owned));
        }
        namespace.sources.entry(name).or_insert(index);
    }

    /// A documentation link can request a source just like a type in code.
    pub fn resolve_documented_type(&self, module: &str, name: &str) -> bool {
        if self.top_level(module, name).is_some() {
            return true;
        }
        self.namespaces.get(module).is_some_and(|ns| ns.sources.contains_key(name))
            || self.namespaces.values().any(|ns| ns.top_level.contains_key(name))
    }

    pub fn take_source_requests(&mut self) -> Vec<usize> {
        let requested = std::mem::take(self.requested_sources.get_mut().unwrap());
        if !requested.is_empty() {
            for namespace in self.namespaces.values_mut() {
                namespace.sources.retain(|_, index| !requested.contains(index));
            }
        }
        requested.into_iter().collect()
    }

    pub(super) fn top_level(&self, module: &str, canonical: &str) -> Option<BinaryTypeId> {
        self.lookup_type(module, |namespace| {
            if let Some(index) = namespace.sources.get(canonical) {
                self.requested_sources.lock().unwrap().insert(*index);
            }
            namespace.top_level.get(canonical).copied()
        })
    }

    fn lookup_type(
        &self,
        module: &str,
        lookup: impl Fn(&Namespace) -> Option<BinaryTypeId>,
    ) -> Option<BinaryTypeId> {
        self.namespaces.get(module).and_then(&lookup).or_else(|| {
            if module.is_empty() {
                lookup(&self.application_fallback)
            } else {
                None
            }
        })
    }

    pub(super) fn member(&self, owner: BinaryTypeId, name: &str) -> Option<BinaryTypeId> {
        let ty = self.ty(owner);
        let namespace = if ty.application_fallback {
            &self.application_fallback
        } else {
            self.namespaces.get(&ty.module)?
        };
        namespace.members.get(&ty.name)?.get(name).copied()
    }

    // Namespace.packages also contains prefixes, which cannot be exported
    // unless the package itself contains a type.
    pub(super) fn contains_package_types(&self, module: &str, package: &str) -> bool {
        self.namespaces.get(module).is_some_and(|namespace| {
            namespace.top_level.keys().chain(namespace.sources.keys()).any(|class| {
                class.rsplit_once('.').is_some_and(|(owner, _)| owner == package)
            })
        })
    }

    pub(super) fn has_package(&self, module: &str, name: &str) -> bool {
        self.namespaces
            .get(module)
            .is_some_and(|namespace| namespace.packages.contains(name))
            || (module.is_empty() && self.application_fallback.packages.contains(name))
    }

    fn summarize(file: ClassFile, module: &str) -> Result<(Option<String>, BinaryType)> {
        let deprecated = file.annotated_members("Ljava/lang/Deprecated;")?;
        let annotation = if file.access & ANNOTATION != 0 {
            let mut defaults = std::collections::BTreeMap::new();
            for method in &file.methods {
                if let Some(value) = file.annotation_default(method)? {
                    defaults.insert(method.name.clone(), value);
                }
            }
            Some(BinaryAnnotation {
                meta: file.runtime_annotations(|_| true)?,
                defaults,
            })
        } else {
            None
        };
        let fields = file
            .fields
            .iter()
            .map(|field| BinaryField {
                name: field.name.clone(),
                descriptor: field.descriptor.clone(),
                access: field.access,
                signature: field.signature.as_deref().and_then(signature::field),
                constant: field
                    .constant
                    .filter(|_| field.access & FINAL != 0)
                    .and_then(|index| {
                        Constant::from_classfile(file.literal(index).ok()?, &field.descriptor)
                    }),
            })
            .collect();
        let (name, owner, access) = match file.nesting {
            ClassNesting::TopLevel => (Some(file.simple_name), None, file.access),
            ClassNesting::Member { owner, access }
                if file
                    .name
                    .strip_prefix(&owner)
                    .and_then(|name| name.strip_prefix('$'))
                    == Some(file.simple_name.as_str()) =>
            {
                (
                    Some(file.simple_name),
                    Some(owner.replace('/', ".")),
                    access,
                )
            }
            ClassNesting::Member { .. } => (None, None, file.access),
            ClassNesting::LocalOrAnonymous => (None, None, file.access),
        };
        Ok((
            name,
            BinaryType {
                name: file.name.replace('/', "."),
                module: module.into(),
                application_fallback: false,
                access,
                annotation,
                owner,
                record: file.record,
                permitted_subclasses: file.permitted_subclasses.map(|names| {
                    names
                        .into_iter()
                        .map(|name| name.replace('/', "."))
                        .collect()
                }),
                signature: file.signature.as_deref().and_then(signature::class),
                super_class: file
                    .super_class
                    .filter(|_| file.access & INTERFACE == 0)
                    .map(|name| name.replace('/', ".")),
                interfaces: file
                    .interfaces
                    .into_iter()
                    .map(|name| name.replace('/', "."))
                    .collect(),
                fields,
                methods: file
                    .methods
                    .into_iter()
                    .map(|method| BinaryMethod {
                        deprecated: deprecated.iter().any(|item| {
                            item.name == method.name && item.descriptor == method.descriptor
                        }),
                        exceptions: method.exceptions,
                        name: method.name,
                        descriptor: method.descriptor,
                        access: method.access,
                        generic: method
                            .signature
                            .as_deref()
                            .is_some_and(|sig| sig.starts_with('<')),
                        signature: method.signature.as_deref().and_then(signature::method),
                    })
                    .collect(),
            },
        ))
    }

    fn register(&mut self, name: Option<String>, ty: BinaryType) {
        if self.register_name(
            name,
            &ty.name,
            ty.owner.as_deref(),
            &ty.module,
            ty.application_fallback,
        ) {
            self.types.push(TypeEntry::Library(ty));
        }
    }

    fn register_name(
        &mut self,
        name: Option<String>,
        binary: &str,
        owner: Option<&str>,
        module: &str,
        application_fallback: bool,
    ) -> bool {
        let namespace = if application_fallback {
            &mut self.application_fallback
        } else {
            self.namespaces.entry(module.to_owned()).or_default()
        };
        let Entry::Vacant(entry) = namespace.binary.entry(binary.to_owned()) else {
            return false;
        };
        let id = BinaryTypeId(self.types.len());
        entry.insert(id);
        let package = binary.rsplit_once('.').map_or("", |(package, _)| package);
        namespace
            .packages
            .extend(package_prefixes(package).map(str::to_owned));
        if let Some(name) = name {
            if let Some(owner) = owner {
                namespace
                    .members
                    .entry(owner.to_owned())
                    .or_default()
                    .entry(name)
                    .or_insert(id);
            } else if name != "package-info" {
                namespace.top_level.insert(binary.to_owned(), id);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_members_are_loaded_only_when_needed() {
        for (version, module) in [(JavaVersion::Java8, ""), (JavaVersion::Java25, "java.base")] {
            let path = ClassPath::with_platform(version);
            let map = path.top_level(module, "java.util.Map").unwrap();
            let entry = path.binary_type(module, "java.util.Map$Entry").unwrap();
            let loaded = || {
                path.types
                    .iter()
                    .filter(|ty| matches!(ty, TypeEntry::Platform(_, slot) if slot.get().is_some()))
                    .count()
            };
            assert_eq!(loaded(), 0);
            assert_eq!(path.member(map, "Entry"), Some(entry));
            assert!(path.ty(map).methods.iter().any(|m| m.name == "get"));
            assert_eq!(loaded(), 1);
            assert_eq!(path.ty(entry).owner.as_deref(), Some("java.util.Map"));
            assert_eq!(loaded(), 2);
        }
    }
}
