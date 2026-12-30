//! Keep the literal servlet prefix separate from REST template syntax.
use super::valid_url_pattern as valid_pattern;
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

use crate::java::classfile::{ClassFile, Method, PUBLIC, RuntimeAnnotation, SYNTHETIC};

pub(crate) fn injectable(annotations: &[RuntimeAnnotation]) -> bool {
    annotations.iter().any(|a| {
        matches!(
            a.descriptor.as_str(),
            "Ljakarta/ws/rs/QueryParam;"
                | "Ljakarta/ws/rs/HeaderParam;"
                | "Ljakarta/ws/rs/FormParam;"
                | "Ljakarta/ws/rs/PathParam;"
                | "Ljakarta/ws/rs/CookieParam;"
                | "Ljakarta/ws/rs/MatrixParam;"
                | "Ljakarta/ws/rs/BeanParam;"
                | "Ljakarta/ws/rs/core/Context;"
        )
    })
}

pub(crate) type Constructor<'a> = (&'a Method, Vec<&'a str>, Vec<Vec<RuntimeAnnotation>>);

pub(crate) fn constructor(bean: &ClassFile) -> Result<Constructor<'_>> {
    constructor_with(bean, |_, attrs| injectable(attrs))
}

pub(crate) fn optional_constructor(bean: &ClassFile) -> Result<Option<Constructor<'_>>> {
    find_constructor(bean, |_, attrs| injectable(attrs))
}

pub(crate) fn constructor_with(
    bean: &ClassFile,
    accepts: impl Fn(&str, &[RuntimeAnnotation]) -> bool,
) -> Result<Constructor<'_>> {
    find_constructor(bean, accepts)?
        .with_context(|| format!("no injectable public REST constructor for {}", bean.name))
}

fn find_constructor(
    bean: &ClassFile,
    accepts: impl Fn(&str, &[RuntimeAnnotation]) -> bool,
) -> Result<Option<Constructor<'_>>> {
    // Choose the longest public constructor whose parameters all have
    // injection sources. Retain classfile order for equal arity.
    let mut selected = None;
    let mut arity = 0;
    for ctor in &bean.methods {
        if ctor.name != "<init>" || ctor.access & (PUBLIC | SYNTHETIC) != PUBLIC {
            continue;
        }
        let (types, _) = crate::wasm::dynamic_class::method_signature(&ctor.descriptor)
            .context("invalid REST constructor descriptor")?;
        if selected.is_some() && types.len() <= arity {
            continue;
        }
        let attrs = bean
            .runtime_parameter_annotations(&ctor.name, &ctor.descriptor)?
            .unwrap_or_default();
        if attrs.len() == types.len() && types.iter().zip(&attrs).all(|(ty, a)| accepts(ty, a)) {
            arity = types.len();
            selected = Some((ctor, types, attrs));
        }
    }
    Ok(selected)
}
#[derive(Clone, Copy)]
pub enum Capture {
    Segment(i32),
    Group(usize),
}

#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub enum Tail {
    Segments(Vec<Option<String>>),
    Regex {
        expression: String,
        literals: usize,
        captures: usize,
        explicit: usize,
    },
}

impl Tail {
    pub fn specificity(&self) -> (usize, usize, usize) {
        match self {
            Self::Segments(parts) => (
                parts.len()
                    + parts
                        .iter()
                        .flatten()
                        .map(|s| s.encode_utf16().count())
                        .sum::<usize>(),
                parts.iter().filter(|s| s.is_none()).count(),
                0,
            ),
            Self::Regex {
                literals,
                captures,
                explicit,
                ..
            } => (*literals, *captures, *explicit),
        }
    }
}

pub struct Pattern {
    pub mapping: String,
    pub tail: Tail,
    pub variables: BTreeMap<String, Capture>,
}

fn literal_path(text: &str) -> bool {
    !text.contains(['*', '?', '#', '\\', '{', '}'])
        && !text.split('/').any(|part| matches!(part, "." | ".."))
}

fn append_literal(expression: &mut String, text: &str) {
    // literal_path excludes backslashes, so the path cannot end \Q...\E early.
    if !text.is_empty() {
        expression.push_str(r"\Q");
        expression.push_str(text);
        expression.push_str(r"\E");
    }
}

// A repetition such as {2,4} is part of the expression. Ignore escaped braces
// and braces in character classes, including classes that contain slashes.
fn end_of_variable(text: &str) -> Option<usize> {
    let mut depth = 0;
    let mut classes = 0usize;
    let mut quoted = false;
    let mut iter = text.char_indices();
    while let Some((i, ch)) = iter.next() {
        if quoted {
            if ch == '\\' && iter.as_str().starts_with('E') {
                iter.next();
                quoted = false;
            }
            continue;
        }
        match ch {
            '\\' => quoted = iter.next()?.1 == 'Q',
            '[' => classes += 1,
            ']' => classes = classes.saturating_sub(1),
            '{' if classes == 0 => depth += 1,
            '}' if classes == 0 && depth == 0 => return Some(i),
            '}' if classes == 0 => depth -= 1,
            _ => {}
        }
    }
    None
}

/// Match a variable name without treating repetition bounds as variables.
pub fn has_variable(mut part: &str, name: &str) -> bool {
    while let Some((_, body)) = part.split_once('{') {
        let Some(end) = end_of_variable(body) else {
            return false;
        };
        let text = &body[..end];
        if text.split_once(':').map_or(text, |(key, _)| key).trim() == name {
            return true;
        }
        part = &body[end + 1..];
    }
    false
}

// Split only literal slashes, never slashes inside a variable's regex.
pub fn template_segments(mut text: &str) -> Option<Vec<String>> {
    let mut pieces = Vec::new();
    let mut part = String::new();
    while let Some(i) = text.find(['/', '{']) {
        part.push_str(&text[..i]);
        text = &text[i..];
        if text.starts_with('/') {
            if !part.is_empty() {
                pieces.push(std::mem::take(&mut part));
            }
            text = &text[1..];
        } else {
            let end = end_of_variable(&text[1..])? + 2;
            part.push_str(&text[..end]);
            text = &text[end..];
        }
    }
    part.push_str(text);
    if !part.is_empty() {
        pieces.push(part);
    }
    Some(pieces)
}

// Validate with the same UTF-16 parser and release as Pattern.compile.
// Inner captures count towards the index of the next path parameter.
fn captures(expression: &str, release: u16) -> Result<usize> {
    let units: Vec<_> = expression.encode_utf16().collect();
    crate::java::regex::parse::parse(&units, 0, i32::from(release))
        .map(|parsed| parsed.groups)
        .map_err(|err| anyhow::anyhow!("{} at UTF-16 index {}", err.message, err.index))
}

pub fn pattern(parts: [&str; 3], release: u16) -> Result<Pattern> {
    let mut path = String::new();
    for part in parts {
        let part = part.trim_matches('/');
        if !part.is_empty() {
            path.push('/');
            path.push_str(part);
        }
    }
    let mut variables = BTreeMap::new();
    let Some(first) = path.find('{') else {
        ensure!(
            literal_path(&path) && valid_pattern(&path),
            "invalid REST path {path}"
        );
        return Ok(Pattern {
            mapping: path,
            tail: Tail::Segments(vec![]),
            variables,
        });
    };
    let prefix = path[..first].rfind('/').context("missing REST prefix")?;
    let mapping = format!("{}/*", &path[..prefix]);
    ensure!(
        literal_path(&path[..prefix]) && valid_pattern(&mapping),
        "invalid REST path {path}"
    );
    let suffix = &path[prefix..];
    let mut remaining = suffix;
    let mut expression = String::new();
    let mut explicit = 0;
    let mut groups = 0;
    let mut literals = 0;
    let mut simple = true;
    while let Some((before, body)) = remaining.split_once('{') {
        ensure!(literal_path(before), "invalid REST path {path}");
        literals += before.encode_utf16().count();
        append_literal(&mut expression, before);
        let end =
            end_of_variable(body).with_context(|| format!("unterminated REST template {path}"))?;
        remaining = &body[end + 1..];
        let (key, re, inner) = match body[..end].split_once(':') {
            Some((key, re)) => {
                explicit += 1;
                let re = re.trim();
                ensure!(!re.is_empty(), "empty REST expression on {path}");
                let inner = captures(re, release)
                    .with_context(|| format!("invalid REST expression on {path}"))?;
                (key, re, inner)
            }
            None => (&body[..end], "[^/]+", 0),
        };
        let key = key.trim();
        ensure!(
            !key.is_empty() && !key.contains(['{', '}', '/']),
            "unsupported REST template {path}"
        );
        simple &= before.ends_with('/') && (remaining.is_empty() || remaining.starts_with('/'));
        let group = groups + 1;
        groups = group + inner;
        ensure!(
            variables
                .insert(key.to_owned(), Capture::Group(group))
                .is_none(),
            "duplicate REST path variable {key} on {path}"
        );
        // Do not reserve a Java group name that the application may use.
        expression.push_str(&format!("({re})"));
    }
    ensure!(literal_path(remaining), "invalid REST path {path}");
    let tail = if simple && explicit == 0 {
        let mut parts = Vec::new();
        for (i, segment) in suffix[1..].split('/').enumerate() {
            ensure!(!segment.is_empty(), "unsupported REST template {path}");
            if let Some(key) = segment.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                variables.insert(
                    key.trim().to_owned(),
                    Capture::Segment(i32::try_from(i + 1)?),
                );
                parts.push(None);
            } else {
                parts.push(Some(segment.to_owned()));
            }
        }
        Tail::Segments(parts)
    } else {
        literals += remaining.encode_utf16().count();
        append_literal(&mut expression, remaining);
        let total = captures(&expression, release)
            .with_context(|| format!("invalid REST template {path}"))?;
        ensure!(total == groups, "invalid REST capture layout on {path}");
        Tail::Regex {
            expression,
            literals,
            captures: variables.len(),
            explicit,
        }
    };
    Ok(Pattern {
        mapping,
        tail,
        variables,
    })
}
