use crate::parser::tokens::Token;

#[derive(Debug)]
pub struct ExprBinary {
    pub lhs: Box<Ast>,
    pub rhs: Box<Ast>,
    pub op: Token,
}

#[derive(Debug)]
pub struct ExprUnary {
    pub e: Box<Ast>,
    pub op: Token,
}

#[derive(Debug)]
pub struct ExprNumber {
    pub n: Token,
}

#[derive(Debug)]
pub struct ExprName {
    pub name: Token,
}

#[derive(Debug)]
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
#[derive(Debug)]
pub enum AstData {
    Expr(Expr),
}

#[derive(Debug)]
pub struct AstPosition {
    line: usize,
    offset: usize,
}

#[derive(Debug)]
pub struct AstMetaData {
    begin: AstPosition,
    end: AstPosition,
}

#[derive(Debug)]
pub struct Ast {
    pub data: AstData,
    // metadata: AstMetaData,
}
