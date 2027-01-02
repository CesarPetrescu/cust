use cust::interpret;

#[test]
fn inferred_outer_dimension_compound_literal_executes() {
    let program = r#"
        int main(void) {
            int (*row)[3] = (int[][3]){{1, 2, 3}, {4, 5, 6}};
            return row[1][2] == 6 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn inferred_outer_dimension_typedef_compound_literal_executes() {
    let program = r#"
        typedef int Row[3];
        int main(void) {
            int (*row)[3] = (Row[]){{1, 2, 3}, {4, 5, 6}};
            return row[1][2] == 6 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn inferred_outer_dimension_sizeof_is_non_evaluating() {
    let program = r#"
        int calls;
        int main(void) {
            int size = sizeof((int[][3]){{calls++, 2, 3}, {4, 5, 6}});
            return size == 6 * sizeof(int) && calls == 0 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn inferred_outer_dimension_double_literal_supports_rows_and_addresses() {
    let program = r#"
        int main(void) {
            double *element = &((double[][2]){{1.5, 2.5}, {3.5, 4.5}})[1][0];
            *element = 7.5;
            return *element == 7.5 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn inferred_outer_dimension_literal_preserves_bounds_and_const_checks() {
    let bounds = "int main(void) { return ((int[][2]){{1, 2}, {3, 4}})[2][0]; }";
    let error = interpret(bounds).unwrap_err().to_string();
    assert!(error.contains("out of bounds for length 2"), "{error}");

    let const_discard = "int main(void) { int (*row)[2] = (const int[][2]){{1, 2}}; return 0; }";
    assert_eq!(
        interpret(const_discard).unwrap_err().to_string(),
        "cannot discard const qualifier from pointer target"
    );
}

#[test]
fn inferred_outer_dimension_literal_rejects_invalid_rows() {
    for (program, expected) in [
        (
            "int main(void) { return ((int[][2]){1, 2})[0][0]; }",
            "expected nested row initializer",
        ),
        (
            "int main(void) { return ((int[][2]){{1, 2, 3}})[0][0]; }",
            "too many initializers",
        ),
    ] {
        let error = interpret(program).unwrap_err().to_string();
        assert!(
            error.contains(expected),
            "expected {expected:?} for {program}, got {error:?}"
        );
    }
}

#[test]
fn inferred_outer_dimension_literal_nesting_is_host_stack_bounded() {
    const CHILD: &str = "CUST_INFERRED_2D_NESTING_DEPTH_CHILD";
    if std::env::var_os(CHILD).is_some() {
        for (declaration, type_name) in [
            ("", "int[1][1]"),
            ("typedef int Row[1];", "Row[]"),
            ("typedef int Matrix[1][1];", "Matrix"),
        ] {
            let mut value = "0".to_string();
            for _ in 0..41 {
                value = format!("({type_name}){{{{{value}}}}}");
            }
            let source = format!("{declaration} int main(void) {{ return sizeof({value}); }}");
            let result = std::thread::Builder::new()
                .stack_size(1024 * 1024)
                .spawn(move || interpret(&source).map_err(|error| error.to_string()))
                .unwrap()
                .join()
                .unwrap();
            let error = result.expect_err("deep literal nesting must be rejected");
            assert!(
                error.contains("nesting limit"),
                "{type_name}: expected a bounded nesting diagnostic, got {error:?}"
            );
        }
        for (declaration, type_name) in [
            ("", "int[1][1]"),
            ("typedef int Row[1];", "Row[]"),
            ("typedef int Matrix[1][1];", "Matrix"),
        ] {
            let mut value = "0".to_string();
            for _ in 0..41 {
                value = format!("({type_name}){{[sizeof({value}) * 0] = {{0}}}}");
            }
            let source = format!("{declaration} int main(void) {{ return sizeof({value}); }}");
            let result = std::thread::Builder::new()
                .stack_size(1024 * 1024)
                .spawn(move || interpret(&source).map_err(|error| error.to_string()))
                .unwrap()
                .join()
                .unwrap();
            let error = result.expect_err("deep designator nesting must be rejected");
            assert!(
                error.contains("nesting limit"),
                "{type_name}: expected a bounded designator nesting diagnostic, got {error:?}"
            );
        }
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "inferred_outer_dimension_literal_nesting_is_host_stack_bounded",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .env_remove("RUST_MIN_STACK")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn empty_inferred_outer_dimension_literal_returns_a_diagnostic() {
    for program in [
        "int main(void) { return **(int[][2]){}; }",
        "typedef int Row[2]; int main(void) { return **(Row[]){}; }",
    ] {
        let result = std::panic::catch_unwind(|| interpret(program));
        assert!(
            matches!(result, Ok(Err(_))),
            "empty inferred literal must return a diagnostic without panicking"
        );
    }
}
