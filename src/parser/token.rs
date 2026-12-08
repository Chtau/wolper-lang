use std::fmt::Display;

use crate::compiler::source_map::SourceSpan;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct SpannedToken {
    pub(super) token: Token,
    pub(super) span: SourceSpan,
}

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
    Try,
    Catch,
    Throw,
    Assert,

    ReadFile,
    WriteFile,
    DeleteFile,
    ExistsFile,

    End,
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Token::Number(value) => format!("[Number({})]", value),
            Token::String(value) => format!("[String({})]", value),
            Token::Identifier(value) => format!("[Identifier({})]", value),
            Token::Plus => "[Plus]".to_string(),
            Token::Minus => "[Minus]".to_string(),
            Token::Star => "[Star]".to_string(),
            Token::Slash => "[Slash]".to_string(),
            Token::EqualEqual => "[EqualEqual]".to_string(),
            Token::Less => "[Less]".to_string(),
            Token::Assign => "[Assign]".to_string(),
            Token::LeftParen => "[LeftParen]".to_string(),
            Token::RightParen => "[RightParen]".to_string(),
            Token::LeftBrace => "[LeftBrace]".to_string(),
            Token::RightBrace => "[RightBrace]".to_string(),
            Token::Semicolon => "[Semicolon]".to_string(),
            Token::Comma => "[Comma]".to_string(),
            Token::Point => "[Point]".to_string(),
            Token::Var => "[Var]".to_string(),
            Token::Print => "[Print]".to_string(),
            Token::Read => "[Read]".to_string(),
            Token::If => "[If]".to_string(),
            Token::Else => "[Else]".to_string(),
            Token::While => "[While]".to_string(),
            Token::Function => "[Function]".to_string(),
            Token::Return => "[Return]".to_string(),
            Token::This => "[This]".to_string(),
            Token::Private => "[Private]".to_string(),
            Token::Class => "[Class]".to_string(),
            Token::Try => "[Try]".to_string(),
            Token::Catch => "[Catch]".to_string(),
            Token::Throw => "[Throw]".to_string(),
            Token::Assert => "[Assert]".to_string(),
            Token::ReadFile => "[ReadFile]".to_string(),
            Token::WriteFile => "[WriteFile]".to_string(),
            Token::DeleteFile => "[DeleteFile]".to_string(),
            Token::ExistsFile => "[ExistsFile]".to_string(),
            Token::End => "[End]".to_string(),
        };
        write!(f, "{}", value)
    }
}
