use crate::parser::tokens::Token;

/// Reads and holds relevant data for `TokenIterator/ParseCtx`
pub trait TokenReader {
    type Data;
    fn get_ctx(&self) -> impl ParseCtx;
}

pub trait TokenIteratorState: Clone {}
pub trait TokenIteratorData {}

pub trait TokenIterator {
    fn is_over(&self) -> bool;
    fn cur(&self) -> &Token;
    fn peek(&self, jmp_by: usize) -> Option<&Token>;
    fn advance(&mut self);
    fn clone(&self) -> impl ParseCtx;
}

pub trait ParseCtx: TokenIterator {}
