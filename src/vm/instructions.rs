use std::{
    cell::RefCell,
    collections::HashMap,
    fmt::{self, Display},
    rc::Rc,
};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MethodInfo {
    pub target: usize,
    pub arity: usize,
    pub local_count: usize,
    pub private: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Object {
    pub class: String,
    pub fields: HashMap<String, Value>,
    pub private_fields: Vec<String>,
    pub methods: HashMap<String, MethodInfo>,
}

use console::style;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    Integer(i64),
    String(String),
    Boolean(bool),
    Object(Rc<RefCell<Object>>),
}

impl Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Value::Integer(i) => format!("{}", i),
            Value::String(s) => format!("{}", s),
            Value::Boolean(value) => format!("{}", value),
            Value::Object(object) => format!("<{} object>", object.borrow().class),
        };
        write!(f, "{}", value)
    }
}

impl Value {
    pub fn to_dev(&self) -> String {
        let value = match self {
            Value::Integer(i) => format!("i_{}", i),
            Value::String(s) => format!("s_{}", s),
            Value::Boolean(value) => format!("{}", value),
            Value::Object(object) => format!("<{} object>", object.borrow().class),
        };
        format!("{}", style(value).green().bold())
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Instruction {
    Halt,
    #[allow(dead_code)]
    NoOp,
    Push(Value),
    #[allow(dead_code)]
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
    PushHandler(usize),
    PopHandler,
    Throw,
    Assert,
    Return,
    ReturnValue,
    Call {
        target: usize,
        argument_count: usize,
        local_count: usize,
    },
    FileRead,
    FileWrite,
    FileDelete,
    FileExists,

    ClassInfo {
        name: String,
        private_fields: Vec<String>,
        methods: HashMap<String, MethodInfo>,
    },
    CallMethod {
        name: String,
        argument_count: usize,
    },
    This,
    SetField(String),
    GetField(String),
    NewObject {
        target: usize,
        argument_count: usize,
        local_count: usize,
    },
}

impl Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let op = match self {
            Instruction::Halt => "HALT",
            Instruction::NoOp => "NO_OP",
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
            Instruction::PushHandler(_) => "PUSH_HANDLER",
            Instruction::PopHandler => "POP_HANDLER",
            Instruction::Throw => "THROW",
            Instruction::Assert => "ASSERT",
            Instruction::Return => "RETURN",
            Instruction::ReturnValue => "RETURN_VALUE",
            Instruction::Call {
                target: _,
                argument_count: _,
                local_count: _,
            } => "CALL",
            Instruction::FileRead => "FILE_READ",
            Instruction::FileWrite => "FILE_WRITE",
            Instruction::FileDelete => "FILE_DELETE",
            Instruction::FileExists => "FILE_EXISTS",
            Instruction::ClassInfo { .. } => "CLASS_INFO",
            Instruction::CallMethod { .. } => "CALL_METHOD",
            Instruction::This => "THIS",
            Instruction::SetField(_) => "SET_FIELD",
            Instruction::GetField(_) => "GET_FIELD",
            Instruction::NewObject {
                target: _,
                argument_count: _,
                local_count: _,
            } => "NEW_OBJECT",
        };
        let suffix: Option<String> = match self {
            Instruction::Push(value) => Some(format!("{}", value.to_dev())),
            Instruction::Load(value) => Some(format!("{}", style(value).cyan().bold())),
            Instruction::Store(value) => Some(format!("{}", style(value).cyan().bold())),
            Instruction::Jump(value) => Some(format!("{}", style(value).yellow().bold())),
            Instruction::JumpIfFalse(value) => Some(format!("{}", style(value).yellow().bold())),
            Instruction::Call {
                target,
                argument_count,
                local_count,
            } => Some(format!(
                "target:{} args: {} locals: {}",
                target, argument_count, local_count
            )),
            Instruction::SetField(name) => Some(format!("{}", style(name).green().bold())),
            Instruction::GetField(name) => Some(format!("{}", style(name).green().bold())),
            Instruction::NewObject {
                target,
                argument_count,
                local_count,
            } => Some(format!(
                "target:{} args: {} locals: {}",
                target, argument_count, local_count
            )),
            Instruction::PushHandler(handler) => {
                Some(format!("{}", style(handler).yellow().bold()))
            }
            _ => None,
        };
        if let Some(su) = suffix {
            write!(f, "{} {}", style(op).blue().bold(), su)
        } else {
            write!(f, "{}", style(op).blue().bold())
        }
    }
}
