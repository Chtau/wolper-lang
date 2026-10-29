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


#[cfg(test)]
mod tests {
    use crate::{parser::{BinaryOp, Expression, Parser, Statement}};

    #[test]
    fn simple_addition() {
        let mut parser = Parser::new();
        let state = parser.parse("1 + 2").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Expression(Expression::Binary { 
                op: BinaryOp::Add,
                left: Box::new(Expression::Number(1)), 
                right: Box::new(Expression::Number(2))
            })]
        );
    }

    #[test]
    fn multiplication_has_precedence_over_addition() {
        let mut parser = Parser::new();
        let state = parser.parse("1 + 2 * 3").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Expression(Expression::Binary { 
                op: BinaryOp::Add,
                left: Box::new(Expression::Number(1)), 
                right: Box::new(Expression::Binary { 
                    op: BinaryOp::Multiply,
                    left: Box::new(Expression::Number(2)), 
                    right: Box::new(Expression::Number(3))
                })
            })]
        );
    }

    #[test]
    fn parentheses_override_precedence() {
        let mut parser = Parser::new();
        let state = parser.parse("(1 + 2) * 3").unwrap();

        assert_eq!(state,
            vec![Statement::Expression(Expression::Binary {
                op: BinaryOp::Multiply,
                left: Box::new(Expression::Binary {
                    op: BinaryOp::Add,
                    left: Box::new(Expression::Number(1)),
                    right: Box::new(Expression::Number(2)),
                }),
                right: Box::new(Expression::Number(3)),
            })]
        );
    }

    #[test]
    fn subtraction_is_left_associative() {
        let mut parser = Parser::new();
        let state = parser.parse("8 - 3 - 1").unwrap();

        assert_eq!(state,
            vec![Statement::Expression(Expression::Binary {
                op: BinaryOp::Subtract,
                left: Box::new(Expression::Binary {
                    op: BinaryOp::Subtract,
                    left: Box::new(Expression::Number(8)),
                    right: Box::new(Expression::Number(3)),
                }),
                right: Box::new(Expression::Number(1)),
            })]
        );
    }

    #[test]
    fn less_than_has_precedence_over_equality() {
        let mut parser = Parser::new();
        let state = parser.parse("1 == 2 < 3").unwrap();

        assert_eq!(state,
            vec![Statement::Expression(Expression::Binary {
                op: BinaryOp::Equal,
                left: Box::new(Expression::Number(1)),
                right: Box::new(Expression::Binary {
                    op: BinaryOp::LessThan,
                    left: Box::new(Expression::Number(2)),
                    right: Box::new(Expression::Number(3)),
                }),
            })]
        );
    }

    #[test]
    fn variable_declaration() {
        let mut parser = Parser::new();
        let state = parser.parse("var test = 1;").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Var { 
                name: "test".to_string(), 
                value: Expression::Number(1)
            }]
        );
    }

    #[test]
    fn variable_print() {
        let mut parser = Parser::new();
        let state = parser.parse("var x = 1 + 2 * 3;\nprint(x);").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Var { 
                name: "x".to_string(), 
                value: Expression::Binary { 
                    op: BinaryOp::Add, 
                    left: Box::new(Expression::Number(1)),
                    right: Box::new(Expression::Binary { 
                        op: BinaryOp::Multiply, 
                        left: Box::new(Expression::Number(2)), 
                        right: Box::new(Expression::Number(3))
                    })
                }
            }, Statement::Print(Expression::Variable("x".to_string()))]
        );
    }

    #[test]
    fn assign_variable() {
        let mut parser = Parser::new();
        let state = parser.parse("test = 1;").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Assign { 
                name: "test".to_string(), 
                value: Expression::Number(1)
            }]
        );
    }

    #[test]
    fn read_input() {
        let mut parser = Parser::new();
        let state = parser.parse("var x = read();").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Var { 
                name: "x".to_string(), 
                value: Expression::Read
            }]
        );
    }

    #[test]
    fn if_else_statement() {
        let mut parser = Parser::new();
        let state = parser.parse("if 1 == 1 {\nprint(1);\n} else {\nprint(2);\n}").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::If { 
                condition: Expression::Binary { 
                    op: BinaryOp::Equal,
                    left: Box::new(Expression::Number(1)),
                    right: Box::new(Expression::Number(1))
                },
                then_branch: vec![
                    Statement::Print(Expression::Number(1))
                ],
                else_branch: vec![
                    Statement::Print(Expression::Number(2))
                ]
            }]
        );
    }

    #[test]
    fn if_statement() {
        let mut parser = Parser::new();
        let state = parser.parse("if 1 == 1 {\nprint(1);\n}").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::If { 
                condition: Expression::Binary { 
                    op: BinaryOp::Equal,
                    left: Box::new(Expression::Number(1)),
                    right: Box::new(Expression::Number(1))
                },
                then_branch: vec![
                    Statement::Print(Expression::Number(1))
                ],
                else_branch: vec![]
            }]
        );
    }

    #[test]
    fn while_statement() {
        let mut parser = Parser::new();
        let state = parser.parse("while 1 == 1 {\nprint(1);\n}").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::While { 
                condition: Expression::Binary { 
                    op: BinaryOp::Equal,
                    left: Box::new(Expression::Number(1)),
                    right: Box::new(Expression::Number(1))
                },
                body: vec![
                    Statement::Print(Expression::Number(1))
                ]
            }]
        );
    }

    #[test]
    fn string_definition() {
        let mut parser = Parser::new();
        let state = parser.parse("\"test\"").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Expression(Expression::String("test".to_string()))]
        );
    }

    #[test]
    fn string_single_quote_definition() {
        let mut parser = Parser::new();
        let state = parser.parse("'test'").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Expression(Expression::String("test".to_string()))]
        );
    }

    #[test]
    fn variable_string() {
        let mut parser = Parser::new();
        let state = parser.parse("var x = \"test\";print(x);").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Var { 
                name: "x".to_string(),
                value: Expression::String("test".to_string())
            }, Statement::Print(Expression::Variable("x".to_string()))]
        );
    }

    #[test]
    fn string_number_addition() {
        let mut parser = Parser::new();
        let state = parser.parse("\"test\" + 1").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Expression(Expression::Binary { 
                op: BinaryOp::Add,
                left: Box::new(Expression::String("test".to_string())), 
                right: Box::new(Expression::Number(1))
            })]
        );
    }

    #[test]
    fn function_with_argument() {
        let mut parser = Parser::new();
        let state = parser.parse("fn test(a) { print(a);return; } test(1);").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Function { 
                name: "test".to_string(),
                parameters: vec!["a".to_string()],
                body: vec![
                    Statement::Print(Expression::Variable("a".to_string())),
                    Statement::Return(None)
                ]
            }, Statement::Expression(Expression::Call {
                name: "test".to_string(),
                arguments: vec![Expression::Number(1)]
            })]
        );
    }

    #[test]
    fn function_assign() {
        let mut parser = Parser::new();
        let state = parser.parse("var x = 1;fn test(a) { return a + 1; } x = test(1);").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![
                Statement::Var { 
                    name: "x".to_string(),
                    value: Expression::Number(1)
                },
                Statement::Function { 
                    name: "test".to_string(),
                    parameters: vec!["a".to_string()],
                    body: vec![
                        Statement::Return(Some(Expression::Binary { 
                            op: BinaryOp::Add,
                            left: Box::new(Expression::Variable("a".to_string())),
                            right: Box::new(Expression::Number(1))
                        }))
                    ]
                }, Statement::Assign { 
                    name: "x".to_string(),
                    value: Expression::Call {
                        name: "test".to_string(),
                        arguments: vec![Expression::Number(1)]
                    }
                }
            ]
        );
    }

    #[test]
    fn read_file() {
        let mut parser = Parser::new();
        let state = parser.parse("var text = read_file(\"input.txt\");print(text);").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Var {
                name: "text".to_string(),
                value: Expression::FileRead("input.txt".to_string())
            }, Statement::Print(Expression::Variable("text".to_string()))]
        );
    }

    #[test]
    fn write_file() {
        let mut parser = Parser::new();
        let state = parser.parse("write_file(\"output.txt\", \"abc\");").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::FileWrite { 
                file: "output.txt".to_string(),
                value: Expression::String("abc".to_string())
            }]
        );
    }

    #[test]
    fn delete_file() {
        let mut parser = Parser::new();
        let state = parser.parse("var deleted = delete_file(\"input.txt\");print(deleted);").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Var {
                name: "deleted".to_string(),
                value: Expression::FileDelete("input.txt".to_string())
            }, Statement::Print(Expression::Variable("deleted".to_string()))]
        );
    }

    #[test]
    fn exists_file() {
        let mut parser = Parser::new();
        let state = parser.parse("var exists = exists_file(\"input.txt\");print(exists);").unwrap();

        println!("{:#?}", state);
        assert_eq!(state,
            vec![Statement::Var {
                name: "exists".to_string(),
                value: Expression::FileExists("input.txt".to_string())
            }, Statement::Print(Expression::Variable("exists".to_string()))]
        );
    }
}
