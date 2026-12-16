// ==========================================
// AST - Abstract Syntax Tree
// ==========================================

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    String(String),
    Number(String),
    Identifier(String),

    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOperator {
    Add,
    Subtract,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    CreateIntelligence { name: String },

    VariableDeclaration {
        name: String,
        value: Expression,
    },

    Show { value: Expression },
}