//! Module containing the `Role` enum and its implementations

use crate::{common::FundamentalType, grammar::types::GrammarNode};

#[derive(Debug, PartialEq, Eq)]
pub enum Role {
    VariableDeclaration {
        identifier: GrammarNode,
        value: FundamentalType,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct RoleAssignment {
    /// The role to which it is assigned
    pub role: Role,
    /// The name of the assigned rule
    pub assigned_rule: String,
}
