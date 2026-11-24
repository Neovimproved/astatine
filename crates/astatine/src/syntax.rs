#![allow(dead_code)]
use std::{fmt::Display, str::FromStr};

use astatine_derive::EnumTryAs;
use derive_more::Display;

use crate::operators::{InfixOperator, PostfixOperator, PrefixOperator};

#[derive(Debug, Display)]
pub enum Keyword {
    Define,
    Let,
}

impl FromStr for Keyword {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let keyword = match s {
            "let" => Self::Let,
            "def" => Self::Define,
            _ => return Err(()),
        };

        Ok(keyword)
    }
}

#[derive(Debug)]
pub struct TryAsErr(&'static str);

impl TryAsErr {
    pub fn tried(&self) -> &'static str {
        self.0
    }
}

impl Display for TryAsErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(ch) = self.0.chars().next()
            && "aeiou".contains(ch)
        {
            write!(f, "Expected an {}", self.0)
        } else {
            write!(f, "Expected a {}", self.0)
        }
    }
}

#[derive(Debug, Display, EnumTryAs)]
#[error(TryAsErr)]
pub enum TokenKind {
    /// \*
    Asterisk,

    /// c
    CharLiteral(char),

    /// :
    Colon,

    /// ,
    Comma,

    /// =
    Equals,

    /// a.b
    Float(String),

    /// foo
    Identifier(String),

    /// a
    Integer(String),

    /// e.g. def
    Keyword(Keyword),

    /// \{
    LeftCurly,

    /// \(
    LeftParen,

    /// \[
    LeftSquare,

    /// \-
    Minus,

    /// \+
    Plus,

    /// \}
    RightCurly,

    /// \)
    RightParen,

    /// \]
    RightSquare,

    /// ;
    Semicolon,

    /// /
    Slash,

    /// "..."
    StringLiteral(String),

    /// \.
    Period,
}

#[derive(Debug)]
pub struct Token {
    kind: TokenKind,
    pos: usize,
}

impl Token {
    pub fn new(kind: TokenKind, pos: usize) -> Self {
        Self { kind, pos }
    }

    pub fn kind(&self) -> &TokenKind {
        &self.kind
    }

    pub fn into_kind(self) -> TokenKind {
        self.kind
    }

    pub fn pos(&self) -> usize {
        self.pos
    }
}

#[derive(Debug)]
pub enum Node {
    Function {
        name: String,
        parameters: Vec<FunctionParameter>,
        nodes: Vec<FunctionNode>,
    },
}

#[derive(Debug)]
pub enum FunctionNode {
    Declaration {
        name: String,
        value: Box<Expression>,
    },
}

#[derive(Debug)]
pub enum Expression {
    CharLiteral(char),

    FloatLiteral(f64),

    Identifier(String),

    IntegerLiteral(i64),

    StringLiteral(String),

    InfixOp {
        lhs: Box<Expression>,
        op: InfixOperator,
        rhs: Box<Expression>,
    },

    PrefixOp {
        op: PrefixOperator,
        expr: Box<Expression>,
    },

    PostfixOp {
        expr: Box<Expression>,
        op: PostfixOperator,
    },

    Index {
        target: Box<Expression>,
        index: Box<Expression>,
    },
}

impl Expression {
    // TODO: give it access to symbols or maybe constant fold early
    pub fn try_evaluate(self) -> f64 {
        match self {
            Expression::CharLiteral(_) => todo!(),
            Expression::FloatLiteral(num) => num,
            Expression::Identifier(_) => todo!(),
            Expression::IntegerLiteral(num) => num as f64,
            Expression::StringLiteral(_) => todo!(),
            Expression::InfixOp { lhs, op, rhs } => {
                let (lhs, rhs) = (lhs.try_evaluate(), rhs.try_evaluate());
                let (lhs_bits, rhs_bits) = (lhs.to_bits(), rhs.to_bits());

                match op {
                    InfixOperator::Add => lhs + rhs,
                    InfixOperator::Sub => lhs - rhs,
                    InfixOperator::Mul => lhs * rhs,
                    InfixOperator::Div => lhs / rhs,
                    InfixOperator::BitwiseLShift => (lhs_bits << rhs_bits) as f64,
                    InfixOperator::BitwiseRShift => (lhs_bits >> rhs_bits) as f64,
                    InfixOperator::BitwiseAnd => (lhs_bits & rhs_bits) as f64,
                    InfixOperator::BitwiseXor => (lhs_bits ^ rhs_bits) as f64,
                    InfixOperator::BitwiseOr => (lhs_bits | rhs_bits) as f64,
                }
            }
            Expression::PrefixOp { op, expr } => match op {
                PrefixOperator::BitwiseNot => !expr.try_evaluate().to_bits() as f64,
                PrefixOperator::Deref => todo!(),
                PrefixOperator::AddressOf => todo!(),
                PrefixOperator::LogicalNot => todo!(),
                PrefixOperator::Negate => -expr.try_evaluate(),
            },
            Expression::PostfixOp { expr: _, op: _ } => todo!(),
        }
    }
}

#[derive(Debug)]
pub struct FunctionParameter {
    name: String,
    ty: String,
}

impl FunctionParameter {
    pub fn new(name: String, ty: String) -> Self {
        Self { name, ty }
    }
}

#[cfg(test)]
mod test {
    use std::str::FromStr;

    use crate::syntax::Expression;

    macro_rules! test_expr {
        ($expr:expr) => {{
            let string = stringify!($expr);
            let expr =
                Expression::from_str(&format!("{string};")).expect("Failed to parse expression");

            assert_eq!(expr.try_evaluate(), ($expr));
        }};
    }

    #[test]
    fn token_parsing() {
        let expr = Expression::from_str("my_list[1]");
    }

    #[test]
    fn expression_evaluation() {
        test_expr!(5.0 * (1.0 + 5.0) / 3.0);
        test_expr!(1.0 + 9.0 / 5.0);
        test_expr!(-6.9 - (7.2 - 1.2 * 8.0));
    }
}
