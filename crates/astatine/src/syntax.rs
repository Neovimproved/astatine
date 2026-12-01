#![allow(dead_code)]
use std::{fmt::Display, ops::Deref};

use astatine_derive::EnumTry;
use derive_more::Display;

use crate::operators::{InfixOperator, PostfixOperator, PrefixOperator};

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

#[derive(Debug, Display, EnumTry)]
#[error(TryAsErr)]
pub enum TokenKind {
    /// let foo: int = 1;
    Identifier(String),

    // Arithmetic
    /// /
    Divide,

    /// \/=
    DivideEquals,

    /// a = b
    Equals,

    /// \-
    Minus,

    /// \-=
    MinusEquals,

    // \*
    Multiply,

    // \*=
    MultiplyEquals,

    /// \+
    Plus,

    /// \+=
    PlusEquals,

    // Boolean
    LogicalAnd,

    LogicalNot,

    LogicalOr,

    // Bitwise
    BitwiseAnd,

    BitwiseAndEquals,

    BitwiseOr,

    BitwiseOrEquals,

    BitwiseLeftShift,

    BitwiseLeftShiftEquals,

    BitwiseRightShift,

    BitwiseRightShiftEquals,

    BitwiseXor,

    BitwiseXorEquals,

    // Literals
    /// 'c'
    CharLiteral(char),

    /// 6.7
    Float(String),

    /// 3
    Integer(String),

    /// "Hello, world!"
    StringLiteral(String),

    // Punctuation
    /// :
    Colon,

    /// ,
    Comma,

    /// \.
    Dot,

    /// \{
    LeftCurly,

    /// \(
    LeftParen,

    /// \[
    LeftSquare,

    /// \}
    RightCurly,

    /// \)
    RightParen,

    /// \]
    RightSquare,

    /// ;
    Semicolon,

    // Keywords
    /// define a function
    Define,

    // if condition { ... }
    If,

    // else { ... }
    Else,

    /// let
    Let,
}

impl TokenKind {
    pub fn parse_keyword(keyword: &str) -> Option<Self> {
        let kind = match keyword {
            "def" => Self::Define,
            "if" => Self::If,
            "else" => Self::Else,
            "let" => Self::Let,
            _ => return None,
        };

        Some(kind)
    }

    pub fn parse_operator(operator: &str) -> Option<Self> {
        let kind = match operator {
            "/" => TokenKind::Divide,
            "/=" => TokenKind::DivideEquals,
            "=" => TokenKind::Equals,
            "-" => TokenKind::Minus,
            "-=" => TokenKind::MinusEquals,
            "*" => TokenKind::Multiply,
            "*=" => TokenKind::MultiplyEquals,
            "+" => TokenKind::Plus,
            "+=" => TokenKind::PlusEquals,

            "&&" => TokenKind::LogicalAnd,
            "!" => TokenKind::LogicalNot,
            "||" => TokenKind::LogicalOr,

            "&" => TokenKind::BitwiseAnd,
            "&=" => TokenKind::BitwiseAndEquals,
            "|" => TokenKind::BitwiseOr,
            "|=" => TokenKind::BitwiseOrEquals,
            "<<" => TokenKind::BitwiseLeftShift,
            "<<=" => TokenKind::BitwiseLeftShiftEquals,
            ">>" => TokenKind::BitwiseRightShift,
            ">>=" => TokenKind::BitwiseRightShiftEquals,
            "^" => TokenKind::BitwiseXor,
            "^=" => TokenKind::BitwiseXorEquals,

            _ => return None,
        };

        Some(kind)
    }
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

impl Deref for Token {
    type Target = TokenKind;

    fn deref(&self) -> &Self::Target {
        &self.kind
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
    Call {
        name: String,
        args: Vec<Expression>,
    },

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

    Index {
        target: Box<Expression>,
        index: Box<Expression>,
    },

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
}

impl Expression {
    // TODO: give it access to symbols or maybe constant fold early
    pub fn try_evaluate(self) -> f64 {
        match self {
            Expression::CharLiteral(_) => unimplemented!(),
            Expression::FloatLiteral(num) => num,
            Expression::Identifier(_) => unimplemented!(),
            Expression::Index { .. } => unimplemented!(),
            Expression::IntegerLiteral(num) => num as f64,
            Expression::StringLiteral(_) => unimplemented!(),
            Expression::InfixOp { lhs, op, rhs } => {
                let (lhs, rhs) = (lhs.try_evaluate(), rhs.try_evaluate());
                let (lhs_bits, rhs_bits) = (lhs.to_bits(), rhs.to_bits());

                match op {
                    InfixOperator::Add => lhs + rhs,
                    InfixOperator::Sub => lhs - rhs,
                    InfixOperator::Mul => lhs * rhs,
                    InfixOperator::Div => lhs / rhs,
                    InfixOperator::BitwiseLeftShift => (lhs_bits << rhs_bits) as f64,
                    InfixOperator::BitwiseRightShift => (lhs_bits >> rhs_bits) as f64,
                    InfixOperator::BitwiseAnd => (lhs_bits & rhs_bits) as f64,
                    InfixOperator::BitwiseXor => (lhs_bits ^ rhs_bits) as f64,
                    InfixOperator::BitwiseOr => (lhs_bits | rhs_bits) as f64,
                }
            }
            Expression::PrefixOp { op, expr } => match op {
                PrefixOperator::BitwiseNot => !expr.try_evaluate().to_bits() as f64,
                PrefixOperator::Deref => unimplemented!(),
                PrefixOperator::AddressOf => unimplemented!(),
                PrefixOperator::LogicalNot => unimplemented!(),
                PrefixOperator::Negate => -expr.try_evaluate(),
            },
            Expression::PostfixOp { .. } => unimplemented!(),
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

        expr.expect("Failed to parse expression");
    }

    #[test]
    fn expression_evaluation() {
        test_expr!(5.0 * (1.0 + 5.0) / 3.0);
        test_expr!(1.0 + 9.0 / 5.0);
        test_expr!(-6.9 - (7.2 - 1.2 * 8.0));
    }
}
