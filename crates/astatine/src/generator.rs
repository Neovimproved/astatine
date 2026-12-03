#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_mut)]

use std::{
    collections::HashMap,
    fmt::{self, Write},
};

use derive_more::{Display, Error, From};
use indexmap::{
    IndexMap,
    map::{RawEntryApiV1, raw_entry_v1::RawEntryMut},
};

use crate::syntax::{Expression, Function, FunctionNode, Node};

#[derive(Debug, Display, Error, From)]
pub enum GenerationError {
    #[from(fmt::Error)]
    #[display("Unknown format error")]
    FmtError,

    #[display("Function appeared twice")]
    DuplicateFunctionName(#[error(not(source))] String),
}

#[derive(Debug)]
pub struct Generator {
    functions: IndexMap<String, Function>,
}

impl Generator {
    pub fn try_new(ast: Vec<Node>) -> Result<Self, GenerationError> {
        let mut functions = IndexMap::new();

        for node in ast {
            match node {
                Node::Function(name, function) => {
                    match functions.raw_entry_mut_v1().from_key(&name) {
                        RawEntryMut::Occupied(_) => {
                            return Err(GenerationError::DuplicateFunctionName(name));
                        }
                        RawEntryMut::Vacant(raw_vacant_entry_mut) => {
                            raw_vacant_entry_mut.insert(name, function);
                        }
                    }
                }
            }
        }

        Ok(Self { functions })
    }

    #[allow(dead_code)]
    pub fn write_expression(
        acc: &mut String,
        expr: &Expression,
        _register: &str,
    ) -> Result<(), GenerationError> {
        match expr {
            Expression::Call { target, args: _ } => match &**target {
                Expression::Call { .. } => todo!("You..."),
                Expression::Identifier(ident) => {
                    writeln!(acc, "call {ident}")?;
                }
                _ => todo!(),
            },
            // Expression::CharLiteral(_) => todo!(),
            // Expression::FloatLiteral(_) => todo!(),
            // Expression::Identifier(_) => todo!(),
            // Expression::Index { target, index } => todo!(),
            // Expression::IntegerLiteral(_) => todo!(),
            // Expression::CharLiteral(_) => todo!(),
            // Expression::FloatLiteral(_) => todo!(),
            // Expression::StringLiteral(_) => todo!(),
            // Expression::InfixOp { lhs, op, rhs } => todo!(),
            // Expression::PrefixOp { op, expr } => todo!(),
            // Expression::PostfixOp { expr, op } => todo!(),
            _ => todo!(),
        };

        Ok(())
    }

    pub fn write_function_body(
        mut acc: impl Write,
        function: &Function,
    ) -> Result<(), GenerationError> {
        let mut stack = Vec::<usize>::new();

        // links to the stack index
        let mut variables = HashMap::<String, usize>::new();

        for node in &function.nodes {
            match node {
                FunctionNode::Expression(expression) => {
                    writeln!(acc, "Hello world")?;
                }
                FunctionNode::Declaration { name, ty, value } => {}
            }
        }

        writeln!(acc, "ret")?;

        Ok(())
    }

    pub fn generate(&mut self) -> Result<String, GenerationError> {
        let mut output = String::new();

        for (name, func) in &self.functions {
            writeln!(output, "{name}:")?;
            Generator::write_function_body(&mut output, func)?;
            writeln!(output, "ret\n")?;
        }

        Ok(output)
    }
}
