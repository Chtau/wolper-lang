#[cfg(test)]
mod tests {
    use crate::vm::{Environment, VM};

    #[test]
    fn script_increment() -> anyhow::Result<()> {
        let path = std::fs::canonicalize("./test_scripts/increment.wo")?;
        let code = std::fs::read_to_string(&path)?;
        let mut vm = VM::new(Environment::default());
        vm.run(code, path.to_string_lossy().to_string())?;

        Ok(())
    }
    #[test]
    fn script_classes() -> anyhow::Result<()> {
        let path = std::fs::canonicalize("./test_scripts/classes.wo")?;
        let code = std::fs::read_to_string(&path)?;
        let mut vm = VM::new(Environment::default());
        vm.run(code, path.to_string_lossy().to_string())?;

        Ok(())
    }

    #[test]
    fn script_try_catch() -> anyhow::Result<()> {
        let path = std::fs::canonicalize("./test_scripts/try_catch.wo")?;
        let mut vm = VM::new(Environment::default());
        vm.run(
            std::fs::read_to_string(&path)?,
            path.to_string_lossy().to_string(),
        )
    }
}
