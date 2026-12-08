use derive_more::{Display, Error};
use indexmap::{
    IndexMap,
    map::{RawEntryApiV1, raw_entry_v1::RawEntryMut},
};

use crate::syntax::{Function, Node, Struct};

#[derive(Debug)]
pub struct Analyzer {
    pub functions: IndexMap<String, Function>,
    pub structs: IndexMap<String, Struct>,
}

#[derive(Debug, Display, Error)]
pub enum SemanticError {
    #[display("You have tried to create a function with the same name more than once")]
    DuplicateFunction(#[error(not(source))] String),

    #[display("You have tried to define a struct with the same name more than once")]
    DuplicateStruct(#[error(not(source))] String),
}

impl TryFrom<Vec<Node>> for Analyzer {
    type Error = SemanticError;

    fn try_from(ast: Vec<Node>) -> Result<Self, Self::Error> {
        let mut functions = IndexMap::new();
        let mut structs = IndexMap::new();

        for node in ast {
            match node {
                Node::Function(name, function) => {
                    match functions.raw_entry_mut_v1().from_key(&name) {
                        RawEntryMut::Occupied(_) => {
                            return Err(SemanticError::DuplicateFunction(name));
                        }
                        RawEntryMut::Vacant(raw_vacant_entry_mut) => {
                            raw_vacant_entry_mut.insert(name, function);
                        }
                    }
                }
                Node::Struct(name, fields) => match structs.raw_entry_mut_v1().from_key(&name) {
                    RawEntryMut::Occupied(raw_occupied_entry_mut) => {
                        return Err(SemanticError::DuplicateStruct(name));
                    }
                    RawEntryMut::Vacant(raw_vacant_entry_mut) => {
                        raw_vacant_entry_mut.insert(name, fields);
                    }
                },
            }
        }

        Ok(Self { functions, structs })
    }
}

enum SyntaxNode {
    Function,
}
