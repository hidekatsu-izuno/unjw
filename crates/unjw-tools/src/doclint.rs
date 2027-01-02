//! Documentation checks on explicitly compiled source declarations.
use super::{ClassPath, JavaVersion, SourceFile};
use anyhow::{Result, ensure};
use unjw::java::compiler::{
    CommentKind, Keyword, Tokenization,
    syntax::{self, ImportKind, Modifier, TypeDeclaration, UnitDeclaration, members::MemberKind},
    tokenize,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Access {
    Private,
    Package,
    Protected,
    Public,
}

fn access(modifiers: &[Modifier], default: Access) -> Access {
    for modifier in modifiers {
        match modifier {
            Modifier::Keyword(Keyword::Private, _) => return Access::Private,
            Modifier::Keyword(Keyword::Protected, _) => return Access::Protected,
            Modifier::Keyword(Keyword::Public, _) => return Access::Public,
            _ => {}
        }
    }
    default
}

#[derive(Clone, Copy)]
pub(super) struct Options(Option<Access>);

impl Options {
    pub(super) fn parse(arg: &str) -> Option<Self> {
        Some(Self(match arg {
            "-Xdoclint:none" => None,
            "-Xdoclint" | "-Xdoclint:all" | "-Xdoclint:all/private" => Some(Access::Private),
            "-Xdoclint:all/package" => Some(Access::Package),
            "-Xdoclint:all/protected" => Some(Access::Protected),
            "-Xdoclint:all/public" => Some(Access::Public),
            _ => return None,
        }))
    }

    pub(super) fn check(
        self,
        inputs: &[SourceFile<'_>],
        modules: &[String],
        version: JavaVersion,
        path: &ClassPath,
        quiet: bool,
        werror: bool,
    ) -> Result<()> {
        let Some(threshold) = self.0 else { return Ok(()) };
        let mut warned = false;
        for (index, file) in inputs.iter().enumerate() {
            let tokens = tokenize(file.text, version);
            let Ok(unit) = syntax::parse_compilation_unit(&tokens) else {
                // The compiler reports syntax errors during normal parsing.
                continue;
            };
            let UnitDeclaration::Ordinary { package, types } = unit.declaration else { continue };
            let package = package.map(|p| qualified(&p.name)).unwrap_or_default();
            let module = modules.get(index).map(String::as_str).unwrap_or("");
            let resolve = |name: &str| {
                let exists = |full: &str| {
                    let (owner, simple) = full.rsplit_once('.').unwrap_or(("", full));
                    (owner == package && (types.iter().any(|t| t.name.text == simple)
                        || inputs.iter().any(|f| f.file_name.strip_suffix(".java") == Some(simple))))
                        || path.resolve_documented_type(module, full)
                };
                if name.contains('.') { return exists(name); }
                for import in &unit.imports {
                    match import.kind {
                        ImportKind::Type if import.name.last().is_some_and(|n| n.text == name) =>
                            return exists(&qualified(&import.name)),
                        ImportKind::TypeOnDemand if exists(&format!("{}.{name}", qualified(&import.name))) =>
                            return true,
                        _ => {}
                    }
                }
                exists(&if package.is_empty() { name.to_owned() } else { format!("{package}.{name}") })
                    || exists(&format!("java.lang.{name}"))
            };
            let mut check = |start: usize, heading: u8| -> Result<()> {
                let line = 1 + file.text[..start].iter().filter(|&&c| c == 10).count();
                let Some(doc) = comment(file.text, &tokens, start) else {
                    if !quiet {
                        eprintln!("{}:{line}: warning: no comment", file.file_name);
                        warned = true;
                    }
                    return Ok(());
                };
                check_doc(&doc, heading, &resolve)
                    .map_err(|e| anyhow::anyhow!("{}:{line}: {e}", file.file_name))
            };
            for ty in &types {
                declarations(ty, threshold, &mut check)?;
            }
        }
        ensure!(!warned || !werror, "warnings found and -Werror specified");
        Ok(())
    }
}

fn qualified(parts: &[syntax::Name]) -> String {
    parts.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(".")
}

fn declarations(
    ty: &TypeDeclaration,
    threshold: Access,
    check: &mut impl FnMut(usize, u8) -> Result<()>,
) -> Result<()> {
    if access(&ty.modifiers, Access::Package) < threshold { return Ok(()); }
    // The generated type page has an h1, member details already have an h3.
    check(ty.span.start, 1)?;
    let default = match ty.kind {
        syntax::TypeDeclarationKind::Interface { .. } => Access::Public,
        _ => Access::Package,
    };
    if let Some(body) = &ty.body.members {
        for member in &body.declarations {
            match &member.kind {
                MemberKind::NestedType(nested) => declarations(nested, threshold, check)?,
                MemberKind::Initializer { .. } | MemberKind::Empty => {}
                _ if access(&member.modifiers, default) >= threshold => check(member.span.start, 3)?,
                _ => {}
            }
        }
    }
    Ok(())
}

fn comment(text: &[u16], tokens: &Tokenization, start: usize) -> Option<String> {
    let doc = tokens.comments.iter().rev().find(|c| c.span.end <= start)?;
    if !matches!(doc.kind, CommentKind::Documentation | CommentKind::MarkdownDocumentation)
        || !String::from_utf16_lossy(&text[doc.span.end..start]).trim().is_empty()
    {
        return None;
    }
    Some(String::from_utf16_lossy(&text[doc.span.start..doc.span.end]))
}

fn check_doc(doc: &str, mut level: u8, resolve: impl Fn(&str) -> bool) -> Result<()> {
    let mut open = None;
    let mut text = doc;
    while let Some(index) = text.find(['<', '{']) {
        text = &text[index..];
        if text.starts_with("{@") {
            let (inline, rest) = text.split_once('}').ok_or_else(|| anyhow::anyhow!("unterminated inline tag"))?;
            let mut words = inline.split_whitespace();
            if matches!(words.next(), Some("{@link" | "{@linkplain" | "{@value")) {
                if let Some(reference) = words.next() {
                    let target = reference.split('#').next().unwrap_or("");
                    ensure!(target.is_empty() || resolve(target), "reference not found: {reference}");
                } else {
                    ensure!(inline == "{@value", "no reference provided");
                }
            }
            text = rest;
            continue;
        }
        text = &text[1..];
        let end = text.starts_with('/');
        let tag = text.trim_start_matches('/').split(['>', ' ', '\n', '\t', '\r']).next().unwrap_or("");
        if let [b'h' | b'H', digit @ b'1'..=b'6'] = tag.as_bytes() {
            let n = digit - b'0';
            if end {
                ensure!(open.take() == Some(n), "unexpected end tag: {tag}");
            } else {
                ensure!(open.replace(n).is_none(), "unclosed heading");
                ensure!(n <= level + 1, "heading used out of sequence: {tag}");
                level = n;
            }
        }
    }
    ensure!(open.is_none(), "unclosed heading");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lint(source: &str, flag: &str, path: &ClassPath) -> Result<()> {
        let text = source.encode_utf16().collect::<Vec<_>>();
        let inputs = [SourceFile { file_name: "Example.java", text: &text }];
        Options::parse(flag).unwrap().check(&inputs, &[], JavaVersion::Java25, path, false, true)
    }

    #[test]
    fn links_request_only_the_documented_source() {
        let mut path = ClassPath::default();
        path.index_source("", "p.Helper".into(), 0);
        path.index_source("", "p.Unrelated".into(), 1);
        let source = "package p; /** Example. */ class Example { /** {@link Helper} */ int field; }";
        lint(source, "-Xdoclint", &path).unwrap();
        assert_eq!(path.take_source_requests(), [0]);
        assert!(lint(source, "-Xdoclint", &path).is_err());
        lint(source, "-Xdoclint:none", &path).unwrap();
    }

    #[test]
    fn implicit_heading_levels_and_access() {
        let path = ClassPath::default();
        let source = "/** <h2>Type</h2> */ public class Example {
            /** <h4>Method</h4> */ public void run() {}
            /** <h6>Skipped</h6> */ private void hidden() {}
        }";
        lint(source, "-Xdoclint:all/public", &path).unwrap();
        assert!(lint(source, "-Xdoclint", &path).is_err());
        assert!(lint(&source.replace("h2", "h3"), "-Xdoclint:all/public", &path).is_err());
        assert!(Options::parse("-Xdoclint:all/nonexistent").is_none());
    }
}
