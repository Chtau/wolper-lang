use console::style;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Token {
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

    Var,
    Print,
    Read,
    If,
    Else,
    While,
    Function,
    Return,

    ReadFile,
    WriteFile,
    DeleteFile,
    ExistsFile,

    End,
}


#[derive(Debug, Clone, PartialEq)]
pub(crate) enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Equal,
    LessThan,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expression {
    Number(i64),
    String(String),
    Variable(String),
    Binary {
        op: BinaryOp,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    Call {
        name: String,
        arguments: Vec<Expression>
    },
    Read,
    FileRead(String),
    FileDelete(String),
    FileExists(String)
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Statement {
    Var {
        name: String,
        value: Expression,
    },
    Assign {
        name: String,
        value: Expression,
    },
    Print(Expression),
    If {
        condition: Expression,
        then_branch: Vec<Statement>,
        else_branch: Vec<Statement>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    Function {
        name: String,
        parameters: Vec<String>,
        body: Vec<Statement>
    },
    Expression(Expression),
    Return(Option<Expression>),
    FileWrite {
        file: String,
        value: Expression
    }
}

pub(crate) struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub(crate) fn new() -> Self {
        Self {
            tokens: vec![],
            position: 0
        }
    }

    pub(crate) fn parse(&mut self, code: &str) -> anyhow::Result<Vec<Statement>> {
        self.position = 0;
        self.tokens = Self::tokenize(code)?;

        self.parse_statements()
    }

    fn tokenize(source: &str) -> anyhow::Result<Vec<Token>> {
        let chars: Vec<char> = source.chars().collect();
        let mut tokens = vec![];
        let mut i = 0;

        while i < chars.len() {
            let ch = chars[i];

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
                tokens.push(Token::Number(number.parse()?));
                continue;
            }

            if ch == '"' || ch == '\'' {
                // accept "..." or '...' as String
                let symbol = if ch == '\'' {
                    '\''
                } else {
                    '"'
                };

                let start = i + 1;
                while (i < (chars.len() - 1) || (chars[i] == '\\' && chars[i + 1] == symbol)) && chars[i + 1] != symbol {
                    i += 1;
                }
                i += 2;

                tokens.push(Token::String(chars[start..i - 1].iter().collect()));
                continue;
            }

            if ch.is_ascii_alphanumeric() || ch == '_' {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }

                let value: String = chars[start..i].iter().collect();
                // check for reserved keyword tokens
                match value.as_str() {
                    "var" => tokens.push(Token::Var),
                    "print" => tokens.push(Token::Print),
                    "read" => tokens.push(Token::Read),
                    "if" => tokens.push(Token::If),
                    "else" => tokens.push(Token::Else),
                    "while" => tokens.push(Token::While),
                    "fn" => tokens.push(Token::Function),
                    "return" => tokens.push(Token::Return),
                    "read_file" => tokens.push(Token::ReadFile),
                    "write_file" => tokens.push(Token::WriteFile),
                    "delete_file" => tokens.push(Token::DeleteFile),
                    "exists_file" => tokens.push(Token::ExistsFile),
                    _ => tokens.push(Token::Identifier(value))
                }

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
                _ => {
                    println!("{} unexpected character: {}", style("WARN").yellow().bold(), style(ch).bold());
                    i += 1;
                    continue;
                },
            };

            // multi char tokens
            if chars.len() > i + 1 && token == Token::Assign {
                let next = chars[i +1];
                if next == '=' {
                    token = Token::EqualEqual;
                    i += 1;
                }
            }

            tokens.push(token);
            i += 1;
        }

        tokens.push(Token::End);
        Ok(tokens)
    }


    fn peek(&self) -> Token {
        self.tokens[self.position].clone()
    }

    fn peek_position(&self, offset: usize) -> Option<Token> {
        if self.tokens.len() > self.position + offset {
            Some(self.tokens[self.position + offset].clone())
        } else {
            None
        }
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.position].clone();
        self.position += 1;
        token
    }

    fn parse_expression(&mut self, min_bp: u8) -> anyhow::Result<Expression> {
        // Parse the expression's left-hand side.
        let mut left = match self.advance() {
            Token::Number(n) => Expression::Number(n),
            Token::String(n) => Expression::String(n),
            Token::Identifier(name) => {
                let next_token = self.peek();
                // function call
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

                    Expression::Call { 
                        name, 
                        arguments: args
                    }
                } else {
                    Expression::Variable(name)
                }
            },
            Token::LeftParen => {
                let expr = self.parse_expression(0)?;
                if self.advance() != Token::RightParen {
                    anyhow::bail!("expected ')'");
                }
                expr
            },
            Token::Read => {
                self.advance(); // open paren (
                self.advance(); // close paren )
                Expression::Read
            },
            Token::ReadFile => {
                self.advance(); // open paren (
                let file_token = self.advance();
                self.advance(); // close paren )
                let file = if let Token::String(value) = file_token {
                    value
                } else {
                    anyhow::bail!("expected identifier token to set as read file path. Received token: {:?}", file_token)
                };
                Expression::FileRead(file)
            },
            Token::DeleteFile => {
                self.advance(); // open paren (
                let file_token = self.advance();
                self.advance(); // close paren )
                let file = if let Token::String(value) = file_token {
                    value
                } else {
                    anyhow::bail!("expected identifier token to set as delete file path. Received token: {:?}", file_token)
                };
                Expression::FileDelete(file)
            },
            Token::ExistsFile => {
                self.advance(); // open paren (
                let file_token = self.advance();
                self.advance(); // close paren )
                let file = if let Token::String(value) = file_token {
                    value
                } else {
                    anyhow::bail!("expected identifier token to set as exists file path. Received token: {:?}", file_token)
                };
                Expression::FileExists(file)
            },

            token => anyhow::bail!("invalid expression start token; found {token:?}"),
        };

        // Consume infix operators while their precedence is high enough.
        loop {
            let op = self.peek();

            // The right binding power is one higher, making them left-associative.
            let (left_bp, right_bp) = match op {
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

            let binary_op = match op {
                Token::Plus => BinaryOp::Add,
                Token::Minus => BinaryOp::Subtract,
                Token::Star => BinaryOp::Multiply,
                Token::Slash => BinaryOp::Divide,
                Token::EqualEqual => BinaryOp::Equal,
                Token::Less => BinaryOp::LessThan,
                _ => anyhow::bail!("expected an operator"),
            };

            left = Expression::Binary {
                op: binary_op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_statement(&mut self) -> anyhow::Result<Statement> {
        // we peek only because the first token could already be a expression token
        let statement = match self.peek() {
            Token::Var => {
                self.advance();
                let name_token = self.advance();
                let name = if let Token::Identifier(n) = name_token {
                    n
                } else {
                    anyhow::bail!("expected identifier token to set as var statement name. Received token: {:?}", name_token)
                };

                let assign_token = self.advance();
                if assign_token != Token::Assign && assign_token != Token::Semicolon {
                    anyhow::bail!("expected assign token to set as var statement expression after. Received token: {:?}", assign_token)
                };
                Statement::Var { 
                    name: name, 
                    value: self.parse_expression(0)?
                }
            },
            Token::Identifier(name) => {
                // this could be any expression or an assign statement
                if self.peek_position(1) == Some(Token::Assign) {
                    // because we peeked position we advance for both
                    self.advance(); 
                    self.advance();
                    Statement::Assign { 
                        name: name, 
                        value: self.parse_expression(0)?
                    }
                } else {
                    Statement::Expression(self.parse_expression(0)?)
                }
            
            },
            Token::Print => {
                self.advance();
                self.advance(); // open parameters (
                let expr = self.parse_expression(0)?;
                self.advance(); // close parameters )
                Statement::Print(expr)
            },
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

                Statement::If { 
                    condition, 
                    then_branch, 
                    else_branch
                }
            },
            Token::While => {
                self.advance();
                let condition = self.parse_expression(0)?;
                self.advance(); // open then block {
                let while_body = self.parse_statements()?;
                self.advance(); // close then block }

                Statement::While { 
                    condition, 
                    body: while_body
                }
            },
            Token::Function => {
                self.advance();
                let name_token = self.advance();
                let name = if let Token::Identifier(n) = name_token {
                    n
                } else {
                    anyhow::bail!("expected identifier token to set as function statement name. Received token: {:?}", name_token)
                };

                let mut params = vec![];
                self.advance(); // open parameters (
                while self.peek() != Token::RightParen {
                    let param_name = self.advance();
                    if let Token::Identifier(name) = param_name {
                        params.push(name);
                    } else {
                        anyhow::bail!("expected identifier token to set as a function parameter name. Received token: {:?}", param_name)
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

                Statement::Function { 
                    name, 
                    parameters: params, 
                    body: function_body
                }
            },
            Token::Return => {
                self.advance();
                let value = if self.peek() == Token::Semicolon {
                    None
                } else {
                    Some(self.parse_expression(0)?)
                };
                
                Statement::Return(value)
            },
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
                    anyhow::bail!("expected identifier token to set as write file path. Received token: {:?}", file_token)
                };
                Statement::FileWrite { file, value: write_value }
            },
            _ => Statement::Expression(self.parse_expression(0)?)
        };

        // remove ; for statement end
        let token = self.peek();
        if token == Token::Semicolon {
            self.advance();
        }
        Ok(statement)
    }

    pub fn parse_statements(&mut self) -> anyhow::Result<Vec<Statement>> {
        let mut statements = vec![];

        while self.peek() != Token::End {
            let statement = self.parse_statement()?;
            statements.push(statement);
            let next = self.peek();
            if next == Token::RightBrace {
                break;
            }
        }
        // we technically do not need to advance after End token, but do it for clean behavior
        let token = self.peek();
        if token == Token::End {
            self.advance();
        }

        Ok(statements)
    }
}
