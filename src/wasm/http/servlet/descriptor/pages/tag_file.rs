//! Local tag files share the deployment catalog, source limits and cycle
//! detection with their callers. Directives and taglib prefixes are local.
use super::{Library, Page, Part};
use crate::java::compiler::emit::jsp::{ActionValue, TagFile, TagVariable, Visibility};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Declaration {
    attributes: BTreeMap<String, (String, bool, bool)>,
    empty: bool,
    raw: bool,
    variables: Vec<(String, Option<String>, Visibility)>,
    dynamic: Option<String>,
}

pub(super) const FRAGMENT: &str = "jakarta.servlet.jsp.tagext.JspFragment";
impl Declaration {
    pub(super) fn is_fragment(&self, name: &str) -> bool {
        self.attributes
            .get(name)
            .is_some_and(|(ty, _, _)| ty == FRAGMENT)
    }
}
impl Page<'_> {
    pub(super) fn directory(&mut self, dir: &str) -> Result<Library> {
        let dir = dir.trim_end_matches('/');
        ensure!(
            (dir == "/WEB-INF/tags" || dir.starts_with("/WEB-INF/tags/"))
                && super::super::fragments::web_resource_path(&dir[1..]),
            "invalid JSP tag directory {dir}"
        );
        Ok(self.catalog.directory(dir))
    }

    pub(super) fn file_directive(
        &mut self,
        kind: &str,
        mut attrs: BTreeMap<&str, &str>,
    ) -> Result<()> {
        let declaration = self
            .tag_file
            .as_mut()
            .context("missing tag directive context")?;
        match kind {
            "tag" => {
                for (key, value) in attrs {
                    match key {
                        "dynamic-attributes" => {
                            ensure!(
                                super::super::super::java_identifier(value)
                                    && declaration.dynamic.is_none(),
                                "invalid dynamic-attributes name {value}"
                            );
                            declaration.dynamic = Some(value.into());
                        }
                        "body-content" => {
                            ensure!(
                                matches!(value, "scriptless" | "empty" | "tagdependent"),
                                "unsupported tag body-content {value}"
                            );
                            declaration.empty = value == "empty";
                            declaration.raw = value == "tagdependent";
                        }
                        "pageEncoding" | "description" | "display-name" | "example"
                        | "small-icon" | "large-icon" | "language"
                            if key != "language" || value == "java" =>
                        {
                            ()
                        }
                        "trimDirectiveWhitespaces" => self.trim = value.parse()?,
                        "isELIgnored" => self.ignore_el = value.parse()?,
                        "deferredSyntaxAllowedAsLiteral" => self.deferred_literal = value.parse()?,
                        _ => bail!("unsupported tag directive attribute {key}"),
                    }
                }
            }
            "attribute" => {
                let name = attrs
                    .remove("name")
                    .context("missing tag file attribute name")?;
                ensure!(
                    super::super::super::java_identifier(name),
                    "invalid tag file attribute {name}"
                );
                let fragment = attrs
                    .remove("fragment")
                    .unwrap_or("false")
                    .parse::<bool>()?;
                let ty = if fragment {
                    ensure!(
                        !attrs.contains_key("type") && !attrs.contains_key("rtexprvalue"),
                        "fragment {name} cannot specify type or rtexprvalue"
                    );
                    FRAGMENT
                } else {
                    attrs.remove("type").unwrap_or("java.lang.String")
                };
                let required = attrs.remove("required").unwrap_or("false").parse()?;
                let expressions = attrs.remove("rtexprvalue").unwrap_or("true").parse()?;
                attrs.remove("description");
                ensure!(
                    attrs.is_empty(),
                    "unsupported tag file attribute declaration {name}"
                );
                ensure!(
                    declaration
                        .attributes
                        .insert(name.into(), (ty.into(), required, expressions))
                        .is_none(),
                    "duplicate tag file attribute {name}"
                );
            }
            "variable" => {
                let (local, source) = match (
                    attrs.remove("name-given"),
                    attrs.remove("name-from-attribute"),
                    attrs.remove("alias"),
                ) {
                    (Some(local), None, None) => (local, None),
                    (None, Some(key), Some(alias)) => (alias, Some(key.to_owned())),
                    _ => bail!("expected name-given or name-from-attribute with alias"),
                };
                let visibility = match attrs.remove("scope").unwrap_or("NESTED") {
                    "NESTED" => Visibility::Nested,
                    "AT_BEGIN" => Visibility::Begin,
                    "AT_END" => Visibility::End,
                    scope => bail!("invalid tag variable scope {scope}"),
                };
                // EL reads page attributes directly. These two options only affect scripting variables.
                attrs.remove("variable-class");
                attrs.remove("declare").unwrap_or("true").parse::<bool>()?;
                attrs.remove("description");
                ensure!(
                    attrs.is_empty() && super::super::super::java_identifier(local),
                    "invalid tag variable {local}"
                );
                declaration
                    .variables
                    .push((local.into(), source, visibility));
            }
            _ => bail!("unsupported tag file directive {kind}"),
        }
        Ok(())
    }

    pub(super) fn tag_file_path(&self, dir: &str, kind: &str) -> Result<String> {
        ensure!(
            !kind.contains(['/', '\\']) && !kind.is_empty(),
            "invalid tag name {kind}"
        );
        let mut matches = ["tag", "tagx"]
            .map(|ext| format!("{dir}/{kind}.{ext}"))
            .into_iter()
            .filter(|path| self.web.files.contains_key(path));
        let path = matches
            .next()
            .with_context(|| format!("missing tag file {dir}/{kind}"))?;
        ensure!(matches.next().is_none(), "ambiguous tag file {dir}/{kind}");
        Ok(path)
    }

    pub(super) fn prepare_tag(&mut self, location: &str) -> Result<Template> {
        let mut child = Page::new(
            self.release,
            self.web,
            self.config,
            self.catalog,
            self.tag_libraries,
        );
        child.el_provider = self.el_provider;
        child.tag_file = Some(Declaration::default());
        child.stack = self.stack.clone();
        child.total = self.total;
        child.session = self.session;
        let path = if let Some((jar, member)) = location.split_once("!/") {
            child.tag_jar = Some(
                self.tag_libraries
                    .included()
                    .find(|lib| lib.path == jar.trim_start_matches('/'))
                    .with_context(|| format!("missing tag library {jar}"))?,
            );
            format!("/{member}")
        } else {
            location.to_owned()
        };
        child.include(&path, true)?;
        ensure!(child.open.is_empty(), "unclosed tag in {path}");
        child.validate_imports(&path)?;
        self.total = child.total;
        if child.provider_used.get() {
            self.provider_used.set(true);
        }
        self.deferred_names.extend(child.deferred_names);
        self.unbound_deferred |= child.unbound_deferred;
        self.custom_tags = true;
        if child.invocation.get() {
            self.invocation.set(true);
        }
        Ok(Template {
            declaration: child.tag_file.unwrap(),
            parts: child.parts,
            strict_el: child.error_on_el_not_found.unwrap_or(false),
        })
    }

    pub(super) fn expand_tag(
        &mut self,
        template: Template,
        kind: &str,
        attrs: indexmap::IndexMap<String, ActionValue>,
        body: Vec<Part>,
    ) -> Result<()> {
        let declaration = template.declaration;
        ensure!(
            !declaration.empty || body.is_empty(),
            "expected empty custom tag {kind}"
        );
        for (name, (_, required, _)) in &declaration.attributes {
            ensure!(
                declaration.dynamic.as_ref() != Some(name),
                "dynamic-attributes conflicts with attribute {name}"
            );
            ensure!(
                !required || attrs.contains_key(name),
                "missing {kind} attribute {name}"
            );
        }
        let mut variables = Vec::new();
        let mut locals = std::collections::BTreeSet::new();
        for (local, source, visibility) in declaration.variables {
            ensure!(
                locals.insert(local.clone())
                    && !declaration.attributes.contains_key(&local)
                    && declaration.dynamic.as_ref() != Some(&local),
                "conflicting tag variable {local}"
            );
            let exported = if let Some(key) = source {
                ensure!(
                    matches!(declaration.attributes.get(&key),Some((ty,true,false)) if ty=="java.lang.String"),
                    "tag variable requires a static required String attribute {key}"
                );
                match attrs.get(&key) {
                    Some(ActionValue::Direct(super::Value::Literal(name))) => name.clone(),
                    Some(ActionValue::Body(parts)) => parts
                        .iter()
                        .map(|p| match p {
                            Part::Text(text) => Ok(text.as_str()),
                            _ => bail!("expected static attribute {key}"),
                        })
                        .collect::<Result<String>>()?,
                    _ => bail!("expected static attribute {key}"),
                }
            } else {
                local.clone()
            };
            variables.push(TagVariable {
                local,
                exported,
                visibility,
            });
        }
        let mut values = Vec::new();
        for (name, value) in attrs {
            let Some((ty, _, expressions)) = declaration.attributes.get(&name) else {
                ensure!(
                    declaration.dynamic.is_some(),
                    "unsupported {kind} attribute {name}"
                );
                values.push((name, None, value));
                continue;
            };
            ensure!(
                ty != FRAGMENT || matches!(&value, ActionValue::Body(_)),
                "fragment {name} requires jsp:attribute"
            );
            if ty == FRAGMENT && let ActionValue::Body(parts) = &value {
                ensure!(!parts.iter().any(super::scripting::scripted), "JSP fragment {name} must be scriptless");
            }
            ensure!(
                *expressions
                    || matches!(&value, ActionValue::Direct(super::Value::Literal(_)))
                    || matches!(&value,ActionValue::Body(parts) if parts.iter().all(|p|matches!(p,Part::Text(_)))),
                "expected static {kind} attribute {name}"
            );
            values.push((name, Some(ty.clone()), value));
        }
        let tag = TagFile::new(
            values,
            declaration.dynamic,
            variables,
            template.parts,
            template.strict_el,
            body,
        )?;
        self.push_tag_file(Box::new(tag))
    }
}

pub(super) struct Template {
    declaration: Declaration,
    parts: Vec<Part>,
    strict_el: bool,
}

impl Template {
    pub(super) fn raw(&self) -> bool {
        self.declaration.raw
    }
}
