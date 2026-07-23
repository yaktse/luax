use crate::parser::tokens::Token;

#[derive(Debug, PartialEq)]
pub struct ExprBinary {
    pub lhs: Box<Ast>,
    pub rhs: Box<Ast>,
    pub op: Token,
}

#[derive(Debug, PartialEq)]
pub struct ExprUnary {
    pub e: Box<Ast>,
    pub op: Token,
}

#[derive(Debug, PartialEq)]
pub struct ExprNumber {
    pub n: Token,
}

#[derive(Debug, PartialEq)]
pub struct ExprName {
    pub name: Token,
}

#[derive(Debug, PartialEq)]
pub enum Expr {
    Binary(ExprBinary),
    Unary(ExprUnary),
    Number(ExprNumber),
    True,
    False,
    Nil,
    Dot3,
}

// @Lang: I like how, because of Rust's enum, data is "naturally" getting separated
#[derive(Debug, PartialEq)]
pub enum AstData {
    Expr(Expr),
}

#[derive(Debug, PartialEq)]
pub struct AstPosition {
    line: usize,
    offset: usize,
}

#[derive(Debug, PartialEq)]
pub struct AstMetaData {
    begin: AstPosition,
    end: AstPosition,
}

#[derive(Debug, PartialEq)]
pub struct Ast {
    pub data: AstData,
    // metadata: AstMetaData,
}
