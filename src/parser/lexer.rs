use crate::parser::tokens::*;

use lazy_static::lazy_static;
use std::collections::HashMap;

lazy_static! {
    static ref STR_TO_KEYWORD_MAP: HashMap<&'static str, KeywordKind> = {
        let mut m = HashMap::new();
        m.insert("and", KeywordKind::And);
        m.insert("break", KeywordKind::Break);
        m.insert("do", KeywordKind::Do);
        m.insert("else", KeywordKind::Else);
        m.insert("elseif", KeywordKind::ElseIf);
        m.insert("false", KeywordKind::False);
        m.insert("for", KeywordKind::For);
        m.insert("function", KeywordKind::Function);
        m.insert("if", KeywordKind::If);
        m.insert("in", KeywordKind::In);
        m.insert("local", KeywordKind::Local);
        m.insert("nil", KeywordKind::Nil);
        m.insert("not", KeywordKind::Not);
        m.insert("or", KeywordKind::Or);
        m.insert("repeat", KeywordKind::Repeat);
        m.insert("return", KeywordKind::Return);
        m.insert("then", KeywordKind::Then);
        m.insert("true", KeywordKind::True);
        m.insert("until", KeywordKind::Until);
        m.insert("while", KeywordKind::While);
        m
    };
}

pub struct Lexer<'a> {
    src: &'a str,

    /// Position in `src` buffer
    i: usize,

    /// Current line
    l: u32,

    /// Start of line in `src` buffer
    st_l: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        return Self {
            src: src,
            i: 0,
            l: 0,
            st_l: 0,
        };
    }

    pub fn get_all(&mut self) -> Vec<Token> {
        let mut tokens = Vec::<Token>::new();
        loop {
            if let Some(t) = self.next() {
                tokens.push(t);
            } else {
                break;
            }
        }
        return tokens;
    }

    pub fn next(&mut self) -> Option<Token> {
        self.skip_useless_chars();
        if self.is_over() {
            return None;
        }

        match self.cur() {
            'a'..'z' | 'A'..'Z' | '_' => Some(self.keyword_or_iden()),
            '0'..'9' => Some(self.number()),
            _ => Some(self.try_symbol()),
        }
    }

    #[inline]
    fn cur(&self) -> char {
        debug_assert!(!self.is_over());
        self.src.chars().nth(self.i).unwrap()
    }

    #[inline]
    fn peek(&self, ahead: usize) -> Option<char> {
        debug_assert!(ahead > 0);
        if self.i + ahead >= self.src.len() {
            return None;
        }
        return Some(self.src.chars().nth(self.i + ahead).unwrap());
    }

    #[inline]
    fn is_over(&self) -> bool {
        self.i >= self.src.len()
    }

    #[inline]
    fn advance(&mut self) {
        self.i += 1;
    }

    fn skip_useless_chars(&mut self) {
        while !self.is_over() {
            match self.src.chars().nth(0).unwrap() {
                ' ' => {
                    self.i += 1;
                }
                '\n' => {
                    self.l += 1;
                    self.i += 1;
                    self.st_l = self.i;
                }
                _ => break,
            }
        }
    }

    fn metadata_begin(&mut self, md: &mut TokenMetaData) {
        md.line = self.l;

        // @Note: Better try cast'ing usize into u32, and fail at runtime (unlikely though, but anyway)
        md.st = (self.i - self.st_l).try_into().unwrap();
    }

    fn metadata_end(&mut self, md: &mut TokenMetaData) {
        // `self.i` must be on next char
        md.en = (self.i - self.st_l - 1).try_into().unwrap();
    }

    fn keyword_or_iden(&mut self) -> Token {
        let mut s = String::from("");

        let mut m_data = TokenMetaData {
            line: 0,
            st: 0,
            en: 0,
        }; // Zero-initialized struct
        self.metadata_begin(&mut m_data);

        while !self.is_over() {
            let c = self.cur();
            if !(c.is_alphanumeric() || c == '_') {
                break;
            }
            s.push(c);
            self.advance();
        }

        self.metadata_end(&mut m_data);

        if STR_TO_KEYWORD_MAP.contains_key(s.as_str()) {
            Token {
                data: TokenData::Keyword(STR_TO_KEYWORD_MAP.get(s.as_str()).unwrap().clone()),
                m_data: m_data,
            }
        } else {
            Token {
                data: TokenData::Iden(s),
                m_data,
            }
        }
    }

    fn number(&mut self) -> Token {
        let mut n: u64 = 0;
        let mut m_data = TokenMetaData {
            line: 0,
            st: 0,
            en: 0,
        }; // Zero-initialized struct
        self.metadata_begin(&mut m_data);

        // @Todo: Check overflows
        while !self.is_over() && self.cur().is_digit(10) {
            n = n * 10 + self.cur().to_digit(10).unwrap() as u64;
            self.advance();
        }

        self.metadata_end(&mut m_data);
        Token {
            data: TokenData::Const(ConstKind::Number(n)),
            m_data,
        }
    }

    fn try_symbol(&mut self) -> Token {
        let mut m_data = TokenMetaData {
            line: 0,
            st: 0,
            en: 0,
        }; // Zero-initialized struct
        self.metadata_begin(&mut m_data);
        let mut sym: SymbolKind;

        match self.cur() {
            '+' => {
                sym = SymbolKind::Plus;
            }

            '-' => {
                sym = SymbolKind::Minus;
            }

            '*' => {
                sym = SymbolKind::Mul;
            }

            '/' => {
                sym = SymbolKind::Divide;
            }

            '%' => {
                sym = SymbolKind::Percent;
            }

            '^' => {
                sym = SymbolKind::Xor;
            }

            '#' => {
                sym = SymbolKind::Hashtag;
            }

            '(' => {
                sym = SymbolKind::Lparen;
            }

            ')' => {
                sym = SymbolKind::Rparen;
            }

            '[' => {
                sym = SymbolKind::Lbracket;
            }

            ']' => {
                sym = SymbolKind::Rbracket;
            }

            '{' => {
                sym = SymbolKind::Lcurly;
            }

            '}' => {
                sym = SymbolKind::Rcurly;
            }

            ';' => {
                sym = SymbolKind::Semicolon;
            }

            ':' => {
                sym = SymbolKind::Colon;
            }

            ',' => {
                sym = SymbolKind::Comma;
            }

            '=' => {
                sym = SymbolKind::Eq;
                match self.peek(1) {
                    Some('=') => {
                        // Wow!
                        sym = SymbolKind::Eq;
                        self.advance();
                    }
                    _ => {}
                }
            }

            '~' => match self.peek(1) {
                Some('=') => {
                    sym = SymbolKind::TildaEq;
                    self.advance();
                }
                _ => {
                    unreachable!("Has to be ~=");
                }
            },

            '<' => {
                sym = SymbolKind::Less;
                match self.peek(1) {
                    Some('=') => {
                        sym = SymbolKind::LessEq;
                        self.advance();
                    }
                    _ => {}
                }
            }

            '>' => {
                sym = SymbolKind::Gt;
                match self.peek(1) {
                    Some('=') => {
                        sym = SymbolKind::GtEq;
                        self.advance();
                    }
                    _ => {}
                }
            }

            '.' => {
                sym = SymbolKind::Dot;
                match self.peek(1) {
                    Some('.') => {
                        sym = SymbolKind::DoubleDot;
                        self.advance();
                        match self.peek(1) {
                            Some('.') => {
                                sym = SymbolKind::TripleDot;
                                self.advance();
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }

            _ => {
                unreachable!("@Todo, some error mechanism");
            }
        }

        self.advance();
        self.metadata_end(&mut m_data);
        return Token {
            data: TokenData::Symbol(sym),
            m_data,
        };
    }
}
