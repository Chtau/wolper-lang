#[cfg(test)]
mod tests {
    use crate::vm::{Environment, VM, Value};

    #[test]
    fn script_increment() -> anyhow::Result<()> {
        let path = std::fs::canonicalize("./test_scripts/increment.wo")?;
        let code = std::fs::read_to_string(path)?;
        let mut vm = VM::new(Environment::default());
        vm.run(code)?;

        Ok(())
    }
    #[test]
    fn script_classes() -> anyhow::Result<()> {
        let code = std::fs::read_to_string("./test_scripts/classes.wo")?;
        let mut vm = VM::new(Environment::default());
        vm.run(code)?;

        assert_eq!(vm.local_value(2), Some(&Value::Integer(5)));
        assert_eq!(vm.local_value(3), Some(&Value::Integer(5)));
        assert_eq!(vm.local_value(5), Some(&Value::Integer(99)));
        assert_eq!(vm.local_value(6), Some(&Value::Integer(7)));
        Ok(())
    }

    #[test]
    fn class_errors() {
        let mut vm = VM::new(Environment::default());
        let err = vm
            .run("class A { priv x = 1; } var a = A(); var x = a.x;".into())
            .unwrap_err();
        assert!(err.to_string().contains("private field"));
        let err = vm
            .run("class A { fn f(x) { return x; } } var a = A(); var x = a.f();".into())
            .unwrap_err();
        assert!(err.to_string().contains("expects 1 arguments"));
    }
}
