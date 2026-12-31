//! Servlet deployment annotations on classfiles in a WAR.

mod rest;
use crate::java::classfile::JakartaNamespace;
use std::{
    collections::HashSet,
    io::{Read, Seek},
};

use anyhow::{Context, Result, bail, ensure};

use crate::java::{
    binary_archive::{BinaryArchive, Scope},
    classfile::{AnnotationValue, RuntimeAnnotation, declarations_with_members},
};
use crate::wasm::archive_runtime::MultipartConfig;

use super::{
    annotations::{AnnotatedFilter, AnnotatedServlet, DeploymentAnnotations},
    descriptor::{Registration, dispatcher_bit, valid_pattern},
    fragments::Libraries,
};

const RESOURCE: &str = "Ljakarta/annotation/Resource;";
const RESOURCES: &str = "Ljakarta/annotation/Resources;";
const LEGACY_RESOURCE: &str = "Ljavax/annotation/Resource;";
const LEGACY_RESOURCES: &str = "Ljavax/annotation/Resources;";
const SOURCE: &str = "Ljakarta/annotation/sql/DataSourceDefinition;";
const SOURCES: &str = "Ljakarta/annotation/sql/DataSourceDefinitions;";
const DECLARE_ROLES: &str = "Ljakarta/annotation/security/DeclareRoles;";
const RUN_AS: &str = "Ljakarta/annotation/security/RunAs;";
const SERVLET: &str = "Ljakarta/servlet/annotation/WebServlet;";
const FILTER: &str = "Ljakarta/servlet/annotation/WebFilter;";
const LISTENER: &str = "Ljakarta/servlet/annotation/WebListener;";
const MULTIPART: &str = "Ljakarta/servlet/annotation/MultipartConfig;";
const INIT_PARAM: &str = "Ljakarta/servlet/annotation/WebInitParam;";
const DISPATCHER: &str = "Ljakarta/servlet/DispatcherType;";

pub(super) fn scan<R: Read + Seek>(
    archive: &mut BinaryArchive<R>,
    libraries: &Libraries,
    namespace: JakartaNamespace<'_>,
    generated: &mut std::collections::BTreeMap<String, Vec<u8>>,
) -> crate::wasm::Result<DeploymentAnnotations> {
    // A direct implementation or annotation must reference the server API.
    // A match is only a scan hint. Resolve actual types in the SCI hierarchy
    // pass, including indirect implementations and the legacy namespace.
    let websocket = memchr::memmem::Finder::new(b"/websocket/server/");
    let mut rest = rest::Resources::default();
    let mut deployment = DeploymentAnnotations::default();
    let (mut servlets, mut filters, mut listeners) =
        (HashSet::new(), HashSet::new(), HashSet::new());
    for (unit, entries) in scan_order(archive, libraries, namespace) {
        for entry in entries {
            let result = (|| -> Result<()> {
                let bytes = archive.read_entry(unit, entry)?;
                if !deployment.websocket_candidates && websocket.find(&bytes).is_some() {
                    deployment.websocket_candidates = true;
                }
                let mut members = Vec::new();
                let annotations = declarations_with_members(
                    &bytes,
                    namespace,
                    |descriptor| {
                        matches!(
                            descriptor,
                            SERVLET
                                | FILTER
                                | LISTENER
                                | MULTIPART
                                | SOURCE
                                | SOURCES
                                | DECLARE_ROLES
                                | RESOURCE
                                | RESOURCES
                                | LEGACY_RESOURCE
                                | LEGACY_RESOURCES
                                | RUN_AS
                                | rest::PROVIDER
                                | rest::APPLICATION
                                | rest::PATH
                        )
                    },
                    Some(|desc| matches!(desc, RESOURCE | LEGACY_RESOURCE)),
                    |method, member, annotation| {
                        if annotation.elements.contains_key("lookup") {
                            members.push((method, member, annotation));
                        }
                        Ok(())
                    },
                )?;
                if annotations.is_empty() && members.is_empty() {
                    return Ok(());
                }
                let path = &archive.units()[unit].entries[entry].name;
                let class =
                    namespace.binary_name(&path.strip_suffix(".class").unwrap().replace('/', "."));
                for (method, member, annotation) in members {
                    let property = if method {
                        let Some(property) = super::descriptor::Environment::property(&member)
                        else {
                            continue;
                        };
                        property
                    } else {
                        member
                    };
                    resource_lookup(
                        &mut deployment,
                        &annotation,
                        Some(format!("{class}/{property}")),
                    )?;
                }
                for annotation in annotations {
                    let values = Values(&annotation);
                    match annotation.descriptor.as_str() {
                        RESOURCE | LEGACY_RESOURCE => {
                            resource_lookup(&mut deployment, &annotation, None)?
                        }
                        RESOURCES | LEGACY_RESOURCES => {
                            for item in values.array("value")? {
                                let AnnotationValue::Annotation(a) = item else {
                                    bail!("invalid @Resources")
                                };
                                ensure!(
                                    matches!(a.descriptor.as_str(), RESOURCE | LEGACY_RESOURCE),
                                    "invalid @Resource"
                                );
                                resource_lookup(&mut deployment, a, None)?;
                            }
                        }
                        SOURCE => deployment.data_sources.push(annotation),
                        SOURCES => {
                            for item in values.array("value")? {
                                let AnnotationValue::Annotation(a) = item else {
                                    bail!("invalid DataSourceDefinitions")
                                };
                                ensure!(a.descriptor == SOURCE, "invalid DataSourceDefinition");
                                deployment.data_sources.push(a.clone());
                            }
                        }
                        rest::PROVIDER => rest.providers.push((unit, entry)),
                        rest::APPLICATION => rest.applications.push((unit, entry)),
                        rest::PATH => rest.resources.push((unit, entry)),
                        SERVLET => {
                            let registration =
                                values.registration(&class, "name", values.startup()?)?;
                            ensure!(
                                servlets.insert(registration.name.clone()),
                                "duplicate annotated servlet name {:?}",
                                registration.name
                            );
                            let paths = values.paths()?;
                            ensure!(!paths.is_empty(), "@WebServlet needs a URL pattern");
                            deployment.servlets.push(AnnotatedServlet {
                                registration,
                                paths,
                            });
                        }
                        FILTER => {
                            let registration = values.registration(&class, "filterName", None)?;
                            ensure!(
                                filters.insert(registration.name.clone()),
                                "duplicate annotated filter name {:?}",
                                registration.name
                            );
                            let paths = values.paths()?;
                            let servlets = values.strings("servletNames")?;
                            ensure!(
                                !paths.is_empty() || !servlets.is_empty(),
                                "@WebFilter needs a URL pattern or servlet name"
                            );
                            deployment.filters.push(AnnotatedFilter {
                                registration,
                                paths,
                                servlets,
                                dispatchers: values.dispatchers()?,
                            });
                        }
                        LISTENER => {
                            values.string("value")?;
                            ensure!(
                                listeners.insert(class.clone()),
                                "duplicate @WebListener annotation"
                            );
                            deployment.listeners.push(class.clone());
                        }
                        DECLARE_ROLES => {
                            let roles = values.strings("value")?;
                            ensure!(
                                deployment.roles.insert(class.clone(), roles).is_none(),
                                "duplicate @DeclareRoles annotation"
                            );
                        }
                        RUN_AS => {
                            let role = values.string("value")?.context("@RunAs requires a role")?;
                            ensure!(
                                deployment.run_as.insert(class.clone(), role).is_none(),
                                "duplicate @RunAs annotation"
                            );
                        }
                        MULTIPART => {
                            let config = values.multipart()?;
                            ensure!(
                                deployment.multipart.insert(class.clone(), config).is_none(),
                                "duplicate @MultipartConfig annotation"
                            );
                        }
                        _ => unreachable!(),
                    }
                }
                Ok(())
            })();
            result.map_err(|error| {
                let contents = &archive.units()[unit];
                let member = &contents.entries[entry].archive_name;
                let message = format!("{error:#}");
                if contents.scope == Scope::Application {
                    super::fragments::input(member, message)
                } else {
                    super::fragments::input(&format!("{}!/{member}", contents.path), message)
                }
            })?;
        }
    }
    rest.deploy(archive, namespace, &mut deployment, generated)
        .map_err(|error| super::fragments::input("REST deployment", format!("{error:#}")))?;
    Ok(deployment)
}

fn resource_lookup(
    deployment: &mut DeploymentAnnotations,
    annotation: &RuntimeAnnotation,
    default: Option<String>,
) -> Result<()> {
    let values = Values(annotation);
    let Some(lookup) = values.string("lookup")?.filter(|v| !v.is_empty()) else {
        return Ok(());
    };
    let name = values
        .string("name")?
        .filter(|v| !v.is_empty())
        .or(default)
        .context("class-level @Resource lookup requires a name")?;
    let ty = match annotation.elements.get("type") {
        Some(AnnotationValue::Class(descriptor)) if descriptor != "Ljava/lang/Object;" => {
            descriptor
                .strip_prefix('L')
                .and_then(|d| d.strip_suffix(';'))
                .map(str::to_owned)
        }
        _ => None,
    };
    deployment.resource_lookups.push((name, lookup, ty));
    Ok(())
}

fn scan_order<R: Read + Seek>(
    archive: &BinaryArchive<R>,
    libraries: &Libraries,
    namespace: JakartaNamespace<'_>,
) -> Vec<(usize, Vec<usize>)> {
    let units = archive.units();
    let application = units
        .iter()
        .position(|unit| unit.scope == Scope::Application);
    let dependencies = libraries.annotation_libraries().filter_map(|path| {
        units
            .iter()
            .position(|unit| unit.path == path && unit.scope == Scope::Dependency)
    });
    let order: Vec<_> = application.into_iter().chain(dependencies).collect();
    let mut entries = vec![None; units.len()];
    for &unit in &order {
        entries[unit] = Some(Vec::new());
    }
    // Apply classpath shadowing before scanning in deployment order.
    let mut seen = HashSet::new();
    for (unit, contents) in archive
        .unit_order()
        .map(|i| (i, &units[i]))
        .filter(|(_, unit)| {
            matches!(
                unit.scope,
                Scope::Application | Scope::Dependency | Scope::Provided
            )
        })
    {
        for (index, entry) in contents.entries.iter().enumerate() {
            if entry.is_class()
                && !entry.name.starts_with("META-INF/")
                && seen.insert(entry.name.as_str())
                && let Some(entries) = &mut entries[unit]
            {
                let name = entry.name.strip_suffix(".class").expect("class entry");
                let mapped;
                let name = if namespace.enabled && name.starts_with("javax/") {
                    mapped = namespace
                        .binary_name(&name.replace('/', "."))
                        .replace('.', "/");
                    &mapped
                } else {
                    name
                };
                if !crate::wasm::bytecode::declarations::runtime_class_exists(
                    archive.target_release(),
                    archive.opentelemetry,
                    name,
                ) {
                    entries.push(index);
                }
            }
        }
    }
    order
        .into_iter()
        .map(|unit| (unit, entries[unit].take().unwrap()))
        .collect()
}

struct Values<'a>(&'a RuntimeAnnotation);

impl Values<'_> {
    fn array(&self, key: &str) -> Result<&[AnnotationValue]> {
        match self.0.elements.get(key) {
            None => Ok(&[]),
            Some(AnnotationValue::Array(values)) => Ok(values),
            _ => bail!("{key} requires an annotation array"),
        }
    }

    fn string(&self, key: &str) -> Result<Option<String>> {
        self.0
            .elements
            .get(key)
            .map(|value| string(key, value))
            .transpose()
    }

    fn strings(&self, key: &str) -> Result<Vec<String>> {
        self.array(key)?
            .iter()
            .map(|value| string(key, value))
            .collect()
    }

    fn paths(&self) -> Result<Vec<String>> {
        let paths = if self.0.elements.contains_key("value") {
            ensure!(
                !self.0.elements.contains_key("urlPatterns"),
                "specify either value or urlPatterns"
            );
            self.strings("value")?
        } else {
            self.strings("urlPatterns")?
        };
        for path in &paths {
            ensure!(valid_pattern(path), "invalid URL pattern {path:?}");
        }
        Ok(paths)
    }

    fn startup(&self) -> Result<Option<i32>> {
        match self.0.elements.get("loadOnStartup") {
            None => Ok(None),
            Some(AnnotationValue::Integer(value)) => Ok(Some(*value)),
            _ => bail!("loadOnStartup requires an int"),
        }
    }

    fn multipart(&self) -> Result<MultipartConfig> {
        let limit = |key| match self.0.elements.get(key) {
            None => Ok(-1),
            Some(AnnotationValue::Long(value)) if *value >= -1 => Ok(*value),
            _ => bail!("invalid @MultipartConfig {key}"),
        };
        let file_size_threshold = match self.0.elements.get("fileSizeThreshold") {
            None => 0,
            Some(AnnotationValue::Integer(value)) if *value >= 0 => *value,
            _ => bail!("invalid @MultipartConfig fileSizeThreshold"),
        };
        Ok(MultipartConfig {
            location: self.string("location")?.unwrap_or_default(),
            max_file_size: limit("maxFileSize")?,
            max_request_size: limit("maxRequestSize")?,
            file_size_threshold,
        })
    }

    fn registration(
        &self,
        class: &str,
        name: &str,
        load_on_startup: Option<i32>,
    ) -> Result<Registration> {
        let name = self
            .string(name)?
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| class.to_owned());
        let mut names = HashSet::new();
        let mut params = Vec::new();
        for value in self.array("initParams")? {
            let AnnotationValue::Annotation(annotation) = value else {
                bail!("expected @WebInitParam");
            };
            ensure!(
                annotation.descriptor == INIT_PARAM,
                "expected @WebInitParam"
            );
            let values = Values(annotation);
            let key = values
                .string("name")?
                .context("@WebInitParam needs a name")?;
            let value = values
                .string("value")?
                .context("@WebInitParam needs a value")?;
            ensure!(
                names.insert(key.clone()),
                "duplicate initialization parameter {key:?}"
            );
            params.push((key, value));
        }
        let async_supported = match self.0.elements.get("asyncSupported") {
            None => None,
            Some(AnnotationValue::Boolean(value)) => Some(*value),
            _ => bail!("asyncSupported requires a boolean"),
        };
        Ok(Registration {
            name,
            class: class.to_owned(),
            params,
            load_on_startup,
            async_supported,
            multipart: None,
            run_as: None,
            role_links: Vec::new(),
        })
    }

    fn dispatchers(&self) -> Result<u8> {
        let mut mask = 0;
        for value in self.array("dispatcherTypes")? {
            let AnnotationValue::Enum { descriptor, name } = value else {
                bail!("expected a DispatcherType enum constant");
            };
            ensure!(
                descriptor == DISPATCHER,
                "expected a DispatcherType enum constant"
            );
            mask |= dispatcher_bit(name).with_context(|| format!("unknown dispatcher {name:?}"))?;
        }
        Ok(if mask == 0 {
            dispatcher_bit("REQUEST").unwrap()
        } else {
            mask
        })
    }
}

fn string(key: &str, value: &AnnotationValue) -> Result<String> {
    let AnnotationValue::String(units) = value else {
        bail!("{key} requires a string");
    };
    String::from_utf16(units).with_context(|| format!("invalid Unicode in {key}"))
}
