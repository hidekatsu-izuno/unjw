//! Discover the default resource set for an annotation-configured REST application.
use super::*;
use crate::java::{
    classfile::{ABSTRACT, ClassFile, ENUM, INTERFACE, Method, PUBLIC, STATIC, SYNTHETIC},
    compiler::emit::rest::{Binding, Converter, Endpoint, Entity, Input, Lifetime, Validation, servlet},
};
use std::collections::{BTreeMap, BTreeSet};

mod constraints;
mod parameters;
mod providers;

pub(super) const APPLICATION: &str = "Ljakarta/ws/rs/ApplicationPath;";
pub(super) const PROVIDER: &str = "Ljakarta/ws/rs/ext/Provider;";
pub(super) const PATH: &str = "Ljakarta/ws/rs/Path;";

#[derive(Default)]
pub(super) struct Resources {
    pub providers: Vec<(usize, usize)>,
    pub applications: Vec<(usize, usize)>,
    pub resources: Vec<(usize, usize)>,
}

fn value(annotations: &[RuntimeAnnotation], name: &str) -> Result<Option<String>> {
    annotations
        .iter()
        .find(|a| a.descriptor == name)
        .map(|a| {
            Values(a)
                .string("value")?
                .context("missing annotation value")
        })
        .transpose()
}

fn produces(annotations: &[RuntimeAnnotation]) -> Result<Option<Vec<String>>> {
    annotations
        .iter()
        .find(|a| a.descriptor == "Ljakarta/ws/rs/Produces;")
        .map(|a| Values(a).strings("value"))
        .transpose()
}

fn consumes(annotations: &[RuntimeAnnotation]) -> Result<Option<Vec<String>>> {
    let Some(annotation) = annotations
        .iter()
        .find(|a| a.descriptor == "Ljakarta/ws/rs/Consumes;")
    else {
        return Ok(None);
    };
    let mut types = Vec::new();
    for item in Values(annotation).strings("value")? {
        let mime = item.split(';').next().unwrap().trim();
        if mime == "*/*" {
            return Ok(Some(Vec::new()));
        }
        let (kind, subtype) = mime
            .split_once('/')
            .context("invalid REST request media type")?;
        ensure!(
            !kind.is_empty()
                && !kind.contains('*')
                && !subtype.is_empty()
                && !subtype.contains('/')
                && (subtype == "*" || !subtype.contains('*')),
            "unsupported REST request media type {item}"
        );
        ensure!(
            mime.bytes().all(|b| b.is_ascii_graphic() && b != b','),
            "invalid REST request media type {item}"
        );
        types.push(mime.to_ascii_lowercase());
    }
    types.sort_unstable();
    types.dedup();
    Ok(Some(types))
}

// The first line encodes the default writer, not a method-selection constraint.
fn encoded(annotations: &[RuntimeAnnotation]) -> bool {
    annotations
        .iter()
        .any(|a| a.descriptor == "Ljakarta/ws/rs/Encoded;")
}

fn validate(annotations: &[RuntimeAnnotation]) -> Result<()> {
    for a in annotations {
        ensure!(
            !matches!(
                a.descriptor.as_str(),
                "Ljakarta/annotation/security/RolesAllowed;"
                    | "Ljakarta/annotation/security/DenyAll;"
            ),
            "unsupported REST constraint {}",
            a.descriptor
        );
    }
    Ok(())
}

// Associate each erased contract with the exact method javac forwards to.
// The target can be on the superclass when the subclass introduces an
// interface but inherits its implementation. Never register the bridge itself.
fn resource_methods<'a>(
    class: &'a ClassFile,
    ancestors: &'a [ClassFile],
) -> Vec<(&'a ClassFile, &'a Method, Vec<&'a Method>)> {
    let mut seen = BTreeSet::new();
    let mut methods = Vec::new();
    let mut aliases = BTreeMap::<_, Vec<&Method>>::new();
    for owner in std::iter::once(class).chain(ancestors) {
        for method in &owner.methods {
            if method.access & (PUBLIC | STATIC) != PUBLIC || method.name == "<init>" {
                continue;
            }
            if method.access & SYNTHETIC != 0 {
                let Some((target_owner, index)) = owner.resolve_bridge(method, |name| {
                    if name == owner.name {
                        Some(owner)
                    } else {
                        ancestors.iter().find(|a| a.name == name)
                    }
                }) else {
                    continue;
                };
                let target = &target_owner.methods[index];
                // A visibility bridge must leave the inherited method visible.
                if target.descriptor == method.descriptor {
                    continue;
                }
                if seen.insert((&method.name, &method.descriptor)) {
                    aliases
                        .entry((&target_owner.name, &target.name, &target.descriptor))
                        .or_default()
                        .push(method);
                }
                continue;
            }
            if seen.insert((&method.name, &method.descriptor)) && method.access & ABSTRACT == 0 {
                methods.push((owner, method));
            }
        }
    }
    methods
        .into_iter()
        .map(|(owner, m)| {
            let bridges = aliases
                .remove(&(&owner.name, &m.name, &m.descriptor))
                .unwrap_or_default();
            (owner, m, bridges)
        })
        .collect()
}

// REST annotations form a single contract. Even one local parameter
// annotation from the REST API suppresses inheritance of the whole contract.
fn inherit_contract(
    ancestors: &[ClassFile],
    declaring: &ClassFile,
    method: &Method,
    bridges: &[&Method],
    attrs: &mut Vec<RuntimeAnnotation>,
    parameters: &mut Option<Vec<Vec<RuntimeAnnotation>>>,
) -> Result<()> {
    let rest = |a: &RuntimeAnnotation| a.descriptor.starts_with("Ljakarta/ws/rs/");
    if attrs.iter().any(rest) || parameters.iter().flatten().flatten().any(rest) {
        return Ok(());
    }
    let name = &method.name;
    let descriptors = std::iter::once(method)
        .chain(bridges.iter().copied())
        .map(|m| m.descriptor.as_str())
        .collect::<Vec<_>>();
    for owner in ancestors {
        if owner.name == declaring.name {
            continue;
        }
        let Some(desc) = descriptors.iter().copied().find(|desc| {
            owner.methods.iter().any(|m| {
                m.name == *name
                    && m.descriptor == *desc
                    && m.access & (PUBLIC | STATIC | SYNTHETIC) == PUBLIC
            })
        }) else {
            continue;
        };
        let inherited = owner.runtime_member_annotations(name, desc, false)?;
        let args = owner.runtime_parameter_annotations(name, desc)?;
        if !inherited.iter().any(rest) && !args.iter().flatten().flatten().any(rest) {
            continue;
        }
        validate(&inherited)?;
        attrs.extend(inherited.into_iter().filter(rest));
        if let Some(args) = args {
            let local = parameters.get_or_insert_with(|| vec![vec![]; args.len()]);
            ensure!(
                local.len() == args.len(),
                "invalid REST parameter count on {name}"
            );
            for (slot, annotations) in local.iter_mut().zip(args) {
                slot.extend(annotations.into_iter().filter(rest));
            }
        }
        break;
    }
    Ok(())
}

use crate::wasm::archive_runtime::rest::{Pattern, pattern};

fn converter<'a>(
    owner: &str,
    access: u16,
    methods: impl Iterator<Item = (u16, &'a str, &'a str)>,
) -> Option<Converter> {
    if access & PUBLIC == 0 {
        return None;
    }
    let factory = format!("(Ljava/lang/String;)L{owner};");
    let mut constructor = false;
    let mut value_of = false;
    let mut from_string = false;
    for (flags, name, descriptor) in methods {
        if flags & PUBLIC == 0 {
            continue;
        }
        if name == "<init>" && descriptor == "(Ljava/lang/String;)V" && access & ABSTRACT == 0 {
            constructor = true;
        } else if flags & STATIC != 0 && descriptor == factory {
            value_of |= name == "valueOf";
            from_string |= name == "fromString";
        }
    }
    let method = if value_of && !(from_string && access & ENUM != 0) {
        "valueOf"
    } else if from_string {
        "fromString"
    } else if constructor {
        "<init>"
    } else {
        return None;
    };
    Some(Converter::Application {
        owner: owner.to_owned(),
        method,
        interface: access & INTERFACE != 0,
    })
}

impl Resources {
    pub(super) fn deploy<R: Read + Seek>(
        self,
        archive: &mut BinaryArchive<R>,
        ns: JakartaNamespace<'_>,
        deployment: &mut DeploymentAnnotations,
        generated: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        if self.applications.is_empty() || self.resources.is_empty() {
            return Ok(());
        }
        let release = archive.target_release();
        let target = release.to_string().parse().map_err(anyhow::Error::msg)?;
        let index = std::cell::OnceCell::new();
        let mut converters = BTreeMap::<String, Converter>::new();
        let load = |archive: &mut BinaryArchive<R>, (unit, entry)| {
            ClassFile::read_linked(
                &archive.read_entry(unit, entry)?,
                target,
                false,
                ns.enabled,
                ns.aliases.cloned(),
                None,
                None,
            )
        };
        ensure!(
            self.applications.len() == 1,
            "multiple REST applications require explicit resource selection"
        );
        let app = load(archive, self.applications[0])?;
        ensure!(
            app.super_class.as_deref() == Some("jakarta/ws/rs/core/Application")
                && app.access & (PUBLIC | ABSTRACT) == PUBLIC,
            "invalid REST application {}",
            app.name
        );
        let (selected, singletons) = crate::wasm::bytecode::rest_application::selection(&app, release)?;
        let dynamic = selected.is_none();
        let selected = selected.unwrap_or_default();
        if dynamic {
            ensure!(
                app.methods.iter().any(|m| m.name == "<init>" && m.descriptor == "()V" && m.access & PUBLIC != 0),
                "dynamic REST Application requires a public no-argument constructor"
            );
        }
        let mut resources = self.resources;
        let explicit = !selected.is_empty();
        let candidates = if !explicit {
            self.providers
                .into_iter()
                .map(|location| load(archive, location))
                .collect::<Result<Vec<_>>>()?
        } else {
            // Use the actual registration set, including providers that have
            // no @Provider. Do not instantiate or validate unrelated providers.
            let table = index.get_or_init(|| archive.class_index_with_namespace(ns.enabled));
            let mut providers = Vec::new();
            resources.clear();
            for name in selected {
                let location = *table
                    .candidates(&name)
                    .first()
                    .with_context(|| format!("missing registered REST class {name}"))?;
                let file = load(archive, location)?;
                let resource = !file.runtime_annotations(|d| d == PATH)?.is_empty();
                if resource {
                    resources.push(location);
                }
                if !resource
                    || !file.runtime_annotations(|d| d == PROVIDER)?.is_empty()
                    || file.interfaces.iter().any(|i| {
                        i.starts_with("jakarta/ws/rs/ext/")
                            || i.starts_with("jakarta/ws/rs/container/")
                    })
                {
                    providers.push(file);
                }
            }
            providers
        };
        let mut classes = Vec::with_capacity(candidates.len());
        let mut separate = explicit;
        for file in candidates {
            if crate::wasm::bytecode::client_only_provider(&file)? {
                separate = true;
                continue;
            }
            classes.push(file);
        }
        ensure!(
            !dynamic || classes.is_empty(),
            "a WAR with server providers requires runtime resource selection for providers"
        );
        // Keep the builder's annotation lookup independent of the WAR
        // when a registration or a runtime constraint changes membership.
        if separate {
            let mut contracts = BTreeMap::<String, Vec<String>>::new();
            for file in &classes {
                for contract in &file.interfaces {
                    contracts.entry(contract.clone()).or_default().push(file.name.clone());
                }
            }
            archive.rest_providers = Some(contracts);
        }
        let parameter_providers = classes.iter().any(|class| class.interfaces.iter().any(|name|
            name == "jakarta/ws/rs/ext/ParamConverterProvider"
        ));
        let readers = classes.iter().any(|class| class.interfaces.iter().any(|name|
            name == "jakarta/ws/rs/ext/MessageBodyReader"
        ));
        let writers = classes.iter().any(|class| class.interfaces.iter().any(|name|
            name == "jakarta/ws/rs/ext/MessageBodyWriter"
        ));
        let mappers = providers::discover(
            classes,
            release,
            generated,
            |name| {
                let table = index.get_or_init(|| archive.class_index_with_namespace(ns.enabled));
                table
                    .candidates(name)
                    .first()
                    .map(|location| load(archive, *location))
                    .transpose()
            },
        )?;
        let application = app.runtime_annotations(|_| true)?;
        validate(&application)?;
        let base = value(&application, APPLICATION)?.context("missing application path")?;
        let mut routes = BTreeMap::<String, BTreeMap<&'static str, Vec<Endpoint>>>::new();
        let mut constraints = BTreeMap::<String, bool>::new();
        let settings = crate::wasm::validation_xml::read(archive)?.unwrap_or_default();
        let mut registrations = BTreeMap::new();
        let mut conflicts = BTreeMap::new();
        let mut lifetimes = BTreeMap::new();
        for location in resources {
            let class = load(archive, location)?;
            if class.access & (PUBLIC | ABSTRACT) != PUBLIC {
                continue;
            }
            if dynamic {
                ensure!(!class.interfaces.iter().any(|i| i.starts_with("jakarta/ws/rs/ext/")
                    || i.starts_with("jakarta/ws/rs/container/")),
                    "dynamic registration of a combined REST resource and provider is unsupported");
                let id = registrations.len();
                registrations.entry(class.name.clone()).or_insert(id);
            }
            let annotations = class.runtime_annotations(|_| true)?;
            let root = value(&annotations, PATH)?.context("missing REST resource path")?;
            validate(&annotations)?;
            // Custom constraints are application annotations. Resolve their
            // meta-annotation once and keep them out of REST binding selection.
            let mut constraint = |a: &RuntimeAnnotation,
                                  archive: &mut BinaryArchive<R>|
             -> Result<bool> {
                let descriptor = a.descriptor.as_str();
                if descriptor.starts_with("Ljakarta/validation/constraints/")
                    || descriptor == "Ljakarta/validation/Valid;"
                {
                    return Ok(true);
                }
                if descriptor.starts_with("Ljakarta/") || descriptor.starts_with("Ljava/") {
                    return Ok(false);
                }
                if let Some(known) = constraints.get(descriptor) {
                    return Ok(*known);
                }
                let Some(name) = descriptor
                    .strip_prefix('L')
                    .and_then(|d| d.strip_suffix(';'))
                else {
                    return Ok(false);
                };
                let table = index.get_or_init(|| archive.class_index_with_namespace(ns.enabled));
                let found = if let Some(location) = table.candidates(name).first() {
                    !load(archive, *location)?
                        .runtime_annotations(|d| d == "Ljakarta/validation/Constraint;")?
                        .is_empty()
                } else {
                    false
                };
                constraints.insert(descriptor.to_owned(), found);
                Ok(found)
            };
            let ancestors = constraints::ancestors(&class, |name| {
                let table = index.get_or_init(|| archive.class_index_with_namespace(ns.enabled));
                table
                    .candidates(name)
                    .first()
                    .map(|location| load(archive, *location))
                    .transpose()
            })?;
            let mut bean = false;
            for owner in std::iter::once(&class).chain(&ancestors) {
                if settings
                    .beans
                    .as_ref()
                    .is_some_and(|beans| beans.contains_key(&owner.name))
                    || constraints::bean(owner, |a| constraint(a, archive))?
                {
                    bean = true;
                    break;
                }
            }
            for (declaring, m, bridges) in resource_methods(&class, &ancestors) {
                let mut attrs =
                    declaring.runtime_member_annotations(&m.name, &m.descriptor, false)?;
                let mut parameters =
                    declaring.runtime_parameter_annotations(&m.name, &m.descriptor)?;
                inherit_contract(
                    &ancestors,
                    declaring,
                    m,
                    &bridges,
                    &mut attrs,
                    &mut parameters,
                )?;
                let mut verbs = attrs.iter().filter_map(|a| match a.descriptor.as_str() {
                    "Ljakarta/ws/rs/GET;" => Some("doGet"),
                    "Ljakarta/ws/rs/POST;" => Some("doPost"),
                    "Ljakarta/ws/rs/PUT;" => Some("doPut"),
                    "Ljakarta/ws/rs/DELETE;" => Some("doDelete"),
                    "Ljakarta/ws/rs/PATCH;" => Some("doPatch"),
                    "Ljakarta/ws/rs/HEAD;" => Some("doHead"),
                    "Ljakarta/ws/rs/OPTIONS;" => Some("doOptions"),
                    _ => None,
                });
                let Some(verb) = verbs.next() else {
                    continue;
                };
                ensure!(
                    verbs.next().is_none(),
                    "multiple HTTP methods on {}.{}",
                    class.name,
                    m.name
                );
                validate(&attrs)?;
                let suffix = value(&attrs, PATH)?.unwrap_or_default();
                let Pattern {
                    mapping: path,
                    tail,
                    variables,
                } = pattern([&base, &root, &suffix], release)?;
                let (types, result) = crate::wasm::dynamic_class::method_signature(&m.descriptor)
                    .context("invalid REST method descriptor")?;
                let output = if result == "Ljakarta/ws/rs/core/Response;" {
                    Some(Entity::Response)
                } else if result == "Ljava/util/List;" && parameters::returns_parts(m) {
                    Some(Entity::Parts)
                } else {
                    Entity::from_descriptor(result).or_else(|| {
                        (writers && result.starts_with(['L', '['])).then_some(Entity::Custom)
                    })
                };
                ensure!(
                    output.is_some() || result == "V",
                    "unsupported REST return type {}.{}{}",
                    class.name,
                    m.name,
                    m.descriptor
                );
                let parameters =
                    parameters.unwrap_or_else(|| (0..types.len()).map(|_| Vec::new()).collect());
                ensure!(
                    types.len() == parameters.len(),
                    "invalid REST parameter annotations on {path}"
                );
                let mut validation = Validation {
                    bean,
                    ..Default::default()
                };
                let executable = constraints::method(
                    &class,
                    &bridges,
                    m,
                    &ancestors,
                    output.is_some(),
                    &settings,
                    &mut validation,
                    |a| constraint(a, archive),
                )?;
                let mut bindings = Vec::with_capacity(parameters.len());
                for param in parameters {
                    validate(&param)?;
                    let mut binding = Vec::new();
                    for ann in param {
                        if constraint(&ann, archive)? {
                            validation.parameters = true;
                        } else {
                            binding.push(ann);
                        }
                    }
                    bindings.push(binding);
                }
                let mut params = parameters::Parameters {
                    encoded: encoded(&annotations),
                    parameter_providers,
                    release,
                    opentelemetry: archive.opentelemetry,
                    converters: &mut converters,
                    variables: &variables,
                    path: &path,
                    resolve: |owner: &str| {
                        let index =
                            index.get_or_init(|| archive.class_index_with_namespace(ns.enabled));
                        let location = index.candidates(owner).first().with_context(|| {
                            format!("missing REST parameter class {owner} on {path}")
                        })?;
                        load(archive, *location)
                    },
                };
                // An application-supplied object need not have an injectable
                // constructor. Do not synthesize a call to a missing <init>.
                let resource = params.construct(
                    &class, &ancestors, &mut BTreeSet::from([class.name.clone()]), singletons,
                )?;
                let lifetime = if resource.descriptor.is_empty() {
                    ensure!(resource.members.is_empty(),
                        "REST singleton cannot use request injection on {}", class.name);
                    Lifetime::Instance
                } else if singletons && resource.members.is_empty() && resource.arguments.is_empty() {
                    Lifetime::Either
                } else {
                    Lifetime::Request
                };
                if singletons {
                    lifetimes.insert(registrations[&class.name], lifetime);
                }
                // Method defaults apply to arguments, not to fields injected
                // while constructing the resource itself.
                params.encoded |= encoded(&attrs);
                let mut inputs = vec![];
                let mut has_entity = false;
                let mut consumes = consumes(&attrs)?
                    .or(consumes(&annotations)?)
                    .unwrap_or_default();
                let multipart = consumes.iter().any(|mime| mime == "multipart/form-data")
                    || types.iter().any(|ty| {
                        matches!(
                            *ty,
                            "Ljakarta/ws/rs/core/EntityPart;" | "Ljava/io/InputStream;"
                        )
                    });
                let mut named_parts = false;
                let generic = parameters::formals(m);
                for (i, (param, &ty)) in bindings.into_iter().zip(&types).enumerate() {
                    if param.len() == 1 && param[0].descriptor == "Ljakarta/ws/rs/core/Context;"
                        && matches!(ty, "Ljakarta/ws/rs/sse/Sse;" | "Ljakarta/ws/rs/sse/SseEventSink;")
                    {
                        let sink = ty.ends_with("SseEventSink;");
                        ensure!(!sink || result == "V", "SSE sink requires a void resource method on {path}");
                        inputs.push(Binding {
                            input: if sink { Input::EventSink } else { Input::Sse },
                            collection: None, default: None, converter: None,
                        });
                        continue;
                    }
                    if param.is_empty() {
                        ensure!(!has_entity, "multiple REST entity parameters on {path}");
                        let entity =
                            if ty == "Ljava/util/List;" && parameters::parts(generic.get(i)) {
                                Entity::Parts
                            } else {
                                Entity::from_descriptor(ty).or_else(|| {
                                    (readers && ty.starts_with(['L', '['])).then_some(Entity::Custom)
                                }).with_context(|| {
                                    format!("unsupported REST entity type {ty} on {path}")
                                })?
                            };
                        inputs.push(Binding {
                            collection: None,
                            input: Input::Body(entity),
                            default: None,
                            converter: None,
                        });
                        has_entity = true;
                        continue;
                    }
                    if multipart && let Some(name) = value(&param, "Ljakarta/ws/rs/FormParam;")? {
                        let class = match ty {
                            "Ljava/lang/String;" => "java/lang/String",
                            "Ljava/io/InputStream;" => "java/io/InputStream",
                            "Ljakarta/ws/rs/core/EntityPart;" => "jakarta/ws/rs/core/EntityPart",
                            _ => anyhow::bail!("unsupported multipart parameter {ty} on {path}"),
                        };
                        let default = value(&param, "Ljakarta/ws/rs/DefaultValue;")?;
                        ensure!(
                            default.is_none() || class == "java/lang/String",
                            "non-text multipart default on {path}"
                        );
                        named_parts = true;
                        inputs.push(Binding {
                            input: Input::Part(name, class),
                            collection: None,
                            default,
                            converter: None,
                        });
                        continue;
                    }
                    inputs.push(params.bind(ty, generic.get(i), &param, &mut BTreeSet::new())?);
                }
                ensure!(
                    !named_parts || !has_entity,
                    "multipart and entity parameters cannot share the body on {path}"
                );
                if named_parts
                    || inputs
                        .iter()
                        .any(|arg| matches!(arg.input, Input::Body(Entity::Parts)))
                {
                    ensure!(
                        consumes.is_empty()
                            || consumes.iter().any(|t| matches!(
                                t.as_str(),
                                "multipart/*" | "multipart/form-data"
                            )),
                        "multipart input has incompatible @Consumes on {path}"
                    );
                    consumes = vec!["multipart/form-data".into()];
                }
                ensure!(
                    !(has_entity || named_parts)
                        || !(resource.uses_form() || inputs.iter().any(Binding::uses_form)),
                    "REST form and entity parameters cannot share the body on {path}"
                );
                if !executable {
                    validation.parameters = false;
                    validation.result = false;
                }
                let readers = readers && inputs.iter().any(|arg| matches!(arg.input, Input::Body(_)));
                if validation.parameters || validation.result || writers || readers || parameter_providers {
                    validation.types = types.into_iter().map(str::to_owned).collect();
                }
                let endpoint = Endpoint {
                    registration: registrations.get(&resource.class).copied(),
                    lifetime,
                    writers,
                    readers,
                    parameter_providers,
                    mappers: mappers.clone(),
                    tail,
                    validation,
                    resource,
                    name: m.name.clone(),
                    descriptor: m.descriptor.clone(),
                    inputs,
                    consumes,
                    output,
                    media: crate::wasm::archive_runtime::rest_media::encode(
                        output.unwrap_or(Entity::Bytes).media(),
                        &produces(&attrs)?
                            .or(produces(&annotations)?)
                            .unwrap_or_default(),
                    )
                    .with_context(|| format!("invalid @Produces on {}.{}", class.name, m.name))?,
                };
                let candidates = routes
                    .entry(path.clone())
                    .or_default()
                    .entry(verb)
                    .or_default();
                for other in candidates.iter().filter(|other| other.tail == endpoint.tail
                    && other.consumes == endpoint.consumes
                    && crate::wasm::archive_runtime::rest_media::equivalent_offers(&other.media, &endpoint.media))
                {
                    let (Some(a), Some(b)) = (other.registration, endpoint.registration) else {
                        anyhow::bail!("ambiguous REST mapping {verb} {path}");
                    };
                    ensure!(a != b, "ambiguous REST mapping {verb} {path}");
                    conflicts.entry((a.min(b), a.max(b)))
                        .or_insert_with(|| format!("ambiguous REST mapping {verb} {path}"));
                }
                candidates.push(endpoint);
            }
        }
        if dynamic && !routes.is_empty() {
            let (name, bytes) = crate::java::compiler::emit::rest::registration(
                &app.name, &registrations, &conflicts, singletons.then_some(&lifetimes), release,
            )?;
            generated.insert(name.into(), bytes);
        }
        for (id, (path, mut endpoints)) in routes.into_iter().enumerate() {
            for methods in endpoints.values_mut() {
                // Prefer literal text to variables. Keep identical templates adjacent
                // so content negotiation sees only the matching resource methods.
                methods.sort_by_cached_key(|e| {
                    (std::cmp::Reverse(e.tail.specificity()), e.tail.clone())
                });
            }
            let name = format!("unjw/rest/Resource{id}");
            generated.insert(
                name.clone(),
                servlet(&name, release, path.ends_with("/*"), &endpoints)?,
            );
            deployment.servlets.push(AnnotatedServlet {
                registration: Registration {
                    name: format!("rest:{path}"),
                    class: name.replace('/', "."),
                    params: vec![],
                    load_on_startup: (parameter_providers || (dynamic && id == 0)).then_some(0),
                    async_supported: None,
                    multipart: None,
                    run_as: None,
                    role_links: vec![],
                },
                paths: vec![path],
            });
        }
        Ok(())
    }
}
