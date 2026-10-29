use std::{
    fmt::{self, Debug, Display}, io::{self, BufRead, BufReader, Write}, path::{Path, PathBuf}
};

use anyhow::Context;
use console::style;

use crate::{compiler::Compiler, vm::Value::Integer};

#[derive(Debug, Clone)]
pub(crate) struct Environment {

}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    Integer(i64),
    String(String),
    Boolean(bool),
}

impl Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Value::Integer(i) => format!("{}", i),
            Value::String(s) => format!("{}", s),
            Value::Boolean(value) => format!("{}", value),
        };
        write!(f, "{}", value)
    }
}

impl Value {
    fn to_dev(&self) -> String {
        let value = match self {
            Value::Integer(i) => format!("i_{}", i),
            Value::String(s) => format!("s_{}", s),
            Value::Boolean(value) => format!("{}", value),
        };
        format!("{}", style(value).green().bold())
    }
}

#[derive(Debug, PartialEq)]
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
    Read,
    Print,
    Return,
    ReturnValue,
    Call {
        target: usize,
        argument_count: usize,
        local_count: usize
    },
    FileRead,
    FileWrite,
    FileDelete,
    FileExists,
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
            Instruction::Read => "READ_STRING",
            Instruction::Print => "PRINT",
            Instruction::Return => "RETURN",
            Instruction::ReturnValue => "RETURN_VALUE",
            Instruction::Call { target: _, argument_count: _, local_count: _ } => "CALL",
            Instruction::FileRead => "FILE_READ",
            Instruction::FileWrite => "FILE_WRITE",
            Instruction::FileDelete => "FILE_DELETE",
            Instruction::FileExists => "FILE_EXISTS"
        };
        let suffix: Option<String> = match self {
            Instruction::Push(value) => Some(format!("{}", value.to_dev())),
            Instruction::Load(value) => Some(format!("{}", style(value).cyan().bold())),
            Instruction::Store(value) => Some(format!("{}", style(value).cyan().bold())),
            Instruction::Jump(value) => Some(format!("{}", style(value).yellow().bold())),
            Instruction::JumpIfFalse(value) => Some(format!("{}", style(value).yellow().bold())),
            Instruction::Call { target, argument_count, local_count } => 
                Some(format!("target:{} args: {} locals: {}", target, argument_count, local_count)),
            _ => None,
        };
        if let Some(su) = suffix {
            write!(f, "{} {}", style(op).blue().bold(), su)
        } else {
            write!(f, "{}", style(op).blue().bold())
        }
    }
}

#[derive(Debug, Clone)]
struct CallFrame {
    return_pc: usize,
    locals: Vec<Option<Value>>,
    stack_base: usize
}

pub(crate) struct Runtime {
    pc: usize,
    stack: Vec<Value>,
    frames: Vec<CallFrame>,
}

pub(crate) struct VM {
    env: Environment,
    runtime: Runtime
}

impl VM {
    pub(crate) fn new() -> VM {
        VM { 
            env: { Environment {  } },
            runtime: { Runtime { 
                pc: 0, 
                stack: vec![], 
                frames: vec![]
            }}
        }
    }

    pub(crate) fn run(&mut self, code: String) -> anyhow::Result<()> {
        println!("Run vam from env: {:?}", self.env);
        println!("VM received code => \n{}", code);
        let mut compiler = Compiler::new(&self.env);
        let code_instructions = compiler.compile(&code)?;

        fn instruction_additional_line(msg: String) {
            println!("             {}", msg);
        }

        self.runtime.frames.push(CallFrame { 
            return_pc: usize::MAX,
            locals: vec![None;100],
            stack_base: 0
        });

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

                    let value = if let Some(Value::Integer(a)) = a {
                        Some(Value::Integer(a.wrapping_add(b_int)))
                    } else if let Some(Value::String(a)) = a {
                        Some(Value::String(format!("{}{}", a, b_int)))
                    } else {
                        None
                    };
                    if let Some(value) = value {
                        instruction_additional_line(format!("Value: {}", &value.to_dev()));
                        self.runtime.stack.push(value);
                    } else {
                        println!("{} => {} Value a from the stack is not supported for string concat", Instruction::NoOp, style("reason:").red());
                        continue;
                    }
                },
                Instruction::Pop => {
                    let value = self.runtime.stack.pop().unwrap();
                    instruction_additional_line(format!("Removed value from stack: {}", &value.to_dev()));
                },
                Instruction::Load(slot) => {
                    let value_opt = self.runtime.frames.last().unwrap().locals.get(*slot);
                    if let Some(Some(value)) = value_opt {
                        instruction_additional_line(format!("Value: {}", value.to_dev()));
                        self.runtime.stack.push(value.clone());
                    } else {
                        println!("{} => {} Stack is empty", Instruction::NoOp, style("reason:").red());
                    }
                },
                Instruction::Store(slot) => {
                    let value = self.runtime.stack.pop().unwrap();
                    self.runtime.frames.last_mut().unwrap().locals.insert(*slot, Some(value));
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
                Instruction::Read => {
                    let mut line = String::new();
                    let bytes = BufReader::new(io::stdin()).read_line(&mut line)?;

                    if bytes == 0 {
                        println!("{} => {} Expected string input, reached EOF", Instruction::NoOp, style("reason:").red());
                        continue;
                    }

                    self.runtime.stack.push(Value::String(line.trim().to_string()));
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
                Instruction::Return => {
                    let frame = self.runtime.frames.pop()
                        .ok_or_else(|| anyhow::anyhow!("return outside a function"))?;

                    if frame.return_pc == usize::MAX {
                        break;
                    }
                    _ = self.runtime.stack.split_off(frame.stack_base);
                    self.runtime.pc = frame.return_pc;
                },
                Instruction::ReturnValue => {
                    let frame = self.runtime.frames.pop()
                        .ok_or_else(|| anyhow::anyhow!("return outside a function"))?;
                    let value = self.runtime.stack.pop()
                        .ok_or_else(|| anyhow::anyhow!("return value missing from stack"))?;

                    if frame.return_pc == usize::MAX {
                        break;
                    }

                    _ = self.runtime.stack.split_off(frame.stack_base);
                    self.runtime.pc = frame.return_pc;
                    self.runtime.stack.push(value);
                },
                Instruction::Call { target, argument_count, local_count } => {
                    if local_count < argument_count {
                        anyhow::bail!("function local count is smaller than its argument count");
                    }

                    let split_at = self.runtime.stack.len()
                        .checked_sub(*argument_count)
                        .ok_or_else(|| anyhow::anyhow!("not enough arguments on the stack"))?;

                    let arguments = self.runtime.stack.split_off(split_at);
                    let stack_base = self.runtime.stack.len();

                    let mut caller_locals = vec![None; *local_count];

                    for (slot, argument) in arguments.into_iter().enumerate() {
                        caller_locals[slot] = Some(argument);
                    }

                    self.runtime.frames.push(CallFrame {
                        return_pc: self.runtime.pc,
                        locals: caller_locals,
                        stack_base
                    });
                    self.runtime.pc = *target;
                },
                Instruction::FileRead => {
                    let v = self.runtime.stack.pop();
                    if let Some(Value::String(path)) = v {
                        let contents = std::fs::read_to_string(Self::file_path(&path)?)?;
                        self.runtime.stack.push(Value::String(contents));    
                    } else {
                        println!("{} => {} Stack is empty", Instruction::NoOp, style("reason:").red());
                    }
                },
                Instruction::FileWrite => {
                    let v = self.runtime.stack.pop();
                    if let Some(Value::String(path)) = v {
                        let write_value = self.runtime.stack.pop().unwrap();
                        std::fs::write(Self::file_path(&path)?, format!("{}", write_value))?;
                    } else {
                        println!("{} => {} Stack is empty", Instruction::NoOp, style("reason:").red());
                    }
                },
                Instruction::FileDelete => {
                    let v = self.runtime.stack.pop();
                    if let Some(Value::String(path)) = v {
                        if let Ok(p) = std::fs::canonicalize(path) {
                            let r = std::fs::remove_file(p);
                            self.runtime.stack.push(Value::Boolean(r.is_ok()));
                        } else {
                            self.runtime.stack.push(Value::Boolean(false));
                        }
                    } else {
                        println!("{} => {} Stack is empty", Instruction::NoOp, style("reason:").red());
                    }
                },
                Instruction::FileExists => {
                    let v = self.runtime.stack.pop();
                    if let Some(Value::String(path)) = v {
                        let p = std::fs::canonicalize(path);
                        self.runtime.stack.push(Value::Boolean(p.is_ok()));    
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

    fn file_path(path: &str) -> anyhow::Result<PathBuf> {
        let requested = Path::new(&path);
        let file_name = requested
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("file path must include a filename"))?
            .to_os_string();

        let parent = requested
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));

        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directory {parent:?}"))?;

        Ok(std::fs::canonicalize(parent)?.join(file_name))
    }
}