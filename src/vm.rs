use std::{
    fmt::{self, Debug, Display}, io::{self, BufRead, BufReader, Write}
};

use console::style;

use crate::{compiler::Compiler, vm::Value::Integer};

#[derive(Debug, Clone)]
pub(crate) struct Environment {

}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Value {
    Integer(i64),
    Boolean(bool),
}

impl Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Value::Integer(i) => format!("i{}", i),
            Value::Boolean(value) => format!("{}", value),
        };
        write!(f, "{}", value)
    }
}

impl Value {
    fn to_dev(&self) -> String {
        let value = match self {
            Value::Integer(i) => format!("i{}", i),
            Value::Boolean(value) => format!("{}", value),
        };
        format!("{}", style(value).green().bold())
    }
}

#[derive(Debug)]
pub(crate) enum Instruction {
    Halt,
    NoOp,
    Push(Value),
    Pop,
    Load(usize),
    Store(usize),
    Add,
    Sub,
    Mul,
    Div,
    Equal,
    LessThan,
    Jump(usize),
    JumpIfFalse(usize),
    ReadInt,
    Print
} 

impl Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let op = match self {
            Instruction::Halt => "HALT",
            Instruction::NoOp => "NOOP",
            Instruction::Push(_value) => "PUSH",
            Instruction::Add => "ADD",
            Instruction::Pop => "POP",
            Instruction::Load(_) => "LOAD",
            Instruction::Store(_) => "STORE",
            Instruction::Sub => "SUB",
            Instruction::Mul => "MUL",
            Instruction::Div => "DIV",
            Instruction::Equal => "EQUAL",
            Instruction::LessThan => "LESS_THAN",
            Instruction::Jump(_) => "JUMP",
            Instruction::JumpIfFalse(_) => "JUMP_IF_FALSE",
            Instruction::ReadInt => "READ_INT",
            Instruction::Print => "PRINT",
        };
        let suffix: Option<String> = match self {
            Instruction::Halt => None,
            Instruction::NoOp => None,
            Instruction::Push(value) => Some(format!("{}", value.to_dev())),
            Instruction::Add => None,
            Instruction::Pop => None,
            Instruction::Load(value) => Some(format!("{}", style(value).cyan().bold())),
            Instruction::Store(value) => Some(format!("{}", style(value).cyan().bold())),
            Instruction::Sub => None,
            Instruction::Mul => None,
            Instruction::Div => None,
            Instruction::Equal => None,
            Instruction::LessThan => None,
            Instruction::Jump(value) => Some(format!("{}", style(value).yellow().bold())),
            Instruction::JumpIfFalse(value) => Some(format!("{}", style(value).yellow().bold())),
            Instruction::ReadInt => None,
            Instruction::Print => None,
        };
        if let Some(su) = suffix {
            write!(f, "{} {}", style(op).blue().bold(), su)
        } else {
            write!(f, "{}", style(op).blue().bold())
        }
    }
}

pub(crate) struct Runtime {
    pc: usize,
    stack: Vec<Value>,
    locals: Vec<Option<Value>>,
}

pub(crate) struct VM {
    env: Environment,
    runtime: Runtime
}

impl VM {
    pub(crate) fn new() -> VM {
        VM { 
            env: { Environment {  } },
            runtime: { Runtime { pc: 0, stack: vec![], locals: vec![None; 100] }}
        }
    }

    pub(crate) fn run(&mut self, code: String) -> anyhow::Result<()> {
        println!("Run vam from env: {:?}", self.env);
        println!("VM received code => {}", code);
        let mut compiler = Compiler::new(&self.env);
        let code_instructions = compiler.execute(code)?;
        
        /*let code_instructions: Vec<Instruction> = vec![
            Instruction::Push(Value::Integer(1)), Instruction::Push(Value::Integer(2)), 
            Instruction::Add, Instruction::NoOp, Instruction::Halt
        ];*/
        /*let code_instructions: Vec<Instruction> = vec![
            Instruction::Push(Value::Integer(10)),
            Instruction::Store(0), // x = 10

            Instruction::Push(Value::Integer(3)),
            Instruction::Store(1), // y = 3

            Instruction::Load(0),  // load x
            Instruction::Load(1),  // load y
            Instruction::Add,      // x + y
            Instruction::Store(0), // save result back to x

            Instruction::Load(0),
            Instruction::Print,
            Instruction::Halt,
        ];*/

        fn instruction_additional_line(msg: String) {
            println!("             {}", msg);
        }

        loop {
            if self.runtime.pc >= code_instructions.len() {
                break;
            }
            let instruction = &code_instructions[self.runtime.pc];
            self.runtime.pc += 1;

            println!("Instruction: {}", instruction);
            match instruction {
                Instruction::Halt => {
                    println!("Exit code from instruction");
                    break;
                },
                Instruction::NoOp => { },
                Instruction::Push(value) => {
                    self.runtime.stack.push(value.to_owned());
                },
                Instruction::Add => {
                    let values = self.get_integer_stack_values();
                    if let Some((a, b)) = values {
                        let value = Value::Integer(a.wrapping_add(b));
                        instruction_additional_line(format!("Value: {}", &value.to_dev()));
                        self.runtime.stack.push(value);
                    } else {
                        continue;
                    }
                },
                Instruction::Pop => {
                    let value = self.runtime.stack.pop().unwrap();
                    instruction_additional_line(format!("Removed value from stack: {}", &value.to_dev()));
                },
                Instruction::Load(slot) => {
                    let value_opt = self.runtime.locals.get(*slot);
                    if let Some(Some(value)) = value_opt {
                        instruction_additional_line(format!("Value: {}", value.to_dev()));
                        self.runtime.stack.push(*value);
                    } else {
                        println!("{} => {} Stack is empty", Instruction::NoOp, style("reason:").red());
                    }
                },
                Instruction::Store(slot) => {
                    let value = self.runtime.stack.pop().unwrap();
                    self.runtime.locals.insert(*slot, Some(value));
                },
                Instruction::Sub => {
                    let values = self.get_integer_stack_values();
                    if let Some((a, b)) = values {
                        let value = Value::Integer(a.wrapping_sub(b));
                        instruction_additional_line(format!("Value: {}", &value.to_dev()));
                        self.runtime.stack.push(value);
                    } else {
                        continue;
                    }
                },
                Instruction::Mul => {
                    let values = self.get_integer_stack_values();
                    if let Some((a, b)) = values {
                        let value = Value::Integer(a.wrapping_mul(b));
                        instruction_additional_line(format!("Value: {}", &value.to_dev()));
                        self.runtime.stack.push(value);
                    } else {
                        continue;
                    }
                },
                Instruction::Div => {
                    let values = self.get_integer_stack_values();
                    if let Some((a, b)) = values {
                        let value = Value::Integer(a.wrapping_div(b));
                        instruction_additional_line(format!("Value: {}", &value.to_dev()));
                        self.runtime.stack.push(value);
                    } else {
                        continue;
                    }
                },
                Instruction::Equal => {
                    let values = self.get_integer_stack_values();
                    if let Some((a, b)) = values {
                        let value = Value::Boolean(a == b);
                        instruction_additional_line(format!("Value: {}", &value.to_dev()));
                        self.runtime.stack.push(value);
                    } else {
                        continue;
                    }
                },
                Instruction::LessThan => {
                    let values = self.get_integer_stack_values();
                    if let Some((a, b)) = values {
                        let value = Value::Boolean(a < b);
                        instruction_additional_line(format!("Value: {}", &value.to_dev()));
                        self.runtime.stack.push(value);
                    } else {
                        continue;
                    }
                },
                Instruction::Jump(pc) => {
                    self.runtime.pc = *pc;
                },
                Instruction::JumpIfFalse(pc) => {
                    let v = self.runtime.stack.pop();
                    if let Some(Value::Boolean(b)) = v {
                        instruction_additional_line(format!("Value: {}", &b));
                        if !b {
                            if pc >= &code_instructions.len() {
                                println!("{} => {} Jump target is out of range. Code: {} PC: {}", Instruction::NoOp, style("reason:").red(), &code_instructions.len(), pc);
                                continue;
                            }
                            self.runtime.pc = *pc;
                            continue;
                        }
                    } else {
                        if v.is_some() {
                            println!("{} => {} Stack value has wrong type: {}", Instruction::NoOp, style("reason:").red(), v.unwrap());
                        } else {
                            println!("{} => {} Stack is empty", Instruction::NoOp, style("reason:").red());
                        }
                    }
                },
                Instruction::ReadInt => {
                    let mut line = String::new();
                    let bytes = BufReader::new(io::stdin()).read_line(&mut line)?;

                    if bytes == 0 {
                        println!("{} => {} Expected integer input, reached EOF", Instruction::NoOp, style("reason:").red());
                        continue;
                    }

                    let value = line.trim().parse::<i64>()?;
                    self.runtime.stack.push(Value::Integer(value));
                },
                Instruction::Print => {
                    let v = self.runtime.stack.pop();
                    if let Some(output) = v {
                        writeln!(&mut io::stdout(), "{output}")?;
                        io::stdout().flush()?;
                    } else {
                        println!("{} => {} Stack is empty", Instruction::NoOp, style("reason:").red());
                    }
                },
            }
        }

        Ok(())
    }

    fn get_integer_stack_values(&mut self) -> Option<(i64, i64)> {
        let b = self.runtime.stack.pop();
        let a = self.runtime.stack.pop();

        if b.is_none() || a.is_none() {
            println!("{} => {} Missing value on the stack", Instruction::NoOp, style("reason:").red());
            return None;
        }
        let b_int = if let Some(Integer(b_i)) = b {
            b_i
        } else {
            println!("{} => {} Value b from the stack is not a valid value", Instruction::NoOp, style("reason:").red());
            return None;
        };
        let a_int = if let Some(Integer(a_i)) = a {
            a_i
        } else {
            println!("{} => {} Value a from the stack is not a valid value", Instruction::NoOp, style("reason:").red());
            return None;
        };
        Some((a_int, b_int))
    }
}