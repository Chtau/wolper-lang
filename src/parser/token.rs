#[derive(Debug, Clone, PartialEq)]
pub(super) enum Token {
    Number(i64),
    String(String),
    Identifier(String),

    Plus,
    Minus,
    Star,
    Slash,
    EqualEqual,
    Less,
    Assign,

    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Semicolon,
    Comma,
    Point,

    Var,
    Print,
    Read,
    If,
    Else,
    While,
    Function,
    Return,
    This,
    Private,
    Class,
    Throw,

    ReadFile,
    WriteFile,
    DeleteFile,
    ExistsFile,

    End,
}
