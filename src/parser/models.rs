use crate::compiler::source_map::SourceSpan;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Equal,
    LessThan,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Expression {
    pub kind: ExpressionKind,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ExpressionKind {
    Number(i64),
    String(String),
    Variable(String),
    Binary {
        op: BinaryOp,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    Call {
        callee: Option<MemberValue>,
        name: String,
        arguments: Vec<Expression>,
    },
    Read,
    FileRead(String),
    FileDelete(String),
    FileExists(String),
    Class {
        name: String,
        inherit_from: Option<String>,
        fields: Vec<ClassField>,
        methods: Vec<ClassMethod>,
    },
    This,
    Member(MemberValue),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MemberValue {
    pub object: Box<Expression>,
    pub property: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ClassField {
    PublicField(String, Expression),
    PrivateField(String, Expression),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ClassMethod {
    PublicMethod(String, FunctionDefinition),
    PrivateMethod(String, FunctionDefinition),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FunctionDefinition {
    pub name: String,
    pub parameters: Vec<String>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum AssignTarget {
    Variable(String),
    Member(MemberValue),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Statement {
    pub kind: StatementKind,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum StatementKind {
    Var {
        name: String,
        value: Expression,
    },
    Assign {
        target: AssignTarget,
        value: Expression,
    },
    Print(Expression),
    Throw(Expression),
    TryCatch {
        body: Vec<Statement>,
        name: String,
        catch_body: Vec<Statement>,
    },
    Assert(Expression),
    If {
        condition: Expression,
        then_branch: Vec<Statement>,
        else_branch: Vec<Statement>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    Function(FunctionDefinition),
    Expression(Expression),
    Return(Option<Expression>),
    FileWrite {
        file: String,
        value: Expression,
    },
}
