use crate::{
    common::{TypedValue, role::RoleAssignment},
    grammar::types::RuleMap,
};

/// The node types that are used to generate an AST of the input source code
enum TreeNode {
    VariableDeclaration { ident: String, value: TypedValue },
}

/// A block of multiple "statements" which are `TreeNode`'s
struct BlockStatement {
    statements: Vec<TreeNode>,
}

pub struct TreeBuilder {
    rules: RuleMap,
    roles: Vec<RoleAssignment>,
    root: BlockStatement,
}

impl TreeBuilder {
    /// Create a new `TreeBuilder` instance
    pub fn new(rules: RuleMap, roles: Vec<RoleAssignment>) -> Self {
        Self {
            rules,
            roles,
            root: BlockStatement { statements: vec![] },
        }
    }

    /// Builds the syntax tree
    pub fn build(&mut self) {}
}

#[cfg(test)]
mod tests {}
