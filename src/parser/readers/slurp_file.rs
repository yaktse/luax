use crate::parser::traits::ParseCtx;
use crate::parser::traits::TokenIterator;
use crate::parser::traits::TokenIteratorState;
use crate::parser::tokens::Token;
use crate::parser::lexer::Lexer;

#[derive(Clone)]
pub struct SlurpFileReaderState {
    i: usize
}

/// Read entire file and tokenize everything.
pub struct SlurpFileReader {
    tokens: Vec<Token>,
    state: SlurpFileReaderState,
}

impl TokenIteratorState for SlurpFileReaderState {}

impl SlurpFileReader {
    pub fn new(src: &str) -> Self {
        let mut l = Lexer::new(src);
        Self { tokens: l.get_all(), state: SlurpFileReaderState { i: 0 }}
    }
}

impl TokenIterator for SlurpFileReader {
    type State = SlurpFileReaderState;

    fn cur(&self) -> &Token {
        debug_assert!(!self.is_over());
        self.tokens.get(self.state.i).unwrap()
    }

    fn peek(&self, ahead: usize) -> Option<&Token> {
        debug_assert!(ahead > 0);
        if self.state.i + ahead >= self.tokens.len() {
            return None;
        }
        return Some(self.tokens.get(self.state.i).unwrap());
    }

    fn is_over(&self) -> bool {
        self.state.i >= self.tokens.len()
    }

    fn advance(&mut self) {
        self.state.i += 1;
    }

    fn clone(&self) -> Self::State {
        return self.state.clone();
    }
}

impl ParseCtx for SlurpFileReader {}
