#[cfg(test)]
mod tests {
    use crate::{
        compiler::source_map::SourceSpan,
        parser::{
            BinaryOp, ExpressionKind as E, Parser, StatementKind as S,
            models::{AssignTarget, ClassField, ClassMethod},
        },
    };

    #[test]
    fn binary_precedence_and_associativity() {
        let statements = Parser::new()
            .parse("1 + 2 * 3; 8 - 3 - 1; 1 == 2 < 3;")
            .unwrap();
        let S::Expression(add) = &statements[0].kind else {
            panic!("expected expression")
        };
        let E::Binary {
            op: BinaryOp::Add,
            left,
            right,
        } = &add.kind
        else {
            panic!("expected addition")
        };
        assert!(matches!(left.kind, E::Number(1)));
        assert!(matches!(
            right.kind,
            E::Binary {
                op: BinaryOp::Multiply,
                ..
            }
        ));
        let S::Expression(sub) = &statements[1].kind else {
            panic!("expected expression")
        };
        let E::Binary {
            op: BinaryOp::Subtract,
            left,
            right,
        } = &sub.kind
        else {
            panic!("expected subtraction")
        };
        assert!(matches!(
            left.kind,
            E::Binary {
                op: BinaryOp::Subtract,
                ..
            }
        ));
        assert!(matches!(right.kind, E::Number(1)));
        let S::Expression(equal) = &statements[2].kind else {
            panic!("expected expression")
        };
        let E::Binary {
            op: BinaryOp::Equal,
            right,
            ..
        } = &equal.kind
        else {
            panic!("expected equality")
        };
        assert!(matches!(
            right.kind,
            E::Binary {
                op: BinaryOp::LessThan,
                ..
            }
        ));
    }

    #[test]
    fn parenthesized_expression_changes_precedence() {
        let statements = Parser::new().parse("(1 + 2) * 3").unwrap();
        let S::Expression(expr) = &statements[0].kind else {
            panic!("expected expression")
        };
        let E::Binary {
            op: BinaryOp::Multiply,
            left,
            right,
        } = &expr.kind
        else {
            panic!("expected multiplication")
        };
        assert!(matches!(
            left.kind,
            E::Binary {
                op: BinaryOp::Add,
                ..
            }
        ));
        assert!(matches!(right.kind, E::Number(3)));
    }

    #[test]
    fn variables_assignments_print_and_input() {
        let statements = Parser::new()
            .parse("var x = read(); x = 1; print(x);")
            .unwrap();
        assert!(
            matches!(&statements[0].kind, S::Var { name, value } if name == "x" && matches!(value.kind, E::Read))
        );
        assert!(
            matches!(&statements[1].kind, S::Assign { target: AssignTarget::Variable(name), value } if name == "x" && matches!(value.kind, E::Number(1)))
        );
        assert!(
            matches!(&statements[2].kind, S::Print(value) if matches!(&value.kind, E::Variable(name) if name == "x"))
        );
    }

    #[test]
    fn branches_and_loops() {
        let statements = Parser::new()
            .parse("if 1 == 1 { print(1); } else { print(2); } while 1 < 2 { print(3); }")
            .unwrap();
        let S::If {
            condition,
            then_branch,
            else_branch,
        } = &statements[0].kind
        else {
            panic!("expected if")
        };
        assert!(matches!(
            condition.kind,
            E::Binary {
                op: BinaryOp::Equal,
                ..
            }
        ));
        assert!(matches!(then_branch[0].kind, S::Print(_)));
        assert!(matches!(else_branch[0].kind, S::Print(_)));
        assert!(
            matches!(&statements[1].kind, S::While { condition, body } if matches!(condition.kind, E::Binary { op: BinaryOp::LessThan, .. }) && matches!(body[0].kind, S::Print(_)))
        );
    }

    #[test]
    fn functions_and_calls() {
        let statements = Parser::new()
            .parse("fn test(a) { return a + 1; } var x = test(1);")
            .unwrap();
        let S::Function(f) = &statements[0].kind else {
            panic!("expected function")
        };
        assert_eq!(f.name, "test");
        assert_eq!(f.parameters, ["a"]);
        assert!(
            matches!(&f.body[0].kind, S::Return(Some(e)) if matches!(e.kind, E::Binary { op: BinaryOp::Add, .. }))
        );
        assert!(
            matches!(&statements[1].kind, S::Var { value, .. } if matches!(&value.kind, E::Call { name, arguments, .. } if name == "test" && matches!(arguments[0].kind, E::Number(1))))
        );
    }

    #[test]
    fn file_operations_and_strings() {
        let statements = Parser::new().parse("var x = read_file('in'); write_file(\"out\", \"abc\"); var d = delete_file('in'); var e = exists_file('in');").unwrap();
        assert!(
            matches!(&statements[0].kind, S::Var { value, .. } if matches!(&value.kind, E::FileRead(path) if path == "in"))
        );
        assert!(
            matches!(&statements[1].kind, S::FileWrite { file, value } if file == "out" && matches!(&value.kind, E::String(s) if s == "abc"))
        );
        assert!(
            matches!(&statements[2].kind, S::Var { value, .. } if matches!(&value.kind, E::FileDelete(path) if path == "in"))
        );
        assert!(
            matches!(&statements[3].kind, S::Var { value, .. } if matches!(&value.kind, E::FileExists(path) if path == "in"))
        );
    }

    #[test]
    fn classes_fields_methods_and_member_access() {
        let source = "class Point { priv x = 1; y = 2; fn get() { this.y = this.y + 1; return this.y; } } var p = Point(); var x = p.y; print(p.get()); p.y = 3;";
        let statements = Parser::new().parse(source).unwrap();
        let S::Expression(class) = &statements[0].kind else {
            panic!("expected class")
        };
        let E::Class {
            name,
            fields,
            methods,
            ..
        } = &class.kind
        else {
            panic!("expected class")
        };
        assert_eq!(name, "Point");
        assert!(matches!(&fields[0], ClassField::PrivateField(name, _) if name == "x"));
        assert!(matches!(&fields[1], ClassField::PublicField(name, _) if name == "y"));
        let ClassMethod::PublicMethod(name, method) = &methods[0] else {
            panic!("expected method")
        };
        assert_eq!(name, "get");
        assert!(matches!(
            method.body[0].kind,
            S::Assign {
                target: AssignTarget::Member(_),
                ..
            }
        ));
        assert!(
            matches!(&method.body[1].kind, S::Return(Some(e)) if matches!(e.kind, E::Member(_)))
        );
        assert!(
            matches!(&statements[1].kind, S::Var { value, .. } if matches!(&value.kind, E::Call { name, .. } if name == "Point"))
        );
        assert!(
            matches!(&statements[2].kind, S::Var { value, .. } if matches!(value.kind, E::Member(_)))
        );
        assert!(
            matches!(&statements[3].kind, S::Print(e) if matches!(&e.kind, E::Call { callee: Some(_), .. }))
        );
        assert!(matches!(
            statements[4].kind,
            S::Assign {
                target: AssignTarget::Member(_),
                ..
            }
        ));
    }

    #[test]
    fn throw_and_assert() {
        let statements = Parser::new()
            .parse("throw('error'); assert(1 == 1);")
            .unwrap();
        assert!(
            matches!(&statements[0].kind, S::Throw(e) if matches!(&e.kind, E::String(s) if s == "error"))
        );
        assert!(
            matches!(&statements[1].kind, S::Assert(e) if matches!(e.kind, E::Binary { op: BinaryOp::Equal, .. }))
        );
    }

    #[test]
    fn statements_and_nested_expressions_have_source_spans() {
        let source = "var s = \"é🐇\";\nthrow((s + 2) * 3);";
        let statements = Parser::new().parse(source).unwrap();
        let slice = |span: SourceSpan| &source[span.start..span.end];
        assert_eq!(slice(statements[0].span), "var s = \"é🐇\";");
        let S::Var { value, .. } = &statements[0].kind else {
            panic!("expected var")
        };
        assert_eq!(slice(value.span), "\"é🐇\"");
        assert_eq!(slice(statements[1].span), "throw((s + 2) * 3);");
        let S::Throw(expr) = &statements[1].kind else {
            panic!("expected throw")
        };
        assert_eq!(slice(expr.span), "(s + 2) * 3");
        let E::Binary { left, right, .. } = &expr.kind else {
            panic!("expected binary")
        };
        assert_eq!(slice(left.span), "(s + 2)");
        assert_eq!(slice(right.span), "3");
        let E::Binary { left, right, .. } = &left.kind else {
            panic!("expected nested binary")
        };
        assert_eq!(slice(left.span), "s");
        assert_eq!(slice(right.span), "2");
    }

    #[test]
    fn call_and_receiver_spans_are_preserved() {
        let source = "print(point.get(4));";
        let statements = Parser::new().parse(source).unwrap();
        let S::Print(expr) = &statements[0].kind else {
            panic!("expected print")
        };
        let slice = |span: SourceSpan| &source[span.start..span.end];
        assert_eq!(slice(expr.span), "point.get(4)");
        let E::Call {
            callee: Some(member),
            arguments,
            ..
        } = &expr.kind
        else {
            panic!("expected call")
        };
        assert_eq!(slice(member.object.span), "point");
        assert_eq!(slice(arguments[0].span), "4");
    }
    #[test]
    fn binary_tree_and_spans_match_entire_source() {
        use crate::parser::{Expression, Statement};
        let source = "1 + 2 * 3;";
        let expr = |kind, start, end| Expression {
            kind,
            span: SourceSpan { start, end },
        };
        let expected = Statement {
            span: SourceSpan { start: 0, end: 10 },
            kind: S::Expression(expr(
                E::Binary {
                    op: BinaryOp::Add,
                    left: Box::new(expr(E::Number(1), 0, 1)),
                    right: Box::new(expr(
                        E::Binary {
                            op: BinaryOp::Multiply,
                            left: Box::new(expr(E::Number(2), 4, 5)),
                            right: Box::new(expr(E::Number(3), 8, 9)),
                        },
                        4,
                        9,
                    )),
                },
                0,
                9,
            )),
        };
        assert_eq!(Parser::new().parse(source).unwrap(), vec![expected]);
    }

    #[test]
    fn function_body_call_and_argument_spans_are_exact() {
        let source = "fn f(a) { return a; }\nvar x = f(4);";
        let statements = Parser::new().parse(source).unwrap();
        assert_eq!(statements.len(), 2);
        assert_eq!(
            &source[statements[0].span.start..statements[0].span.end],
            "fn f(a) { return a; }"
        );
        let S::Function(function) = &statements[0].kind else {
            panic!("expected function")
        };
        assert_eq!(function.name, "f");
        assert_eq!(function.parameters, ["a"]);
        assert_eq!(function.body.len(), 1);
        assert_eq!(
            &source[function.body[0].span.start..function.body[0].span.end],
            "return a;"
        );
        let S::Return(Some(value)) = &function.body[0].kind else {
            panic!("expected return value")
        };
        assert!(matches!(&value.kind, E::Variable(name) if name == "a"));
        assert_eq!(&source[value.span.start..value.span.end], "a");
        let S::Var { name, value } = &statements[1].kind else {
            panic!("expected declaration")
        };
        assert_eq!(name, "x");
        assert_eq!(
            &source[statements[1].span.start..statements[1].span.end],
            "var x = f(4);"
        );
        assert_eq!(&source[value.span.start..value.span.end], "f(4)");
        let E::Call {
            name,
            callee,
            arguments,
        } = &value.kind
        else {
            panic!("expected call")
        };
        assert_eq!(name, "f");
        assert!(callee.is_none());
        assert_eq!(arguments.len(), 1);
        assert!(matches!(arguments[0].kind, E::Number(4)));
        assert_eq!(&source[arguments[0].span.start..arguments[0].span.end], "4");
    }

    #[test]
    fn assert_parses_condition_and_span() {
        let source = "assert(2 < 3);";
        let statements = Parser::new().parse(source).unwrap();
        assert_eq!(statements.len(), 1);
        assert_eq!(
            statements[0].span,
            SourceSpan {
                start: 0,
                end: source.len()
            }
        );
        let S::Assert(condition) = &statements[0].kind else {
            panic!("expected assert")
        };
        assert_eq!(&source[condition.span.start..condition.span.end], "2 < 3");
        let E::Binary {
            op: BinaryOp::LessThan,
            left,
            right,
        } = &condition.kind
        else {
            panic!("expected comparison")
        };
        assert!(matches!(left.kind, E::Number(2)));
        assert!(matches!(right.kind, E::Number(3)));
    }

    #[test]
    fn assert_rejects_missing_parentheses_or_condition() {
        for source in ["assert 1;", "assert();", "assert(1;"] {
            assert!(Parser::new().parse(source).is_err(), "accepted {source}");
        }
    }

    #[test]
    fn utf8_offsets_are_bytes_and_not_character_positions() {
        let source = "var text = \"é🐇\";\nthrow(text);";
        let statements = Parser::new().parse(source).unwrap();
        assert_eq!(statements[0].span, SourceSpan { start: 0, end: 20 });
        assert_eq!(statements[1].span, SourceSpan { start: 21, end: 33 });
        let S::Throw(value) = &statements[1].kind else {
            panic!("expected throw")
        };
        assert_eq!(value.span, SourceSpan { start: 27, end: 31 });
        assert!(matches!(&value.kind, E::Variable(name) if name == "text"));
    }

    #[test]
    fn try_catch_rejects_incomplete_syntax() {
        for source in [
            "try {",
            "try {}",
            "try {} catch (e) {",
            "try {} catch () {}",
            "}",
        ] {
            assert!(Parser::new().parse(source).is_err(), "{source}");
        }
    }
    #[test]
    fn rejects_invalid_tokens_unterminated_strings_and_missing_delimiters() {
        for source in [
            "@",
            "var x = @1;",
            "'",
            "\"unfinished",
            "\"escaped \\\"",
            "print 1;",
            "print(1;",
            "throw 1;",
            "throw(1;",
            "read;",
            "read(1);",
            "read_file 'x');",
            "delete_file('x';",
            "exists_file('x';",
            "write_file('x' 1);",
            "write_file('x', 1;",
            "f(1;",
            "fn f {}",
            "fn f( { }",
            "fn f() {",
            "class A {",
            "class A x = 1; }",
            "if (1 == 1) print(1);",
            "if (1 == 1) {",
            "while (1 == 1) {",
            "if (1 == 1) {} else print(1);",
            "var x; 1;",
        ] {
            assert!(Parser::new().parse(source).is_err(), "accepted {source:?}");
        }
    }

    #[test]
    fn eof_after_each_token_is_reported_without_panicking() {
        for source in [
            "var",
            "var x =",
            "print(",
            "throw(",
            "read_file(",
            "write_file(",
            "f(",
            "fn",
            "fn f(",
            "class",
            "class A { priv",
            "if",
            "if (1 == 1)",
            "while",
            "try",
            "try {} catch (",
        ] {
            assert!(Parser::new().parse(source).is_err(), "accepted {source:?}");
        }
    }
}
