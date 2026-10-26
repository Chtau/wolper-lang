use std::collections::HashMap;

use anyhow::Ok;

use crate::{parser::{BinaryOp, Expression, Parser, Statement}, vm::{Environment, Instruction, Value}};

pub(crate) struct Compiler {
    parser: Parser,
    env: Environment,
    slot_index: HashMap<String, usize>
}

impl Compiler {
    pub(crate) fn new(env: &Environment) -> Self {
        Self { 
            parser: Parser::new(),
            env: env.clone(),
            slot_index: HashMap::new()
        }
    }

    pub(crate) fn compile(&mut self, code: &str) -> anyhow::Result<Vec<Instruction>> {
        self.slot_index.clear();
        let statements = self.parser.parse(code)?;
        let instr = self.compile_statements(statements)?;
        println!("Compile result: {:#?}", instr);

        Ok(instr)
    }

    fn compile_statements(&mut self, statements: Vec<Statement>) -> anyhow::Result<Vec<Instruction>> {
        let mut instructions = vec![];

        for statement in statements {
            self.code_gen_statement(&statement, &mut instructions);
        }
        instructions.push(Instruction::Halt);
        Ok(instructions)
    }

    fn code_gen_statement(&mut self, statement: &Statement, instructions: &mut Vec<Instruction>) {
        match statement {
            Statement::Var { name, value } => {
                // generate a new slot with the variable declaration
                let slot = self.slot_index.len();
                self.slot_index.insert(name.clone(), slot);
                self.code_gen_expression(value, instructions);
                instructions.push(Instruction::Store(slot));
            },
            Statement::Assign { name, value } => {
                let slot = self.slot_index.get(name).unwrap();
                self.code_gen_expression(value, instructions);
                instructions.push(Instruction::Store(*slot));
            },
            Statement::Read { name, int } => {
                let slot = self.slot_index.get(name).unwrap();
                if *int {
                    instructions.push(Instruction::ReadInt);    
                } else {
                    instructions.push(Instruction::ReadString);
                }
                instructions.push(Instruction::Store(*slot));
            },
            Statement::Print(expression) => {
                self.code_gen_expression(expression, instructions);
                instructions.push(Instruction::Print);
            },
            Statement::If { condition, then_branch, else_branch } => {
                self.code_gen_expression(condition, instructions);
                // instruction index for the jump over the then branch to be later replaced after the instructions are evaluated
                let false_jump = instructions.len();
                instructions.push(Instruction::JumpIfFalse(usize::MAX));

                for statement in then_branch {
                    self.code_gen_statement(statement, instructions);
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
                        self.code_gen_statement(statement, instructions);
                    }

                    // replace the jump over the else branch
                    instructions[end_jump] = Instruction::Jump(instructions.len());
                }
            },
            Statement::While { condition, body } => {
                let loop_start = instructions.len();

                self.code_gen_expression(condition, instructions);
                // instruction index for the jump to the exit to be later replaced after the instructions are evaluated
                let exit_jump = instructions.len();
                instructions.push(Instruction::JumpIfFalse(usize::MAX));

                for statement in body {
                    self.code_gen_statement(statement, instructions);
                }

                // jump to the start to evaluate the loop condition again
                instructions.push(Instruction::Jump(loop_start));
                // replace the exit jump
                instructions[exit_jump] = Instruction::JumpIfFalse(instructions.len());
            },
        }
    }

    fn code_gen_expression(self: &Self, expr: &Expression, instructions: &mut Vec<Instruction>) {
        match expr {
            Expression::Number(value) => {
                instructions.push(Instruction::Push(Value::Integer(*value)));
            },
            Expression::String(value) => {
                instructions.push(Instruction::Push(Value::String(value.clone())));
            },
            Expression::Variable(name) => {
                let slot = self.slot_index.get(name).unwrap();
                instructions.push(Instruction::Load(*slot));
            },
            Expression::Binary { op, left, right } => {
                // Emit operands first, then the operation: this is RPN order.
                self.code_gen_expression(left, instructions);
                self.code_gen_expression(right, instructions);

                let instruction = match op {
                    BinaryOp::Add => Instruction::Add,
                    BinaryOp::Subtract => Instruction::Sub,
                    BinaryOp::Multiply => Instruction::Mul,
                    BinaryOp::Divide => Instruction::Div,
                    BinaryOp::LessThan => Instruction::LessThan,
                    BinaryOp::Equal => Instruction::Equal
                };

                instructions.push(instruction);
            }
        }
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
            Instruction::Print,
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
            Instruction::Print,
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
            Instruction::Print,
            Instruction::Halt,
        ]);
    }

    #[test]
    fn print() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("print 1;").unwrap();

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
        let instructions = compiler.compile("var x = 1;\nprint x;").unwrap();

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
        let instructions = compiler.compile("var x = 1;\nread x;").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::Integer(1)),
            Instruction::Store(0),
            Instruction::ReadString,
            Instruction::Store(0),
            Instruction::Halt,
        ]);
    }

    #[test]
    fn read_int_variable() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("var x = 1;\nread_int x;").unwrap();

        println!("{:#?}", instructions);
        assert_eq!(instructions, vec![
            Instruction::Push(Value::Integer(1)),
            Instruction::Store(0),
            Instruction::ReadInt,
            Instruction::Store(0),
            Instruction::Halt,
        ]);
    }

    #[test]
    fn if_else_condition() {
        let mut compiler = Compiler::new(&Environment {  });
        let instructions = compiler.compile("if 1 < 10 { print 10; } else { print 0; }").unwrap();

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
        let instructions = compiler.compile("if 1 < 10 { print 10; }").unwrap();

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
        let instructions = compiler.compile("var x = 0;\nwhile x < 10 { print x; x = x + 1; }").unwrap();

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
}