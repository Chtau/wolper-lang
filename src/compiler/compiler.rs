use std::collections::HashMap;

use anyhow::{Ok, bail};

use crate::{
    compiler::source_map::SourceMap,
    parser::{
        BinaryOp, Expression, ExpressionKind, Parser, Statement, StatementKind,
        models::{AssignTarget, ClassField, ClassMethod, FunctionDefinition, MemberValue},
    },
    vm::{Environment, Instruction, Value, instructions::MethodInfo},
};

struct FunctionInfo {
    entry_pc: usize,
    arity: usize,
    local_count: usize,
}

struct Placeholder {
    call_instructions: Vec<(usize, usize)>,
}

struct ClassDefinition {
    initializer_addr: usize,
    methods: HashMap<String, usize>,
}

pub(crate) struct Compiler {
    parser: Parser,
    env: Environment,
    function_table: Vec<FunctionInfo>,
    global_functions: HashMap<String, usize>,
    call_placeholders: HashMap<String, Placeholder>,
    class_table: HashMap<String, ClassDefinition>,
    source_map: SourceMap,
}

impl Compiler {
    pub(crate) fn new(env: &Environment) -> Self {
        Self {
            parser: Parser::new(),
            env: env.clone(),
            function_table: Vec::new(),
            global_functions: HashMap::new(),
            call_placeholders: HashMap::new(),
            class_table: HashMap::new(),
            source_map: SourceMap::new(env.disable_source_map),
        }
    }

    pub(crate) fn compile(&mut self, code: &str, file: &str) -> anyhow::Result<Vec<Instruction>> {
        self.function_table.clear();
        self.global_functions.clear();
        self.call_placeholders.clear();
        self.class_table.clear();
        self.source_map.clear();
        let statements = self.parser.parse(code)?;

        self.source_map.add_file(file, code);
        let mut instructions = vec![];
        let mut slot_index = HashMap::new();
        self.compile_statements(&mut instructions, &mut slot_index, &statements)?;
        instructions.push(Instruction::Halt);

        // handling classes
        let mut class_functions = Vec::new();
        for statement in &statements {
            if let StatementKind::Expression(Expression {
                kind:
                    ExpressionKind::Class {
                        name,
                        fields,
                        methods,
                        ..
                    },
                ..
            }) = &statement.kind
            {
                let class_start = instructions.len();
                if self.class_table.contains_key(name) {
                    bail!("duplicate class '{}'", name);
                }
                let entry_pc = instructions.len();
                instructions.push(Instruction::ClassInfo {
                    name: name.clone(),
                    private_fields: vec![],
                    methods: HashMap::new(),
                });
                let mut slots = HashMap::new();
                let mut private_fields = Vec::new();
                let mut field_names = std::collections::HashSet::new();
                for field in fields {
                    let (field_name, expression, private) = match field {
                        ClassField::PublicField(n, e) => (n, e, false),
                        ClassField::PrivateField(n, e) => (n, e, true),
                    };
                    if !field_names.insert(field_name.clone()) {
                        bail!("duplicate field '{}'", field_name);
                    }
                    if private {
                        private_fields.push(field_name.clone());
                    }
                    instructions.push(Instruction::This);
                    self.code_gen_expression(&mut slots, expression, &mut instructions)?;
                    instructions.push(Instruction::SetField(field_name.clone()));
                }
                instructions.push(Instruction::Return);
                let mut method_names = std::collections::HashSet::new();
                for method in methods {
                    let (method_name, function, private) = match method {
                        ClassMethod::PublicMethod(n, f) => (n, f, false),
                        ClassMethod::PrivateMethod(n, f) => (n, f, true),
                    };
                    if !method_names.insert(method_name.clone()) {
                        bail!("duplicate method '{}'", method_name);
                    }
                    class_functions.push((
                        name.clone(),
                        method_name.clone(),
                        function.clone(),
                        private,
                    ));
                }
                instructions[entry_pc] = Instruction::ClassInfo {
                    name: name.clone(),
                    private_fields,
                    methods: HashMap::new(),
                };
                self.source_map.map_instructions(
                    class_start,
                    instructions.len(),
                    0,
                    statement.span,
                );
                self.class_table.insert(
                    name.clone(),
                    ClassDefinition {
                        initializer_addr: entry_pc,
                        methods: HashMap::new(),
                    },
                );
            }
        }
        let mut functions = Vec::new();
        for statement in &statements {
            if let StatementKind::Function(f) = &statement.kind {
                functions.push((None, f.name.clone(), f.clone(), false));
            }
        }
        functions.extend(
            class_functions
                .into_iter()
                .map(|(class, name, f, private)| (Some(class), name, f, private)),
        );

        // handling functions
        for (
            class,
            name,
            FunctionDefinition {
                parameters, body, ..
            },
            private,
        ) in functions
        {
            let entry_pc = instructions.len();
            let mut slots: HashMap<String, usize> = parameters
                .iter()
                .enumerate()
                .map(|(i, n)| (n.clone(), i))
                .collect();
            if slots.len() != parameters.len() {
                bail!("duplicate parameter in '{}'", name);
            }
            self.compile_statements(&mut instructions, &mut slots, &body)?;
            if !matches!(
                body.last().map(|statement| &statement.kind),
                Some(StatementKind::Return(_))
            ) {
                instructions.push(Instruction::Return);
            }
            let id = self.function_table.len();
            self.function_table.push(FunctionInfo {
                entry_pc,
                arity: parameters.len(),
                local_count: slots.len(),
            });
            if let Some(class_name) = class {
                let class = self.class_table.get_mut(&class_name).unwrap();
                class.methods.insert(name.clone(), id);
                if let Instruction::ClassInfo { methods, .. } =
                    &mut instructions[class.initializer_addr]
                {
                    methods.insert(
                        name,
                        MethodInfo {
                            target: entry_pc,
                            arity: parameters.len(),
                            local_count: slots.len(),
                            private,
                        },
                    );
                }
            } else if self.class_table.contains_key(&name)
                || self.global_functions.insert(name.clone(), id).is_some()
            {
                bail!("duplicate function '{}'", name);
            }
        }

        // Resolve call placeholders (functions, class instance)
        for (name, placeholders) in &self.call_placeholders {
            if let Some(class) = self.class_table.get(name) {
                for (inst, supplied) in &placeholders.call_instructions {
                    if *supplied != 0 {
                        bail!("class {} expects no arguments", name);
                    }
                    instructions[*inst] = Instruction::NewObject {
                        target: class.initializer_addr,
                        argument_count: 0,
                        local_count: 0,
                    };
                }
            } else {
                let id = self
                    .global_functions
                    .get(name)
                    .ok_or_else(|| anyhow::anyhow!("undefined function '{}'", name))?;
                let func = &self.function_table[*id];
                for (inst, supplied) in &placeholders.call_instructions {
                    if *supplied != func.arity {
                        bail!(
                            "function {} expects {} arguments, got {}",
                            name,
                            func.arity,
                            supplied
                        );
                    }
                    instructions[*inst] = Instruction::Call {
                        target: func.entry_pc,
                        argument_count: func.arity,
                        local_count: func.local_count,
                    };
                }
            }
        }

        if self.env.compiler_trace {
            println!("Compile result: {:#?}", instructions);
        }

        Ok(instructions)
    }

    /// Get the created source code instruction mapping.
    pub(crate) fn get_source_map(&mut self) -> &SourceMap {
        &self.source_map
    }

    fn compile_statements(
        &mut self,
        instructions: &mut Vec<Instruction>,
        slot_index: &mut HashMap<String, usize>,
        statements: &Vec<Statement>,
    ) -> anyhow::Result<()> {
        for statement in statements {
            self.code_gen_statement(slot_index, statement, instructions)?;
        }
        Ok(())
    }

    fn code_gen_statement(
        &mut self,
        slot_index: &mut HashMap<String, usize>,
        statement: &Statement,
        instructions: &mut Vec<Instruction>,
    ) -> anyhow::Result<()> {
        let start = instructions.len();
        match &statement.kind {
            StatementKind::Var { name, value } => {
                if slot_index.contains_key(name) {
                    bail!(
                        "already declared variable with the same name in scope. {}",
                        name
                    );
                }
                // generate a new slot with the variable declaration
                let slot = slot_index.len();
                slot_index.insert(name.clone(), slot);
                self.code_gen_expression(slot_index, value, instructions)?;
                instructions.push(Instruction::Store(slot));
            }
            StatementKind::Assign { target, value } => match target {
                AssignTarget::Variable(name) => {
                    let slot = *slot_index
                        .get(name)
                        .ok_or_else(|| anyhow::anyhow!("undefined variable '{}'", name))?;
                    self.code_gen_expression(slot_index, value, instructions)?;
                    instructions.push(Instruction::Store(slot));
                }
                AssignTarget::Member(member) => {
                    self.code_gen_expression(slot_index, &member.object, instructions)?;
                    self.code_gen_expression(slot_index, value, instructions)?;
                    instructions.push(Instruction::SetField(member.property.clone()));
                }
            },
            StatementKind::Print(expression) => {
                self.code_gen_expression(slot_index, expression, instructions)?;
                instructions.push(Instruction::Print);
            }
            StatementKind::Assert(expression) => {
                self.code_gen_expression(slot_index, expression, instructions)?;
                instructions.push(Instruction::Assert);
            }
            StatementKind::Throw(expression) => {
                self.code_gen_expression(slot_index, expression, instructions)?;
                instructions.push(Instruction::Throw);
            }
            StatementKind::TryCatch {
                body,
                name,
                catch_body,
            } => {
                let handler = instructions.len();
                instructions.push(Instruction::PushHandler(usize::MAX));
                self.compile_statements(instructions, slot_index, body)?;
                instructions.push(Instruction::PopHandler);
                let jump = instructions.len();
                instructions.push(Instruction::Jump(usize::MAX));
                instructions[handler] = Instruction::PushHandler(instructions.len());
                // Reserve a unique slot while exposing the catch name only inside its block.
                let slot = slot_index.len();
                let hidden = format!("<catch:{slot}>");
                let previous = slot_index.remove(name);
                if previous.is_some() {
                    slot_index.insert(hidden.clone(), previous.unwrap());
                }
                slot_index.insert(name.clone(), slot);
                instructions.push(Instruction::Store(slot));
                self.compile_statements(instructions, slot_index, catch_body)?;
                slot_index.remove(name);
                if let Some(old) = previous {
                    slot_index.remove(&hidden);
                    slot_index.insert(name.clone(), old);
                }
                slot_index.insert(hidden, slot);
                instructions[jump] = Instruction::Jump(instructions.len());
            }
            StatementKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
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
            }
            StatementKind::While { condition, body } => {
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
            }
            StatementKind::Function(_) => {
                // functions are compiled in an extra pass
            }
            StatementKind::Expression(expr) => {
                self.code_gen_expression(slot_index, expr, instructions)?;
            }
            StatementKind::Return(expr) => {
                if let Some(expr) = expr {
                    self.code_gen_expression(slot_index, expr, instructions)?;
                    instructions.push(Instruction::ReturnValue);
                } else {
                    instructions.push(Instruction::Return);
                }
            }
            StatementKind::FileWrite { file, value } => {
                self.code_gen_expression(slot_index, value, instructions)?;
                instructions.push(Instruction::Push(Value::String(file.to_string())));
                instructions.push(Instruction::FileWrite);
            }
        }
        self.source_map
            .map_instructions(start, instructions.len(), 0, statement.span);
        Ok(())
    }

    fn code_gen_expression(
        self: &mut Self,
        slot_index: &mut HashMap<String, usize>,
        expr: &Expression,
        instructions: &mut Vec<Instruction>,
    ) -> anyhow::Result<()> {
        let start = instructions.len();
        match &expr.kind {
            ExpressionKind::Number(value) => {
                instructions.push(Instruction::Push(Value::Integer(*value)));
            }
            ExpressionKind::String(value) => {
                instructions.push(Instruction::Push(Value::String(value.clone())));
            }
            ExpressionKind::Variable(name) => {
                let slot = slot_index
                    .get(name)
                    .ok_or_else(|| anyhow::anyhow!("undefined variable '{}'", name))?;
                instructions.push(Instruction::Load(*slot));
            }
            ExpressionKind::Binary { op, left, right } => {
                // Emit operands first, then the operation: this is RPN order.
                self.code_gen_expression(slot_index, left, instructions)?;
                self.code_gen_expression(slot_index, right, instructions)?;

                let instruction = match op {
                    BinaryOp::Add => Instruction::Add,
                    BinaryOp::Subtract => Instruction::Sub,
                    BinaryOp::Multiply => Instruction::Mul,
                    BinaryOp::Divide => Instruction::Div,
                    BinaryOp::LessThan => Instruction::LessThan,
                    BinaryOp::Equal => Instruction::Equal,
                };

                instructions.push(instruction);
            }
            ExpressionKind::Call {
                callee,
                name,
                arguments,
            } => {
                if let Some(member) = callee {
                    self.code_gen_expression(slot_index, &member.object, instructions)?;
                    for expr in arguments {
                        self.code_gen_expression(slot_index, expr, instructions)?;
                    }
                    instructions.push(Instruction::CallMethod {
                        name: member.property.clone(),
                        argument_count: arguments.len(),
                    });
                } else {
                    for expr in arguments {
                        self.code_gen_expression(slot_index, expr, instructions)?;
                    }
                    self.call_placeholders
                        .entry(name.clone())
                        .or_insert_with(|| Placeholder {
                            call_instructions: vec![],
                        })
                        .call_instructions
                        .push((instructions.len(), arguments.len()));
                    instructions.push(Instruction::Jump(usize::MAX));
                }
            }
            ExpressionKind::Read => {
                instructions.push(Instruction::Read);
            }
            ExpressionKind::FileRead(file) => {
                instructions.push(Instruction::Push(Value::String(file.to_string())));
                instructions.push(Instruction::FileRead);
            }
            ExpressionKind::FileDelete(file) => {
                instructions.push(Instruction::Push(Value::String(file.to_string())));
                instructions.push(Instruction::FileDelete);
            }
            ExpressionKind::FileExists(file) => {
                instructions.push(Instruction::Push(Value::String(file.to_string())));
                instructions.push(Instruction::FileExists);
            }
            ExpressionKind::Class {
                name: _,
                inherit_from: _,
                fields: _,
                methods: _,
            } => {
                // class definitions are compiled in an extra pass
            }
            ExpressionKind::This => instructions.push(Instruction::This),
            ExpressionKind::Member(MemberValue { object, property }) => {
                self.code_gen_expression(slot_index, object, instructions)?;
                instructions.push(Instruction::GetField(property.to_string()));
            }
        }
        self.source_map
            .map_instructions(start, instructions.len(), 0, expr.span);
        Ok(())
    }
}
