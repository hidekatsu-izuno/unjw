use std::collections::HashMap;

use anyhow::{Context, Result, ensure};

use crate::java::{
    classfile::{AnnotationValue, RuntimeAnnotation},
    compiler::{JavaVersion, resolve::Class, signature::Type},
};

use super::{Binder, Scope, Target, retention, target_values};

pub(super) const REPEATABLE: &str = "Ljava/lang/annotation/Repeatable;";

#[derive(Default)]
pub(super) struct Uses {
    groups: Vec<(Class, Vec<RuntimeAnnotation>)>,
    positions: HashMap<Class, usize>,
}

impl Uses {
    pub(super) fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    pub(super) fn push(&mut self, class: Class, annotation: RuntimeAnnotation) {
        let position = *self.positions.entry(class).or_insert_with(|| {
            self.groups.push((class, Vec::new()));
            self.groups.len() - 1
        });
        self.groups[position].1.push(annotation);
    }

    pub(super) fn pack(
        self,
        binder: &Binder<'_, '_>,
        target: Target,
        scope: Scope,
    ) -> Result<Vec<(Class, RuntimeAnnotation)>> {
        if self.groups.iter().all(|(_, group)| group.len() == 1) {
            return Ok(self
                .groups
                .into_iter()
                .map(|(class, mut group)| (class, group.pop().unwrap()))
                .collect());
        }
        let mut containers = HashMap::new();
        for (class, annotations) in &self.groups {
            let repeated = annotations.len() > 1;
            let container = binder.repeatable_container(*class)?;
            if !repeated {
                if let Some(position) = container.and_then(|ty| self.positions.get(&ty)) {
                    ensure!(
                        self.groups[*position].1.len() == 1,
                        "repeated container {} cannot accompany its base annotation {}",
                        binder.resolver.binary_name(self.groups[*position].0),
                        annotations[0].descriptor
                    );
                }
                continue;
            }
            let container = container
                .with_context(|| format!("duplicate annotation {}", annotations[0].descriptor))?;
            let name = binder.resolver.binary_name(container);
            ensure!(
                !self.positions.contains_key(&container),
                "container {name} is also explicitly applied alongside repeated annotations {}",
                annotations[0].descriptor
            );
            ensure!(
                binder
                    .resolver
                    .accessible(container, binder.source, scope.owner),
                "annotation container {name} is inaccessible"
            );
            binder.validate_container(*class, container)?;
            binder.check_target(container, target)?;
            containers.insert(*class, container);
        }

        Ok(self
            .groups
            .into_iter()
            .map(|(class, mut annotations)| {
                if let Some(&container) = containers.get(&class) {
                    let name = binder.resolver.binary_name(container).replace('.', "/");
                    (
                        container,
                        RuntimeAnnotation {
                            descriptor: format!("L{name};"),
                            elements: [(
                                "value".into(),
                                AnnotationValue::Array(
                                    annotations
                                        .into_iter()
                                        .map(AnnotationValue::Annotation)
                                        .collect(),
                                ),
                            )]
                            .into(),
                        },
                    )
                } else {
                    (class, annotations.pop().unwrap())
                }
            })
            .collect())
    }
}

impl Binder<'_, '_> {
    pub(super) fn repeatable_container(&self, base: Class) -> Result<Option<Class>> {
        let meta = self.metadata(base)?;
        let Some(marker) = meta.iter().find(|marker| marker.descriptor == REPEATABLE) else {
            return Ok(None);
        };
        let Some(AnnotationValue::Class(descriptor)) = marker.elements.get("value") else {
            return Ok(None);
        };
        let name = descriptor
            .strip_prefix('L')
            .and_then(|name| name.strip_suffix(';'));
        Ok(name.and_then(|name| self.resolver.class_referenced_from(base, name)))
    }

    pub(super) fn validate_container(&self, base: Class, container: Class) -> Result<()> {
        let base_name = self.resolver.binary_name(base);
        let container_name = self.resolver.binary_name(container);
        ensure!(
            base != container,
            "{base_name} cannot be its own annotation container"
        );
        let elements = self.elements(container)?;
        let mut values = elements.iter().filter(|element| element.name == "value");
        let value = values.next().with_context(|| {
            format!("annotation container {container_name} requires a value element")
        })?;
        ensure!(
            values.next().is_none()
                && matches!(&value.ty, Type::Array(component)
            if matches!(component.as_ref(), Type::Class { name, arguments, .. } if arguments.is_empty()
                && self.resolver.class_referenced_from(container, name) == Some(base))),
            "annotation container {container_name}.value() must return {base_name}[]"
        );
        for element in elements.iter().filter(|element| element.name != "value") {
            ensure!(
                element.has_default,
                "annotation container {container_name}.{} requires a default value",
                element.name
            );
        }
        let base = self.metadata(base)?;
        let container = self.metadata(container)?;
        ensure!(
            retention(container) >= retention(base),
            "annotation container {container_name} has shorter retention than {base_name}"
        );
        let base_targets = target_names(base, self.release)?;
        for kind in target_names(container, self.release)? {
            let allowed = match kind {
                "ANNOTATION_TYPE" => {
                    contains_any(&base_targets, &["ANNOTATION_TYPE", "TYPE", "TYPE_USE"])
                }
                "TYPE" => contains_any(&base_targets, &["TYPE", "TYPE_USE"]),
                "TYPE_PARAMETER" => contains_any(&base_targets, &["TYPE_PARAMETER", "TYPE_USE"]),
                _ => base_targets.contains(&kind),
            };
            ensure!(
                allowed,
                "annotation container {container_name} has target {kind} unavailable on {base_name}"
            );
        }
        for (name, descriptor) in [
            ("Documented", "Ljava/lang/annotation/Documented;"),
            ("Inherited", "Ljava/lang/annotation/Inherited;"),
        ] {
            ensure!(
                !base
                    .iter()
                    .any(|annotation| annotation.descriptor == descriptor)
                    || container
                        .iter()
                        .any(|annotation| annotation.descriptor == descriptor),
                "annotation container {container_name} requires @{name} because it contains {base_name}"
            );
        }
        Ok(())
    }
}

fn contains_any(targets: &[&str], alternatives: &[&str]) -> bool {
    alternatives.iter().any(|target| targets.contains(target))
}

fn target_names(meta: &[RuntimeAnnotation], release: JavaVersion) -> Result<Vec<&str>> {
    if let Some(values) = target_values(meta)? {
        return values
            .iter()
            .map(|value| match value {
                AnnotationValue::Enum { descriptor, name }
                    if descriptor == "Ljava/lang/annotation/ElementType;" =>
                {
                    Ok(name.as_str())
                }
                _ => anyhow::bail!("invalid annotation target"),
            })
            .collect();
    }
    let mut defaults = vec![
        "PACKAGE",
        "TYPE",
        "FIELD",
        "METHOD",
        "CONSTRUCTOR",
        "ANNOTATION_TYPE",
        "LOCAL_VARIABLE",
        "PARAMETER",
    ];
    if release.release() >= 9 {
        defaults.push("MODULE");
    }
    if release.release() >= 16 {
        defaults.push("RECORD_COMPONENT");
    }
    Ok(defaults)
}
