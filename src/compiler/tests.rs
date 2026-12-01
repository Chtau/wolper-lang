#[cfg(test)]
mod tests {
    use crate::{
        compiler::Compiler,
        vm::{Environment, Instruction, Value},
    };

    #[test]
    fn simple_addition() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler.compile("1 + 2", "<inline>").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            [
                Instruction::Push(Value::Integer(1)),
                Instruction::Push(Value::Integer(2)),
                Instruction::Add,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn string() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler.compile("\"test\"", "<inline>").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            [
                Instruction::Push(Value::String("test".to_string())),
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn string_concat() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler.compile("\"test\" + 1", "<inline>").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            [
                Instruction::Push(Value::String("test".to_string())),
                Instruction::Push(Value::Integer(1)),
                Instruction::Add,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn print() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler.compile("print(1);", "<inline>").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(1)),
                Instruction::Print,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn variable_declaration() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler.compile("var x = 1;", "<inline>").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(1)),
                Instruction::Store(0),
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn variable_print() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile("var x = 1;\nprint(x);", "<inline>")
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(1)),
                Instruction::Store(0),
                Instruction::Load(0),
                Instruction::Print,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn variable_assign() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler.compile("var x = 1;\nx = 2;", "<inline>").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(1)),
                Instruction::Store(0),
                Instruction::Push(Value::Integer(2)),
                Instruction::Store(0),
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn read_variable() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile("var x = 1;\nx = read();", "<inline>")
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(1)),
                Instruction::Store(0),
                Instruction::Read,
                Instruction::Store(0),
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn if_else_condition() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile("if 1 < 10 { print(10); } else { print(0); }", "<inline>")
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(1)),
                Instruction::Push(Value::Integer(10)),
                Instruction::LessThan,
                Instruction::JumpIfFalse(7),
                Instruction::Push(Value::Integer(10)),
                Instruction::Print,
                Instruction::Jump(9),
                Instruction::Push(Value::Integer(0)),
                Instruction::Print,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn if_condition() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile("if 1 < 10 { print(10); }", "<inline>")
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(1)),
                Instruction::Push(Value::Integer(10)),
                Instruction::LessThan,
                Instruction::JumpIfFalse(6),
                Instruction::Push(Value::Integer(10)),
                Instruction::Print,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn while_condition() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile(
                "var x = 0;\nwhile x < 10 { print(x); x = x + 1; }",
                "<inline>",
            )
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(0)),
                Instruction::Store(0),
                Instruction::Load(0),
                Instruction::Push(Value::Integer(10)),
                Instruction::LessThan,
                Instruction::JumpIfFalse(13),
                Instruction::Load(0),
                Instruction::Print,
                Instruction::Load(0),
                Instruction::Push(Value::Integer(1)),
                Instruction::Add,
                Instruction::Store(0),
                Instruction::Jump(2),
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn function_with_argument() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile("fn test(a) { print(a);return; } test(1);", "<inline>")
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(1)),
                Instruction::Call {
                    target: 3,
                    argument_count: 1,
                    local_count: 1
                },
                Instruction::Halt,
                Instruction::Load(0),
                Instruction::Print,
                Instruction::Return,
            ]
        );
    }

    #[test]
    fn function_return_assign() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile(
                "var x = 1;fn test(a) { return a + 1; } x = test(1);",
                "<inline>",
            )
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::Integer(1)),
                Instruction::Store(0),
                Instruction::Push(Value::Integer(1)),
                Instruction::Call {
                    target: 6,
                    argument_count: 1,
                    local_count: 1
                },
                Instruction::Store(0),
                Instruction::Halt,
                Instruction::Load(0),
                Instruction::Push(Value::Integer(1)),
                Instruction::Add,
                Instruction::ReturnValue,
            ]
        );
    }

    #[test]
    fn read_file() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile(
                "var text = read_file(\"input.txt\");print(text);",
                "<inline>",
            )
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::String("input.txt".to_string())),
                Instruction::FileRead,
                Instruction::Store(0),
                Instruction::Load(0),
                Instruction::Print,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn write_file() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile("write_file(\"output.txt\", \"abc\");", "<inline>")
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::String("abc".to_string())),
                Instruction::Push(Value::String("output.txt".to_string())),
                Instruction::FileWrite,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn delete_file() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile(
                "var deleted = delete_file(\"input.txt\");print(deleted);",
                "<inline>",
            )
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::String("input.txt".to_string())),
                Instruction::FileDelete,
                Instruction::Store(0),
                Instruction::Load(0),
                Instruction::Print,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn exists_file() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile(
                "var exists = exists_file(\"input.txt\");print(exists);",
                "<inline>",
            )
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::String("input.txt".to_string())),
                Instruction::FileExists,
                Instruction::Store(0),
                Instruction::Load(0),
                Instruction::Print,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn class_definition() {
        let mut compiler = Compiler::new(&Environment::default());
        let state = compiler
            .compile(
                r"
class Point {
    priv z = 0;
    y = 1;
    x = 5;

    fn getDistance() {
        return 1 + 2;
    }
}
print('Test');
",
                "<inline>",
            )
            .unwrap();

        println!("{:#?}", state);
        assert!(
            matches!(&state[3], Instruction::ClassInfo { name, methods, private_fields } if name == "Point" && methods.contains_key("getDistance") && private_fields == &["z"])
        );
        assert!(
            state.iter().any(
                |instruction| matches!(instruction, Instruction::SetField(name) if name == "x")
            )
        );
    }

    #[test]
    fn class_instance() {
        let mut compiler = Compiler::new(&Environment::default());
        let state = compiler
            .compile(
                r"
class Point {
    priv z = 0;
    y = 1;
    x = 5;

    fn getDistance() {
        return 1 + 2;
    }
}

var point = Point();
var a = point.x;
print(point.getDistance());
",
                "<inline>",
            )
            .unwrap();

        println!("{:#?}", state);
        assert!(matches!(&state[0], Instruction::NewObject { .. }));
        assert!(
            state.iter().any(
                |instruction| matches!(instruction, Instruction::GetField(name) if name == "x")
            )
        );
        assert!(state.iter().any(|instruction| matches!(instruction, Instruction::CallMethod { name, argument_count: 0 } if name == "getDistance")));
    }

    #[test]
    fn throw_error() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile("throw('error message');", "<inline>")
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::String("error message".to_string())),
                Instruction::Throw,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn throw_error_variable() {
        let mut compiler = Compiler::new(&Environment::default());
        let instructions = compiler
            .compile(
                "var message = 'error message';\nthrow(message);",
                "<inline>",
            )
            .unwrap();

        println!("{:#?}", instructions);
        assert_eq!(
            instructions,
            vec![
                Instruction::Push(Value::String("error message".to_string())),
                Instruction::Store(0),
                Instruction::Load(0),
                Instruction::Throw,
                Instruction::Halt,
            ]
        );
    }
}
