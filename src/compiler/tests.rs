#[cfg(test)]
mod tests {
    use crate::{compiler::Compiler, vm::{Environment, Instruction, Value}};

    #[test]
    fn simple_addition() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("1 + 2").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, [
            Instruction::Push(Value::Integer(1)),
            Instruction::Push(Value::Integer(2)),
            Instruction::Add,
            Instruction::Halt,
        ]);
    }

    #[test]
    fn string() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("\"test\"").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, [
            Instruction::Push(Value::String("test".to_string())),
            Instruction::Halt,
        ]);
    }

    #[test]
    fn string_concat() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("\"test\" + 1").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, [
            Instruction::Push(Value::String("test".to_string())),
            Instruction::Push(Value::Integer(1)),
            Instruction::Add,
            Instruction::Halt,
        ]);
    }

    #[test]
    fn print() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("print(1);").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::Integer(1)),
            Instruction::Print,
            Instruction::Halt,
        ]);
    }

    #[test]
    fn variable_declaration() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var x = 1;").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::Integer(1)),
            Instruction::Store(0),
            Instruction::Halt,
        ]);
    }

    #[test]
    fn variable_print() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var x = 1;\nprint(x);").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::Integer(1)),
            Instruction::Store(0),
            Instruction::Load(0),
            Instruction::Print,
            Instruction::Halt,
        ]);
    }

    #[test]
    fn variable_assign() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var x = 1;\nx = 2;").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::Integer(1)),
            Instruction::Store(0),
            Instruction::Push(Value::Integer(2)),
            Instruction::Store(0),
            Instruction::Halt,
        ]);
    }

    #[test]
    fn read_variable() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var x = 1;\nx = read();").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::Integer(1)),
            Instruction::Store(0),
            Instruction::Read,
            Instruction::Store(0),
            Instruction::Halt,
        ]);
    }

    #[test]
    fn if_else_condition() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("if 1 < 10 { print(10); } else { print(0); }").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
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
        ]);
    }

    #[test]
    fn if_condition() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("if 1 < 10 { print(10); }").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::Integer(1)),
            Instruction::Push(Value::Integer(10)),
            Instruction::LessThan,
            Instruction::JumpIfFalse(6),
            Instruction::Push(Value::Integer(10)),
            Instruction::Print,
            Instruction::Halt,
        ]);
    }

    #[test]
    fn while_condition() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var x = 0;\nwhile x < 10 { print(x); x = x + 1; }").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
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
        ]);
    }

    #[test]
    fn function_with_argument() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("fn test(a) { print(a);return; } test(1);").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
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
        ]);
    }

    #[test]
    fn function_return_assign() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var x = 1;fn test(a) { return a + 1; } x = test(1);").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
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
        ]);
    }

    #[test]
    fn read_file() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var text = read_file(\"input.txt\");print(text);").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::String("input.txt".to_string())),            
            Instruction::FileRead,
            Instruction::Store(0),
            Instruction::Load(0),
            Instruction::Print,
            Instruction::Halt,
        ]);
    }

    #[test]
    fn write_file() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("write_file(\"output.txt\", \"abc\");").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::String("abc".to_string())),
            Instruction::Push(Value::String("output.txt".to_string())),
            Instruction::FileWrite,
            Instruction::Halt,
        ]);
    }

    #[test]
    fn delete_file() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var deleted = delete_file(\"input.txt\");print(deleted);").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::String("input.txt".to_string())),            
            Instruction::FileDelete,
            Instruction::Store(0),
            Instruction::Load(0),
            Instruction::Print,
            Instruction::Halt,
        ]);
    }

    #[test]
    fn exists_file() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var exists = exists_file(\"input.txt\");print(exists);").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::String("input.txt".to_string())),            
            Instruction::FileExists,
            Instruction::Store(0),
            Instruction::Load(0),
            Instruction::Print,
            Instruction::Halt,
        ]);
    }
}