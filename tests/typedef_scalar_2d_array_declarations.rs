use cust::interpret;

#[test]
fn typedef_scalar_row_fixed_outer_dimension_executes() {
    let program = r#"
        typedef int Row[3];
        int main(void) {
            Row values[2] = {{1, 2, 3}, {4, 5, 6}};
            return values[1][2];
        }
    "#;

    assert_eq!(interpret(program), Ok(6));
}

#[test]
fn typedef_scalar_row_inferred_outer_dimension_executes() {
    let program = r#"
        typedef int Row[3];
        int main(void) {
            Row values[] = {{1, 2, 3}, {4, 5, 6}};
            return values[1][2];
        }
    "#;

    assert_eq!(interpret(program), Ok(6));
}

#[test]
fn typedef_scalar_row_declaration_list_executes() {
    let program = r#"
        typedef int Row[2];
        int main(void) {
            Row values[] = {{1, 2}, {3, 4}}, fixed[1] = {{5}},
                uninitialized[2];
            uninitialized[1][0] = 7;
            return values[1][0] + fixed[0][0] + uninitialized[1][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(15));
}

#[test]
fn typedef_scalar_row_storage_scopes_and_scalar_types_execute() {
    let program = r#"
        typedef int Row[2];
        Row global[] = {{1, 2}, {3, 4}};
        int main(void) {
            static Row local[1] = {{5, 6}};
            int sum = 0;
            for (Row values[] = {{7, 8}, {9, 10}}; sum == 0; sum = 1) {
                typedef char Bytes[2];
                typedef _Bool Flags[2];
                typedef double Reals[2];
                Bytes bytes[] = {{'A', 'B'}};
                Flags flags[] = {{1, 0}, {2, 3}};
                Reals reals[] = {{1.5, 2.5}};
                return global[1][1] + local[0][1] + values[1][0]
                    + bytes[0][1] - 'A' + flags[1][1] + (reals[0][1] == 2.5);
            }
            return 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(22));
}

#[test]
fn typedef_scalar_row_sizeof_decay_and_alias_const_are_preserved() {
    let program = r#"
        typedef int Row[2];
        int main(void) {
            int marker = 0;
            Row values[] = {{marker = marker + 1, 2}, {3, 4}};
            int *row = values[1];
            int size = sizeof(values);
            int row_size = sizeof(values[0]);
            return marker == 1 && size == 4 * sizeof(int)
                && row_size == 2 * sizeof(int) && row[1] == 4 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));

    for program in [
        "typedef const int Row[2]; int main(void) { Row values[] = {{1, 2}}; values[0][0] = 3; return 0; }",
        "typedef int Row[2]; int main(void) { const Row values[] = {{1, 2}}; values[0][0] = 3; return 0; }",
    ] {
        let error = interpret(program).unwrap_err().to_string();
        assert!(error.contains("read-only"), "{error}");
    }
}

#[test]
fn typedef_scalar_row_fixture_executes() {
    let program = include_str!("fixtures/compat/valid/typedef_scalar_2d_array_declarations.c");

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn typedef_scalar_row_invalid_boundaries_are_diagnostics() {
    for (program, expected) in [
        (
            "typedef int Row[2]; int main(void) { Row values[]; return 0; }",
            "expected '=' after inferred typedef row array declaration",
        ),
        (
            "typedef int Row[2]; int main(void) { Row values[] = {}; return 0; }",
            "inferred two-dimensional array initializer requires at least one row initializer",
        ),
        (
            "typedef int Row[2]; int main(void) { Row values[1] = {{1, 2}, {3, 4}}; return 0; }",
            "too many row initializers",
        ),
        (
            "typedef int Row[2]; int main(void) { Row values[] = {{1, 2}, {3, 4}}; return values[2][0]; }",
            "out of bounds for length 2",
        ),
        (
            "typedef int Row[2]; int main(void) { Row values[1][2]; return 0; }",
            "arrays with more than two dimensions are not supported",
        ),
    ] {
        let error = interpret(program).unwrap_err().to_string();
        assert!(
            error.contains(expected),
            "expected {expected:?}, got {error:?}"
        );
    }
}
