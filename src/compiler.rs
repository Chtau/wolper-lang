use std::collections::HashMap;

use anyhow::{Ok, bail};

use crate::{parser::{BinaryOp, Expression, Parser, Statement}, vm::{Environment, Instruction, Value}};

struct FunctionInfo {
    entry_pc: usize,
    arity: usize,
    local_count: usize
}

struct FunctionPlaceholder {
    call_instructions: Vec<usize>
}

pub(crate) struct Compiler {
    parser: Parser,
    env: Environment,
    function_tables: HashMap<String, FunctionInfo>,
    function_placeholders: HashMap<String, FunctionPlaceholder>
}

impl Compiler {
    pub(crate) fn new(env: &Environment) -> Self {
        Self { 
            parser: Parser::new(),
            env: env.clone(),
            function_tables: HashMap::new(),
            function_placeholders: HashMap::new()
        }
    }

    pub(crate) fn compile(&mut self, code: &str) -> anyhow::Result<Vec<Instruction>> {
        let statements = self.parser.parse(code)?;

        let mut instructions = vec![];
        let mut slot_index = HashMap::new();
        self.compile_statements(&mut instructions, &mut slot_index, &statements)?;
        instructions.push(Instruction::Halt);

        // handling functions
        for statement in &statements {
            if let Statement::Function { name, parameters, body } = statement {
                let entry_pc = instructions.len();
                // Record entry_pc, set up parameter slots, compile body into instructions.
                let mut fn_slot_index: HashMap<String, usize> = parameters
                    .iter()
                    .enumerate()
                    .map(|(slot, name)| (name.clone(), slot))
                    .collect();
                self.compile_statements(&mut instructions, &mut fn_slot_index, body).unwrap();
                self.function_tables.insert(name.to_string(), FunctionInfo { 
                    entry_pc: entry_pc,
                    arity: parameters.len(),
                    local_count: fn_slot_index.len()
                });
            }
        }
        for (name, fn_placeholder) in &self.function_placeholders {
            let func = &self.function_tables[name];
            for inst in &fn_placeholder.call_instructions {
                instructions[*inst] = Instruction::Call { 
                    target: func.entry_pc,
                    argument_count: func.arity,
                    local_count: func.local_count
                };
            }
        }

        println!("Compile result: {:#?}", instructions);

        Ok(instructions)
    }

    fn compile_statements(&mut self, instructions: &mut Vec<Instruction>, slot_index: &mut HashMap<String, usize>, statements: &Vec<Statement>) -> anyhow::Result<()> {
        for statement in statements {
            self.code_gen_statement(slot_index, statement, instructions)?;
        }
        Ok(())
    }

    fn code_gen_statement(&mut self, slot_index: &mut HashMap<String, usize>, statement: &Statement, instructions: &mut Vec<Instruction>) -> anyhow::Result<()> {
        match statement {
            Statement::Var { name, value } => {
                if slot_index.contains_key(name) {
                    bail!("already declared variable with the same name in scope. {}", name);
                }
                // generate a new slot with the variable declaration
                let slot = slot_index.len();
                slot_index.insert(name.clone(), slot);
                self.code_gen_expression(slot_index, value, instructions)?;
                instructions.push(Instruction::Store(slot));
            },
            Statement::Assign { name, value } => {
                let slot = slot_index.get(name).unwrap().clone();
                self.code_gen_expression(slot_index, value, instructions)?;
                instructions.push(Instruction::Store(slot));
            },
            Statement::Print(expression) => {
                self.code_gen_expression(slot_index, expression, instructions)?;
                instructions.push(Instruction::Print);
            },
            Statement::If { condition, then_branch, else_branch } => {
                self.code_gen_expression(slot_index, condition, instructions)?;
                // instruction index for the jump over the then branch to be later replaced after the instructions are evaluated
                let false_jump = instructions.len();
                instructions.push(Instruction::JumpIfFalse(usize::MAX));

                for statement in then_branch {
                    self.code_gen_statement(slot_index, statement, instructions)?;
                }

                if else_branch.is_empty() {
                    // replace false jump to be after the end of the then branch because there is no else branch
                    instructions[false_jump] = Instruction::JumpIfFalse(instructions.len());
                } else {
                    // instruction index for the jump over the else branch which is replaced after the instructions are evaluated
                    let end_jump = instructions.len();
                    instructions.push(Instruction::Jump(usize::MAX));

                    // replace false jump to be the start of the else branch
                    let else_start = instructions.len();
                    instructions[false_jump] = Instruction::JumpIfFalse(else_start);

                    for statement in else_branch {
                        self.code_gen_statement(slot_index, statement, instructions)?;
                    }

                    // replace the jump over the else branch
                    instructions[end_jump] = Instruction::Jump(instructions.len());
                }
            },
            Statement::While { condition, body } => {
                let loop_start = instructions.len();

                self.code_gen_expression(slot_index, condition, instructions)?;
                // instruction index for the jump to the exit to be later replaced after the instructions are evaluated
                let exit_jump = instructions.len();
                instructions.push(Instruction::JumpIfFalse(usize::MAX));

                for statement in body {
                    self.code_gen_statement(slot_index, statement, instructions)?;
                }

                // jump to the start to evaluate the loop condition again
                instructions.push(Instruction::Jump(loop_start));
                // replace the exit jump
                instructions[exit_jump] = Instruction::JumpIfFalse(instructions.len());
            },
            Statement::Function { name: _, parameters: _, body: _ } => {
                // functions are compiled in an extra pass
            },
            Statement::Expression(expr) => {
                self.code_gen_expression(slot_index, expr, instructions)?;
            },
            Statement::Return(expr) => {
                if let Some(expr) = expr {
                    self.code_gen_expression(slot_index, expr, instructions)?;
                    instructions.push(Instruction::ReturnValue);
                } else {
                    instructions.push(Instruction::Return);
                }
            },
            Statement::FileWrite { file, value } => {
                self.code_gen_expression(slot_index, value, instructions)?;
                instructions.push(Instruction::Push(Value::String(file.to_string())));
                instructions.push(Instruction::FileWrite);
            }
        }
        Ok(())
    }

    fn code_gen_expression(self: &mut Self, slot_index: &mut HashMap<String, usize>, expr: &Expression, instructions: &mut Vec<Instruction>) -> anyhow::Result<()> {
        match expr {
            Expression::Number(value) => {
                instructions.push(Instruction::Push(Value::Integer(*value)));
            },
            Expression::String(value) => {
                instructions.push(Instruction::Push(Value::String(value.clone())));
            },
            Expression::Variable(name) => {
                let slot = slot_index.get(name).unwrap();
                instructions.push(Instruction::Load(*slot));
            },
            Expression::Binary { op, left, right } => {
                // Emit operands first, then the operation: this is RPN order.
                self.code_gen_expression(slot_index, left, instructions)?;
                self.code_gen_expression(slot_index, right, instructions)?;

                let instruction = match op {
                    BinaryOp::Add => Instruction::Add,
                    BinaryOp::Subtract => Instruction::Sub,
                    BinaryOp::Multiply => Instruction::Mul,
                    BinaryOp::Divide => Instruction::Div,
                    BinaryOp::LessThan => Instruction::LessThan,
                    BinaryOp::Equal => Instruction::Equal
                };

                instructions.push(instruction);
            },
            Expression::Call { name, arguments } => {
                for expr in arguments {
                    self.code_gen_expression(slot_index, expr, instructions)?;
                }
                if self.function_placeholders.contains_key(name) {
                    self.function_placeholders.get_mut(name).unwrap().call_instructions.push(instructions.len());
                } else {
                    self.function_placeholders.insert(name.to_string(), FunctionPlaceholder { 
                        call_instructions: vec![instructions.len()]
                    });
                }
                
                instructions.push(Instruction::Jump(usize::MAX));
            },
            Expression::Read => {
                instructions.push(Instruction::Read);
            }
            Expression::FileRead(file) => {
                instructions.push(Instruction::Push(Value::String(file.to_string())));
                instructions.push(Instruction::FileRead);
            },
            Expression::FileDelete(file) => {
                instructions.push(Instruction::Push(Value::String(file.to_string())));
                instructions.push(Instruction::FileDelete);
            },
            Expression::FileExists(file) => {
                instructions.push(Instruction::Push(Value::String(file.to_string())));
                instructions.push(Instruction::FileExists);
            }
        }
        Ok(())
    }
}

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