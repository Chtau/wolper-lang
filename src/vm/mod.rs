pub(crate) mod instructions;
pub(crate) mod vm;
pub(crate) use instructions::{Instruction, Value};
pub(crate) use vm::{Environment, VM};

#[cfg(test)]
mod tests;
