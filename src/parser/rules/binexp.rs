use crate::parser::rules::rule::*;
use crate::parser::ast::{Ast, AstData, Expr, ExprBinary};
use crate::parser::tokens::*;
use crate::parser::traits::ParseCtx;

pub struct BinExp;

impl BinExp {
    pub fn parse(&self, ctx: &mut impl ParseCtx, outer_prec: OperatorPrecedence) -> Box<Ast> {
        let mut primary_exp_rule = PrimaryExp{};
        let mut lhs = primary_exp_rule.parse(ctx);

        while !ctx.is_over() {
            let op = ctx.cur().clone();
            let inner_prec = token_to_precedence(&op);

            // Don't bind lhs to this operator, as "outer" have more precedence
            if inner_prec < outer_prec {
                break;
            }

            ctx.advance();
            let rhs = Self::parse(&Self, ctx, inner_prec);
            lhs = Box::new(
                Ast {
                    data: AstData::Expr(
                        Expr::Binary(ExprBinary { lhs, rhs, op }))
                }
            );
        }

        return lhs;
    }
}

#[derive(PartialEq, PartialOrd, Debug)]
pub enum OperatorPrecedence {
    Invalid = -1, // @Note: Pratt parser, will just stop on invalid token
    Lowest = 1,
    Or = 2,
    And = 3,
    Relational = 4,
    BitwiseOr = 5,
    BitwiseNot = 6,
    BitwiseAnd = 7,
    BitwiseShift = 8,
    Dots = 9,
    Sum = 10,
    Product = 11,
    Unary = 12,
    Xor = 13,
    Highest = 14,
}

fn token_to_precedence(t: &Token) -> OperatorPrecedence {
    match t.data {
        TokenData::Symbol(SymbolKind::Plus) => OperatorPrecedence::Sum,
        TokenData::Symbol(SymbolKind::Minus) => OperatorPrecedence::Sum,
        TokenData::Symbol(SymbolKind::Mul) => OperatorPrecedence::Sum,
        TokenData::Symbol(SymbolKind::Divide) => OperatorPrecedence::Product,
        TokenData::Symbol(SymbolKind::DoubleEq) => OperatorPrecedence::Relational,
        TokenData::Symbol(SymbolKind::LessEq) => OperatorPrecedence::Relational,
        TokenData::Symbol(SymbolKind::GtEq) => OperatorPrecedence::Relational,
        TokenData::Symbol(SymbolKind::Less) => OperatorPrecedence::Relational,
        TokenData::Symbol(SymbolKind::Gt) => OperatorPrecedence::Relational,
        _ => OperatorPrecedence::Invalid,
    }
}

#[cfg(test)]
mod tests {
    use super::{BinExp, OperatorPrecedence};

    use crate::parser::ast::{
        Ast, AstData, Expr, ExprBinary, ExprNumber,
    };
    use crate::parser::readers::StrReader;
    use crate::parser::tokens::{
        ConstKind, SymbolKind, Token, TokenData, TokenMetaData,
    };
    use crate::parser::traits::ParseCtx;
    use crate::parser::traits::parse_ctx::TokenReader;

    #[test]
    fn test_basic() {
        let mut p = StrReader::new("2+2*3");
        let mut p_ctx = p.get_ctx();

        let rule = BinExp {};
        let ast = rule.parse(&mut p_ctx, OperatorPrecedence::Lowest);

        let mul_exp = Ast {
            data: AstData::Expr(
                Expr::Binary(ExprBinary {
                    lhs: Box::new(Ast {
                        data: AstData::Expr(
                            Expr::Number(ExprNumber {
                                n: Token {
                                    data: TokenData::Const(ConstKind::Number(2)),
                                    m_data: TokenMetaData {
                                        line: 0,
                                        st: 2,
                                        en: 2,
                                    },
                                },
                            }),
                        ),
                    }),
                    rhs: Box::new(Ast {
                        data: AstData::Expr(
                            Expr::Number(ExprNumber {
                                n: Token {
                                    data: TokenData::Const(ConstKind::Number(3)),
                                    m_data: TokenMetaData {
                                        line: 0,
                                        st: 4,
                                        en: 4,
                                    },
                                },
                            }),
                        ),
                    }),
                    op: Token {
                        data: TokenData::Symbol(SymbolKind::Mul),
                        m_data: TokenMetaData {
                            line: 0,
                            st: 3,
                            en: 3,
                        },
                    },
                }),
            ),
        };

        let expected = Ast {
            data: AstData::Expr(
                Expr::Binary(ExprBinary {
                    lhs: Box::new(Ast {
                        data: AstData::Expr(
                            Expr::Number(ExprNumber {
                                n: Token {
                                    data: TokenData::Const(ConstKind::Number(2)),
                                    m_data: TokenMetaData {
                                        line: 0,
                                        st: 0,
                                        en: 0,
                                    },
                                },
                            }),
                        ),
                    }),
                    rhs: Box::new(mul_exp),
                    op: Token {
                        data: TokenData::Symbol(SymbolKind::Plus),
                        m_data: TokenMetaData {
                            line: 0,
                            st: 1,
                            en: 1,
                        },
                    },
                }),
            ),
        };

        assert_eq!(*ast, expected);
    }
}
