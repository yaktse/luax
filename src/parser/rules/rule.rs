use crate::parser::traits::ParseCtx;
use crate::parser::ast::*;
use crate::parser::tokens::*;
use crate::parser::rules::binexp;

pub struct PrimaryExp;
struct UnaryExp;

pub struct Exp;
pub struct Var;

impl PrimaryExp {
    pub fn parse(&self, ctx: &mut impl ParseCtx) -> Box<Ast> {
        let t = ctx.cur().clone();

        match t.data {
            // Parsing literals
            TokenData::Const(ConstKind::Number(_)) => {
                ctx.advance();
                return Box::new(Ast {
                    data: AstData::Expr(Expr::Number(ExprNumber { n: t })),
                });
            }
            TokenData::Keyword(KeywordKind::True) => {
                ctx.advance();
                return Box::new(Ast {
                    data: AstData::Expr(Expr::True)
                });
            }
            TokenData::Keyword(KeywordKind::False) => {
                ctx.advance();
                return Box::new(Ast {
                    data: AstData::Expr(Expr::False)
                });
            }
            TokenData::Keyword(KeywordKind::Nil) => {
                ctx.advance();
                return Box::new(Ast {
                    data: AstData::Expr(Expr::Nil)
                });
            }

            // Parsing unary expression
            TokenData::Symbol(SymbolKind::Minus)
                | TokenData::Symbol(SymbolKind::Hashtag)
                | TokenData::Keyword(KeywordKind::Not) => {
                    let unary_exp_rule = UnaryExp{};
                    return unary_exp_rule.parse(ctx, t.clone());
            }

            _ => {
                todo!("try parsing prefix expr @Todo");
            }
        }
    }
}

impl UnaryExp {
    pub fn parse(&self, ctx: &mut impl ParseCtx, op: Token) -> Box<Ast> {
        let binexp_rule = binexp::BinExp{};
        let e = binexp_rule.parse(ctx, binexp::OperatorPrecedence::Unary);
        ctx.advance();
        return Box::new(Ast {
            data: AstData::Expr(Expr::Unary(
                ExprUnary { e, op })),
        });
    }
}

impl Exp {
}

