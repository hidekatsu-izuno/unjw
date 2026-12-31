use super::{
    BindingType, BodyParser, InstanceOf, Pattern, PatternKind, VariableModifier, primitive_scalar,
};
use crate::java::compiler::{
    TokenKind,
    syntax::{
        ParseError, ParseErrorKind, Span, Symbol, Type, TypeArgument, TypeKind, WildcardBound,
    },
};

impl BodyParser<'_, '_> {
    pub(super) fn instance_test(&mut self) -> Result<InstanceOf, ParseError> {
        let start = self.cursor.offset();
        let modifiers = self.cursor.variable_modifiers()?;
        let mut ty = self.cursor.ty()?;
        if primitive_scalar(&ty) {
            return Err(ParseError {
                kind: ParseErrorKind::ExpectedReferenceType,
                span: ty.span,
            });
        }
        if self.cursor.at(Symbol::OpenParen)
            || super::lambda::name_token(&self.cursor.current().kind)
        {
            let pattern = self.typed_pattern(start, BindingType::Explicit(ty), modifiers)?;
            return Ok(InstanceOf::Pattern(pattern));
        }

        add_type_annotations(start, &mut ty, modifiers)?;
        Ok(InstanceOf::Type(ty))
    }

    pub(super) fn case_pattern(&mut self) -> Result<Pattern, ParseError> {
        self.cursor
            .check_release(21, "switch patterns", self.cursor.span())?;
        self.pattern(false)
    }

    fn component_pattern(&mut self) -> Result<Pattern, ParseError> {
        self.pattern(true)
    }

    fn pattern(&mut self, component: bool) -> Result<Pattern, ParseError> {
        let start = self.cursor.offset();
        if component && self.cursor.current().kind == TokenKind::Underscore {
            let span = self.cursor.bump();
            self.cursor
                .check_release(22, "unnamed variables and patterns", span)?;
            return Ok(Pattern {
                kind: PatternKind::Unnamed,
                span,
            });
        }
        let modifiers = self.cursor.variable_modifiers()?;
        let ty = if component
            && self.cursor.at_word("var")
            && !self
                .cursor
                .lookahead(1)
                .is_some_and(|token| token.kind == TokenKind::Symbol(Symbol::Dot))
        {
            BindingType::Var(self.cursor.bump())
        } else {
            BindingType::Explicit(self.cursor.ty()?)
        };
        if !component && self.cursor.release() < 25 && matches!(&ty, BindingType::Explicit(ty) if primitive_scalar(ty)) {
            return Err(self.cursor.error(ParseErrorKind::InvalidPattern));
        }
        self.typed_pattern(start, ty, modifiers)
    }

    fn typed_pattern(
        &mut self,
        start: usize,
        ty: BindingType,
        modifiers: Vec<VariableModifier>,
    ) -> Result<Pattern, ParseError> {
        let kind = if let Some(open) = self.cursor.take(Symbol::OpenParen) {
            self.cursor.check_release(21, "record patterns", open)?;
            let BindingType::Explicit(ty) = ty else {
                return Err(self.cursor.error(ParseErrorKind::InvalidPattern));
            };
            if !matches!(ty.kind, TypeKind::Named(_)) || !ty.dimensions.is_empty() {
                return Err(ParseError {
                    kind: ParseErrorKind::InvalidPattern,
                    span: ty.span,
                });
            }
            if let Some(modifier) = modifiers.into_iter().next() {
                let (kind, span) = match modifier {
                    VariableModifier::Annotation(annotation) => {
                        (ParseErrorKind::RecordPatternAnnotation, annotation.span)
                    }
                    VariableModifier::Final(span) => (ParseErrorKind::InvalidPattern, span),
                };
                return Err(ParseError { kind, span });
            }
            if let Some(span) = type_annotation(&ty) {
                return Err(ParseError {
                    kind: ParseErrorKind::RecordPatternAnnotation,
                    span,
                });
            }
            let mut components = Vec::new();
            if !self.cursor.at(Symbol::CloseParen) {
                components.push(self.nested(Self::component_pattern)?);
                while self.cursor.take(Symbol::Comma).is_some() {
                    components.push(self.nested(Self::component_pattern)?);
                }
            }
            self.cursor.expect(Symbol::CloseParen)?;
            PatternKind::Record { ty, components }
        } else {
            self.cursor
                .check_release(16, "type patterns", self.cursor.span())?;
            let name = self.binding_name()?;
            PatternKind::Binding {
                ty,
                modifiers,
                name,
            }
        };
        Ok(Pattern {
            kind,
            span: self.cursor.spanned(start),
        })
    }
}

pub(super) fn type_annotation(ty: &Type) -> Option<Span> {
    let leading = match &ty.kind {
        TypeKind::Primitive { annotations, .. } => annotations.first().map(|item| item.span),
        TypeKind::Named(segments) => segments.iter().find_map(|segment| {
            segment
                .annotations
                .first()
                .map(|item| item.span)
                .or_else(|| {
                    segment
                        .arguments
                        .iter()
                        .find_map(|argument| match argument {
                            TypeArgument::Reference(ty) => type_annotation(ty),
                            TypeArgument::Wildcard {
                                annotations, bound, ..
                            } => {
                                annotations
                                    .first()
                                    .map(|item| item.span)
                                    .or_else(|| match bound {
                                        Some(
                                            WildcardBound::Extends(ty) | WildcardBound::Super(ty),
                                        ) => type_annotation(ty),
                                        None => None,
                                    })
                            }
                        })
                })
        }),
    };
    leading.or_else(|| {
        ty.dimensions
            .iter()
            .find_map(|dimension| dimension.annotations.first().map(|item| item.span))
    })
}

fn add_type_annotations(
    start: usize,
    ty: &mut Type,
    modifiers: Vec<VariableModifier>,
) -> Result<(), ParseError> {
    let mut prefix = Vec::new();
    for modifier in modifiers {
        match modifier {
            VariableModifier::Annotation(annotation) => prefix.push(annotation),
            VariableModifier::Final(span) => {
                return Err(ParseError {
                    kind: ParseErrorKind::InvalidPattern,
                    span,
                });
            }
        }
    }
    if !prefix.is_empty() {
        let annotations = match &mut ty.kind {
            TypeKind::Named(segments) => &mut segments[0].annotations,
            TypeKind::Primitive { annotations, .. } => annotations,
        };
        prefix.append(annotations);
        *annotations = prefix;
        ty.span.start = start;
    }
    Ok(())
}
