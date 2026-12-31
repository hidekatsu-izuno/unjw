//! Source diagnostics for try-with-resources declarations.
use super::{
    CompilationUnit, ExprKind, Expression, Member, MemberKind, Modifier, Resource, Span, StmtKind,
    TypeDeclaration, UnitDeclaration, VariableModifier, suppresses,
};
use crate::java::compiler::{
    emit::body::BodySyntax,
    syntax::{
        Name,
        expression::{LambdaBody, SwitchArm, SwitchBody},
        statement::StmtId,
    },
};
use std::collections::{HashMap, HashSet};

pub(in crate::java::compiler::emit) fn collect(
    units: &[(String, CompilationUnit)],
    explicit_close: bool,
) -> Vec<(usize, Span)> {
    let mut warnings = Vec::new();
    for (source, (_, unit)) in units.iter().enumerate() {
        let mut check = Check::default();
        match &unit.declaration {
            UnitDeclaration::Ordinary { types, .. } => {
                for ty in types {
                    check.ty(ty);
                }
            }
            UnitDeclaration::Compact { members, .. } => check.members(members),
            _ => {}
        }
        for (name, scope) in check.resources {
            if explicit_close {
                for (receiver, span) in &check.closes {
                    if receiver.text == name.text && scope.contains(&receiver.span.start) {
                        warnings.push((source, *span));
                    }
                }
            } else if !check
                .uses
                .get(name.text.as_str())
                .is_some_and(|positions| positions.iter().any(|&pos| scope.contains(&pos)))
            {
                warnings.push((source, name.span));
            }
        }
    }
    warnings.sort_unstable_by_key(|(source, span)| (*source, span.start));
    warnings
}

#[derive(Default)]
struct Check<'a> {
    resources: Vec<(&'a Name, std::ops::Range<usize>)>,
    uses: HashMap<&'a str, Vec<usize>>,
    closes: Vec<(&'a Name, Span)>,
}

fn suppressed(modifiers: &[Modifier]) -> bool {
    modifiers
        .iter()
        .any(|m| matches!(m, Modifier::Annotation(a) if suppresses(a, "try")))
}

impl<'a> Check<'a> {
    fn ty(&mut self, ty: &'a TypeDeclaration) {
        if let Some(body) = &ty.body.members
            && !suppressed(&ty.modifiers)
        {
            self.members(&body.declarations);
            for constant in &body.constants {
                if let Some(ty) = &constant.body {
                    self.ty(ty);
                }
            }
        }
    }

    fn members(&mut self, members: &'a [Member]) {
        for member in members {
            if suppressed(&member.modifiers) {
                continue;
            }
            let body = match &member.kind {
                MemberKind::NestedType(ty) => {
                    self.ty(ty);
                    continue;
                }
                MemberKind::Method(m) => m.body.as_ref(),
                MemberKind::Constructor(c) => Some(&c.body),
                MemberKind::Initializer { body, .. } => Some(body),
                MemberKind::Field(field) => {
                    for item in &field.declarators {
                        if let Some(tree) = &item.initializer {
                            self.body(tree, tree.expressions(), None);
                        }
                    }
                    continue;
                }
                MemberKind::Empty => continue,
            };
            if let Some(tree) = body {
                self.body(tree, tree.expressions(), Some(tree.root));
            }
        }
    }

    fn body(
        &mut self,
        tree: &'a dyn BodySyntax,
        expressions: &'a [Expression],
        root: Option<StmtId>,
    ) {
        let mut stack: Vec<_> = root.into_iter().collect();
        // A bare method call named like a variable does not read it. For
        // r.method(), the target is a Select and r is a distinct Name node.
        let mut methods = HashSet::new();
        for expression in expressions {
            match &expression.kind {
                ExprKind::Call {
                    target, arguments, ..
                } => match &tree.expression(*target).kind {
                    ExprKind::Name(name) => {
                        methods.insert(name.span.start);
                    }
                    ExprKind::Select { receiver, field }
                        if field.text == "close" && arguments.is_empty() =>
                    {
                        let mut target = tree.expression(*receiver);
                        let start = target.span.end;
                        while let ExprKind::Parenthesized(inner) = &target.kind {
                            target = tree.expression(*inner);
                        }
                        if let ExprKind::Name(name) = &target.kind {
                            self.closes.push((
                                name,
                                Span {
                                    start,
                                    end: field.span.end,
                                },
                            ));
                        }
                    }
                    _ => {}
                },
                ExprKind::Lambda {
                    body: LambdaBody::Block(id),
                    ..
                } => stack.push(*id),
                ExprKind::Switch { arms, .. } => add_arms(&mut stack, arms),
                ExprKind::NewObject {
                    anonymous_body: Some(ty),
                    ..
                } => self.ty(ty),
                _ => {}
            }
        }
        for expression in expressions {
            if let ExprKind::Name(name) = &expression.kind
                && !methods.contains(&name.span.start)
            {
                self.uses
                    .entry(&name.text)
                    .or_default()
                    .push(name.span.start);
            }
        }
        while let Some(id) = stack.pop() {
            match &tree.statement(id).kind {
                StmtKind::Block(ids) => stack.extend(ids),
                StmtKind::LocalType(ty) => self.ty(ty),
                StmtKind::Labeled { body, .. }
                | StmtKind::DoWhile { body, .. }
                | StmtKind::While { body, .. }
                | StmtKind::For { body, .. }
                | StmtKind::ForEach { body, .. }
                | StmtKind::Synchronized { body, .. } => stack.push(*body),
                StmtKind::If {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    stack.push(*then_branch);
                    stack.extend(*else_branch);
                }
                StmtKind::Switch { arms, .. } => add_arms(&mut stack, arms),
                StmtKind::Try {
                    resources,
                    body,
                    catches,
                    finally,
                } => {
                    for resource in resources {
                        // An existing variable in try (r) is a use, not a declaration.
                        let Resource::Declaration(local) = resource else {
                            continue;
                        };
                        if local.modifiers.iter().any(|m| {
                            matches!(m,
                            VariableModifier::Annotation(a) if suppresses(a, "try"))
                        }) {
                            continue;
                        }
                        if let Some(name) = &local.declarators[0].name {
                            // Later initializers can use this resource. This try's
                            // catch and finally blocks are outside its scope.
                            self.resources
                                .push((name, local.span.end..tree.statement(*body).span.end));
                        }
                    }
                    stack.push(*body);
                    stack.extend(catches.iter().map(|c| c.body));
                    stack.extend(*finally);
                }
                _ => {}
            }
        }
    }
}

fn add_arms(stack: &mut Vec<StmtId>, arms: &[SwitchArm]) {
    for arm in arms {
        match &arm.body {
            SwitchBody::Block(id) => stack.push(*id),
            SwitchBody::Statements(ids) => stack.extend(ids),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::java::{
        JavaVersion,
        compiler::{syntax, tokenize},
    };

    #[test]
    fn distinguishes_declared_resources_from_existing_variables_and_close_overloads() {
        let source = r#"
            class Example {
                void test(R existing) {
                    try (R first = open(); R second = wrap(first); R unused = open()) {
                        try (existing) { second.close(42); }
                        unused();
                    } finally { use(this.unused); }
                    try (R manual = open()) { manual.close(); }
                    try (R nested = open()) {
                        try (R inner = open()) { use(nested); }
                    }
                    try (R captured = open()) { run(() -> use(captured)); }
                    try (R _ = open()) {}
                }
                @SuppressWarnings({"try", "cast"})
                void suppressed() { try (R quiet = open()) { quiet.close(); } }
                @SuppressWarnings("try")
                class Inner { void hidden() { try (R quiet = open()) {} } }
            }
        "#;
        let text: Vec<_> = source.encode_utf16().collect();
        let tokens = tokenize(&text, JavaVersion::Java25);
        let tree = syntax::parse_compilation_unit(&tokens).unwrap();
        let units = [("Example.java".into(), tree)];
        let warnings = |close| {
            collect(&units, close)
                .into_iter()
                .map(|(file, span)| {
                    (
                        file,
                        String::from_utf16(&text[span.start..span.end]).unwrap(),
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            warnings(false),
            [(0, "unused".to_string()), (0, "inner".to_string())]
        );
        assert_eq!(warnings(true), [(0, ".close".to_string())]);
    }
}
