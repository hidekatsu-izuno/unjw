//! Executable Java syntax. Statements and expressions in a body share an arena.

mod constructor;
mod control;
mod local;

use super::{
    ArrayDimension, Keyword, Name, ParseError, ParseErrorKind, Span, Symbol, Type, TypeDeclaration,
    TypeDeclarationKind,
    cursor::Parser,
    expression::{
        BindingType, BodyNodes, BodyParser, ExprId, ExprKind, Expression, SwitchArm,
        VariableModifier,
    },
};
use crate::java::compiler::TokenKind;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StmtId(pub(super) usize);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StatementTree {
    nodes: BodyNodes,
    pub root: StmtId,
}

impl StatementTree {
    pub(in crate::java::compiler) fn statements(&self) -> &[Statement] {
        &self.nodes.statements
    }

    pub(in crate::java::compiler) fn expressions(&self) -> &[Expression] {
        self.nodes.expressions()
    }

    pub fn get(&self, id: StmtId) -> &Statement {
        self.nodes.statement(id)
    }

    pub fn expression(&self, id: ExprId) -> &Expression {
        self.nodes.expression(id)
    }

    pub(in crate::java::compiler) fn local_types(&self) -> Vec<(&TypeDeclaration, usize)> {
        self.nodes.local_types()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Statement {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StmtKind {
    Block(Vec<StmtId>),
    Empty,
    Local(LocalDeclaration),
    LocalType(TypeDeclaration),
    Labeled {
        label: Name,
        body: StmtId,
    },
    Expression(ExprId),
    If {
        condition: ExprId,
        then_branch: StmtId,
        else_branch: Option<StmtId>,
    },
    While {
        condition: ExprId,
        body: StmtId,
    },
    DoWhile {
        body: StmtId,
        condition: ExprId,
    },
    For {
        initializer: ForInitializer,
        condition: Option<ExprId>,
        update: Vec<ExprId>,
        body: StmtId,
    },
    ForEach {
        variable: LocalDeclaration,
        iterable: ExprId,
        body: StmtId,
    },
    Switch {
        selector: ExprId,
        arms: Vec<SwitchArm>,
    },
    Try {
        resources: Vec<Resource>,
        body: StmtId,
        catches: Vec<Catch>,
        finally: Option<StmtId>,
    },
    Synchronized {
        monitor: ExprId,
        body: StmtId,
    },
    Assert {
        condition: ExprId,
        detail: Option<ExprId>,
    },
    Break(Option<Name>),
    Continue(Option<Name>),
    Return(Option<ExprId>),
    Throw(ExprId),
    Yield(ExprId),
    ConstructorInvocation {
        target: ConstructorTarget,
        qualifier: Option<ExprId>,
        type_arguments: Vec<Type>,
        arguments: Vec<ExprId>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConstructorTarget {
    This,
    Super,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalDeclaration {
    pub modifiers: Vec<VariableModifier>,
    pub ty: BindingType,
    pub declarators: Vec<VariableDeclarator>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VariableDeclarator {
    /// An unnamed variable has no name.
    pub name: Option<Name>,
    pub dimensions: Vec<ArrayDimension>,
    pub initializer: Option<ExprId>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForInitializer {
    Empty,
    Declaration(LocalDeclaration),
    Expressions(Vec<ExprId>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Resource {
    Declaration(LocalDeclaration),
    Access(ExprId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Catch {
    pub modifiers: Vec<VariableModifier>,
    pub types: Vec<Type>,
    pub name: Option<Name>,
    pub body: StmtId,
    pub span: Span,
}

pub(super) fn parse(cursor: &mut Parser<'_>) -> Result<StatementTree, ParseError> {
    parse_body(cursor, false)
}

pub(super) fn parse_constructor(cursor: &mut Parser<'_>) -> Result<StatementTree, ParseError> {
    parse_body(cursor, true)
}

fn parse_body(cursor: &mut Parser<'_>, constructor: bool) -> Result<StatementTree, ParseError> {
    let mut parser = BodyParser::new(cursor);
    let root = parser.nested_statement(|parser| parser.block_inner(constructor))?;
    Ok(StatementTree {
        nodes: parser.nodes,
        root,
    })
}

impl BodyParser<'_, '_> {
    fn add_statement(&mut self, start: usize, kind: StmtKind) -> StmtId {
        let id = StmtId(self.nodes.statements.len());
        self.nodes.statements.push(Statement {
            kind,
            span: self.cursor.spanned(start),
        });
        id
    }

    fn nested_statement<T>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> Result<T, ParseError>,
    ) -> Result<T, ParseError> {
        if self.cursor.nesting == super::MAX_SYNTAX_NESTING {
            return Err(self.cursor.error(ParseErrorKind::StatementNestingTooDeep));
        }
        self.cursor.nesting += 1;
        let result = parse(self);
        self.cursor.nesting -= 1;
        result
    }

    pub(super) fn block(&mut self) -> Result<StmtId, ParseError> {
        self.nested_statement(|parser| parser.block_inner(false))
    }

    fn block_inner(&mut self, constructor: bool) -> Result<StmtId, ParseError> {
        let start = self.cursor.expect(Symbol::OpenBrace)?.start;
        let mut statements = Vec::new();
        let mut invoked = false;
        while !self.cursor.at(Symbol::CloseBrace) {
            if self.cursor.at_end() {
                return Err(self
                    .cursor
                    .error(ParseErrorKind::ExpectedSymbol(Symbol::CloseBrace)));
            }
            let span = self.cursor.span();
            if constructor && let Some(invocation) = self.constructor_invocation()? {
                if invoked {
                    return Err(ParseError {
                        kind: ParseErrorKind::InvalidConstructorInvocation,
                        span,
                    });
                }
                if !statements.is_empty() {
                    self.cursor.check_release(
                        25,
                        "statements before a constructor invocation",
                        span,
                    )?;
                }
                invoked = true;
                statements.push(self.add_statement(span.start, invocation));
            } else {
                statements.push(self.block_statement()?);
            }
        }
        self.cursor.bump();
        Ok(self.add_statement(start, StmtKind::Block(statements)))
    }

    pub(super) fn block_statement(&mut self) -> Result<StmtId, ParseError> {
        let start = self.cursor.offset();
        if self.cursor.at_local_type() {
            let declaration = self.cursor.type_declaration(Vec::new())?;
            match declaration.kind {
                TypeDeclarationKind::Enum { .. } => {
                    self.cursor.check_release(
                        16,
                        "local enum declarations",
                        declaration.name.span,
                    )?;
                }
                TypeDeclarationKind::Interface { .. } => {
                    self.cursor.check_release(
                        16,
                        "local interface declarations",
                        declaration.name.span,
                    )?;
                }
                TypeDeclarationKind::AnnotationInterface => {
                    return Err(ParseError {
                        kind: ParseErrorKind::InvalidLocalAnnotationInterface,
                        span: declaration.keyword_span,
                    });
                }
                _ => {}
            }
            return Ok(self.add_statement(start, StmtKind::LocalType(declaration)));
        }
        if let Some(head) = self.local_head()? {
            let declaration = self.local_declaration(head)?;
            self.cursor.expect(Symbol::Semicolon)?;
            return Ok(self.add_statement(start, StmtKind::Local(declaration)));
        }
        self.statement()
    }

    fn statement(&mut self) -> Result<StmtId, ParseError> {
        self.nested_statement(Self::statement_inner)
    }

    fn statement_inner(&mut self) -> Result<StmtId, ParseError> {
        let start = self.cursor.offset();
        let kind = match self.cursor.current().kind {
            TokenKind::Symbol(Symbol::OpenBrace) => return self.block_inner(false),
            TokenKind::Symbol(Symbol::Semicolon) => {
                self.cursor.bump();
                StmtKind::Empty
            }
            TokenKind::Keyword(Keyword::If) => {
                self.cursor.bump();
                let condition = self.parenthesized_expression()?;
                let then_branch = self.statement()?;
                let else_branch = if self.cursor.take_keyword(Keyword::Else).is_some() {
                    Some(self.statement()?)
                } else {
                    None
                };
                StmtKind::If {
                    condition,
                    then_branch,
                    else_branch,
                }
            }
            TokenKind::Keyword(Keyword::While) => {
                self.cursor.bump();
                let condition = self.parenthesized_expression()?;
                let body = self.statement()?;
                StmtKind::While { condition, body }
            }
            TokenKind::Keyword(Keyword::Do) => {
                self.cursor.bump();
                let body = self.statement()?;
                self.cursor.expect_keyword(Keyword::While)?;
                let condition = self.parenthesized_expression()?;
                self.cursor.expect(Symbol::Semicolon)?;
                StmtKind::DoWhile { body, condition }
            }
            TokenKind::Keyword(Keyword::For) => {
                self.cursor.bump();
                self.for_statement()?
            }
            TokenKind::Keyword(Keyword::Switch) => {
                self.cursor.bump();
                let (selector, arms) = self.switch_parts(false)?;
                StmtKind::Switch { selector, arms }
            }
            TokenKind::Keyword(Keyword::Try) => {
                self.cursor.bump();
                self.try_statement()?
            }
            TokenKind::Keyword(Keyword::Synchronized) => {
                self.cursor.bump();
                let monitor = self.parenthesized_expression()?;
                let body = self.block()?;
                StmtKind::Synchronized { monitor, body }
            }
            TokenKind::Keyword(Keyword::Assert) => {
                self.cursor.bump();
                let condition = self.expression()?;
                let detail = if self.cursor.take(Symbol::Colon).is_some() {
                    Some(self.expression()?)
                } else {
                    None
                };
                self.cursor.expect(Symbol::Semicolon)?;
                StmtKind::Assert { condition, detail }
            }
            TokenKind::Keyword(Keyword::Break | Keyword::Continue) => {
                let breaks = self.cursor.at_keyword(Keyword::Break);
                self.cursor.bump();
                let label = if self.cursor.at(Symbol::Semicolon) {
                    None
                } else {
                    Some(self.cursor.name()?)
                };
                self.cursor.expect(Symbol::Semicolon)?;
                if breaks {
                    StmtKind::Break(label)
                } else {
                    StmtKind::Continue(label)
                }
            }
            TokenKind::Keyword(Keyword::Return) => {
                self.cursor.bump();
                let value = if self.cursor.at(Symbol::Semicolon) {
                    None
                } else {
                    Some(self.expression()?)
                };
                self.cursor.expect(Symbol::Semicolon)?;
                StmtKind::Return(value)
            }
            TokenKind::Keyword(Keyword::Throw) => {
                self.cursor.bump();
                let value = self.expression()?;
                self.cursor.expect(Symbol::Semicolon)?;
                StmtKind::Throw(value)
            }
            TokenKind::Identifier(_) | TokenKind::Underscore
                if self
                    .cursor
                    .lookahead(1)
                    .is_some_and(|token| token.kind == TokenKind::Symbol(Symbol::Colon)) =>
            {
                let label = self.cursor.name()?;
                self.cursor.expect(Symbol::Colon)?;
                let body = self.statement()?;
                StmtKind::Labeled { label, body }
            }
            _ if self.at_yield_statement() => {
                self.cursor.bump();
                let value = self.expression()?;
                self.cursor.expect(Symbol::Semicolon)?;
                StmtKind::Yield(value)
            }
            TokenKind::End => return Err(self.cursor.error(ParseErrorKind::ExpectedStatement)),
            _ => {
                let expression = self.statement_expression()?;
                self.cursor.expect(Symbol::Semicolon)?;
                StmtKind::Expression(expression)
            }
        };
        Ok(self.add_statement(start, kind))
    }

    pub(super) fn parenthesized_expression(&mut self) -> Result<ExprId, ParseError> {
        self.cursor.expect(Symbol::OpenParen)?;
        let expression = self.expression()?;
        self.cursor.expect(Symbol::CloseParen)?;
        Ok(expression)
    }

    pub(super) fn statement_expression(&mut self) -> Result<ExprId, ParseError> {
        let id = self.expression()?;
        let expression = self.node(id);
        if matches!(
            expression.kind,
            ExprKind::Assign { .. }
                | ExprKind::Call { .. }
                | ExprKind::NewObject { .. }
                | ExprKind::Prefix {
                    operator: Symbol::Increment | Symbol::Decrement,
                    ..
                }
                | ExprKind::Postfix {
                    operator: Symbol::Increment | Symbol::Decrement,
                    ..
                }
        ) {
            Ok(id)
        } else {
            Err(ParseError {
                kind: ParseErrorKind::StatementExpressionRequired,
                span: expression.span,
            })
        }
    }

    fn at_yield_statement(&self) -> bool {
        if self.cursor.release() < 14 || !self.cursor.at_word("yield") {
            return false;
        }
        let Some(next) = self.cursor.lookahead(1) else {
            return false;
        };
        match next.kind {
            TokenKind::Symbol(Symbol::OpenParen) => self.yield_parenthesized(),
            TokenKind::Symbol(Symbol::Increment | Symbol::Decrement) => self
                .cursor
                .lookahead(2)
                .is_some_and(|token| token.kind != TokenKind::Symbol(Symbol::Semicolon)),
            TokenKind::Symbol(
                Symbol::Plus | Symbol::Minus | Symbol::Not | Symbol::Complement | Symbol::Semicolon,
            )
            | TokenKind::Keyword(
                Keyword::New
                | Keyword::This
                | Keyword::Super
                | Keyword::Switch
                | Keyword::Boolean
                | Keyword::Byte
                | Keyword::Short
                | Keyword::Int
                | Keyword::Long
                | Keyword::Char
                | Keyword::Float
                | Keyword::Double
                | Keyword::Void,
            )
            | TokenKind::Identifier(_)
            | TokenKind::Underscore
            | TokenKind::Number(_)
            | TokenKind::Character(_)
            | TokenKind::String(_)
            | TokenKind::TextBlock(_)
            | TokenKind::Boolean(_)
            | TokenKind::Null => true,
            _ => false,
        }
    }

    fn yield_parenthesized(&self) -> bool {
        // A nonempty parenthesized expression can follow a yield keyword. An
        // empty or comma-separated list belongs to a call, unless it is a lambda.
        let mut depth = 1;
        let mut type_depth: usize = 0;
        let mut comma = false;
        let mut distance = 2;
        while let Some(token) = self.cursor.lookahead(distance) {
            match token.kind {
                TokenKind::Symbol(Symbol::OpenParen) => depth += 1,
                TokenKind::Symbol(Symbol::CloseParen) => {
                    depth -= 1;
                    if depth == 0 {
                        return (distance > 2 && !comma)
                            || self.cursor.lookahead(distance + 1).is_some_and(|token| {
                                token.kind == TokenKind::Symbol(Symbol::Arrow)
                            });
                    }
                }
                TokenKind::Symbol(Symbol::Less) if depth == 1 => type_depth += 1,
                TokenKind::Symbol(Symbol::Greater) if depth == 1 => {
                    type_depth = type_depth.saturating_sub(1)
                }
                TokenKind::Symbol(Symbol::ShiftRight) if depth == 1 => {
                    type_depth = type_depth.saturating_sub(2)
                }
                TokenKind::Symbol(Symbol::UnsignedShiftRight) if depth == 1 => {
                    type_depth = type_depth.saturating_sub(3)
                }
                TokenKind::Symbol(Symbol::Comma) if depth == 1 && type_depth == 0 => comma = true,
                TokenKind::End => break,
                _ => {}
            }
            distance += 1;
        }
        false
    }
}

#[cfg(test)]
mod tests;
