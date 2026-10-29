pub(crate) mod parser;
pub(crate) use parser::{BinaryOp, Expression, Parser, Statement};

#[cfg(test)]
mod tests;