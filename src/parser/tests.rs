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
