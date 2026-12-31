//! Members of classes, interfaces, records, and enum constant bodies.

mod parameters;

use super::{
    Annotation, AnnotationValue, ArrayDimension, Keyword, Modifier, Name, ParseError,
    ParseErrorKind, Span, Symbol, Type, TypeDeclaration, TypeDeclarationKind, TypeParameter,
    cursor::Parser,
    expression::{self, ExpressionTree},
    statement::{self, StatementTree},
};
use crate::java::compiler::TokenKind;
use std::ops::Range;

pub use parameters::{Parameter, Parameters, ReceiverParameter};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypeBody {
    /// A range in the original tokenization, including the braces.
    pub tokens: Range<usize>,
    pub span: Span,
    /// Present when the source was parsed with member parsing enabled.
    pub members: Option<TypeMembers>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypeMembers {
    pub constants: Vec<EnumConstant>,
    pub declarations: Vec<Member>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnumConstant {
    pub annotations: Vec<Annotation>,
    pub name: Name,
    pub arguments: Option<Vec<ExpressionTree>>,
    pub body: Option<Box<TypeDeclaration>>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Member {
    /// Nested type declarations store their modifiers on the type declaration.
    pub modifiers: Vec<Modifier>,
    pub kind: MemberKind,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MemberKind {
    Empty,
    NestedType(TypeDeclaration),
    Field(FieldDeclaration),
    Method(MethodDeclaration),
    Constructor(ConstructorDeclaration),
    Initializer {
        is_static: bool,
        body: StatementTree,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FieldDeclaration {
    pub ty: Type,
    pub declarators: Vec<FieldDeclarator>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FieldDeclarator {
    pub name: Name,
    pub dimensions: Vec<ArrayDimension>,
    pub initializer: Option<ExpressionTree>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MethodDeclaration {
    pub name: Name,
    pub type_parameters: Vec<TypeParameter>,
    pub result: MethodResult,
    pub parameters: Parameters,
    pub dimensions: Vec<ArrayDimension>,
    pub throws: Vec<Type>,
    pub default: Option<AnnotationValue>,
    pub body: Option<StatementTree>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MethodResult {
    Type(Type),
    Void {
        annotations: Vec<Annotation>,
        span: Span,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstructorDeclaration {
    pub name: Name,
    pub type_parameters: Vec<TypeParameter>,
    /// Compact record constructors take their parameters from the record header.
    pub parameters: Option<Parameters>,
    pub throws: Vec<Type>,
    pub body: StatementTree,
}

#[derive(Clone, Copy)]
pub(super) enum BodyKind<'a> {
    Class(&'a Name),
    Interface,
    Enum(&'a Name),
    Record(&'a Name),
    Annotation,
    Anonymous,
    Compact,
}

impl<'a> BodyKind<'a> {
    fn constructor_name(self) -> Option<&'a Name> {
        match self {
            Self::Class(name) | Self::Enum(name) | Self::Record(name) => Some(name),
            Self::Interface | Self::Annotation | Self::Anonymous | Self::Compact => None,
        }
    }
}

impl Parser<'_> {
    pub(super) fn type_body(&mut self, kind: BodyKind<'_>) -> Result<TypeBody, ParseError> {
        if !self.parse_members {
            let group = self.group(Symbol::OpenBrace, Symbol::CloseBrace)?;
            return Ok(TypeBody {
                tokens: group.tokens,
                span: group.span,
                members: None,
            });
        }
        if self.nesting == super::MAX_SYNTAX_NESTING {
            return Err(self.error(ParseErrorKind::MemberNestingTooDeep));
        }
        self.nesting += 1;
        let body = self.type_body_inner(kind);
        self.nesting -= 1;
        body
    }

    fn type_body_inner(&mut self, kind: BodyKind<'_>) -> Result<TypeBody, ParseError> {
        let first = self.index();
        let start = self.expect(Symbol::OpenBrace)?.start;
        let constants = if matches!(kind, BodyKind::Enum(_)) {
            self.enum_constants()?
        } else {
            Vec::new()
        };
        let mut declarations = Vec::new();
        while !self.at(Symbol::CloseBrace) {
            if self.at_end() {
                return Err(self.error(ParseErrorKind::ExpectedSymbol(Symbol::CloseBrace)));
            }
            let start = self.offset();
            let modifiers = self.modifiers(Vec::new())?;
            declarations.push(self.member(start, modifiers, kind)?);
        }
        self.bump();
        Ok(TypeBody {
            tokens: first..self.index(),
            span: self.spanned(start),
            members: Some(TypeMembers {
                constants,
                declarations,
            }),
        })
    }

    pub(super) fn anonymous_type(&mut self) -> Result<Box<TypeDeclaration>, ParseError> {
        let keyword_span = self.span();
        let body = self.type_body(BodyKind::Anonymous)?;
        Ok(Box::new(TypeDeclaration {
            kind: TypeDeclarationKind::Class {
                superclass: None,
                interfaces: Vec::new(),
            },
            keyword_span,
            modifiers: Vec::new(),
            name: Name {
                text: String::new(),
                span: keyword_span,
            },
            parameters: Vec::new(),
            permits: Vec::new(),
            span: body.span,
            body,
        }))
    }

    fn enum_constants(&mut self) -> Result<Vec<EnumConstant>, ParseError> {
        let mut constants = Vec::new();
        if self.take(Symbol::Comma).is_none() {
            while !self.at(Symbol::CloseBrace) && !self.at(Symbol::Semicolon) {
                let start = self.offset();
                let annotations = self.annotations()?;
                let name = self.name()?;
                let arguments = if self.take(Symbol::OpenParen).is_some() {
                    let arguments = if self.at(Symbol::CloseParen) {
                        Vec::new()
                    } else {
                        self.comma_list(expression::parse)?
                    };
                    self.expect(Symbol::CloseParen)?;
                    Some(arguments)
                } else {
                    None
                };
                let body = if self.at(Symbol::OpenBrace) {
                    Some(self.anonymous_type()?)
                } else {
                    None
                };
                constants.push(EnumConstant {
                    annotations,
                    name,
                    arguments,
                    body,
                    span: self.spanned(start),
                });
                if self.take(Symbol::Comma).is_none() {
                    break;
                }
            }
        }
        if !self.at(Symbol::CloseBrace) {
            self.expect(Symbol::Semicolon)?;
        }
        Ok(constants)
    }

    pub(super) fn member(
        &mut self,
        start: usize,
        mut modifiers: Vec<Modifier>,
        owner: BodyKind<'_>,
    ) -> Result<Member, ParseError> {
        let kind = if modifiers.is_empty() && self.take(Symbol::Semicolon).is_some() {
            MemberKind::Empty
        } else if self.at_type_declaration() {
            let declaration =
                self.type_declaration_with_modifiers(start, std::mem::take(&mut modifiers))?;
            MemberKind::NestedType(declaration)
        } else if self.at(Symbol::OpenBrace) {
            let is_static = matches!(
                modifiers.as_slice(),
                [Modifier::Keyword(Keyword::Static, _)]
            );
            if (!modifiers.is_empty() && !is_static)
                || matches!(
                    owner,
                    BodyKind::Interface | BodyKind::Annotation | BodyKind::Compact
                )
            {
                return Err(self.error(ParseErrorKind::ExpectedMemberDeclaration));
            }
            MemberKind::Initializer {
                is_static,
                body: statement::parse(self)?,
            }
        } else {
            self.field_or_callable(owner, &mut modifiers)?
        };
        if matches!(owner, BodyKind::Interface) && matches!(kind, MemberKind::Method(_)) {
            for modifier in &modifiers {
                if let Modifier::Keyword(Keyword::Private, span) = modifier {
                    self.check_release(9, "private interface methods", *span)?;
                }
            }
        }
        Ok(Member {
            modifiers,
            kind,
            span: self.spanned(start),
        })
    }

    fn field_or_callable(
        &mut self,
        owner: BodyKind<'_>,
        modifiers: &mut Vec<Modifier>,
    ) -> Result<MemberKind, ParseError> {
        let type_parameters = self.type_parameters()?;
        if self.lookahead(1).is_some_and(|token| {
            token.kind == TokenKind::Symbol(Symbol::OpenParen)
                || (matches!(owner, BodyKind::Record(_))
                    && token.kind == TokenKind::Symbol(Symbol::OpenBrace))
        }) && matches!(
            self.current().kind,
            TokenKind::Identifier(_) | TokenKind::Underscore
        ) {
            let name = self.name()?;
            if !owner
                .constructor_name()
                .is_some_and(|owner| owner.text == name.text)
            {
                return Err(ParseError {
                    kind: ParseErrorKind::InvalidConstructorDeclaration,
                    span: name.span,
                });
            }
            let parameters = if matches!(owner, BodyKind::Record(_)) && self.at(Symbol::OpenBrace) {
                if !type_parameters.is_empty() {
                    return Err(ParseError {
                        kind: ParseErrorKind::InvalidConstructorDeclaration,
                        span: name.span,
                    });
                }
                None
            } else {
                Some(self.parameters()?)
            };
            let throws = if parameters.is_some() {
                self.throws_clause()?
            } else {
                Vec::new()
            };
            let body = if parameters.is_some() {
                statement::parse_constructor(self)?
            } else {
                statement::parse(self)?
            };
            return Ok(MemberKind::Constructor(ConstructorDeclaration {
                name,
                type_parameters,
                parameters,
                throws,
                body,
            }));
        }

        let mut ahead = self.clone();
        let annotations = ahead.annotations()?;
        let result = if let Some(span) = ahead.take_keyword(Keyword::Void) {
            *self = ahead;
            MethodResult::Void { annotations, span }
        } else {
            // An annotation between the type parameters and the result
            // can target the method, the return type, or both. Let the
            // binder partition it together with earlier modifiers.
            if !type_parameters.is_empty() && !annotations.is_empty() {
                *self = ahead;
                modifiers.extend(annotations.into_iter().map(Modifier::Annotation));
            }
            MethodResult::Type(self.ty()?)
        };
        let name = self.name()?;
        if self.at(Symbol::OpenParen) {
            return self
                .method(owner, name, type_parameters, result)
                .map(MemberKind::Method);
        }

        let MethodResult::Type(ty) = result else {
            return Err(self.error(ParseErrorKind::ExpectedSymbol(Symbol::OpenParen)));
        };
        if !type_parameters.is_empty() {
            return Err(self.error(ParseErrorKind::ExpectedSymbol(Symbol::OpenParen)));
        }
        let mut declarators = vec![self.field_declarator(name)?];
        while self.take(Symbol::Comma).is_some() {
            let name = self.name()?;
            declarators.push(self.field_declarator(name)?);
        }
        self.expect(Symbol::Semicolon)?;
        Ok(MemberKind::Field(FieldDeclaration { ty, declarators }))
    }

    fn field_declarator(&mut self, name: Name) -> Result<FieldDeclarator, ParseError> {
        let start = name.span.start;
        let dimensions = self.trailing_dimensions()?;
        let initializer = if self.take(Symbol::Assign).is_some() {
            Some(expression::parse_initializer(self)?)
        } else {
            None
        };
        Ok(FieldDeclarator {
            name,
            dimensions,
            initializer,
            span: self.spanned(start),
        })
    }

    fn method(
        &mut self,
        owner: BodyKind<'_>,
        name: Name,
        type_parameters: Vec<TypeParameter>,
        result: MethodResult,
    ) -> Result<MethodDeclaration, ParseError> {
        let parameters = self.parameters()?;
        let dimensions = self.trailing_dimensions()?;
        let throws = self.throws_clause()?;
        let (default, body) = if matches!(owner, BodyKind::Annotation) {
            if !type_parameters.is_empty()
                || !parameters.formals.is_empty()
                || parameters.receiver.is_some()
                || !throws.is_empty()
                || matches!(result, MethodResult::Void { .. })
            {
                return Err(ParseError {
                    kind: ParseErrorKind::InvalidAnnotationElement,
                    span: name.span,
                });
            }
            let default = if self.take_keyword(Keyword::Default).is_some() {
                Some(self.annotation_value()?)
            } else {
                None
            };
            self.expect(Symbol::Semicolon)?;
            (default, None)
        } else if self.take(Symbol::Semicolon).is_some() {
            (None, None)
        } else {
            (None, Some(statement::parse(self)?))
        };
        Ok(MethodDeclaration {
            name,
            type_parameters,
            result,
            parameters,
            dimensions,
            throws,
            default,
            body,
        })
    }

    fn throws_clause(&mut self) -> Result<Vec<Type>, ParseError> {
        if self.take_keyword(Keyword::Throws).is_some() {
            self.comma_list(Self::named_type)
        } else {
            Ok(Vec::new())
        }
    }
}

#[cfg(test)]
mod tests;
