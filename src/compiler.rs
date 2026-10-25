use anyhow::Ok;
use console::style;

use crate::{parser::{BinaryOp, Expression, Parser, Statement}, vm::{Environment, Instruction, Value}};

fn code_gen(expr: &Expression, instructions: &mut Vec<Instruction>) {
    match expr {
        Expression::Number(value) => {
            instructions.push(Instruction::Push(Value::Integer(*value)));
        }
        Expression::Variable(_value) => {
            todo!("Need to map variable name to local slot")
        },
        Expression::Binary { op, left, right } => {
            // Emit operands first, then the operation: this is RPN order.
            code_gen(left, instructions);
            code_gen(right, instructions);

            let instruction = match op {
                BinaryOp::Add => Instruction::Add,
                BinaryOp::Subtract => Instruction::Sub,
                BinaryOp::Multiply => Instruction::Mul,
                BinaryOp::Divide => Instruction::Div,
                _ => unreachable!("only arithmetic operators appear here"),
            };

            instructions.push(instruction);
        }
    }
}

fn compile_expression(source: &str) -> anyhow::Result<Vec<Instruction>> {
    /*let tokens = tokenize(source)?;
    let mut parser = Parser {
        tokens,
        position: 0,
    };

    let expression = parser.parse_expression(0)?;

    if parser.peek() != Token::End {
        anyhow::bail!("unexpected token after expression: {:?}", parser.peek());
    }*/

    let mut instructions = Vec::new();
    /*code_gen(&expression, &mut instructions);
    instructions.push(Instruction::Halt);*/

    Ok(instructions)
}

pub(crate) struct Compiler {
    parser: Parser,
    env: Environment
}

impl Compiler {
    pub(crate) fn new(env: &Environment) -> Self {
        Self { 
            parser: Parser::new(),
            env: env.clone()
        }
    }

    pub(crate) fn execute(&mut self, code: String) -> anyhow::Result<Vec<Instruction>> {
        let statements = self.parser.parse(&code)?;
        let instr = self.compile_statements(statements)?;
        //let instr = compile_expression(&code).unwrap();
        println!("Compile result: {:#?}", instr);

        Ok(instr)
    }

    fn compile_statements(&self, statements: Vec<Statement>) -> anyhow::Result<Vec<Instruction>> {
        let mut instructions = vec![];

        for statement in statements {
            self.code_gen_statement(&statement, &mut instructions);
        }
        instructions.push(Instruction::Halt);
        Ok(instructions)
    }

    fn code_gen_statement(self: &Self, statement: &Statement, instructions: &mut Vec<Instruction>) {
        match statement {
            Statement::Var { name, value } => todo!(),
            Statement::Assign { name, value } => todo!(),
            Statement::Read { name } => todo!(),
            Statement::Print(expression) => self.code_gen_expression(expression, instructions),
            Statement::If { condition, then_branch, else_branch } => todo!(),
            Statement::While { condition, body } => todo!(),
        }
    }

    fn code_gen_expression(self: &Self, expr: &Expression, instructions: &mut Vec<Instruction>) {
        match expr {
            Expression::Number(value) => {
                instructions.push(Instruction::Push(Value::Integer(*value)));
            }
            Expression::Variable(_value) => {
                todo!("Need to map variable name to local slot")
            },
            Expression::Binary { op, left, right } => {
                // Emit operands first, then the operation: this is RPN order.
                code_gen(left, instructions);
                code_gen(right, instructions);

                let instruction = match op {
                    BinaryOp::Add => Instruction::Add,
                    BinaryOp::Subtract => Instruction::Sub,
                    BinaryOp::Multiply => Instruction::Mul,
                    BinaryOp::Divide => Instruction::Div,
                    _ => unreachable!("only arithmetic operators appear here"),
                };

                instructions.push(instruction);
            }
        }
    }
}
