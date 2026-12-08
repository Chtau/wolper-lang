#[cfg(test)]
mod tests {
    use crate::vm::{Environment, VM};

    #[test]
    fn try_catch_handles_errors_and_cleans_up_handlers() -> anyhow::Result<()> {
        let mut vm = VM::new(Environment::default());
        vm.run(
            r#"
            fn fail() { throw("nested"); }
            fn early() { try { return 7; } catch (e) { return 0; } }
            var value = early();
            assert(value == 7);
            try { fail(); } catch (e) { assert(e == "nested"); }
            try { assert(1 == 2); } catch (e) { assert(e == "assertion failed"); }
            try { try { throw("first"); } catch (e) { throw("second"); } }
            catch (e) { assert(e == "second"); }
            try {} catch (e) { throw("unexpected"); }
            try { throw("shadow"); } catch (value) { assert(value == "shadow"); }
            assert(value == 7);
        "#
            .into(),
            "catch.wo".into(),
        )?;
        let error = vm
            .run(
                "fn early() { try { return 1; } catch (e) {} } var x = early(); throw('uncaught');"
                    .into(),
                "return.wo".into(),
            )
            .unwrap_err()
            .to_string();
        assert!(error.contains("uncaught"), "{error}");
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
    #[test]
    fn arithmetic_failures_are_catchable() -> anyhow::Result<()> {
        let mut vm = VM::new(Environment::default());
        for (expression, message) in [
            ("9223372036854775807 + 1", "integer overflow in addition"),
            (
                "(0 - 9223372036854775807 - 1) - 1",
                "integer overflow in subtraction",
            ),
            (
                "9223372036854775807 * 2",
                "integer overflow in multiplication",
            ),
            ("1 / 0", "division by zero"),
            (
                "(0 - 9223372036854775807 - 1) / (0 - 1)",
                "integer overflow in division",
            ),
            (
                "1 + 'bad'",
                "addition expects two integers or a string and an integer",
            ),
            ("'bad' - 1", "operation expects integer operands"),
        ] {
            let code = format!(
                "try {{ var value = {expression}; }} catch (e) {{ assert(e == '{message}'); }}"
            );
            vm.run(code, "arithmetic.wo".into())?;
            let err = vm
                .run(format!("var value = {expression};"), "arithmetic.wo".into())
                .unwrap_err()
                .to_string();
            assert!(
                err.contains(message) && err.contains("arithmetic.wo:1:"),
                "{err}"
            );
        }
        vm.run(
            "try { if (1) {} } catch (e) { assert(e == 'condition expects a boolean'); }".into(),
            "condition.wo".into(),
        )?;
        Ok(())
    }

    #[test]
    fn file_errors_are_catchable_and_missing_file_does_not_exist() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let missing = dir.path().join("missing.txt");
        let path = missing.to_str().unwrap();
        let mut vm = VM::new(Environment::default());
        vm.run(
            format!("assert(exists_file('{path}') == (1 == 2));"),
            "files.wo".into(),
        )?;
        let code = format!(
            "var caught = 0; try {{ var result = delete_file('{path}'); }} catch (e) {{ caught = 1; }} assert(caught == 1);"
        );
        vm.run(code, "files.wo".into())?;
        let err = vm
            .run(
                format!("var result = delete_file('{path}');"),
                "files.wo".into(),
            )
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("failed to delete file")
                && err.contains(path)
                && err.contains("files.wo:1:"),
            "{err}"
        );
        let existing = dir.path().join("present.txt");
        std::fs::write(&existing, "hello")?;
        let existing_path = existing.to_str().unwrap();
        vm.run(
            format!(
                "assert(exists_file('{existing_path}')); assert(delete_file('{existing_path}'));"
            ),
            "files.wo".into(),
        )?;
        assert!(!existing.exists());
        // A component that is a file is an I/O error, not a missing file.
        std::fs::write(&existing, "hello")?;
        let invalid = existing.join("child");
        let invalid_path = invalid.to_str().unwrap();
        let err = vm
            .run(
                format!("var result = exists_file('{invalid_path}');"),
                "files.wo".into(),
            )
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("failed to check file") && err.contains(invalid_path),
            "{err}"
        );
        vm.run(format!("var caught = 0; try {{ var result = exists_file('{invalid_path}'); }} catch (e) {{ caught = 1; }} assert(caught == 1);"), "files.wo".into())?;
        Ok(())
    }
}
