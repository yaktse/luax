use crate::parser::rules::rule::*;
use crate::parser::ast::{Ast, AstData, Expr, ExprBinary};
use crate::parser::tokens::*;
use crate::parser::traits::ParseCtx;

/// # With Left Recursion
///
/// Grammar rule for 'prefixexp' is bad form to parse with recursive descent parser as it contains left recursion (indirect, or non-immediate).
/// All rules relevant for removing left-recursion listed below.
///
/// ```text
///     var ::=  Name | prefixexp ‘[’ exp ‘]’ | prefixexp ‘.’ Name 
///     prefixexp ::= var | functioncall | ‘(’ exp ‘)’
///     functioncall ::=  prefixexp args | prefixexp ‘:’ Name args 
/// ```
///
/// # Left recursion eliminated (for top-down parser)
///
/// ```text
///     prefixexp ::= Name prefixexp2 | '(' exp ')' | functioncall
///     prefixexp2 ::=    '[' exp ']' prefixexp2
///                     | ‘.’ Name prefixexp2
///                     | ':' Name args prefixexp2
///                     | args prefixexp2
///                     | EPSILON_MOVE                  NOTE: Empty string, not related to ebnf format
/// ```
pub struct PrefixExp;

impl PrefixExp {
    // pub fn parse(&self, ctx: &mut Parser) -> Box<Ast> {

    // }

    pub fn ok_start(&self, ctx: &mut impl ParseCtx) -> bool {
        match ctx.cur().data {
            TokenData::Symbol(SymbolKind::Lparen)
                | TokenData::Iden(_) => true,
            _ => false, // check with prefixexp2
        }
    }
}

struct PrefixExp2;

impl PrefixExp2 {
    pub fn parse(&self, ctx: &mut impl ParseCtx) {
        match ctx.cur().data {
            TokenData::Symbol(SymbolKind::Dot) => todo!("member lookup"),
            TokenData::Symbol(SymbolKind::Lbracket) => todo!("array lookup"),
            _ => {
                todo!("parse args");
            }
        }
    }
}
