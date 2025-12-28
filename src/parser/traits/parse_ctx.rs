use crate::parser::tokens::Token;

pub trait TokenIteratorState: Clone {}

pub trait TokenIterator {
    type State: TokenIteratorState;

    fn is_over(&self) -> bool;
    fn cur(&self) -> &Token;
    fn peek(&self, ahead: usize) -> Option<&Token>;
    fn advance(&mut self);
    fn clone(&self) -> Self::State;
}

pub trait ParseCtx: TokenIterator {}
