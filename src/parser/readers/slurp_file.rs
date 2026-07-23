use crate::parser::traits::*;
use crate::parser::tokens::Token;
use crate::parser::lexer::Lexer;

use std::rc::Rc;

#[derive(Clone)]
pub struct SlurpFileReaderState {
    i: usize
}

#[derive(Clone)]
pub struct SlurpFileReaderData {
    tokens: Vec<Token>,
}

impl TokenIteratorState for SlurpFileReaderState {}
impl TokenIteratorData for SlurpFileReaderData {}

/// Read entire file and tokenize everything.
pub struct SlurpFileReader {
    data: Rc<SlurpFileReaderData>,
}

#[derive(Clone)]
pub struct SlurpFileCtx {
    /// Reference to data, residing in `SlurpFileReader`
    data: Rc<SlurpFileReaderData>,
    state: SlurpFileReaderState,
}

impl SlurpFileReader {
    pub fn new(src: &str) -> Self {
        // TODO: Read a file here...
        let mut l = Lexer::new(src);
        Self {
            data: Rc::new(SlurpFileReaderData { tokens: l.get_all() }),
        }
    }
}

impl TokenReader for SlurpFileReader {
    type Data = SlurpFileReaderData;

    fn get_ctx(&self) -> impl ParseCtx {
        return SlurpFileCtx {
            data: self.data.clone(),
            state: SlurpFileReaderState {
                i: 0,
            }
        }
    }
}

impl TokenIterator for SlurpFileCtx {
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
        return SlurpFileCtx {
            data: Rc::clone(&self.data),
            state: self.state.clone(),
        }
    }
}

impl ParseCtx for SlurpFileCtx {}
