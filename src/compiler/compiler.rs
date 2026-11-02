use std::collections::HashMap;

use anyhow::{Ok, bail};

use crate::{parser::{BinaryOp, Expression, Parser, Statement, parser::{AssignTarget, FunctionDefinition, MemberValue}}, vm::{Environment, Instruction, Value}};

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
            if let Statement::Function(FunctionDefinition { name, parameters, body }) = statement {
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
            Statement::Assign { target, value } => {
                let name = if let AssignTarget::Variable(name) = target {
                    name.to_string()
                } else {
                    anyhow::bail!("unsupported assign code_gen_statement target. Received AssignTarget: {:?}", target)
                };

                let slot = slot_index.get(&name).unwrap().clone();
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
            Statement::Function(_) => {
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
            Expression::Call { callee, name, arguments } => {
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
            },
            Expression::Class { name, inherit_from, fields, methods } => todo!(),
            Expression::This => todo!(),
            Expression::Member(MemberValue { object, property }) => todo!()
        }
        Ok(())
    }
}
