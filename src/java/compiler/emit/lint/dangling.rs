//! Documentation comments consumed by a declaration's signature.

use super::{
    CommentKind, CompilationUnit, Member, MemberKind, Modifier, Span, StmtKind, Tokenization,
    TypeDeclaration, UnitDeclaration, VariableModifier, suppresses,
    syntax::statement::StatementTree,
};

const KEY: &str = "dangling-doc-comments";

fn suppressed(modifiers: &[Modifier]) -> bool {
    modifiers
        .iter()
        .any(|m| matches!(m, Modifier::Annotation(a) if suppresses(a, KEY)))
}

pub(in crate::java::compiler::emit) fn collect(
    text: &[u16],
    tokens: &Tokenization,
    tree: &CompilationUnit,
) -> Vec<Span> {
    let docs: Vec<_> = tokens
        .comments
        .iter()
        .filter_map(|c| {
            match c.kind {
                CommentKind::Documentation => Some(c.span),
                // A single Markdown line at offset zero can be a launcher directive.
                CommentKind::MarkdownDocumentation
                    if c.span.start != 0
                        || text[..c.span.end]
                            .iter()
                            .any(|unit| matches!(unit, 10 | 13)) =>
                {
                    Some(c.span)
                }
                _ => None,
            }
        })
        .collect();
    if docs.is_empty() {
        return Vec::new();
    }
    let mut check = Check {
        docs,
        tokens,
        warnings: Vec::new(),
    };
    match &tree.declaration {
        UnitDeclaration::Ordinary { types, .. } => {
            for ty in types {
                check.ty(ty, ty.span.start);
            }
        }
        UnitDeclaration::Compact { members } => check.members(members),
        UnitDeclaration::Modular(_) => {}
    }
    check.warnings.sort_unstable_by_key(|span| span.start);
    check.warnings
}

struct Check<'a> {
    docs: Vec<Span>,
    tokens: &'a Tokenization,
    warnings: Vec<Span>,
}

impl Check<'_> {
    fn header(&mut self, first: usize, start: usize, end: usize) {
        // Only the last doc comment immediately preceding the first token
        // of the declaration is attached. Empty declarations can leave
        // comments pending, but those cannot become the primary comment.
        let previous = |offset| {
            let index = self
                .tokens
                .tokens
                .partition_point(|t| t.span.start < offset);
            index
                .checked_sub(1)
                .map_or(0, |i| self.tokens.tokens[i].span.end)
        };
        let leading = previous(first);
        let attached = previous(start);
        let begin = self.docs.partition_point(|span| span.start < leading);
        let last = self.docs.partition_point(|span| span.end <= end);
        let primary = self.docs[begin..last]
            .iter()
            .rfind(|span| span.start >= attached && span.end <= start);
        self.warnings.extend(
            self.docs[begin..last]
                .iter()
                .copied()
                .filter(|span| Some(span) != primary),
        );
    }

    fn ty(&mut self, ty: &TypeDeclaration, first: usize) {
        if suppressed(&ty.modifiers) {
            return;
        }
        if !ty.name.text.is_empty() {
            self.header(first, ty.span.start, ty.body.span.start);
        }
        if let Some(body) = &ty.body.members {
            for constant in &body.constants {
                if !constant.annotations.iter().any(|a| suppresses(a, KEY)) {
                    self.header(
                        constant.span.start,
                        constant.span.start,
                        constant.name.span.end,
                    );
                    if let Some(body) = &constant.body {
                        self.ty(body, body.span.start);
                    }
                }
            }
            self.members(&body.declarations);
        }
    }

    fn members(&mut self, members: &[Member]) {
        let mut pending = None;
        for member in members {
            let start = member.span.start;
            let first = pending.take().unwrap_or(start);
            if suppressed(&member.modifiers) {
                continue;
            }
            match &member.kind {
                MemberKind::Empty => pending = Some(first),
                MemberKind::NestedType(ty) => self.ty(ty, first),
                MemberKind::Field(field) => {
                    let end = field
                        .declarators
                        .iter()
                        .find_map(|d| d.initializer.as_ref())
                        .map_or(member.span.end, |expr| expr.get(expr.root).span.start);
                    self.header(first, start, end);
                    for initializer in field
                        .declarators
                        .iter()
                        .filter_map(|d| d.initializer.as_ref())
                    {
                        for (ty, _) in initializer.local_types() {
                            self.ty(ty, ty.span.start);
                        }
                    }
                }
                MemberKind::Method(method) => {
                    let end = method
                        .body
                        .as_ref()
                        .map_or(member.span.end, |body| body.get(body.root).span.start);
                    self.header(first, start, end);
                    if let Some(body) = &method.body {
                        self.block(body);
                    }
                }
                MemberKind::Constructor(constructor) => {
                    let body = &constructor.body;
                    self.header(first, start, body.get(body.root).span.start);
                    self.block(body);
                }
                MemberKind::Initializer { body, .. } => self.block(body),
            }
        }
    }

    fn block(&mut self, body: &StatementTree) {
        // Ordinary statements do not carry documentation into a later declaration.
        for statement in body.statements() {
            if let StmtKind::Local(local) = &statement.kind
                && !local
                    .modifiers
                    .iter()
                    .any(|m| matches!(m, VariableModifier::Annotation(a) if suppresses(a, KEY)))
                && let Some(item) = local.declarators.first()
            {
                self.header(statement.span.start, statement.span.start, item.span.start);
            }
        }
        for (ty, _) in body.local_types() {
            self.ty(ty, ty.span.start);
        }
    }
}

#[test]
fn dangling_deprecation_comment_does_not_mark_the_following_class() {
    use super::super::{JavaVersion, Options, ParsedSources, SourceFile};
    let source = "class Holder { ; /** @deprecated */ ; static class Nested {} }";
    let text: Vec<_> = source.encode_utf16().collect();
    let release = JavaVersion::Java25;
    for enabled in [false, true] {
        let options = Options {
            compiler_release: release,
            parameter_names: false,
            source_file: true,
        };
        let mut parsed = ParsedSources::new(release, release, options).unwrap();
        if enabled {
            parsed.enable_dangling_doc_warnings();
        }
        parsed
            .push(&SourceFile {
                file_name: "Holder.java",
                text: &text,
            })
            .unwrap();
        assert!(parsed.missing_deprecated().is_empty());
        assert_eq!(parsed.dangling_doc_warnings().len(), usize::from(enabled));
        if enabled {
            let (index, span) = parsed.dangling_doc_warnings()[0];
            assert_eq!(index, 0);
            assert_eq!(&source[span.start..span.end], "/** @deprecated */");
        }
    }
}

#[test]
fn dangling_comments_follow_headers_and_suppression_scopes() {
    use crate::java::{
        JavaVersion,
        compiler::{syntax, tokenize},
    };
    let source = r#"///usr/bin/env jbang
        /** extra */ /** preferred */
        public /** misplaced */ class Example /** after name */ {
            ; /** @deprecated */ ;
            static class Next {}
            /// first
            /// continued
            /** field */ int field;
            @SuppressWarnings("dangling-doc-comments") /** ignored */ void hidden() {}
            /** initializer */ static { /** statement */ System.out.println(); }
            enum Kind { /** old */ /** primary */ VALUE }
            void m() { /** ignored */ return; }
            @SuppressWarnings({"unchecked", "dangling-doc-comments"})
            class Inner { /** ignored */ /** docs */ int n; }
        }
    "#;
    let text = source.encode_utf16().collect::<Vec<_>>();
    let tokens = tokenize(&text, JavaVersion::Java25);
    let tree = syntax::parse_compilation_unit(&tokens).unwrap();
    let positions = collect(&text, &tokens, &tree)
        .iter()
        .map(|span| span.start)
        .collect::<Vec<_>>();
    assert_eq!(
        positions,
        [
            "/** extra",
            "/** misplaced",
            "/** after",
            "/** @deprecated",
            "/// first",
            "/** old"
        ]
        .map(|prefix| source.find(prefix).unwrap())
    );
}
