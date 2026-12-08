use crate::compiler::source_map::SourceSpan;
use console::style;

use crate::parser::{
    BinaryOp, Expression, ExpressionKind, Statement, StatementKind,
    models::{AssignTarget, ClassField, ClassMethod, FunctionDefinition, MemberValue},
    token::{SpannedToken, Token},
};

pub(crate) struct Parser {
    tokens: Vec<SpannedToken>,
    position: usize,
}

impl Parser {
    pub(crate) fn new() -> Self {
        Self {
            tokens: vec![],
            position: 0,
        }
    }

    pub(crate) fn parse(&mut self, code: &str) -> anyhow::Result<Vec<Statement>> {
        self.position = 0;
        self.tokens = Self::tokenize(code)?;

        let statements = self.parse_statements()?;
        if self.peek() != Token::End {
            anyhow::bail!("unexpected token: {:?}", self.peek());
        }
        Ok(statements)
    }

    fn tokenize(source: &str) -> anyhow::Result<Vec<SpannedToken>> {
        let chars: Vec<char> = source.chars().collect();
        let mut tokens = vec![];
        let byte_offsets: Vec<usize> = source
            .char_indices()
            .map(|(offset, _)| offset)
            .chain(std::iter::once(source.len()))
            .collect();
        let mut i = 0;

        while i < chars.len() {
            let ch = chars[i];
            let token_start = i;

            if ch.is_whitespace() {
                i += 1;
                continue;
            }

            if ch.is_ascii_digit() {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }

                let number: String = chars[start..i].iter().collect();
                tokens.push(SpannedToken {
                    token: Token::Number(number.parse()?),
                    span: SourceSpan {
                        start: byte_offsets[token_start],
                        end: byte_offsets[i],
                    },
                });
                continue;
            }

            if ch == '"' || ch == '\'' {
                // accept "..." or '...' as String
                let symbol = if ch == '\'' { '\'' } else { '"' };

                let start = i + 1;
                while (i < (chars.len() - 1) || (chars[i] == '\\' && chars[i + 1] == symbol))
                    && chars[i + 1] != symbol
                {
                    i += 1;
                }
                i += 2;

                tokens.push(SpannedToken {
                    token: Token::String(chars[start..i - 1].iter().collect()),
                    span: SourceSpan {
                        start: byte_offsets[token_start],
                        end: byte_offsets[i],
                    },
                });
                continue;
            }

            if ch.is_ascii_alphanumeric() || ch == '_' {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }

                let value: String = chars[start..i].iter().collect();
                // check for reserved keyword tokens
                let token = match value.as_str() {
                    "var" => Token::Var,
                    "print" => Token::Print,
                    "read" => Token::Read,
                    "if" => Token::If,
                    "else" => Token::Else,
                    "while" => Token::While,
                    "fn" => Token::Function,
                    "return" => Token::Return,
                    "read_file" => Token::ReadFile,
                    "write_file" => Token::WriteFile,
                    "delete_file" => Token::DeleteFile,
                    "exists_file" => Token::ExistsFile,
                    "this" => Token::This,
                    "priv" => Token::Private,
                    "class" => Token::Class,
                    "try" => Token::Try,
                    "catch" => Token::Catch,
                    "throw" => Token::Throw,
                    "assert" => Token::Assert,
                    _ => Token::Identifier(value),
                };
                tokens.push(SpannedToken {
                    token,
                    span: SourceSpan {
                        start: byte_offsets[token_start],
                        end: byte_offsets[i],
                    },
                });

                continue;
            }

            let mut token = match ch {
                '+' => Token::Plus,
                '-' => Token::Minus,
                '*' => Token::Star,
                '/' => Token::Slash,
                '<' => Token::Less,
                '=' => Token::Assign,

                '(' => Token::LeftParen,
                ')' => Token::RightParen,
                '{' => Token::LeftBrace,
                '}' => Token::RightBrace,
                ';' => Token::Semicolon,
                ',' => Token::Comma,
                '.' => Token::Point,
                _ => {
                    println!(
                        "{} unexpected character: {}",
                        style("WARN").yellow().bold(),
                        style(ch).bold()
                    );
                    i += 1;
                    continue;
                }
            };

            // multi char tokens
            if chars.len() > i + 1 && token == Token::Assign {
                let next = chars[i + 1];
                if next == '=' {
                    token = Token::EqualEqual;
                    i += 1;
                }
            }

            i += 1;
            tokens.push(SpannedToken {
                token,
                span: SourceSpan {
                    start: byte_offsets[token_start],
                    end: byte_offsets[i],
                },
            });
        }

        tokens.push(SpannedToken {
            token: Token::End,
            span: SourceSpan {
                start: source.len(),
                end: source.len(),
            },
        });
        Ok(tokens)
    }

    fn peek(&self) -> Token {
        self.tokens[self.position].token.clone()
    }

    fn peek_position(&self, offset: usize) -> Option<Token> {
        if self.tokens.len() > self.position + offset {
            Some(self.tokens[self.position + offset].token.clone())
        } else {
            None
        }
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.position].token.clone();
        self.position += 1;
        token
    }

    fn parse_expression(&mut self, min_bp: u8) -> anyhow::Result<Expression> {
        let start = self.tokens[self.position].span.start;
        let first_span = self.tokens[self.position].span;
        // Parse the expression's left-hand side.
        let left = match self.advance() {
            Token::Number(n) => ExpressionKind::Number(n),
            Token::String(n) => ExpressionKind::String(n),
            Token::Identifier(name) => {
                // before we check if what we should do with the identifier check if a member access follows.
                let mut member = None;
                let point_token = self.peek();
                if point_token == Token::Point {
                    // get the member access
                    self.advance(); // consume '.'

                    let property = match self.advance() {
                        Token::Identifier(name) => name,
                        token => anyhow::bail!("expected property name after '.', found {token:?}"),
                    };

                    member = Some(MemberValue {
                        object: Box::new(Expression {
                            kind: ExpressionKind::Variable(name.clone()),
                            span: first_span,
                        }),
                        property,
                    });
                }

                // function call
                let next_token = self.peek();
                if next_token == Token::LeftParen {
                    self.advance();
                    let mut args = vec![];
                    while self.peek() != Token::RightParen {
                        args.push(self.parse_expression(0)?);

                        let next = self.peek();
                        if next == Token::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    self.advance(); // close parameters )

                    ExpressionKind::Call {
                        callee: member,
                        name,
                        arguments: args,
                    }
                } else if member.is_some() {
                    ExpressionKind::Member(member.unwrap())
                } else {
                    ExpressionKind::Variable(name)
                }
            }
            Token::LeftParen => {
                let expr = self.parse_expression(0)?;
                if self.advance() != Token::RightParen {
                    anyhow::bail!("expected ')'");
                }
                expr.kind
            }
            Token::Read => {
                self.advance(); // open paren (
                self.advance(); // close paren )
                ExpressionKind::Read
            }
            Token::ReadFile => {
                self.advance(); // open paren (
                let file_token = self.advance();
                self.advance(); // close paren )
                let file = if let Token::String(value) = file_token {
                    value
                } else {
                    anyhow::bail!(
                        "expected identifier token to set as read file path. Received token: {:?}",
                        file_token
                    )
                };
                ExpressionKind::FileRead(file)
            }
            Token::DeleteFile => {
                self.advance(); // open paren (
                let file_token = self.advance();
                self.advance(); // close paren )
                let file = if let Token::String(value) = file_token {
                    value
                } else {
                    anyhow::bail!(
                        "expected identifier token to set as delete file path. Received token: {:?}",
                        file_token
                    )
                };
                ExpressionKind::FileDelete(file)
            }
            Token::ExistsFile => {
                self.advance(); // open paren (
                let file_token = self.advance();
                self.advance(); // close paren )
                let file = if let Token::String(value) = file_token {
                    value
                } else {
                    anyhow::bail!(
                        "expected identifier token to set as exists file path. Received token: {:?}",
                        file_token
                    )
                };
                ExpressionKind::FileExists(file)
            }
            Token::This => ExpressionKind::This,
            Token::Class => {
                let class_name_token = self.advance();
                let class_name = if let Token::Identifier(value) = class_name_token {
                    value
                } else {
                    anyhow::bail!(
                        "expected identifier token to set as class name. Received token: {:?}",
                        class_name_token
                    )
                };
                self.advance(); // {

                let mut fields = vec![];
                let mut methods = vec![];

                while self.peek() != Token::RightBrace {
                    let is_priv = self.peek() == Token::Private;
                    if is_priv {
                        self.advance();
                    }
                    let statement = self.parse_statement()?;

                    match &statement.kind {
                        StatementKind::Assign { target, value } => {
                            let name = if let AssignTarget::Variable(name) = target {
                                name.to_string()
                            } else {
                                anyhow::bail!(
                                    "expected variable name for class field. Received AssignTarget: {:?}",
                                    target
                                )
                            };
                            if is_priv {
                                fields.push(ClassField::PrivateField(name, value.clone()));
                            } else {
                                fields.push(ClassField::PublicField(name, value.clone()));
                            }
                        }
                        StatementKind::Function(func) => {
                            if is_priv {
                                methods.push(ClassMethod::PrivateMethod(
                                    func.name.to_owned(),
                                    func.clone(),
                                ));
                            } else {
                                methods.push(ClassMethod::PublicMethod(
                                    func.name.to_owned(),
                                    func.clone(),
                                ));
                            }
                        }
                        _ => anyhow::bail!(
                            "unsupported statement received in class body. Received statement: {:?}",
                            statement
                        ),
                    }

                    let next = self.peek();
                    if next == Token::RightBrace {
                        break;
                    }
                }

                self.advance(); // }

                ExpressionKind::Class {
                    name: class_name,
                    inherit_from: None,
                    fields,
                    methods,
                }
            }

            token => anyhow::bail!("invalid expression start token; found {token:?}"),
        };

        let mut left = Expression {
            kind: left,
            span: SourceSpan {
                start,
                end: self.tokens[self.position - 1].span.end,
            },
        };

        // Consume infix operators while their precedence is high enough.
        loop {
            let next = self.peek();

            if self.peek() == Token::Point {
                self.advance(); // consume '.'

                let property = match self.advance() {
                    Token::Identifier(name) => name,
                    token => anyhow::bail!("expected property name after '.', found {token:?}"),
                };

                let member = MemberValue {
                    object: Box::new(left),
                    property,
                };
                if self.peek() == Token::LeftParen {
                    self.advance();
                    let mut arguments = vec![];
                    while self.peek() != Token::RightParen {
                        arguments.push(self.parse_expression(0)?);
                        if self.peek() == Token::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    if self.advance() != Token::RightParen {
                        anyhow::bail!("expected ')' after arguments");
                    }
                    left = Expression {
                        span: SourceSpan {
                            start,
                            end: self.tokens[self.position - 1].span.end,
                        },
                        kind: ExpressionKind::Call {
                            name: member.property.clone(),
                            callee: Some(member),
                            arguments,
                        },
                    };
                } else {
                    left = Expression {
                        kind: ExpressionKind::Member(member),
                        span: SourceSpan {
                            start,
                            end: self.tokens[self.position - 1].span.end,
                        },
                    };
                }
                continue;
            }

            // The right binding power is one higher, making them left-associative.
            let (left_bp, right_bp) = match next {
                Token::EqualEqual => (1, 2),
                Token::Less => (3, 4),
                Token::Plus | Token::Minus => (5, 6),
                Token::Star | Token::Slash => (7, 8),
                _ => break,
            };

            if left_bp < min_bp {
                break;
            }

            self.advance(); // consume the operator
            let right = self.parse_expression(right_bp)?;

            let binary_op = match next {
                Token::Plus => BinaryOp::Add,
                Token::Minus => BinaryOp::Subtract,
                Token::Star => BinaryOp::Multiply,
                Token::Slash => BinaryOp::Divide,
                Token::EqualEqual => BinaryOp::Equal,
                Token::Less => BinaryOp::LessThan,
                _ => anyhow::bail!("expected an operator"),
            };

            let end = right.span.end;
            left = Expression {
                span: SourceSpan { start, end },
                kind: ExpressionKind::Binary {
                    op: binary_op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
            };
        }

        Ok(left)
    }

    fn parse_statement(&mut self) -> anyhow::Result<Statement> {
        let start = self.tokens[self.position].span.start;
        let first_span = self.tokens[self.position].span;
        // we peek only because the first token could already be a expression token
        let statement = match self.peek() {
            Token::Var => {
                self.advance();
                let name_token = self.advance();
                let name = if let Token::Identifier(n) = name_token {
                    n
                } else {
                    anyhow::bail!(
                        "expected identifier token to set as var statement name. Received token: {:?}",
                        name_token
                    )
                };

                let assign_token = self.advance();
                if assign_token != Token::Assign && assign_token != Token::Semicolon {
                    anyhow::bail!(
                        "expected assign token to set as var statement expression after. Received token: {:?}",
                        assign_token
                    )
                };
                StatementKind::Var {
                    name: name,
                    value: self.parse_expression(0)?,
                }
            }
            Token::Identifier(name) => {
                // before we check if what we should do with the identifier check if a member access follows.
                let point_token = self.peek_position(1);
                if point_token == Some(Token::Point) {
                    // get the member access
                    self.advance(); // consume identifier itself
                    self.advance(); // consume '.'

                    let property = match self.advance() {
                        Token::Identifier(name) => name,
                        token => anyhow::bail!("expected property name after '.', found {token:?}"),
                    };

                    if self.peek() == Token::Assign {
                        // because we peeked position we advance for both
                        self.advance();
                        StatementKind::Assign {
                            target: AssignTarget::Member(MemberValue {
                                object: Box::new(Expression {
                                    kind: ExpressionKind::Variable(name.clone()),
                                    span: first_span,
                                }),
                                property,
                            }),
                            value: self.parse_expression(0)?,
                        }
                    } else {
                        anyhow::bail!(
                            "unexpected token after identifier member access. Received: {:?}",
                            self.peek()
                        )
                    }
                } else {
                    // this could be any expression or an assign statement
                    if self.peek_position(1) == Some(Token::Assign) {
                        // because we peeked position we advance for both
                        self.advance();
                        self.advance();
                        StatementKind::Assign {
                            target: AssignTarget::Variable(name),
                            value: self.parse_expression(0)?,
                        }
                    } else {
                        StatementKind::Expression(self.parse_expression(0)?)
                    }
                }
            }
            Token::This => {
                let member_expr = self.parse_expression(0)?;
                let member = if let ExpressionKind::Member(member) = member_expr.kind {
                    member
                } else {
                    anyhow::bail!(
                        "expected MemberValue from left sign assign expression. Received: {:?}",
                        member_expr
                    )
                };

                if self.peek() == Token::Assign {
                    self.advance();
                    StatementKind::Assign {
                        target: AssignTarget::Member(member),
                        value: self.parse_expression(0)?,
                    }
                } else {
                    StatementKind::Expression(self.parse_expression(0)?)
                }
            }
            Token::Print => {
                self.advance();
                self.advance(); // open parameters (
                let expr = self.parse_expression(0)?;
                self.advance(); // close parameters )
                StatementKind::Print(expr)
            }
            Token::Assert => {
                self.advance();
                if self.peek() != Token::LeftParen {
                    anyhow::bail!("expected '(' after assert");
                }
                self.advance();
                let condition = self.parse_expression(0)?;
                if self.peek() != Token::RightParen {
                    anyhow::bail!("expected ')' after assert condition");
                }
                self.advance();
                StatementKind::Assert(condition)
            }
            Token::Try => {
                self.advance();
                if self.advance() != Token::LeftBrace {
                    anyhow::bail!("expected opening brace after try");
                }
                let body = self.parse_statements()?;
                if self.advance() != Token::RightBrace {
                    anyhow::bail!("expected closing brace after try block");
                }
                if self.advance() != Token::Catch {
                    anyhow::bail!("expected catch after try block");
                }
                if self.advance() != Token::LeftParen {
                    anyhow::bail!("expected '(' after catch");
                }
                let name = match self.advance() {
                    Token::Identifier(name) => name,
                    token => anyhow::bail!("expected catch variable, found {token:?}"),
                };
                if self.advance() != Token::RightParen {
                    anyhow::bail!("expected ')' after catch variable");
                }
                if self.advance() != Token::LeftBrace {
                    anyhow::bail!("expected opening brace after catch");
                }
                let catch_body = self.parse_statements()?;
                if self.advance() != Token::RightBrace {
                    anyhow::bail!("expected closing brace after catch block");
                }
                StatementKind::TryCatch {
                    body,
                    name,
                    catch_body,
                }
            }
            Token::Throw => {
                self.advance();
                self.advance(); // open parameters (
                let expr = self.parse_expression(0)?;
                self.advance(); // close parameters )
                StatementKind::Throw(expr)
            }
            Token::If => {
                self.advance();
                let condition = self.parse_expression(0)?;
                self.advance(); // open then block {
                let then_branch = self.parse_statements()?;
                self.advance(); // close then block }

                let next = self.peek();
                let mut else_branch: Vec<Statement> = vec![];
                if next == Token::Else {
                    self.advance(); // consume peeked else
                    self.advance(); // open else block {
                    else_branch = self.parse_statements()?;
                    self.advance(); // close else block }
                }

                StatementKind::If {
                    condition,
                    then_branch,
                    else_branch,
                }
            }
            Token::While => {
                self.advance();
                let condition = self.parse_expression(0)?;
                self.advance(); // open then block {
                let while_body = self.parse_statements()?;
                self.advance(); // close then block }

                StatementKind::While {
                    condition,
                    body: while_body,
                }
            }
            Token::Function => {
                self.advance();
                let name_token = self.advance();
                let name = if let Token::Identifier(n) = name_token {
                    n
                } else {
                    anyhow::bail!(
                        "expected identifier token to set as function statement name. Received token: {:?}",
                        name_token
                    )
                };

                let mut params = vec![];
                self.advance(); // open parameters (
                while self.peek() != Token::RightParen {
                    let param_name = self.advance();
                    if let Token::Identifier(name) = param_name {
                        params.push(name);
                    } else {
                        anyhow::bail!(
                            "expected identifier token to set as a function parameter name. Received token: {:?}",
                            param_name
                        )
                    }

                    let next = self.peek();
                    if next == Token::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.advance(); // close parameters )
                self.advance(); // open body {
                let function_body = self.parse_statements()?;
                self.advance(); // close body }

                StatementKind::Function(FunctionDefinition {
                    name,
                    parameters: params,
                    body: function_body,
                })
            }
            Token::Return => {
                self.advance();
                let value = if self.peek() == Token::Semicolon {
                    None
                } else {
                    Some(self.parse_expression(0)?)
                };

                StatementKind::Return(value)
            }
            Token::WriteFile => {
                self.advance();
                self.advance(); // open paren (
                let file_token = self.advance();
                self.advance(); // ,
                let write_value = self.parse_expression(0)?;
                self.advance(); // close paren )
                let file = if let Token::String(value) = file_token {
                    value
                } else {
                    anyhow::bail!(
                        "expected identifier token to set as write file path. Received token: {:?}",
                        file_token
                    )
                };
                StatementKind::FileWrite {
                    file,
                    value: write_value,
                }
            }
            _ => StatementKind::Expression(self.parse_expression(0)?),
        };

        // remove ; for statement end
        let token = self.peek();
        if token == Token::Semicolon {
            self.advance();
        }
        let end = self.tokens[self.position - 1].span.end;
        Ok(Statement {
            kind: statement,
            span: SourceSpan { start, end },
        })
    }

    fn parse_statements(&mut self) -> anyhow::Result<Vec<Statement>> {
        let mut statements = vec![];

        while self.peek() != Token::End && self.peek() != Token::RightBrace {
            let statement = self.parse_statement()?;
            statements.push(statement);
            let next = self.peek();
            if next == Token::RightBrace {
                break;
            }
        }
        Ok(statements)
    }
}
