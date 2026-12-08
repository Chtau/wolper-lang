use std::{
    fmt::Debug,
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
};

use anyhow::Context;
use console::style;

use crate::{
    compiler::Compiler,
    vm::{
        Instruction,
        Value::{self, Integer},
    },
};

#[derive(Debug, Clone)]
pub(crate) struct Environment {
    pub compiler_trace: bool,
    pub vm_trace: bool,
    pub disable_source_map: bool,
}

impl Environment {
    // used in tests
    #[allow(dead_code)]
    pub fn default() -> Self {
        Self {
            compiler_trace: false,
            vm_trace: false,
            disable_source_map: false,
        }
    }
}

#[derive(Debug, Clone)]
struct CallFrame {
    return_pc: usize,
    locals: Vec<Option<Value>>,
    stack_base: usize,
    receiver: Option<Value>,
    initializing: bool,
}

struct ErrorHandler {
    target: usize,
    frame_depth: usize,
    stack_depth: usize,
}

pub(crate) struct Runtime {
    pc: usize,
    stack: Vec<Value>,
    frames: Vec<CallFrame>,
    handlers: Vec<ErrorHandler>,
}

pub(crate) struct VM {
    env: Environment,
    runtime: Runtime,
}

impl VM {
    pub(crate) fn new(env: Environment) -> VM {
        VM {
            env,
            runtime: {
                Runtime {
                    pc: 0,
                    stack: vec![],
                    frames: vec![],
                    handlers: vec![],
                }
            },
        }
    }

    pub(crate) fn run(&mut self, code: String, file: String) -> anyhow::Result<()> {
        if self.env.vm_trace {
            println!("Run vm from env: {:?}", self.env);
            println!("VM received code => \nFile: {file}\n{}", code);
        }
        let mut compiler = Compiler::new(&self.env);
        let code_instructions = compiler.compile(&code, &file)?;
        let source_map = compiler.get_source_map();

        self.runtime = Runtime {
            pc: 0,
            stack: vec![],
            frames: vec![],
            handlers: vec![],
        };
        self.runtime.frames.push(CallFrame {
            return_pc: usize::MAX,
            locals: vec![None; 100],
            stack_base: 0,
            receiver: None,
            initializing: false,
        });

        self.execute(&code_instructions)
            .map_err(|error| anyhow::anyhow!("{error:#}{}", self.format_call_stack(source_map)))
    }

    fn execute(&mut self, code_instructions: &[Instruction]) -> anyhow::Result<()> {
        fn instruction_additional_line(msg: String) {
            println!("             {}", msg);
        }

        loop {
            if self.runtime.pc >= code_instructions.len() {
                break;
            }
            let instruction = &code_instructions[self.runtime.pc];
            self.runtime.pc += 1;

            if self.env.vm_trace {
                println!("Instruction: {}", instruction);
            }
            let result = (|| -> anyhow::Result<bool> {
                match instruction {
                    Instruction::Halt => {
                        println!("Exit code from instruction");
                        return Ok(false);
                    }
                    Instruction::NoOp => {}
                    Instruction::Push(value) => {
                        self.runtime.stack.push(value.to_owned());
                    }
                    Instruction::Add => {
                        let b = self.runtime.stack.pop();
                        let a = self.runtime.stack.pop();

                        if b.is_none() || a.is_none() {
                            println!(
                                "{} => {} Missing value on the stack",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                            return Ok(true);
                        }
                        let b_int = if let Some(Integer(b_i)) = b {
                            b_i
                        } else {
                            println!(
                                "{} => {} Value b from the stack is not a valid value",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                            return Ok(true);
                        };

                        let value = if let Some(Value::Integer(a)) = a {
                            Some(Value::Integer(a.wrapping_add(b_int)))
                        } else if let Some(Value::String(a)) = a {
                            Some(Value::String(format!("{}{}", a, b_int)))
                        } else {
                            None
                        };
                        if let Some(value) = value {
                            if self.env.vm_trace {
                                instruction_additional_line(format!("Value: {}", &value.to_dev()));
                            }
                            self.runtime.stack.push(value);
                        } else {
                            println!(
                                "{} => {} Value a from the stack is not supported for string concat",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                            return Ok(true);
                        }
                    }
                    Instruction::Pop => {
                        let value = self.runtime.stack.pop().unwrap();
                        if self.env.vm_trace {
                            instruction_additional_line(format!(
                                "Removed value from stack: {}",
                                &value.to_dev()
                            ));
                        }
                    }
                    Instruction::Load(slot) => {
                        let value_opt = self.runtime.frames.last().unwrap().locals.get(*slot);
                        if let Some(Some(value)) = value_opt {
                            if self.env.vm_trace {
                                instruction_additional_line(format!("Value: {}", value.to_dev()));
                            }
                            self.runtime.stack.push(value.clone());
                        } else {
                            println!(
                                "{} => {} Stack is empty",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                        }
                    }
                    Instruction::Store(slot) => {
                        let value = self
                            .runtime
                            .stack
                            .pop()
                            .ok_or_else(|| anyhow::anyhow!("missing value to store"))?;
                        self.runtime
                            .frames
                            .last_mut()
                            .unwrap()
                            .locals
                            .get_mut(*slot)
                            .map(|local| *local = Some(value))
                            .ok_or_else(|| anyhow::anyhow!("invalid local slot {}", slot))?;
                    }
                    Instruction::Sub => {
                        let values = self.get_integer_stack_values();
                        if let Some((a, b)) = values {
                            let value = Value::Integer(a.wrapping_sub(b));
                            if self.env.vm_trace {
                                instruction_additional_line(format!("Value: {}", &value.to_dev()));
                            }
                            self.runtime.stack.push(value);
                        } else {
                            return Ok(true);
                        }
                    }
                    Instruction::Mul => {
                        let values = self.get_integer_stack_values();
                        if let Some((a, b)) = values {
                            let value = Value::Integer(a.wrapping_mul(b));
                            if self.env.vm_trace {
                                instruction_additional_line(format!("Value: {}", &value.to_dev()));
                            }
                            self.runtime.stack.push(value);
                        } else {
                            return Ok(true);
                        }
                    }
                    Instruction::Div => {
                        let values = self.get_integer_stack_values();
                        if let Some((a, b)) = values {
                            let value = Value::Integer(a.wrapping_div(b));
                            if self.env.vm_trace {
                                instruction_additional_line(format!("Value: {}", &value.to_dev()));
                            }
                            self.runtime.stack.push(value);
                        } else {
                            return Ok(true);
                        }
                    }
                    Instruction::Equal => {
                        let b = self
                            .runtime
                            .stack
                            .pop()
                            .ok_or_else(|| anyhow::anyhow!("equality is missing an operand"))?;
                        let a = self
                            .runtime
                            .stack
                            .pop()
                            .ok_or_else(|| anyhow::anyhow!("equality is missing an operand"))?;
                        let equal = match (a, b) {
                            (Value::Integer(a), Value::Integer(b)) => a == b,
                            (Value::String(a), Value::String(b)) => a == b,
                            (Value::Boolean(a), Value::Boolean(b)) => a == b,
                            (Value::Object(a), Value::Object(b)) => std::rc::Rc::ptr_eq(&a, &b),
                            _ => false,
                        };
                        self.runtime.stack.push(Value::Boolean(equal));
                    }
                    Instruction::LessThan => {
                        let values = self.get_integer_stack_values();
                        if let Some((a, b)) = values {
                            let value = Value::Boolean(a < b);
                            if self.env.vm_trace {
                                instruction_additional_line(format!("Value: {}", &value.to_dev()));
                            }
                            self.runtime.stack.push(value);
                        } else {
                            return Ok(true);
                        }
                    }
                    Instruction::Jump(pc) => {
                        self.runtime.pc = *pc;
                    }
                    Instruction::JumpIfFalse(pc) => {
                        let v = self.runtime.stack.pop();
                        if let Some(Value::Boolean(b)) = v {
                            if self.env.vm_trace {
                                instruction_additional_line(format!("Value: {}", &b));
                            }
                            if !b {
                                if pc >= &code_instructions.len() {
                                    println!(
                                        "{} => {} Jump target is out of range. Code: {} PC: {}",
                                        Instruction::NoOp,
                                        style("reason:").red(),
                                        &code_instructions.len(),
                                        pc
                                    );
                                    return Ok(true);
                                }
                                self.runtime.pc = *pc;
                                return Ok(true);
                            }
                        } else {
                            if v.is_some() {
                                println!(
                                    "{} => {} Stack value has wrong type: {}",
                                    Instruction::NoOp,
                                    style("reason:").red(),
                                    v.unwrap()
                                );
                            } else {
                                println!(
                                    "{} => {} Stack is empty",
                                    Instruction::NoOp,
                                    style("reason:").red()
                                );
                            }
                        }
                    }
                    Instruction::Read => {
                        let mut line = String::new();
                        let bytes = BufReader::new(io::stdin()).read_line(&mut line)?;

                        if bytes == 0 {
                            println!(
                                "{} => {} Expected string input, reached EOF",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                            return Ok(true);
                        }

                        self.runtime
                            .stack
                            .push(Value::String(line.trim().to_string()));
                    }
                    Instruction::Print => {
                        let v = self.runtime.stack.pop();
                        if let Some(output) = v {
                            writeln!(&mut io::stdout(), "{output}")?;
                            io::stdout().flush()?;
                        } else {
                            println!(
                                "{} => {} Stack is empty",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                        }
                    }
                    Instruction::Assert => match self.runtime.stack.pop() {
                        Some(Value::Boolean(true)) => {}
                        Some(Value::Boolean(false)) => anyhow::bail!("assertion failed"),
                        Some(_) => anyhow::bail!("assert expects a boolean"),
                        None => anyhow::bail!("assert is missing its condition"),
                    },
                    Instruction::PushHandler(target) => self.runtime.handlers.push(ErrorHandler {
                        target: *target,
                        frame_depth: self.runtime.frames.len(),
                        stack_depth: self.runtime.stack.len(),
                    }),
                    Instruction::PopHandler => {
                        self.runtime.handlers.pop();
                    }
                    Instruction::Throw => {
                        let v = self.runtime.stack.pop();
                        if let Some(output) = v {
                            anyhow::bail!("{}", output)
                        } else {
                            anyhow::bail!("throw is missing its message")
                        }
                    }
                    Instruction::Return => {
                        let frame = self
                            .runtime
                            .frames
                            .pop()
                            .ok_or_else(|| anyhow::anyhow!("return outside a function"))?;

                        self.runtime
                            .handlers
                            .retain(|handler| handler.frame_depth <= self.runtime.frames.len());
                        if frame.return_pc == usize::MAX {
                            return Ok(false);
                        }
                        _ = self.runtime.stack.split_off(frame.stack_base);
                        self.runtime.pc = frame.return_pc;
                        if frame.initializing {
                            self.runtime.stack.push(frame.receiver.unwrap());
                        }
                    }
                    Instruction::ReturnValue => {
                        let value =
                            self.runtime.stack.pop().ok_or_else(|| {
                                anyhow::anyhow!("return value missing from stack")
                            })?;
                        let frame = self
                            .runtime
                            .frames
                            .pop()
                            .ok_or_else(|| anyhow::anyhow!("return outside a function"))?;

                        self.runtime
                            .handlers
                            .retain(|handler| handler.frame_depth <= self.runtime.frames.len());
                        if frame.return_pc == usize::MAX {
                            return Ok(false);
                        }

                        _ = self.runtime.stack.split_off(frame.stack_base);
                        self.runtime.pc = frame.return_pc;
                        self.runtime.stack.push(value);
                    }
                    Instruction::Call {
                        target,
                        argument_count,
                        local_count,
                    } => {
                        if local_count < argument_count {
                            anyhow::bail!(
                                "function local count is smaller than its argument count"
                            );
                        }

                        let split_at = self
                            .runtime
                            .stack
                            .len()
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
                            stack_base,
                            receiver: None,
                            initializing: false,
                        });
                        self.runtime.pc = *target;
                    }
                    Instruction::FileRead => {
                        let v = self.runtime.stack.pop();
                        if let Some(Value::String(path)) = v {
                            let contents = std::fs::read_to_string(Self::file_path(&path)?)?;
                            self.runtime.stack.push(Value::String(contents));
                        } else {
                            println!(
                                "{} => {} Stack is empty",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                        }
                    }
                    Instruction::FileWrite => {
                        let v = self.runtime.stack.pop();
                        if let Some(Value::String(path)) = v {
                            let write_value = self.runtime.stack.pop().unwrap();
                            std::fs::write(Self::file_path(&path)?, format!("{}", write_value))?;
                        } else {
                            println!(
                                "{} => {} Stack is empty",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                        }
                    }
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
                            println!(
                                "{} => {} Stack is empty",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                        }
                    }
                    Instruction::FileExists => {
                        let v = self.runtime.stack.pop();
                        if let Some(Value::String(path)) = v {
                            let p = std::fs::canonicalize(path);
                            self.runtime.stack.push(Value::Boolean(p.is_ok()));
                        } else {
                            println!(
                                "{} => {} Stack is empty",
                                Instruction::NoOp,
                                style("reason:").red()
                            );
                        }
                    }
                    Instruction::ClassInfo { .. } => {}
                    Instruction::This => {
                        let receiver = self
                            .runtime
                            .frames
                            .last()
                            .and_then(|f| f.receiver.clone())
                            .ok_or_else(|| {
                                anyhow::anyhow!("this outside a method or initializer")
                            })?;
                        self.runtime.stack.push(receiver);
                    }
                    Instruction::SetField(name) => {
                        let value = self
                            .runtime
                            .stack
                            .pop()
                            .ok_or_else(|| anyhow::anyhow!("missing field value"))?;
                        let receiver = self
                            .runtime
                            .stack
                            .pop()
                            .ok_or_else(|| anyhow::anyhow!("missing object"))?;
                        let Value::Object(object) = receiver else {
                            anyhow::bail!("field access on non-object");
                        };
                        let allowed = self.runtime.frames.last().and_then(|f| f.receiver.as_ref()).is_some_and(|v| matches!(v, Value::Object(o) if o.borrow().class == object.borrow().class));
                        let mut obj = object.borrow_mut();
                        if obj.private_fields.contains(name) && !allowed {
                            anyhow::bail!("private field '{}'", name);
                        }
                        if !obj.fields.contains_key(name)
                            && !self
                                .runtime
                                .frames
                                .last()
                                .is_some_and(|f| f.initializing && allowed)
                        {
                            anyhow::bail!("unknown field '{}'", name);
                        }
                        obj.fields.insert(name.clone(), value);
                    }
                    Instruction::GetField(name) => {
                        let receiver = self
                            .runtime
                            .stack
                            .pop()
                            .ok_or_else(|| anyhow::anyhow!("missing object"))?;
                        let Value::Object(object) = receiver else {
                            anyhow::bail!("field access on non-object");
                        };
                        let obj = object.borrow();
                        let allowed = self
                            .runtime
                            .frames
                            .last()
                            .and_then(|f| f.receiver.as_ref())
                            .is_some_and(
                                |v| matches!(v, Value::Object(o) if o.borrow().class == obj.class),
                            );
                        if obj.private_fields.contains(name) && !allowed {
                            anyhow::bail!("private field '{}'", name);
                        }
                        let value = obj
                            .fields
                            .get(name)
                            .cloned()
                            .ok_or_else(|| anyhow::anyhow!("unknown field '{}'", name))?;
                        self.runtime.stack.push(value);
                    }
                    Instruction::CallMethod {
                        name,
                        argument_count,
                    } => {
                        let split = self
                            .runtime
                            .stack
                            .len()
                            .checked_sub(argument_count + 1)
                            .ok_or_else(|| {
                                anyhow::anyhow!("missing method receiver or arguments")
                            })?;
                        let mut values = self.runtime.stack.split_off(split);
                        let receiver = values.remove(0);
                        let Value::Object(object) = &receiver else {
                            anyhow::bail!("method call on non-object");
                        };
                        let obj = object.borrow();
                        let method = obj
                            .methods
                            .get(name)
                            .cloned()
                            .ok_or_else(|| anyhow::anyhow!("unknown method '{}'", name))?;
                        let allowed = self
                            .runtime
                            .frames
                            .last()
                            .and_then(|f| f.receiver.as_ref())
                            .is_some_and(
                                |v| matches!(v, Value::Object(o) if o.borrow().class == obj.class),
                            );
                        if method.private && !allowed {
                            anyhow::bail!("private method '{}'", name);
                        }
                        if *argument_count != method.arity {
                            anyhow::bail!(
                                "method '{}' expects {} arguments, got {}",
                                name,
                                method.arity,
                                argument_count
                            );
                        }
                        drop(obj);
                        let mut locals = vec![None; method.local_count];
                        for (i, value) in values.into_iter().enumerate() {
                            locals[i] = Some(value);
                        }
                        self.runtime.frames.push(CallFrame {
                            return_pc: self.runtime.pc,
                            locals,
                            stack_base: self.runtime.stack.len(),
                            receiver: Some(receiver),
                            initializing: false,
                        });
                        self.runtime.pc = method.target;
                    }
                    Instruction::NewObject {
                        target,
                        argument_count,
                        local_count,
                    } => {
                        if *argument_count != 0 {
                            anyhow::bail!("constructors do not accept arguments");
                        }
                        let Some(Instruction::ClassInfo {
                            name,
                            private_fields,
                            methods,
                        }) = code_instructions.get(*target)
                        else {
                            anyhow::bail!("invalid class initializer");
                        };
                        let object = Value::Object(std::rc::Rc::new(std::cell::RefCell::new(
                            crate::vm::instructions::Object {
                                class: name.clone(),
                                fields: Default::default(),
                                private_fields: private_fields.clone(),
                                methods: methods.clone(),
                            },
                        )));
                        self.runtime.frames.push(CallFrame {
                            return_pc: self.runtime.pc,
                            locals: vec![None; *local_count],
                            stack_base: self.runtime.stack.len(),
                            receiver: Some(object),
                            initializing: true,
                        });
                        self.runtime.pc = *target;
                    }
                }
                Ok(true)
            })();
            match result {
                Ok(true) => {}
                Ok(false) => break,
                Err(error) => {
                    if let Some(handler) = self.runtime.handlers.pop() {
                        self.runtime.frames.truncate(handler.frame_depth);
                        self.runtime.stack.truncate(handler.stack_depth);
                        self.runtime.stack.push(Value::String(format!("{error:#}")));
                        self.runtime.pc = handler.target;
                    } else {
                        return Err(error);
                    }
                }
            }
        }

        Ok(())
    }

    fn get_integer_stack_values(&mut self) -> Option<(i64, i64)> {
        let b = self.runtime.stack.pop();
        let a = self.runtime.stack.pop();

        if b.is_none() || a.is_none() {
            println!(
                "{} => {} Missing value on the stack",
                Instruction::NoOp,
                style("reason:").red()
            );
            return None;
        }
        let b_int = if let Some(Integer(b_i)) = b {
            b_i
        } else {
            println!(
                "{} => {} Value b from the stack is not a valid value",
                Instruction::NoOp,
                style("reason:").red()
            );
            return None;
        };
        let a_int = if let Some(Integer(a_i)) = a {
            a_i
        } else {
            println!(
                "{} => {} Value a from the stack is not a valid value",
                Instruction::NoOp,
                style("reason:").red()
            );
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

    fn format_call_stack(&self, source_map: &crate::compiler::source_map::SourceMap) -> String {
        let mut trace = String::new();
        let failing_pc = self.runtime.pc.saturating_sub(1);
        let describe = |pc| match source_map.location(pc) {
            Some(location) => format!("{}:{}:{}", location.file, location.line, location.column),
            None => format!("instruction {pc}"),
        };
        trace.push_str(&format!("\n\nCall stack:\n  at {}", describe(failing_pc)));

        for frame in self.runtime.frames.iter().rev() {
            if frame.return_pc != usize::MAX {
                let call_site = frame.return_pc.saturating_sub(1);
                trace.push_str(&format!("\n  called from {}", describe(call_site)));
            }
        }

        trace
    }
}
