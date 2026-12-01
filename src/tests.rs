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
    fn class_errors() {
        let mut vm = VM::new(Environment::default());
        let err = vm
            .run(
                "class A { priv x = 1; } var a = A(); var x = a.x;".into(),
                "<inline>".to_string(),
            )
            .unwrap_err();
        assert!(err.to_string().contains("private field"));
        let err = vm
            .run(
                "class A { fn f(x) { return x; } } var a = A(); var x = a.f();".into(),
                "<inline>".to_string(),
            )
            .unwrap_err();
        assert!(err.to_string().contains("expects 1 arguments"));
    }

    #[test]
    fn throw_reports_source_for_nested_calls() {
        let source =
            "var label = \"é\";\nfn fail() { throw(\"bad\"); }\nfn outer() { fail(); }\nouter();";
        let mut vm = VM::new(Environment::default());
        let error = vm
            .run(source.into(), "example.wo".into())
            .unwrap_err()
            .to_string();
        assert!(error.contains("bad"), "{error}");
        assert!(error.contains("at example.wo:2:13"), "{error}");
        assert!(error.contains("called from example.wo:3:14"), "{error}");
        assert!(error.contains("called from example.wo:4:1"), "{error}");
    }

    #[test]
    fn runtime_errors_report_source_and_callers() {
        let source = "class A { x = 1; }\nfn fail(a) { return a.missing; }\nvar a = A();\nvar value = fail(a);";
        let mut vm = VM::new(Environment::default());
        let error = vm
            .run(source.into(), "runtime.wo".into())
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown field 'missing'"), "{error}");
        assert!(error.contains("at runtime.wo:2:21"), "{error}");
        assert!(error.contains("called from runtime.wo:4:13"), "{error}");
        assert_eq!(error.matches("Call stack:").count(), 1);
    }

    #[test]
    fn io_errors_report_source() {
        let source = "var value = read_file(\"/nonexistent-wolper-test-file\");";
        let mut vm = VM::new(Environment::default());
        let error = vm
            .run(source.into(), "io.wo".into())
            .unwrap_err()
            .to_string();
        assert!(error.contains("at io.wo:1:13"), "{error}");
    }
    #[test]
    fn assertions_validate_conditions_and_report_locations() -> anyhow::Result<()> {
        let mut vm = VM::new(Environment::default());
        vm.run("assert(1 == 1);".into(), "assert.wo".into())?;
        let error = vm
            .run(
                "fn check() { assert(1 == 2); }\ncheck();".into(),
                "assert.wo".into(),
            )
            .unwrap_err()
            .to_string();
        assert!(error.contains("assertion failed"), "{error}");
        assert!(error.contains("at assert.wo:1:14"), "{error}");
        assert!(error.contains("called from assert.wo:2:1"), "{error}");
        let error = vm
            .run("assert(1);".into(), "assert.wo".into())
            .unwrap_err()
            .to_string();
        assert!(error.contains("assert expects a boolean"), "{error}");
        assert!(error.contains("at assert.wo:1:1"), "{error}");
        Ok(())
    }
}
