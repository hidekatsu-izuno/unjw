//! Java expression syntax. Child expressions refer to nodes in the same tree.

mod creation;
mod lambda;
mod patterns;
mod primary;
mod switch;

use super::{
    Annotation, ArrayDimension, Name, Span, Symbol, Type, TypeDeclaration, Varargs,
    statement::{Statement, StmtId, StmtKind},
};
use crate::java::compiler::Number;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ExprId(usize);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpressionTree {
    nodes: BodyNodes,
    pub root: ExprId,
}

impl ExpressionTree {
    pub(in crate::java::compiler) fn expressions(&self) -> &[Expression] {
        self.nodes.expressions()
    }

    pub fn get(&self, id: ExprId) -> &Expression {
        self.nodes.expression(id)
    }

    pub fn statement(&self, id: StmtId) -> &Statement {
        self.nodes.statement(id)
    }

    pub(in crate::java::compiler) fn local_types(&self) -> Vec<(&TypeDeclaration, usize)> {
        self.nodes.local_types()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Expression {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExprKind {
    Literal(Literal),
    Name(Name),
    This(Option<ExprId>),
    Super(Option<ExprId>),
    Parenthesized(ExprId),
    Prefix {
        operator: Symbol,
        operand: ExprId,
    },
    Postfix {
        operator: Symbol,
        operand: ExprId,
    },
    Binary {
        operator: Symbol,
        left: ExprId,
        right: ExprId,
    },
    Conditional {
        condition: ExprId,
        then_value: ExprId,
        else_value: ExprId,
    },
    Assign {
        operator: Symbol,
        target: ExprId,
        value: ExprId,
    },
    Cast {
        ty: Type,
        bounds: Vec<Type>,
        operand: ExprId,
    },
    InstanceOf {
        operand: ExprId,
        test: InstanceOf,
    },
    Select {
        receiver: ExprId,
        field: Name,
    },
    Call {
        target: ExprId,
        type_arguments: Vec<Type>,
        arguments: Vec<ExprId>,
    },
    Index {
        array: ExprId,
        index: ExprId,
    },
    ClassLiteral(ClassLiteralType),
    MethodReference {
        qualifier: ReferenceQualifier,
        type_arguments: Vec<Type>,
        member: ReferenceMember,
    },
    NewObject {
        enclosing: Option<ExprId>,
        constructor_type_arguments: Vec<Type>,
        ty: Type,
        arguments: Vec<ExprId>,
        anonymous_body: Option<Box<TypeDeclaration>>,
    },
    NewArray {
        element: Type,
        dimensions: Vec<Dimension>,
        initializer: Option<ExprId>,
    },
    ArrayInitializer(Vec<ExprId>),
    Lambda {
        parameters: Vec<LambdaParameter>,
        body: LambdaBody,
    },
    Switch {
        selector: ExprId,
        arms: Vec<SwitchArm>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwitchArm {
    pub labels: Vec<CaseLabel>,
    pub guard: Option<ExprId>,
    pub body: SwitchBody,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaseLabel {
    Default(Span),
    Null(Span),
    Constant(ExprId),
    Pattern(Pattern),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SwitchBody {
    Expression(ExprId),
    Throw(ExprId),
    Block(StmtId),
    /// Statements between this colon label and the next label or closing brace.
    Statements(Vec<StmtId>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Literal {
    Number(Number),
    Character(u16),
    String(Vec<u16>),
    TextBlock(Vec<u16>),
    Boolean(bool),
    Null,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClassLiteralType {
    Type(Type),
    Void(Span),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReferenceQualifier {
    Expression(ExprId),
    Type(Type),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReferenceMember {
    Method(Name),
    Constructor(Span),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Dimension {
    pub annotations: Vec<Annotation>,
    pub size: Option<ExprId>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InstanceOf {
    Type(Type),
    Pattern(Pattern),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pattern {
    pub kind: PatternKind,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternKind {
    Binding {
        ty: BindingType,
        modifiers: Vec<VariableModifier>,
        name: Option<Name>,
    },
    Record {
        ty: Type,
        components: Vec<Pattern>,
    },
    Unnamed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BindingType {
    Explicit(Type),
    Var(Span),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VariableModifier {
    Annotation(Annotation),
    Final(Span),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LambdaParameter {
    pub modifiers: Vec<VariableModifier>,
    /// An inferred parameter written without a type has no binding type.
    pub ty: Option<BindingType>,
    pub varargs: Option<Varargs>,
    pub name: Option<Name>,
    pub trailing_dimensions: Vec<ArrayDimension>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LambdaBody {
    Expression(ExprId),
    Block(StmtId),
}

use super::{Keyword, ParseError, ParseErrorKind, cursor::Parser};
use crate::java::compiler::TokenKind;

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<ExpressionTree, ParseError> {
    let mut parser = BodyParser::new(parser);
    let root = parser.expression()?;
    Ok(ExpressionTree {
        nodes: parser.nodes,
        root,
    })
}

pub(super) fn parse_initializer(parser: &mut Parser<'_>) -> Result<ExpressionTree, ParseError> {
    if !parser.at(Symbol::OpenBrace) {
        return parse(parser);
    }
    let mut parser = BodyParser::new(parser);
    let root = parser.nested(BodyParser::array_initializer)?;
    Ok(ExpressionTree {
        nodes: parser.nodes,
        root,
    })
}

pub(super) fn parse_conditional(parser: &mut Parser<'_>) -> Result<ExpressionTree, ParseError> {
    let mut parser = BodyParser::new(parser);
    let root = parser.nested(|parser| parser.conditional(false))?;
    Ok(ExpressionTree {
        nodes: parser.nodes,
        root,
    })
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct BodyNodes {
    expressions: Vec<Expression>,
    pub(super) statements: Vec<Statement>,
}

impl BodyNodes {
    pub(super) fn expressions(&self) -> &[Expression] {
        &self.expressions
    }

    pub(super) fn expression(&self, id: ExprId) -> &Expression {
        &self.expressions[id.0]
    }

    pub(super) fn statement(&self, id: StmtId) -> &Statement {
        &self.statements[id.0]
    }

    pub(super) fn local_types(&self) -> Vec<(&TypeDeclaration, usize)> {
        let mut result = Vec::new();
        let mut append = |statements: &[StmtId], end| {
            result.extend(statements.iter().filter_map(|&id| {
                let StmtKind::LocalType(ty) = &self.statement(id).kind else {
                    return None;
                };
                Some((ty, end))
            }));
        };
        let mut switch_arms = Vec::new();
        for statement in &self.statements {
            match &statement.kind {
                StmtKind::Block(statements) => append(statements, statement.span.end),
                StmtKind::Switch { arms, .. } => switch_arms.extend(arms),
                _ => {}
            }
        }
        for expression in &self.expressions {
            if let ExprKind::Switch { arms, .. } = &expression.kind {
                switch_arms.extend(arms);
            }
        }
        for arm in switch_arms {
            if let SwitchBody::Statements(statements) = &arm.body {
                append(statements, arm.span.end);
            }
        }
        result.extend(self.expressions.iter().filter_map(|expression| {
            let ExprKind::NewObject {
                anonymous_body: Some(ty),
                ..
            } = &expression.kind
            else {
                return None;
            };
            Some((ty.as_ref(), ty.span.end))
        }));
        result.sort_by_key(|(ty, _)| ty.span.start);
        result
    }
}

pub(super) struct BodyParser<'a, 'source> {
    pub(super) cursor: &'a mut Parser<'source>,
    pub(super) nodes: BodyNodes,
}

impl<'a, 'source> BodyParser<'a, 'source> {
    pub(super) fn new(cursor: &'a mut Parser<'source>) -> Self {
        Self {
            cursor,
            nodes: BodyNodes::default(),
        }
    }
}

impl BodyParser<'_, '_> {
    fn add(&mut self, start: usize, kind: ExprKind) -> ExprId {
        let id = ExprId(self.nodes.expressions.len());
        self.nodes.expressions.push(Expression {
            kind,
            span: self.cursor.spanned(start),
        });
        id
    }

    pub(super) fn node(&self, id: ExprId) -> &Expression {
        self.nodes.expression(id)
    }

    fn nested<T>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> Result<T, ParseError>,
    ) -> Result<T, ParseError> {
        if self.cursor.nesting == super::MAX_SYNTAX_NESTING {
            return Err(self.cursor.error(ParseErrorKind::ExpressionNestingTooDeep));
        }
        self.cursor.nesting += 1;
        let result = parse(self);
        self.cursor.nesting -= 1;
        result
    }

    pub(super) fn expression(&mut self) -> Result<ExprId, ParseError> {
        self.nested(|parser| parser.assignment(true))
    }

    fn assignment(&mut self, allow_lambda: bool) -> Result<ExprId, ParseError> {
        if allow_lambda && self.lambda_head() {
            return self.lambda();
        }
        let target = self.conditional(allow_lambda)?;
        let Some(operator) = self
            .cursor
            .symbol()
            .filter(|&operator| is_assignment(operator))
        else {
            return Ok(target);
        };
        if !self.assignment_target(target) {
            return Err(ParseError {
                kind: ParseErrorKind::InvalidAssignmentTarget,
                span: self.node(target).span,
            });
        }
        self.cursor.bump();
        let start = self.node(target).span.start;
        let value = self.expression()?;
        Ok(self.add(
            start,
            ExprKind::Assign {
                operator,
                target,
                value,
            },
        ))
    }

    fn assignment_target(&self, mut id: ExprId) -> bool {
        loop {
            match self.node(id).kind {
                ExprKind::Name(_) | ExprKind::Select { .. } | ExprKind::Index { .. } => {
                    return true;
                }
                ExprKind::Parenthesized(inner) => id = inner,
                _ => return false,
            }
        }
    }

    fn conditional(&mut self, allow_lambda: bool) -> Result<ExprId, ParseError> {
        let condition = self.binary(1, allow_lambda)?;
        if self.cursor.take(Symbol::Question).is_none() {
            return Ok(condition);
        }
        let then_value = self.expression()?;
        self.cursor.expect(Symbol::Colon)?;
        let else_value = self.nested(|parser| {
            if allow_lambda && parser.lambda_head() {
                parser.lambda()
            } else {
                parser.conditional(allow_lambda)
            }
        })?;
        let start = self.node(condition).span.start;
        Ok(self.add(
            start,
            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            },
        ))
    }

    fn binary(&mut self, minimum: u8, allow_lambda: bool) -> Result<ExprId, ParseError> {
        let mut left = self.unary(allow_lambda)?;
        loop {
            let start = self.node(left).span.start;
            if minimum <= 7 && self.cursor.take_keyword(Keyword::Instanceof).is_some() {
                let test = self.instance_test()?;
                left = self.add(
                    start,
                    ExprKind::InstanceOf {
                        operand: left,
                        test,
                    },
                );
                continue;
            }
            let Some((operator, precedence)) = self
                .cursor
                .symbol()
                .and_then(|operator| {
                    binary_precedence(operator).map(|precedence| (operator, precedence))
                })
                .filter(|&(_, precedence)| precedence >= minimum)
            else {
                return Ok(left);
            };
            self.cursor.bump();
            let right = self.binary(precedence + 1, allow_lambda)?;
            left = self.add(
                start,
                ExprKind::Binary {
                    operator,
                    left,
                    right,
                },
            );
        }
    }

    fn unary(&mut self, allow_lambda: bool) -> Result<ExprId, ParseError> {
        let start = self.cursor.offset();
        if let Some(
            operator @ (Symbol::Plus
            | Symbol::Minus
            | Symbol::Not
            | Symbol::Complement
            | Symbol::Increment
            | Symbol::Decrement),
        ) = self.cursor.symbol()
        {
            self.cursor.bump();
            let operand = self.nested(|parser| parser.unary(allow_lambda))?;
            return Ok(self.add(start, ExprKind::Prefix { operator, operand }));
        }
        if let Some((ty, bounds)) = self.cast_head() {
            let operand = self.nested(|parser| {
                if allow_lambda && !primitive_scalar(&ty) && parser.lambda_head() {
                    parser.lambda()
                } else {
                    parser.unary(allow_lambda)
                }
            })?;
            return Ok(self.add(
                start,
                ExprKind::Cast {
                    ty,
                    bounds,
                    operand,
                },
            ));
        }
        if let Some(keyword) = self.cursor.take_keyword(Keyword::Switch) {
            self.cursor
                .check_release(14, "switch expressions", keyword)?;
            return self.switch_expression(start);
        }
        let primary = self.primary()?;
        self.postfix(primary)
    }

    fn cast_head(&mut self) -> Option<(Type, Vec<Type>)> {
        if !self.cursor.at(Symbol::OpenParen) {
            return None;
        }
        let mut ahead = self.cursor.clone();
        ahead.bump();
        let ty = ahead.ty().ok()?;
        let primitive = primitive_scalar(&ty);
        let mut bounds = Vec::new();
        while !primitive && ahead.take(Symbol::And).is_some() {
            bounds.push(ahead.named_type().ok()?);
        }
        ahead.take(Symbol::CloseParen)?;
        let starts_operand = token_starts_unary(&ahead, primitive);
        if starts_operand {
            *self.cursor = ahead;
            Some((ty, bounds))
        } else {
            None
        }
    }
}

fn primitive_scalar(ty: &Type) -> bool {
    ty.dimensions.is_empty() && matches!(ty.kind, super::TypeKind::Primitive { .. })
}

fn token_starts_unary(cursor: &Parser<'_>, primitive_cast: bool) -> bool {
    match cursor.current().kind {
        TokenKind::Symbol(Symbol::Plus | Symbol::Minus | Symbol::Increment | Symbol::Decrement) => {
            primitive_cast
        }
        TokenKind::Symbol(Symbol::Less) => {
            let mut ahead = cursor.clone();
            ahead.explicit_type_arguments().is_ok()
                && ahead.name().is_ok()
                && ahead.at(Symbol::OpenParen)
        }
        TokenKind::Symbol(Symbol::OpenParen | Symbol::Not | Symbol::Complement | Symbol::At)
        | TokenKind::Identifier(_)
        | TokenKind::Number(_)
        | TokenKind::Character(_)
        | TokenKind::String(_)
        | TokenKind::TextBlock(_)
        | TokenKind::Boolean(_)
        | TokenKind::Null
        | TokenKind::Keyword(
            Keyword::This
            | Keyword::Super
            | Keyword::New
            | Keyword::Switch
            | Keyword::Void
            | Keyword::Boolean
            | Keyword::Byte
            | Keyword::Short
            | Keyword::Int
            | Keyword::Long
            | Keyword::Char
            | Keyword::Float
            | Keyword::Double,
        ) => true,
        TokenKind::Underscore => cursor.release() == 8,
        _ => false,
    }
}

fn is_assignment(symbol: Symbol) -> bool {
    use Symbol::*;
    matches!(
        symbol,
        Assign
            | AddAssign
            | SubtractAssign
            | MultiplyAssign
            | DivideAssign
            | RemainderAssign
            | ShiftLeftAssign
            | ShiftRightAssign
            | UnsignedShiftRightAssign
            | AndAssign
            | XorAssign
            | OrAssign
    )
}

fn binary_precedence(symbol: Symbol) -> Option<u8> {
    use Symbol::*;
    Some(match symbol {
        OrElse => 1,
        AndThen => 2,
        Or => 3,
        Xor => 4,
        And => 5,
        Equal | NotEqual => 6,
        Less | LessOrEqual | Greater | GreaterOrEqual => 7,
        ShiftLeft | ShiftRight | UnsignedShiftRight => 8,
        Plus | Minus => 9,
        Multiply | Divide | Remainder => 10,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
