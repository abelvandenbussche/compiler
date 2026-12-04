//! Module containing the `Role` enum and its implementations

use std::str::FromStr;

#[derive(Debug, PartialEq, Eq)]
pub enum Role {
    VariableDeclaration,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RoleAssignment {
    /// The role to which it is assigned
    pub role: Role,
    /// The name of the assigned rule
    pub assigned_rule: String,
}

impl FromStr for Role {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "var_decl:" => Ok(Self::VariableDeclaration),
            _ => Err(format!("Invalid role: ({s})")),
        }
    }
}
