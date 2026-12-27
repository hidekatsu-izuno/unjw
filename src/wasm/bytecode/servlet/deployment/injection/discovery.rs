//! Discovery and explicitly enabled decorators and interceptors are tracked per archive.
use super::*;
use std::collections::HashSet;

const PRODUCES: &str = "Ljakarta/enterprise/inject/Produces;";
type EnhancedMembers = indexmap::IndexMap<MethodRef, Vec<RuntimeAnnotation>>;
type ParameterAnnotations = Vec<Vec<RuntimeAnnotation>>;
type EnhancedParameters = indexmap::IndexMap<MethodRef, ParameterAnnotations>;

#[derive(Default)]
pub(super) struct Alternatives {
    pub(super) classes: HashSet<String>,
    pub(super) stereotypes: HashSet<String>,
}

#[derive(Default)]
pub(in crate::wasm::bytecode) struct Discovery {
    pub(in crate::wasm::bytecode) naming_context: Option<u32>,
    pub(in crate::wasm::bytecode) environment: crate::wasm::http::Environment,
    // Portable extension class, deployment instance global and constructor.
    pub(in crate::wasm::bytecode) extensions: Vec<(u32, u32, u32)>,
    pub(in crate::wasm::bytecode) xml_selection: bool,
    pub(super) xml_alternatives: std::collections::BTreeMap<i32, Alternatives>,
    pub(super) custom_contexts: Option<std::rc::Rc<[(BeanScope, Storage)]>>,
    // A declared observer is inherited throughout its subtree. An extension
    // can instead add the marker to one bean's view of a parent method.
    pub(super) observers: indexmap::IndexMap<MethodRef, Option<Vec<u32>>>,
    pub(super) synthetic_observers: Vec<std::rc::Rc<event::SyntheticObserver>>,
    pub(super) observer_plan: Option<std::rc::Rc<[event::Observer]>>,
    pub(super) observer_presence: std::collections::HashMap<u32, Vec<W<'static>>>,
    pub(super) cleanup_methods: Vec<MethodRef>,
    pub(super) disposers: std::collections::HashMap<MethodRef, MethodRef>,
    // One-based selector on MemberProducer, zero for a standalone producer.
    pub(in crate::wasm::bytecode) portable_disposers: indexmap::IndexSet<u32>,
    pub(super) portable_observers: std::rc::Rc<event::PortableObservers>,
    // One shared binding per passivation ID, independent of lookup view.
    pub(super) factory_bindings: std::collections::HashMap<u32, u32>,
    pub(super) point_overrides: std::collections::HashMap<(u32, MethodRef, Option<usize>), u32>,
    pub(super) target_overrides: std::collections::HashMap<u32, u32>,
    pub(super) producer_overrides: std::collections::HashMap<MethodRef, u32>,
    pub(super) producers: Vec<MethodRef>,
    pub(super) synthetic: Vec<std::rc::Rc<synthetic::Component>>,
    pub(super) interceptors: Vec<String>,
    pub(super) xml_interceptors: std::collections::HashMap<usize, Vec<String>>,
    pub(super) decorators: Vec<String>,
    pub(super) xml_decorators: std::collections::HashMap<usize, Vec<String>>,
    pub(super) active: bool,
    pub(super) validation_services: bool,
    pub(super) constraints: bool,
    pub(super) validation_methods:
        Option<std::rc::Rc<crate::wasm::bytecode::bean_validation::MethodChecks>>,
    // Only registrations guaranteed by the observer's entry block may
    // participate in ahead-of-time binding. Runtime role queries are separate.
    pub(super) portable_scopes: std::collections::HashMap<String, (bool, bool)>,
    pub(super) registered_scopes: Option<u32>,
    pub(super) lookup_invocation: Option<u32>,
    excluded: HashSet<usize>,
    pub(super) portable_priorities: std::collections::HashMap<u32, u32>,
    pub(in crate::wasm::bytecode) portable_enabled: std::collections::HashMap<u32, u32>,
    added: HashSet<u32>,
    metadata: std::collections::HashMap<String, Vec<RuntimeAnnotation>>,
    enhanced: std::collections::HashMap<u32, Vec<RuntimeAnnotation>>,
    enhanced_members: std::collections::HashMap<u32, EnhancedMembers>,
    enhanced_parameters: std::collections::HashMap<u32, EnhancedParameters>,
}

impl Discovery {
    pub(in crate::wasm::bytecode) fn descriptor(
        &mut self,
        unit: usize,
        bytes: &[u8],
    ) -> Result<()> {
        self.active = true;
        let text = std::str::from_utf8(bytes)?.trim_start_matches('\u{feff}');
        if text.trim().is_empty() {
            return Ok(());
        }
        let document = crate::wasm::deployment_xml::Document::parse(text)?;
        let root = document.root_element();
        ensure!(root.has_tag_name("beans"), "expected a beans root element");
        match root
            .view()
            .get_attribute("bean-discovery-mode")
            .as_deref()
            .unwrap_or("annotated")
            .trim()
        {
            "annotated" => {}
            "none" => {
                self.excluded.insert(unit);
            }
            "all" => bail!("CDI Lite does not support bean-discovery-mode=all"),
            mode => bail!("invalid bean-discovery-mode {mode}"),
        }
        if !self.excluded.contains(&unit) {
            for group in root.children() {
                if self.xml_selection && group.has_tag_name("alternatives") {
                    let entries = self
                        .xml_alternatives
                        .entry(i32::try_from(unit + 1)?)
                        .or_default();
                    for node in group.children() {
                        let set = if node.has_tag_name("class") {
                            &mut entries.classes
                        } else if node.has_tag_name("stereotype") {
                            &mut entries.stereotypes
                        } else {
                            continue;
                        };
                        let name = node
                            .view()
                            .get_content()
                            .unwrap_or_default()
                            .trim()
                            .replace('.', "/");
                        ensure!(
                            !name.is_empty() && set.insert(name.clone()),
                            "missing or duplicate alternative in beans.xml: {name}"
                        );
                    }
                    continue;
                }
                let (role, entries) = if group.has_tag_name("decorators") {
                    ("decorator", &mut self.xml_decorators)
                } else if group.has_tag_name("interceptors") {
                    ("interceptor", &mut self.xml_interceptors)
                } else {
                    continue;
                };
                let ordered = entries.entry(unit).or_default();
                for node in group.children().filter(|n| n.has_tag_name("class")) {
                    let name = node
                        .view()
                        .get_content()
                        .unwrap_or_default()
                        .trim()
                        .replace('.', "/");
                    ensure!(
                        !name.is_empty() && !ordered.contains(&name),
                        "missing or duplicate {role} in beans.xml: {name}"
                    );
                    ordered.push(name);
                }
            }
        }
        Ok(())
    }

    // The initial scan uses the original class file. Explicit additions from
    // ScannedClasses are handled separately, even for excluded archives.
    pub(in crate::wasm::bytecode) fn scan_candidate(
        &self,
        unit: Option<usize>,
        descriptors: &[String],
        has_stereotype: bool,
    ) -> bool {
        !unit.is_some_and(|u| self.excluded.contains(&u))
            && (has_stereotype
                || descriptors.iter().any(|d| {
                    defining(d)
                        || matches!(
                            d.as_str(),
                            decorator::DECORATOR
                                | interceptor::INTERCEPTOR
                                | "Ljakarta/enterprise/inject/Model;"
                        )
                }))
    }

    pub(super) fn enhanced_owners(&self) -> impl Iterator<Item = u32> + '_ {
        self.enhanced
            .keys()
            .chain(self.enhanced_members.keys())
            .chain(self.enhanced_parameters.keys())
            .copied()
    }

    // Retain standalone Jakarta Inject support for applications without CDI.
    pub(super) fn observe(&mut self, file: &crate::java::classfile::ClassFile, bean: Option<u32>) {
        if !self.validation_services || !self.constraints {
            let (service, constraints) = file.validation_references();
            self.validation_services |= service;
            self.constraints |= constraints;
        }
        let role = |d: &str| matches!(d, decorator::DECORATOR | interceptor::INTERCEPTOR);
        let mut roles = file.runtime_annotations(role).unwrap_or_default();
        if let Some(extra) = bean.and_then(|id| self.enhanced.get(&id)) {
            Self::merge(&mut roles, extra, role);
        }
        if let Some(marker) = roles.first() {
            self.active = true;
            if marker.descriptor == decorator::DECORATOR {
                self.decorators.push(file.name.clone());
            } else {
                self.interceptors.push(file.name.clone());
            }
            return;
        }
        for marker in [event::SYNC, event::ASYNC] {
            if let Ok(methods) = file.methods_with_parameter_annotation(marker) {
                self.active |= !methods.is_empty();
                for target in methods {
                    self.observers.insert(target, None);
                }
            }
        }
        if let Ok(methods) = file.methods_with_parameter_annotation(disposer::DISPOSES) {
            self.cleanup_methods.extend(methods);
        }
        if let Some(id) = bean
            && let Some(enhanced) = self.enhanced_parameters.get(&id)
        {
            for (target, params) in enhanced {
                if params.iter().flatten().any(event::observes)
                    && let Some(owners) = self
                        .observers
                        .entry(target.clone())
                        .or_insert_with(|| Some(Vec::new()))
                {
                    owners.push(id);
                }
                // CDI 4.1 §4.2 excludes disposers and producers from inheritance.
                if target.class != file.name {
                    continue;
                }
                if params
                    .iter()
                    .flatten()
                    .any(|a| a.descriptor == disposer::DISPOSES)
                    && !self.cleanup_methods.contains(target)
                {
                    self.cleanup_methods.push(target.clone());
                }
            }
        }
        if let Ok(mut members) = file.annotated_members(PRODUCES) {
            if let Some(enhanced) = bean.and_then(|id| self.enhanced_members.get(&id)) {
                for (target, markers) in enhanced {
                    if target.class != file.name {
                        continue;
                    }
                    if markers.iter().any(|a| a.descriptor == PRODUCES) && !members.contains(target)
                    {
                        members.push(target.clone());
                    }
                }
            }
            self.active |= !members.is_empty();
            self.producers.extend(members);
        }
        if !self.active {
            self.active = file
                .runtime_annotations(|d| {
                    d.starts_with("Ljakarta/enterprise/context/")
                        || matches!(
                            d,
                            "Ljakarta/enterprise/inject/Model;"
                                | "Ljakarta/enterprise/inject/Stereotype;"
                                | "Ljakarta/enterprise/inject/Alternative;"
                        )
                })
                .is_ok_and(|annotations| !annotations.is_empty());
        }
    }

    pub(in crate::wasm::bytecode) fn register_meta(&mut self, name: &str, descriptor: String) {
        self.active = true;
        Self::add_marker(
            self.metadata.entry(name.to_owned()).or_default(),
            descriptor,
        );
    }

    pub(in crate::wasm::bytecode) fn enhance(&mut self, class: u32, descriptor: String) {
        self.active = true;
        Self::add_marker(self.enhanced.entry(class).or_default(), descriptor);
    }

    pub(super) fn portable_alternative(&mut self, class: u32, scope: &str, priority: i32) -> Result<()> {
        ensure!(!self.added.contains(&class), "duplicate portable bean registration");
        self.include(class);
        self.enhance(class, format!("L{scope};"));
        self.enhance(class, "Ljakarta/enterprise/inject/Alternative;".into());
        self.enhanced.entry(class).or_default().push(RuntimeAnnotation {
            descriptor: "Ljakarta/annotation/Priority;".into(),
            elements: [("value".into(), AnnotationValue::Integer(priority))].into(),
        });
        Ok(())
    }

    // A parent declaration can have different annotations in each selected
    // bean's AnnotatedType. Keep that view separate from the declaring owner.
    pub(in crate::wasm::bytecode) fn enhance_member(
        &mut self,
        bean: u32,
        target: MethodRef,
        descriptor: String,
    ) {
        self.active = true;
        let members = self.enhanced_members.entry(bean).or_default();
        Self::add_marker(members.entry(target).or_default(), descriptor);
    }

    // Parameter positions are declaration indices, not JVM local slots.
    // Include the full method descriptor to keep overloads independent.
    pub(in crate::wasm::bytecode) fn enhance_parameter(
        &mut self,
        bean: u32,
        target: MethodRef,
        index: usize,
        descriptor: String,
    ) {
        self.active = true;
        let rows = self
            .enhanced_parameters
            .entry(bean)
            .or_default()
            .entry(target)
            .or_default();
        if rows.len() <= index {
            rows.resize_with(index + 1, Vec::new);
        }
        Self::add_marker(&mut rows[index], descriptor);
    }

    pub(super) fn parameter_annotations(
        &self,
        bean: u32,
        file: &crate::java::classfile::ClassFile,
        name: &str,
        descriptor: &str,
    ) -> Result<ParameterAnnotations> {
        let mut result = file
            .runtime_parameter_annotations(name, descriptor)?
            .unwrap_or_default();
        if let Some(methods) = self.enhanced_parameters.get(&bean)
            && let Some(rows) = methods.get(&MethodRef {
                class: file.name.clone(),
                name: name.to_owned(),
                descriptor: descriptor.to_owned(),
            })
        {
            if result.len() < rows.len() {
                result.resize_with(rows.len(), Vec::new);
            }
            for (declared, markers) in result.iter_mut().zip(rows) {
                Self::merge(declared, markers, |_| true);
            }
        }
        Ok(result)
    }

    pub(super) fn parameter_site_markers(
        &self,
        bean: u32,
        file: &crate::java::classfile::ClassFile,
        target: &MethodRef,
    ) -> Result<ParameterAnnotations> {
        let Some(rows) = self
            .enhanced_parameters
            .get(&bean)
            .and_then(|m| m.get(target))
        else {
            return Ok(Vec::new());
        };
        let mut result = rows.clone();
        if let Some(declared) =
            file.runtime_parameter_annotations(&target.name, &target.descriptor)?
        {
            for (markers, original) in result.iter_mut().zip(declared) {
                markers.retain(|a| !original.iter().any(|d| d.descriptor == a.descriptor));
            }
        }
        Ok(result)
    }

    fn add_marker(markers: &mut Vec<RuntimeAnnotation>, descriptor: String) {
        if !markers.iter().any(|a| a.descriptor == descriptor) {
            markers.push(RuntimeAnnotation {
                descriptor,
                elements: Default::default(),
            });
        }
    }

    // Read the deployment's CDI view without changing Java reflection or
    // overwriting member values already present on the class declaration.
    pub(super) fn annotations(
        &self,
        class: u32,
        file: &crate::java::classfile::ClassFile,
        include: impl Fn(&str) -> bool,
    ) -> Result<Vec<RuntimeAnnotation>> {
        let mut result = file.runtime_annotations(&include)?;
        if let Some(markers) = self.enhanced.get(&class) {
            Self::merge(&mut result, markers, include);
        }
        Ok(result)
    }

    // Use the declaring class and JVM descriptor so overloads and hidden fields
    // cannot inherit each other's enhancement markers.
    pub(in crate::wasm::bytecode::servlet::deployment) fn member_annotations(
        &self,
        bean: u32,
        file: &crate::java::classfile::ClassFile,
        name: &str,
        descriptor: &str,
    ) -> Result<Vec<RuntimeAnnotation>> {
        let mut result =
            file.runtime_member_annotations(name, descriptor, !descriptor.starts_with('('))?;
        if let Some(members) = self.enhanced_members.get(&bean)
            && let Some(markers) = members.get(&MethodRef {
                class: file.name.clone(),
                name: name.to_owned(),
                descriptor: descriptor.to_owned(),
            })
        {
            Self::merge(&mut result, markers, |_| true);
        }
        Ok(result)
    }

    // Reflection supplies the original annotations (including inherited
    // annotations). Store just the additional markers on the CDI site.
    pub(super) fn site_markers(
        &self,
        bean: u32,
        owner: u32,
        file: &crate::java::classfile::ClassFile,
        member: Option<&MethodRef>,
    ) -> Result<Vec<RuntimeAnnotation>> {
        let markers = match member {
            Some(m) => self
                .enhanced_members
                .get(&bean)
                .and_then(|members| members.get(m)),
            None => self.enhanced.get(&owner),
        };
        let Some(markers) = markers else {
            return Ok(Vec::new());
        };
        let declared = match member {
            Some(m) => file.runtime_member_annotations(
                &m.name,
                &m.descriptor,
                !m.descriptor.starts_with('('),
            )?,
            None => file.runtime_annotations(|_| true)?,
        };
        Ok(markers
            .iter()
            .filter(|a| !declared.iter().any(|d| d.descriptor == a.descriptor))
            .cloned()
            .collect())
    }

    pub(in crate::wasm::bytecode) fn has_site_markers(&self) -> bool {
        !self.enhanced.is_empty()
            || !self.enhanced_members.is_empty()
            || !self.enhanced_parameters.is_empty()
    }

    fn merge(
        result: &mut Vec<RuntimeAnnotation>,
        markers: &[RuntimeAnnotation],
        include: impl Fn(&str) -> bool,
    ) {
        for marker in markers {
            if include(&marker.descriptor)
                && !result.iter().any(|a| a.descriptor == marker.descriptor)
            {
                result.push(marker.clone());
            }
        }
    }

    pub(super) fn modified_types<R: Read + Seek>(
        &self,
        linker: &Linker<R>,
    ) -> std::collections::BTreeSet<u32> {
        self.enhanced
            .keys()
            .copied()
            .chain(
                self.metadata
                    .keys()
                    .filter_map(|name| linker.classes.loaded(name)),
            )
            .collect()
    }

    pub(super) fn meta(&self, name: &str) -> &[RuntimeAnnotation] {
        self.metadata
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub(in crate::wasm::bytecode) fn include(&mut self, class: u32) {
        self.active = true;
        self.added.insert(class);
    }

    pub(super) fn excluded(&self, class: u32, unit: Option<usize>) -> bool {
        !self.added.contains(&class) && unit.is_some_and(|u| self.excluded.contains(&u))
    }

    pub(super) fn accepts<R: Read + Seek>(
        &self,
        class: u32,
        annotations: &[RuntimeAnnotation],
        declared_stereotype: bool,
        linker: &Linker<R>,
    ) -> Result<bool> {
        if annotations.iter().any(|a| {
            matches!(
                a.descriptor.as_str(),
                decorator::DECORATOR | interceptor::INTERCEPTOR
            )
        }) {
            return Ok(false);
        }
        let Some(file) = linker.classes.file(class) else {
            return Ok(false);
        };
        // Even the fallback scan for Instance<Object> must be able to
        // construct each candidate. An ordinary resource with only parameterized
        // non-injectable constructors has no bean factory.
        let mut constructible = false;
        for m in file.methods.iter().filter(|m| m.name == CONSTRUCTOR) {
            if m.descriptor == "()V"
                || injected(&self.member_annotations(class, &file, &m.name, &m.descriptor)?)
            {
                constructible = true;
                break;
            }
        }
        if !constructible {
            return Ok(false);
        }
        if !self.active
            || self.added.contains(&class)
            || declared_stereotype
            || annotations.iter().any(|a| defining(&a.descriptor))
        {
            return Ok(true);
        }
        // A supported CDI scope is inherited, but @Singleton alone does not
        // define a bean in an annotated archive.
        let mut parent = linker.classes.parent(class);
        while let Some(owner) = parent {
            let Some(base) = linker.classes.file(owner) else {
                break;
            };
            if !self.annotations(owner, &base, defining)?.is_empty() {
                return Ok(true);
            }
            parent = linker.classes.parent(owner);
        }
        Ok(false)
    }
}

fn defining(descriptor: &str) -> bool {
    matches!(
        BeanScope::from_descriptor(descriptor),
        Some(
            BeanScope::Dependent
                | BeanScope::Application
                | BeanScope::Request
                | BeanScope::Session
                | BeanScope::Conversation
        )
    )
}
