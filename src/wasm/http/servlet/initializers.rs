//! Servlet container initializer registrations in WARs.

use crate::java::classfile::JakartaNamespace;
use std::{
    collections::{BTreeMap, HashSet},
    io::{Read, Seek},
};

use crate::java::{
    binary_archive::{BinaryArchive, Scope},
    classfile::{
        ANNOTATION, AnnotationValue, ClassDeclarations, class_declarations, runtime_annotations,
    },
};
use crate::wasm::{CompileError, Result, archive::Resource};

const FILE: &str = "META-INF/services/jakarta.servlet.ServletContainerInitializer";
const LEGACY_FILE: &str = "META-INF/services/javax.servlet.ServletContainerInitializer";
const HANDLES_TYPES: &str = "Ljakarta/servlet/annotation/HandlesTypes;";

pub(super) struct Provider {
    name: String,
    file: String,
    line: usize,
}

impl Provider {
    fn error(&self, message: &str) -> CompileError {
        CompileError::Input(format!(
            "{}:{}: {}: {message}",
            self.file, self.line, self.name
        ))
    }
}

pub(in crate::wasm) struct BinaryInitializer {
    pub class: String,
    pub handles: Vec<String>,
    pub location: String,
}

pub(super) fn application_services<R: Read + Seek>(
    archive: &mut BinaryArchive<R>,
    remap: bool,
) -> Result<Vec<Resource>> {
    let Some((unit, contents)) = archive
        .units()
        .iter()
        .enumerate()
        .find(|(_, unit)| unit.scope == Scope::Application)
    else {
        return Ok(Vec::new());
    };
    let entries: Vec<_> = contents
        .entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| service_file(&entry.name, remap))
        .map(|(index, entry)| (index, entry.name.clone()))
        .collect();
    entries
        .into_iter()
        .map(|(index, name)| {
            let bytes = archive
                .read_entry(unit, index)
                .map_err(|error| CompileError::Input(format!("reading {name}: {error:#}")))?;
            Ok(Resource::new(name, bytes))
        })
        .collect()
}

fn service_file(path: &str, remap: bool) -> bool {
    path == FILE || remap && path == LEGACY_FILE
}

/// WSC 6.2 limits each selector's input to its own WAR or nested library.
#[derive(Default)]
pub(in crate::wasm) struct WebSocketArchive {
    pub selectors: Vec<String>,
    pub programmatic: Vec<String>,
    pub annotated: Vec<crate::wasm::archive_runtime::websocket_routes::Endpoint>,
}

struct Candidate {
    unit: usize,
    entry: usize,
    included: bool,
}

pub(super) fn binary<R: Read + Seek>(
    archive: &mut BinaryArchive<R>,
    libraries: &super::fragments::Libraries,
    providers: &[Provider],
    namespace: JakartaNamespace<'_>,
    platform_parents: impl Fn(&str) -> Vec<String>,
    scan_websockets: bool,
    websockets: &mut crate::wasm::archive_runtime::websocket_routes::Registry,
    selections: &mut Vec<WebSocketArchive>,
) -> Result<Vec<BinaryInitializer>> {
    if providers.is_empty() && !scan_websockets {
        return Ok(Vec::new());
    }
    let included_libraries: HashSet<_> = libraries
        .included()
        .map(|library| library.path.as_str())
        .collect();
    let candidates = candidate_classes(archive, &included_libraries, namespace);
    let mut initializers = Vec::with_capacity(providers.len());
    let mut handled_types = HashSet::new();
    for provider in providers {
        let key = provider.name.replace('.', "/");
        let types = if let Some(candidate) = candidates.get(&key) {
            if !candidate.included {
                continue;
            }
            let bytes = archive
                .read_entry(candidate.unit, candidate.entry)
                .map_err(|error| {
                    provider.error(&format!("reading initializer class: {error:#}"))
                })?;
            handles_types(&bytes, namespace)
                .map_err(|error| provider.error(&format!("reading @HandlesTypes: {error:#}")))?
        } else {
            Vec::new()
        };
        handled_types.extend(types.iter().cloned());
        initializers.push((
            BinaryInitializer {
                class: provider.name.clone(),
                handles: Vec::new(),
                location: format!("{}:{}", provider.file, provider.line),
            },
            types,
        ));
    }
    if scan_websockets {
        handled_types.insert("jakarta/websocket/server/ServerEndpoint".to_owned());
    }
    if handled_types.is_empty() {
        return Ok(initializers
            .into_iter()
            .map(|(initializer, _)| initializer)
            .collect());
    }
    let mut declarations = BTreeMap::new();
    let mut pending: Vec<_> = candidates
        .iter()
        .filter(|(_, candidate)| candidate.included)
        .map(|(name, _)| name.as_str())
        .collect();
    while let Some(name) = pending.pop() {
        if declarations.contains_key(name) {
            continue;
        }
        let candidate = &candidates[name];
        let bytes = archive
            .read_entry(candidate.unit, candidate.entry)
            .map_err(|error| candidate_error(archive, candidate, error))?;
        let declarations_for_class = class_declarations(&bytes, namespace, |descriptor| {
            candidate.included
                && reference_name(descriptor).is_some_and(|name| handled_types.contains(name))
        })
        .map_err(|error| candidate_error(archive, candidate, error))?;
        if declarations_for_class.name != name {
            return Err(candidate_error(
                archive,
                candidate,
                format!("declares class {}", declarations_for_class.name),
            ));
        }
        // An excluded JAR may still define a superclass of an included class.
        // Read that hierarchy without treating the excluded class as a candidate.
        pending.extend(declarations_for_class.parents.iter().filter_map(|parent| {
            candidates
                .get_key_value(parent)
                .map(|(name, _)| name.as_str())
        }));
        declarations.insert(name, declarations_for_class);
    }
    let mut automatic = Vec::new();
    let mut archives = BTreeMap::<usize, WebSocketArchive>::new();
    for (name, candidate) in &candidates {
        if !candidate.included {
            continue;
        }
        let declaration = &declarations[name.as_str()];
        if declaration.access & ANNOTATION != 0 {
            continue;
        }
        let supers = ancestors(declaration, &declarations, &platform_parents);
        if scan_websockets {
            use crate::java::classfile::{ABSTRACT, INTERFACE, PUBLIC};
            if declaration.access & (PUBLIC | ABSTRACT | INTERFACE) == PUBLIC {
                if supers.contains("jakarta/websocket/server/ServerApplicationConfig") {
                    archives
                        .entry(candidate.unit)
                        .or_default()
                        .selectors
                        .push(name.clone());
                }
                if supers.contains("jakarta/websocket/Endpoint") {
                    archives
                        .entry(candidate.unit)
                        .or_default()
                        .programmatic
                        .push(name.clone());
                }
                for annotation in &declaration.annotations {
                    if annotation.descriptor == "Ljakarta/websocket/server/ServerEndpoint;" {
                        automatic.push((candidate, name, annotation));
                    }
                }
            }
        }
        if initializers.is_empty() {
            continue;
        }
        let annotations: HashSet<_> = declaration
            .annotations
            .iter()
            .chain(&declaration.member_annotations)
            .filter_map(|annotation| reference_name(&annotation.descriptor))
            .collect();
        for (initializer, types) in &mut initializers {
            if types.iter().any(|target| {
                annotations.contains(target.as_str())
                    || supers.contains(target)
                        && declarations
                            .get(target.as_str())
                            .is_none_or(|target| target.access & ANNOTATION == 0)
            }) {
                initializer.handles.push(name.clone());
            }
        }
    }
    // WSC 6.2: a configuration can suppress all annotated endpoints. Do not
    // validate conflicts or publish any automatic routes before that selection.
    use crate::wasm::archive_runtime::websocket_routes::Endpoint;
    let configured = archives.values().any(|unit| !unit.selectors.is_empty());
    for (candidate, class, annotation) in automatic {
        let result = (|| -> anyhow::Result<()> {
            let Some(AnnotationValue::String(value)) = annotation.elements.get("value") else {
                anyhow::bail!("@ServerEndpoint requires a path");
            };
            let endpoint = Endpoint {
                class: class.clone(),
                path: String::from_utf16(value)?,
            };
            if configured {
                archives
                    .entry(candidate.unit)
                    .or_default()
                    .annotated
                    .push(endpoint);
                Ok(())
            } else {
                websockets.register(endpoint)
            }
        })();
        result.map_err(|error| candidate_error(archive, candidate, error))?;
    }
    if configured {
        selections.extend(archives.into_values());
    }
    Ok(initializers
        .into_iter()
        .map(|(initializer, _)| initializer)
        .collect())
}

fn candidate_classes<R: Read + Seek>(
    archive: &BinaryArchive<R>,
    included: &HashSet<&str>,
    namespace: JakartaNamespace<'_>,
) -> BTreeMap<String, Candidate> {
    let mut candidates = BTreeMap::new();
    for unit in archive.unit_order() {
        let contents = &archive.units()[unit];
        let included = match contents.scope {
            Scope::Application => true,
            Scope::Dependency => included.contains(contents.path.as_str()),
            Scope::Provided => false,
            _ => continue,
        };
        for (entry, item) in contents.entries.iter().enumerate() {
            if !item.is_class() || item.name.starts_with("META-INF/") {
                continue;
            }
            let name = item.name.strip_suffix(".class").expect("class entry");
            if name != "module-info" && !name.ends_with("/package-info") && name != "package-info" {
                let name = if name.starts_with("javax/") {
                    namespace
                        .binary_name(&name.replace('/', "."))
                        .replace('.', "/")
                } else {
                    name.to_owned()
                };
                if crate::wasm::bytecode::declarations::runtime_class_exists(
                    archive.target_release(),
                    archive.opentelemetry,
                    &name,
                ) {
                    continue;
                }
                candidates.entry(name).or_insert(Candidate {
                    unit,
                    entry,
                    included,
                });
            }
        }
    }
    candidates
}

fn candidate_error<R: Read + Seek>(
    archive: &BinaryArchive<R>,
    candidate: &Candidate,
    error: impl std::fmt::Display,
) -> CompileError {
    let unit = &archive.units()[candidate.unit];
    let path = &unit.entries[candidate.entry].archive_name;
    if unit.scope == Scope::Application {
        super::fragments::input(path, error)
    } else {
        super::fragments::input(&format!("{}!/{path}", unit.path), error)
    }
}

fn handles_types(bytes: &[u8], namespace: JakartaNamespace<'_>) -> anyhow::Result<Vec<String>> {
    let annotations = runtime_annotations(bytes, namespace, |name| name == HANDLES_TYPES)?;
    let Some(annotation) = annotations.first() else {
        return Ok(Vec::new());
    };
    let Some(AnnotationValue::Array(values)) = annotation.elements.get("value") else {
        anyhow::bail!("@HandlesTypes.value must be a class array");
    };
    let mut types = Vec::new();
    for value in values {
        let AnnotationValue::Class(reference) = value else {
            anyhow::bail!("@HandlesTypes.value must contain class literals");
        };
        if let Some(name) = reference_name(reference) {
            types.push(name.to_owned());
        }
    }
    Ok(types)
}

fn reference_name(descriptor: &str) -> Option<&str> {
    descriptor.strip_prefix('L')?.strip_suffix(';')
}

fn ancestors(
    declaration: &ClassDeclarations,
    declarations: &BTreeMap<&str, ClassDeclarations>,
    platform_parents: impl Fn(&str) -> Vec<String>,
) -> HashSet<String> {
    let mut parents = HashSet::new();
    let mut remaining = declaration.parents.clone();
    while let Some(name) = remaining.pop() {
        if parents.insert(name.clone()) {
            if let Some(parent) = declarations.get(name.as_str()) {
                remaining.extend(parent.parents.iter().cloned());
            } else {
                remaining.extend(platform_parents(&name));
            }
        }
    }
    parents
}

pub(super) fn providers<'a>(
    resources: impl IntoIterator<Item = (Option<&'a str>, &'a Resource)>,
    namespace: JakartaNamespace<'_>,
) -> Result<Vec<Provider>> {
    let mut providers = Vec::new();
    let mut seen = HashSet::new();
    for (jar, resource) in resources
        .into_iter()
        .filter(|(_, resource)| service_file(&resource.path, namespace.enabled))
    {
        let path = jar.map_or_else(
            || resource.path.clone(),
            |jar| format!("{jar}!/{}", resource.path),
        );
        let text = std::str::from_utf8(&resource.bytes).map_err(|error| {
            CompileError::Input(format!("{path}: expected a UTF-8 service file: {error}"))
        })?;
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        for (line, entry) in text.lines().enumerate() {
            let entry = entry.split('#').next().unwrap().trim();
            if entry.is_empty() {
                continue;
            }
            let provider = Provider {
                name: namespace.binary_name(entry),
                file: path.clone(),
                line: line + 1,
            };
            if !provider.name.split('.').all(super::java_identifier) {
                return Err(provider.error("invalid service provider binary name"));
            }
            if seen.insert(provider.name.clone()) {
                providers.push(provider);
            }
        }
    }
    Ok(providers)
}
