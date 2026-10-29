#[cfg(test)]
mod tests {
    use crate::vm::VM;

    #[test]
    fn script_increment() -> anyhow::Result<()> {
        let path = std::fs::canonicalize("./test_scripts/increment.wo")?;
        let code = std::fs::read_to_string(path)?;
        let mut vm = VM::new();
        vm.run(code)?;

        Ok(())
    }
}