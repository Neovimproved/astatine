#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_mut)]

use std::{
    collections::HashMap,
    fmt::{self, Debug, Display, Write},
};

use derive_more::{Display, Error, From};
use indexmap::{IndexMap, map::Entry};

use crate::{
    analyzer::Analyzer,
    syntax::{Expression, Function, FunctionNode},
};

const RODATA_SECTION: &str = "rodata";

#[derive(Debug, Display, Error, From)]
pub enum GenerationError {
    #[from(fmt::Error)]
    #[display("Unknown format error")]
    FmtError,

    #[display("Function appeared twice")]
    DuplicateFunctionName(#[error(not(source))] String),

    #[display("You have tried to declare the struct {_0} twice")]
    DuplicateStructDeclaration(#[error(not(source))] String),
}

#[derive(Debug)]
struct RoDataSection {
    // mapping the string
    symbols: IndexMap<String, String>,
}

enum RoStringState {
    MidString,
    Number,
    None,
}

impl Display for RoDataSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (string, name) in &self.symbols {
            write!(f, "{name} db ")?;

            let mut state = RoStringState::None;

            for ch in string.chars() {
                match ch {
                    '\x00'..='\x1F' => {
                        match state {
                            RoStringState::MidString => write!(f, "\", {}", ch as u8),
                            RoStringState::Number => write!(f, ", {}", ch as u8),
                            RoStringState::None => write!(f, "{}", ch as u8),
                        }?;

                        state = RoStringState::Number;
                    }
                    _ => {
                        match state {
                            RoStringState::MidString => write!(f, "{ch}"),
                            RoStringState::Number => write!(f, ", \"{ch}"),
                            RoStringState::None => write!(f, "\"{ch}"),
                        }?;

                        state = RoStringState::MidString;
                    }
                }
            }

            match state {
                RoStringState::MidString => writeln!(f, "\""),
                RoStringState::Number => writeln!(f),
                RoStringState::None => writeln!(f, "\"\""),
            }?;
        }

        Ok(())
    }
}

#[derive(Debug)]
struct DataSection {}

#[derive(Debug)]
struct BssSection {}

#[derive(Debug)]
struct TextSection {
    accumulator: String,
}

#[derive(Debug)]
pub struct GeneratorState {
    rodata: RoDataSection,
    data: DataSection,
    bss: BssSection,
    text: TextSection,
}

impl GeneratorState {
    pub fn new() -> Self {
        Self {
            rodata: RoDataSection {
                symbols: IndexMap::new(),
            },
            data: DataSection {},
            bss: BssSection {},
            text: TextSection {
                accumulator: String::new(),
            },
        }
    }

    fn get_rodata(&mut self, s: String) -> &str {
        let length = self.rodata.symbols.len();

        match self.rodata.symbols.entry(s) {
            Entry::Occupied(occupied_entry) => occupied_entry.into_mut(),
            Entry::Vacant(vacant_entry) => vacant_entry.insert(format!("string{length}")),
        }
    }

    pub fn write_expression(
        &mut self,
        acc: &mut String,
        expr: &Expression,
        register: &str,
    ) -> Result<(), GenerationError> {
        match expr {
            Expression::Call { target, args: _ } => match &**target {
                Expression::Call { .. } => todo!("You..."),
                Expression::Identifier(ident) => {
                    writeln!(acc, "call {ident}")?;
                    writeln!(acc, "push rax")?;
                }
                _ => todo!(),
            },
            Expression::CharLiteral(ch) => {
                writeln!(acc, "mov rax, {}", *ch as u8)?;
                writeln!(acc, "push rax")?;
            }
            Expression::FloatLiteral(float) => {
                writeln!(acc, "mov {register} {float}")?;
                writeln!(acc, "push {register}")?;
            }
            // Expression::Identifier(_) => todo!(),
            // Expression::Index { target, index } => todo!(),
            Expression::IntegerLiteral(num) => {
                writeln!(acc, "mov rax, {num}")?;
                writeln!(acc, "push rax")?;
            }
            Expression::StringLiteral(s) => {}
            // Expression::InfixOp { lhs, op, rhs } => todo!(),
            // Expression::PrefixOp { op, expr } => todo!(),
            // Expression::PostfixOp { expr, op } => todo!(),
            _ => todo!(),
        };

        Ok(())
    }

    pub fn write_function_body(
        &mut self,
        acc: &mut String,
        function: &Function,
    ) -> Result<(), GenerationError> {
        let mut stack = Vec::<usize>::new();

        // links to the stack index
        let mut variables = IndexMap::<String, usize>::new();

        let mut identifiers = IndexMap::<String, Expression>::new();

        for node in &function.nodes {
            match node {
                FunctionNode::Expression(expression) => {
                    self.write_expression(acc, expression, "rax")?;
                }
                FunctionNode::Declaration { name, ty, value } => {}
            }
        }

        writeln!(acc, "ret")?;

        Ok(())
    }

    pub fn generate(&mut self, analyzer: Analyzer) -> Result<String, GenerationError> {
        let mut text = String::new();
        writeln!(text)?;

        for (name, func) in analyzer.functions {
            writeln!(text, "{name}:")?;
            self.write_function_body(&mut text, &func)?;
            writeln!(text)?;
        }

        writeln!(
            text,
            r#"
global _start:

_start:
call main
mov rdi, rax
mov rax, 60
syscall
            "#
        )?;

        Ok(text)
    }
}

impl Default for GeneratorState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn rodata_test() {
        let data = RoDataSection {
            symbols: IndexMap::from(
                [("Ted\nbundy", "favorite_serial_killer")]
                    .map(|(a, b)| (a.to_string(), b.to_string())),
            ),
        };

        panic!("{data}");
    }
}
