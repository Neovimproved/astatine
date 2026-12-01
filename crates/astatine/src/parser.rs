#![allow(dead_code)]
use std::{
    fmt::{self, Display},
    num::{ParseFloatError, ParseIntError},
    ops::{Deref, DerefMut},
    str::FromStr,
};

use derive_more::{Display, Error, From};
use miette::IntoDiagnostic;

use crate::{
    lexer::Lexer,
    operators::{InfixOperator, PostLhsOp, PrefixOperator},
    span::Span,
    syntax::{Expression, FunctionNode, FunctionParameter, Node, Token, TokenKind, TryAsErr},
};

struct MissingToken(usize);

impl Display for MissingToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 == 0 {
            write!(f, "Expected another token but it was missing")
        } else {
            write!(
                f,
                "Expected at least {} more tokens but they were not found",
                self.0
            )
        }
    }
}

#[derive(Debug, Display, Error, From)]
pub enum ParseError {
    // NOTE: I know it's not technically grammatically correct but shut up
    #[display("Expected {} {}", if let Some(ch) = _0.chars().next() && "aeiou".contains(ch) { "an" } else { "a" }, _0 )]
    InvalidToken(#[error(not(source))] &'static str),

    #[display("{}", MissingToken(*_0))]
    MissingToken(#[error(not(source))] usize),

    ParseIntError(ParseIntError),

    ParseFloatError(ParseFloatError),

    #[display("Parenthesis were not closed")]
    UnclosedParenthesis,
}

impl From<TryAsErr> for ParseError {
    fn from(value: TryAsErr) -> Self {
        Self::InvalidToken(value.tried())
    }
}

#[derive(Debug)]
pub struct Parser {
    tokens: Span<Token>,
}

impl Deref for Parser {
    type Target = Span<Token>;

    fn deref(&self) -> &Self::Target {
        &self.tokens
    }
}

impl DerefMut for Parser {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.tokens
    }
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens: Span::new(tokens.into()),
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Node>, ParseError> {
        let mut nodes = vec![];

        while let Some(token) = self.peek() {
            let node = match token.kind() {
                TokenKind::Define => self.parse_function()?,
                _ => todo!("{self:#?}"),
            };

            nodes.push(node);
        }

        Ok(nodes)
    }

    fn peek_ok(&mut self) -> Result<&Token, ParseError> {
        self.peek().ok_or(ParseError::MissingToken(0))
    }

    fn peek_nth_ok(&mut self, idx: usize) -> Result<&Token, ParseError> {
        self.peek_nth(idx).ok_or(ParseError::MissingToken(idx))
    }

    fn next_ok(&mut self) -> Result<Token, ParseError> {
        self.next().ok_or(ParseError::MissingToken(0))
    }

    fn parse_function(&mut self) -> Result<Node, ParseError> {
        // advance past definition keyword
        self.next();

        let name = self.next_ok()?.try_as_identifier()?.to_string();

        self.next_ok()?.try_as_left_paren()?;

        let mut parameters = vec![];

        // parse args
        loop {
            let tok = self.next_ok()?;

            let param_name = match tok.into_kind() {
                TokenKind::Identifier(ident) => ident,
                TokenKind::RightParen => break,
                _ => {
                    return Err(ParseError::InvalidToken(
                        "right parentheis or next parameter",
                    ));
                }
            };

            self.next_ok()?.try_as_colon()?;
            let arg_type = self.next_ok()?.into_kind().try_into_identifier()?;

            // TODO: figure out borrow
            parameters.push(FunctionParameter::new(param_name, arg_type));

            if let TokenKind::Comma = self.peek_ok()?.kind() {
                self.next();
            }
        }

        self.next_ok()?.try_as_left_curly()?;

        let mut nodes = vec![];

        // parse nodes
        while let Some(node) = self.parse_function_node()? {
            nodes.push(node);
        }

        self.next_ok()?.try_as_right_curly()?;

        Ok(Node::Function {
            name,
            parameters,
            nodes,
        })
    }

    fn parse_function_node(&mut self) -> Result<Option<FunctionNode>, ParseError> {
        // TODO: some lookahead shit for detecting hmm is it a function call or is it assignment
        let node = loop {
            break match self.peek_ok()?.kind() {
                TokenKind::Define => {
                    return Err(ParseError::InvalidToken(
                        "cannot define function inside function",
                    ));
                }
                TokenKind::Identifier(_ident) => match self.peek_nth_ok(1)?.kind() {
                    TokenKind::DivideEquals => todo!(),
                    TokenKind::Equals => todo!(),
                    TokenKind::MinusEquals => todo!(),
                    TokenKind::MultiplyEquals => todo!(),
                    TokenKind::PlusEquals => todo!(),
                    TokenKind::BitwiseAndEquals => todo!(),
                    TokenKind::BitwiseOrEquals => todo!(),
                    TokenKind::BitwiseLeftShiftEquals => todo!(),
                    TokenKind::BitwiseRightShiftEquals => todo!(),
                    TokenKind::BitwiseXorEquals => todo!(),
                    TokenKind::Dot => todo!("Implement fields"),
                    TokenKind::LeftCurly => todo!("Maybe"),
                    TokenKind::LeftParen => self.parse_call_statement()?,
                    TokenKind::LeftSquare => todo!("Implement indexing"),
                    _ => unimplemented!(),
                },
                TokenKind::Let => self.parse_declaration()?,
                TokenKind::Semicolon => {
                    self.next();
                    continue;
                }
                TokenKind::RightCurly => {
                    return Ok(None);
                }

                _ => todo!(),
            };
        };

        Ok(Some(node))
    }

    fn parse_call_statement(&mut self) -> Result<FunctionNode, ParseError> {
        let name = self.next_ok()?.into_kind().try_into_identifier()?;

        // skip left paren
        self.next();

        let mut args = vec![];

        loop {
            let arg = self.parse_expression(0)?;

            match self.next_ok()?.into_kind() {
                TokenKind::Comma => {}
                TokenKind::RightParen => break,
                _ => return Err(ParseError::UnclosedParenthesis),
            }

            args.push(arg);
        }

        Ok(FunctionNode::Call { name, args })
    }

    fn parse_declaration(&mut self) -> Result<FunctionNode, ParseError> {
        // skip declaration keyword
        self.next_ok()?;

        let name = self.next_ok()?.try_as_identifier()?.to_string();

        // skip equals
        self.next_ok()?.try_as_equals()?;

        // pop until semicolon
        let value = self.parse_expression(0)?;

        self.next_ok()?.try_as_semicolon()?;

        Ok(FunctionNode::Declaration {
            name,
            value: Box::new(value),
        })
    }

    fn parse_expression(&mut self, min_binding_power: usize) -> Result<Expression, ParseError> {
        let mut lhs = match self.next_ok()?.into_kind() {
            TokenKind::CharLiteral(ch) => Expression::CharLiteral(ch),
            TokenKind::Float(num) => Expression::FloatLiteral(num.parse()?),
            TokenKind::Identifier(ident) => Expression::Identifier(ident),
            TokenKind::Integer(num) => Expression::IntegerLiteral(num.parse()?),
            TokenKind::LeftParen => {
                let expr = self.parse_expression(0)?;
                self.next_ok()?.try_as_right_paren()?;
                expr
            }
            TokenKind::Minus => {
                let op = PrefixOperator::Negate;
                Expression::PrefixOp {
                    op,
                    expr: Box::new(self.parse_expression(op.binding_power())?),
                }
            }
            TokenKind::RightParen => panic!("Unexpected right paren"),
            TokenKind::Semicolon => panic!("Unexpected semicolon"),
            TokenKind::StringLiteral(lit) => Expression::StringLiteral(lit),
            _ => todo!(),
        };

        loop {
            let op = match self.peek_ok()?.kind() {
                TokenKind::Multiply => PostLhsOp::Infix(InfixOperator::Mul),
                TokenKind::Minus => PostLhsOp::Infix(InfixOperator::Sub),
                TokenKind::Plus => PostLhsOp::Infix(InfixOperator::Add),
                TokenKind::Divide => PostLhsOp::Infix(InfixOperator::Div),
                TokenKind::Comma | TokenKind::RightParen | TokenKind::Semicolon => return Ok(lhs),
                TokenKind::LeftSquare => {
                    let index = self.parse_expression(0)?;
                    self.next_ok()?.try_as_right_square()?;

                    lhs = Expression::Index {
                        target: Box::new(lhs),
                        index: Box::new(index),
                    };

                    continue;
                }
                _ => todo!("{self:#?}"),
            };

            let bp = op.binding_power();

            if bp > min_binding_power {
                self.next();

                lhs = match op {
                    PostLhsOp::Infix(op) => Expression::InfixOp {
                        lhs: Box::new(lhs),
                        op,
                        rhs: Box::new(self.parse_expression(bp)?),
                    },
                    PostLhsOp::Postfix(op) => Expression::PostfixOp {
                        expr: Box::new(lhs),
                        op,
                    },
                };
            } else {
                return Ok(lhs);
            }
        }
    }
}

impl FromStr for Expression {
    type Err = miette::Error;

    fn from_str(s: &str) -> miette::Result<Self> {
        Self::try_from(s.chars().collect::<Vec<char>>())
    }
}

impl TryFrom<Vec<char>> for Expression {
    type Error = miette::Error;

    fn try_from(value: Vec<char>) -> miette::Result<Self> {
        let mut tokens = Lexer::new(value);
        let mut parser = Parser::new(tokens.tokenize().into_diagnostic()?);

        parser.parse_expression(0).into_diagnostic()
    }
}
