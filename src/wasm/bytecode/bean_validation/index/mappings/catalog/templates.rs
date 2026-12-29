//! Recognize mapping documents assembled by javac string concatenation
//! or String.format. Only establish dormant candidates. The actual input
//! stream must still pass the regular XML parser and declaration checks.
mod calls;
pub(super) use calls::trace_calls;
pub(super) mod resources;
use super::{Linker, Read, Seek, Settings, parse, property, suppliers::Source};
use crate::java::classfile::{ANNOTATION, ClassFile, Literal, STATIC, SYNTHETIC};
use std::collections::BTreeSet;

pub(super) fn recipe(file: &ClassFile, id: u16, release: u16) -> Option<String> {
    use crate::wasm::bytecode::concat;
    let site = file.dynamic_call(id).ok()?;
    if !concat::is_bootstrap(&site, release) || site.bootstrap.name != "makeConcatWithConstants" {
        return None;
    }
    let [index] = site.arguments else { return None };
    let Literal::String(raw) = file.literal(*index).ok()? else {
        return None;
    };
    String::from_utf16(&raw).ok()
}

pub(super) fn collect<R: Read + Seek>(
    file: &ClassFile,
    source: &Source,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
) -> bool {
    let mut trace = false;
    let root = source
        .root
        .then(|| file.validation_strings())
        .into_iter()
        .flatten();
    for literal in root.chain(source.literals.iter().cloned()) {
        if literal.ends_with(".xml") {
            if !literal.contains('\u{1}') {
                out.insert(literal);
            }
        } else if literal.contains("<constraint-mappings") {
            // A builder can split a document across several ldc constants.
            trace |= !literal.contains("</constraint-mappings>");
            if literal.contains(['\u{1}', '%']) {
                trace = true;
                expand(file, &literal, out, l);
            }
            if !literal.contains('\u{1}') {
                out.insert(literal);
            }
        }
    }
    trace
}

#[derive(Clone, Copy)]
enum Name {
    Bean,
    Constraint,
    ShortConstraint,
    Member,
    Element,
    Parameter,
}

fn attribute(prefix: &str, suffix: &str) -> Option<Name> {
    let quote = suffix.chars().next()?;
    if !matches!(quote, '"' | '\'') {
        return None;
    }
    let short = prefix.strip_suffix("jakarta.validation.constraints.");
    let tag = short.unwrap_or(prefix).rsplit_once('<')?.1;
    let attr = tag
        .strip_suffix(quote)?
        .trim_end()
        .strip_suffix('=')?
        .trim_end();
    let tag_name = attr.split_ascii_whitespace().next()?;
    let key = attr.split_ascii_whitespace().last()?;
    if short.is_some() {
        return (matches!(tag_name, "constraint" | "constraint-definition") && key == "annotation")
            .then_some(Name::ShortConstraint);
    }
    match (tag_name, key) {
        ("element", "name") => Some(Name::Element),
        ("parameter", "type") => Some(Name::Parameter),
        ("bean", "class") => Some(Name::Bean),
        ("constraint" | "constraint-definition", "annotation") => Some(Name::Constraint),
        ("field" | "getter" | "method", "name") => Some(Name::Member),
        _ => None,
    }
}

fn placeholder(prefix: &str, suffix: &str) -> Option<&'static str> {
    let nested = suffix.trim_start().starts_with("</value>");
    let (element, single) = if nested {
        let (_, child) = prefix
            .trim_end()
            .strip_suffix("<value>")?
            .rsplit_once("<element")?;
        if child.contains("</element>") {
            return None;
        }
        let (attrs, previous) = child.split_once('>')?;
        let next = suffix.trim_start().strip_prefix("</value>")?.trim_start();
        (
            attrs,
            previous.trim().is_empty() && next.starts_with("</element>"),
        )
    } else {
        if !suffix.trim_start().starts_with("</element>") {
            return None;
        }
        let attrs = prefix
            .trim_end()
            .strip_suffix('>')?
            .rsplit_once('<')?
            .1
            .strip_prefix("element")?;
        (attrs, true)
    };
    let key = element
        .trim_start()
        .strip_prefix("name")?
        .trim_start()
        .strip_prefix('=')?
        .trim()
        .trim_matches(['"', '\'']);
    // A scalar can use either text or exactly one nested value.
    // Only the flags array can have earlier or later siblings.
    if !single && key != "flags" {
        return None;
    }
    // Legal placeholders for the linker only. Every active slot is
    // overwritten from the caller's document at factory construction.
    let standard = |names: &[&str]| {
        let Some((_, body)) = prefix.rsplit_once("<constraint") else {
            return false;
        };
        if !body.starts_with([' ', '\n', '\r', '\t']) {
            return false;
        }
        let Some(tag) = body.split('>').next() else {
            return false;
        };
        let Some((_, value)) = tag.split_once("annotation") else {
            return false;
        };
        let Some(value) = value.trim_start().strip_prefix('=') else {
            return false;
        };
        let value = value.trim_start();
        let Some(quote @ ('"' | '\'')) = value.chars().next() else {
            return false;
        };
        let Some((name, _)) = value[1..].split_once(quote) else {
            return false;
        };
        if let Some(simple) = name.strip_prefix("jakarta.validation.constraints.") {
            return names.contains(&simple);
        }
        // Only reserve built-in slots for unqualified annotations when
        // the mapping supplies their package. The XML parser still checks
        // the effective declaration and any validator overrides.
        names.contains(&name)
            && prefix
                .split_once("<default-package>")
                .and_then(|(_, tail)| tail.split_once("</default-package>"))
                .is_some_and(|(package, _)| package.trim() == "jakarta.validation.constraints")
    };
    match key {
        "flags" if standard(&["Pattern", "Email"]) => Some("UNIX_LINES"),
        "regexp" if standard(&["Pattern", "Email"]) => Some(".*"),
        "min" if standard(&["Size"]) => Some("0"),
        "integer" | "fraction" if standard(&["Digits"]) => Some("0"),
        "max" if standard(&["Size"]) => Some("2147483647"),
        "inclusive" if standard(&["DecimalMin", "DecimalMax"]) => Some("true"),
        "value" if standard(&["Min", "Max", "DecimalMin", "DecimalMax"]) => Some("0"),
        _ => None,
    }
}

// Filter the pool before copying a potentially large XML string per name.
fn member_names<R: Read + Seek>(
    text: &str,
    position: usize,
    l: &mut Linker<R>,
) -> BTreeSet<String> {
    const MARKER: &str = "__unjw_member_slot";
    let mut xml = text.to_owned();
    xml.insert_str(position, MARKER);
    let mut spec = Settings::default();
    let mut names = BTreeSet::new();
    let beans = spec.beans.as_mut().unwrap();
    if parse(&xml, beans, &mut spec.definitions).is_none() {
        return names;
    }
    for (owner, bean) in beans {
        let Some(class) = l.classes.bean_file(owner) else {
            continue;
        };
        if bean.fields.contains_key(MARKER) {
            names.extend(
                class
                    .fields
                    .iter()
                    .filter(|f| f.access & (STATIC | SYNTHETIC) == 0)
                    .map(|f| f.name.clone()),
            );
        }
        if bean.getters.contains_key(MARKER) {
            names.extend(
                class
                    .methods
                    .iter()
                    .filter(|m| m.access & (STATIC | SYNTHETIC) == 0)
                    .filter_map(|m| property(&m.name, &m.descriptor)),
            );
        }
        for parameters in bean
            .methods
            .keys()
            .filter_map(|key| key.strip_prefix(MARKER).filter(|s| s.starts_with('(')))
        {
            names.extend(
                class
                    .methods
                    .iter()
                    .filter(|m| {
                        m.access & (STATIC | SYNTHETIC) == 0 && m.descriptor.starts_with(parameters)
                    })
                    .map(|m| m.name.clone()),
            );
        }
    }
    names
}

fn expand_member<R: Read + Seek>(
    text: &str,
    position: usize,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
) {
    // The XML fixes the owner and constraint. A member name may come
    // from outside the program, without any matching ldc instruction.
    // Restrict discovery to this declaration and its parameter types.
    for value in member_names(text, position, l) {
        if valid_name(&value) {
            let mut candidate = text.to_owned();
            candidate.insert_str(position, &value);
            out.insert(candidate);
        }
    }
}

// A helper can bind its owner and constraint while taking the member
// from a runtime argument. Expand one slot only, never a Cartesian product.
pub(super) fn expand_calls<R: Read + Seek>(out: &mut BTreeSet<String>, l: &mut Linker<R>) {
    let mut pending = Vec::new();
    out.retain(|xml| {
        let Some((prefix, suffix)) = xml.split_once('\u{1}') else {
            return true;
        };
        if !suffix.contains('\u{1}') && matches!(attribute(prefix, suffix), Some(Name::Member)) {
            pending.push((format!("{prefix}{suffix}"), prefix.len()));
        }
        false
    });
    for (text, position) in pending {
        expand_member(&text, position, out, l);
    }
}

fn valid_name(value: &str) -> bool {
    value.split('.').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
    })
}

fn expand<R: Read + Seek>(
    file: &ClassFile,
    literal: &str,
    out: &mut BTreeSet<String>,
    l: &mut Linker<R>,
) {
    let mut text = String::with_capacity(literal.len());
    let mut rest = literal;
    let mut name = None;
    while let Some(at) = rest.find(['\u{1}', '%']) {
        text.push_str(&rest[..at]);
        rest = &rest[at..];
        let marker = if rest.starts_with('\u{1}') {
            1
        } else if rest.starts_with("%d") || rest.starts_with("%s") {
            2
        } else {
            text.push('%');
            rest = &rest[1..];
            continue;
        };
        let tail = &rest[marker..];
        if let Some(value) = placeholder(&text, tail) {
            text.push_str(value);
        } else if !rest.starts_with("%d")
            && let Some(kind) = attribute(&text, tail)
        {
            // Do not interpret unrelated string literals as type names or
            // standard constraints. Use actual arguments at the call site.
            if matches!(
                kind,
                Name::Parameter | Name::ShortConstraint | Name::Element
            ) {
                return;
            }
            // Never generate a cross product of possible owners and members.
            if name.replace((kind, text.len())).is_some() {
                return;
            }
        } else if marker == 1 {
            return;
        } else {
            text.push_str(&rest[..marker]);
        }
        rest = tail;
    }
    text.push_str(rest);
    let Some((kind, position)) = name else {
        if text != literal {
            out.insert(text);
        }
        return;
    };
    if matches!(kind, Name::Member) {
        expand_member(&text, position, out, l);
        return;
    }
    let classes = file
        .referenced_classes()
        .filter(|s| !s.starts_with("java/") && !s.starts_with("jdk/"))
        .map(|s| s.replace('/', "."));
    let values = file.validation_strings().chain(classes);
    for value in values {
        if !valid_name(&value) {
            continue;
        }
        match kind {
            Name::Bean if l.classes.bean_file(&value.replace('.', "/")).is_none() => continue,
            Name::Constraint if !value.starts_with("jakarta.validation.constraints.") => {
                let Some(annotation) = l.classes.bean_file(&value.replace('.', "/")) else {
                    continue;
                };
                if annotation.access & ANNOTATION == 0 {
                    continue;
                }
            }
            _ => {}
        }
        let mut candidate = text.clone();
        candidate.insert_str(position, &value);
        out.insert(candidate);
    }
}

#[cfg(test)]
mod tests {
    use super::placeholder;

    #[test]
    fn scalar_slots_require_one_value_and_the_builtin_constraint() {
        let prefix = "<constraint annotation='jakarta.validation.constraints.Size'><element name='min'> <value>";
        let end = "</value> </element>";
        assert_eq!(placeholder(prefix, end), Some("0"));
        assert_eq!(
            placeholder(
                &prefix.replace("jakarta.validation.constraints", "app"),
                end
            ),
            None
        );
        assert_eq!(
            placeholder(prefix, "</value><value>2</value></element>"),
            None
        );
        assert_eq!(placeholder(&format!("{prefix}1</value><value>"), end), None);
        let flags = prefix.replace("Size", "Pattern").replace("min", "flags");
        assert_eq!(
            placeholder(&flags, "</value><value>DOTALL</value></element>"),
            Some("UNIX_LINES")
        );
    }

    #[test]
    fn standard_slots_follow_the_mapping_package() {
        let slot = |package: &str, name: &str| {
            let prefix = format!(
                "<default-package>{package}</default-package><constraint\n annotation='{name}'><element name='regexp'>"
            );
            placeholder(&prefix, "</element>")
        };
        assert_eq!(
            slot("jakarta.validation.constraints", "Pattern"),
            Some(".*")
        );
        assert_eq!(slot("example", "Pattern"), None);
        assert_eq!(
            slot("example", "jakarta.validation.constraints.Pattern"),
            Some(".*")
        );
        assert_eq!(
            slot("jakarta.validation.constraints", "other.Pattern"),
            None
        );
    }
}
