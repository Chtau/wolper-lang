use std::fmt::{self, Display};

use console::style;

use crate::vm::Value::Integer;

pub(crate) struct Environment {

}

#[derive(Clone, Copy)]
pub(crate) enum Value {
    Integer(i64)
}

impl Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Value::Integer(i) => format!("i{}", i),
        };
        write!(f, "{}", style(value).green().bold())
    }
}

pub(crate) enum Instruction {
    Exit,
    NoOp,
    Push { value: Value },
    Add
} 

impl Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let op = match self {
            Instruction::Exit => "EXIT",
            Instruction::NoOp => "NOOP",
            Instruction::Push { value: _value } => "PUSH",
            Instruction::Add => "ADD",
        };
        let suffix: Option<String> = match self {
            Instruction::Exit => None,
            Instruction::NoOp => None,
            Instruction::Push { value } => Some(format!("{}", value)),
            Instruction::Add => None,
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
    stack: Vec<Value>
}

pub(crate) struct VM {
    env: Environment,
    runtime: Runtime
}

impl VM {
    pub(crate) fn new() -> VM {
        VM { 
            env: { Environment {  } },
            runtime: { Runtime { pc: 0, stack: vec![] }}
        }
    }

    pub(crate) fn run(&mut self, code: String) -> anyhow::Result<()> {
        let code_instructions: Vec<Instruction> = vec![
            Instruction::Push { value: Value::Integer(1) }, Instruction::Push { value: Value::Integer(2) }, 
            Instruction::Add, Instruction::NoOp, Instruction::Exit
        ];

        loop {
            if self.runtime.pc >= code_instructions.len() {
                break;
            }
            let instruction = &code_instructions[self.runtime.pc];
            self.runtime.pc += 1;

            println!("Instruction: {}", instruction);
            match instruction {
                Instruction::Exit => {
                    println!("Exit code from instruction");
                    break;
                },
                Instruction::NoOp => { },
                Instruction::Push { value } => {
                    self.runtime.stack.push(value.to_owned());
                },
                Instruction::Add => {
                    let b = self.runtime.stack.pop();
                    let a = self.runtime.stack.pop();

                    if b.is_none() || a.is_none() {
                        println!("{} => {} Missing value on the stack", Instruction::NoOp, style("reason:").red());
                        continue;
                    }
                    let b_int = if let Some(Integer(b_i)) = b {
                        b_i
                    } else {
                        println!("{} => {} Value b from the stack is not a valid value", Instruction::NoOp, style("reason:").red());
                        continue;
                    };
                    let a_int = if let Some(Integer(a_i)) = a {
                        a_i
                    } else {
                        println!("{} => {} Value a from the stack is not a valid value", Instruction::NoOp, style("reason:").red());
                        continue;
                    };
                    let value = Value::Integer(a_int.wrapping_add(b_int));
                    println!("{} result value: {}", instruction, value);
                    self.runtime.stack.push(value);
                },
            }
        }

        Ok(())
    }
}