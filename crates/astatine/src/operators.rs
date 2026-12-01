#![allow(dead_code)]
use astatine_derive::PoweredEnum;
use derive_more::TryInto;

#[derive(Debug)]
pub enum PostLhsOp {
    Infix(InfixOperator),
    Postfix(PostfixOperator),
}

impl PostLhsOp {
    pub fn binding_power(&self) -> usize {
        match self {
            PostLhsOp::Infix(infix_operator) => infix_operator.binding_power(),
            PostLhsOp::Postfix(postfix_operator) => postfix_operator.binding_power(),
        }
    }
}

#[derive(Clone, Copy, Debug, PoweredEnum, TryInto)]
pub enum InfixOperator {
    /// a * b
    #[power = 10]
    Mul,

    /// a / b
    #[power = 10]
    Div,

    /// a + b
    #[power = 9]
    Add,

    /// a - b
    #[power = 9]
    Sub,

    /// a << b
    #[power = 7]
    BitwiseLeftShift,

    /// a >> b
    #[power = 7]
    BitwiseRightShift,

    /// a & b
    #[power = 6]
    BitwiseAnd,

    /// a ^ b
    #[power = 5]
    BitwiseXor,

    /// a | b
    #[power = 4]
    BitwiseOr,
}

#[derive(Clone, Copy, Debug, PoweredEnum)]
pub enum PrefixOperator {
    /// ~a
    #[power = 20]
    BitwiseNot,

    /// *a
    #[power = 20]
    Deref,

    /// &a
    #[power = 20]
    AddressOf,

    /// !a
    #[power = 20]
    LogicalNot,

    /// -a
    #[power = 20]
    Negate,
}

#[derive(Clone, Copy, Debug, PoweredEnum)]
pub enum PostfixOperator {
    /// f(x, y)
    #[power = 21]
    Call,

    /// foo.bar
    #[power = 21]
    Dot,

    /// arr[idx]
    #[power = 21]
    Index,
}

#[cfg(test)]
mod test {
    use crate::operators::InfixOperator;

    #[test]
    fn name() {
        let op = InfixOperator::Add;

        assert_eq!(op.binding_power(), 9);
    }
}
