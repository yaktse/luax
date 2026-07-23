#[derive(Eq, PartialEq, Clone, Debug)]
pub enum SymbolKind {
    Plus,
    Minus,
    Mul,
    Divide,
    Percent,
    Xor,
    Hashtag,
    DoubleEq,
    TildaEq,
    LessEq,
    GtEq,
    Less,
    Gt,
    Eq,
    Lparen,
    Rparen,
    Lcurly,
    Rcurly,
    Lbracket,
    Rbracket,
    Colon,
    Semicolon,
    Comma,
    Dot,
    DoubleDot,
    TripleDot,
}

#[derive(Eq, PartialEq, Clone, Debug)]
pub enum KeywordKind {
    And,
    Break,
    Do,
    False,
    True,
    Else,
    ElseIf,
    End,
    For,
    Function,
    If,
    In,
    Local,
    Nil,
    Not,
    Or,
    Repeat,
    Return,
    Then,
    Until,
    While,
}

#[derive(Eq, PartialEq, Clone, Debug)]
pub enum ConstKind {
    String(String),
    Number(u64),
}

#[derive(Eq, PartialEq, Clone, Debug)]
pub enum TokenData {
    Keyword(KeywordKind),
    Symbol(SymbolKind),
    Const(ConstKind),
    Iden(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct TokenMetaData {
    pub line: u32,
    pub st: u32,
    pub en: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub data: TokenData,
    pub m_data: TokenMetaData,
}
