use crate::parser::traits::*;
use crate::parser::tokens::Token;
use crate::parser::lexer::Lexer;

use std::rc::Rc;

#[derive(Clone)]
pub struct StrReaderState {
    i: usize
}

#[derive(Clone)]
pub struct StrReaderData {
    tokens: Vec<Token>,
}

impl TokenIteratorState for StrReaderState {}
impl TokenIteratorData for StrReaderData {}

/// Read entire file and tokenize everything.
pub struct StrReader {
    data: Rc<StrReaderData>,
}

#[derive(Clone)]
pub struct StrCtx {
    /// Reference to data, residing in `StrReader`
    data: Rc<StrReaderData>,
    state: StrReaderState,
}

impl StrReader {
    pub fn new(src: &str) -> Self {
        let mut l = Lexer::new(src);
        Self {
            data: Rc::new(StrReaderData { tokens: l.get_all() }),
        }
    }
}

impl TokenReader for StrReader {
    type Data = StrReaderData;

    fn get_ctx(&self) -> impl ParseCtx {
        return StrCtx {
            data: self.data.clone(),
            state: StrReaderState {
                i: 0,
            }
        }
    }
}

impl TokenIterator for StrCtx {
    fn cur(&self) -> &Token {
        debug_assert!(!self.is_over());
        self.data.tokens.get(self.state.i).unwrap()
    }

    fn peek(&self, jmp_by: usize) -> Option<&Token> {
        debug_assert!(jmp_by > 0);
        if self.state.i + jmp_by >= self.data.tokens.len() {
            return None;
        }
        return Some(self.data.tokens.get(self.state.i + jmp_by).unwrap());
    }

    fn is_over(&self) -> bool {
        self.state.i >= self.data.tokens.len()
    }

    fn advance(&mut self) {
        self.state.i += 1;
    }

    fn clone(&self) -> impl ParseCtx {
        return StrCtx {
            data: Rc::clone(&self.data),
            state: self.state.clone(),
        }
    }
}

impl ParseCtx for StrCtx {}
