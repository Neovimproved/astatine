use std::{fmt::Display, ops::Deref};

use astatine_derive::EnumTry;
use derive_more::Display;
use indexmap::IndexMap;

use crate::operators::{InfixOperator, PostfixOperator, PrefixOperator};

#[derive(Debug)]
pub struct TryAsErr(pub &'static str, pub TokenKind);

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

#[derive(Clone, Debug, Display, EnumTry)]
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

    /// ::
    DoubleColon,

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

    /// struct { ... }
    Struct,
}

impl From<&TokenKind> for TokenKind {
    fn from(value: &TokenKind) -> Self {
        value.clone()
    }
}

impl TokenKind {
    pub fn parse_keyword(keyword: &str) -> Option<Self> {
        let kind = match keyword {
            "def" => Self::Define,
            "if" => Self::If,
            "else" => Self::Else,
            "let" => Self::Let,
            "struct" => Self::Struct,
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
#[allow(dead_code)]
pub struct Type {
    name: String,
}

impl Type {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    #[allow(dead_code)]
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Function {
    pub parameters: Vec<FunctionParameter>,
    pub nodes: Vec<FunctionNode>,
}

#[derive(Debug)]
pub struct Struct {
    pub fields: IndexMap<String, Type>,
}

#[derive(Debug)]
#[allow(dead_code)]
pub enum Node {
    Function(String, Function),

    Struct(String, Struct),
}

#[derive(Debug)]
#[allow(dead_code)]
pub enum FunctionNode {
    Expression(Expression),

    Declaration {
        name: String,
        ty: Type,
        value: Box<Expression>,
    },
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub enum Expression {
    Call {
        target: Box<Expression>,
        args: Vec<Expression>,
    },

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

#[derive(Debug)]
#[allow(dead_code)]
pub struct FunctionParameter {
    name: String,
    ty: Type,
}

impl FunctionParameter {
    pub fn new(name: String, ty: Type) -> Self {
        Self { name, ty }
    }
}

#[cfg(test)]
mod test {
    use derive_more::{From, Neg, PartialEq};

    use super::*;
    use std::{
        ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Not, Shl, Shr, Sub},
        str::FromStr,
    };

    use crate::syntax::Expression;

    #[derive(Clone, Copy, Debug, From, EnumTry, PartialEq, Neg)]
    enum Number {
        Integer(i64),
        Float(f64),
    }

    impl Number {
        fn to_float(self) -> f64 {
            match self {
                Number::Integer(n) => n as f64,
                Number::Float(n) => n,
            }
        }
    }

    impl Add for Number {
        type Output = Number;

        fn add(self, rhs: Self) -> Self::Output {
            if let Number::Integer(a) = self
                && let Number::Integer(b) = rhs
            {
                Number::Integer(a + b)
            } else {
                Number::Float(self.to_float() + rhs.to_float())
            }
        }
    }

    impl Sub for Number {
        type Output = Number;

        fn sub(self, rhs: Self) -> Self::Output {
            if let Number::Integer(a) = self
                && let Number::Integer(b) = rhs
            {
                Number::Integer(a - b)
            } else {
                Number::Float(self.to_float() - rhs.to_float())
            }
        }
    }

    impl Mul for Number {
        type Output = Number;

        fn mul(self, rhs: Self) -> Self::Output {
            if let Number::Integer(a) = self
                && let Number::Integer(b) = rhs
            {
                Number::Integer(a * b)
            } else {
                Number::Float(self.to_float() * rhs.to_float())
            }
        }
    }

    impl Div for Number {
        type Output = Number;

        fn div(self, rhs: Self) -> Self::Output {
            let a = self.to_float();
            let b = rhs.to_float();

            Number::Float(a / b)
        }
    }

    impl Shl for Number {
        type Output = Number;

        fn shl(self, rhs: Self) -> Self::Output {
            Self::Integer(
                self.try_into_integer()
                    .expect("Failed to convert lhs to integer")
                    << rhs
                        .try_into_integer()
                        .expect("Failed to convert rhs to integer"),
            )
        }
    }

    impl Shr for Number {
        type Output = Number;

        fn shr(self, rhs: Self) -> Self::Output {
            Self::Integer(
                self.try_into_integer()
                    .expect("Failed to convert lhs to integer")
                    >> rhs
                        .try_into_integer()
                        .expect("Failed to convert rhs to integer"),
            )
        }
    }

    impl BitAnd for Number {
        type Output = Number;

        fn bitand(self, rhs: Self) -> Self::Output {
            Self::Integer(
                self.try_into_integer()
                    .expect("Failed to convert lhs to integer")
                    & rhs
                        .try_into_integer()
                        .expect("Failed to convert rhs to integer"),
            )
        }
    }

    impl BitXor for Number {
        type Output = Number;

        fn bitxor(self, rhs: Self) -> Self::Output {
            Self::Integer(
                self.try_into_integer()
                    .expect("Failed to convert lhs to integer")
                    ^ rhs
                        .try_into_integer()
                        .expect("Failed to convert rhs to integer"),
            )
        }
    }

    impl BitOr for Number {
        type Output = Number;

        fn bitor(self, rhs: Self) -> Self::Output {
            Self::Integer(
                self.try_into_integer()
                    .expect("Failed to convert lhs to integer")
                    | rhs
                        .try_into_integer()
                        .expect("Failed to convert rhs to integer"),
            )
        }
    }

    impl Not for Number {
        type Output = Number;

        fn not(self) -> Self::Output {
            Self::Integer(
                !self
                    .try_into_integer()
                    .expect("Failed to convert to integer"),
            )
        }
    }

    impl Expression {
        // TODO: give it access to symbols or maybe constant fold early
        fn try_evaluate(self) -> Number {
            match self {
                Expression::Call { .. } => unimplemented!(),
                Expression::CharLiteral(_) => unimplemented!(),
                Expression::FloatLiteral(num) => num.into(),
                Expression::Identifier(_) => unimplemented!(),
                Expression::Index { .. } => unimplemented!(),
                Expression::IntegerLiteral(num) => num.into(),
                Expression::StringLiteral(_) => unimplemented!(),
                Expression::InfixOp { lhs, op, rhs } => {
                    let lhs = lhs.try_evaluate();
                    let rhs = rhs.try_evaluate();

                    match op {
                        InfixOperator::Add => lhs + rhs,
                        InfixOperator::Sub => lhs - rhs,
                        InfixOperator::Mul => lhs * rhs,
                        InfixOperator::Div => lhs / rhs,
                        InfixOperator::BitwiseLeftShift => lhs << rhs,
                        InfixOperator::BitwiseRightShift => lhs >> rhs,
                        InfixOperator::BitwiseAnd => lhs & rhs,
                        InfixOperator::BitwiseXor => lhs ^ rhs,
                        InfixOperator::BitwiseOr => lhs | rhs,
                    }
                }
                Expression::PrefixOp { op, expr } => match op {
                    PrefixOperator::BitwiseNot => !expr.try_evaluate(),
                    PrefixOperator::Deref => unimplemented!(),
                    PrefixOperator::AddressOf => unimplemented!(),
                    PrefixOperator::LogicalNot => unimplemented!(),
                    PrefixOperator::Negate => -expr.try_evaluate(),
                },
                Expression::PostfixOp { .. } => unimplemented!(),
            }
        }
    }

    macro_rules! test_expr {
        ($expr:expr) => {{
            let string = stringify!($expr);
            let expr =
                Expression::from_str(&format!("{string};")).expect("Failed to parse expression");

            assert_eq!(expr.try_evaluate(), Number::Float($expr));
        }};
    }

    #[test]
    fn token_parsing() {
        let expr = Expression::from_str("my_list[1];");

        expr.expect("Failed to parse expression");
    }

    #[test]
    fn expression_evaluation() {
        test_expr!(5.0 * (1.0 + 5.0) / 3.0);
        test_expr!(1.0 + 9.0 / 5.0);
        test_expr!(-6.9 - (7.2 - 1.2 * 8.0));
    }
}
