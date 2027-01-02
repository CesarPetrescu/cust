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
fn typedef_scalar_row_designated_outer_initializers_execute() {
    let program = r#"
        typedef int Row[2];
        int main(void) {
            Row values[] = {[1] = {3, 4}, {5, 6}};
            int direct[][2] = {[1] = {[0] = 7, 8}, {9, 10}};
            return values[0][0] + values[0][1] + values[1][0] + values[1][1]
                + values[2][0] + values[2][1] + direct[0][0] + direct[0][1]
                + direct[1][0] + direct[1][1] + direct[2][0] + direct[2][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(52));
}

#[test]
fn typedef_scalar_row_out_of_order_designators_execute() {
    let program = r#"
        typedef int Row[2];
        int main(void) {
            Row values[] = {[2] = {5, 6}, [0] = {1, 2}, {3, 4}};
            Row fixed[3] = {[2] = {7, 8}, [0] = {9, 10}};
            return values[0][0] + values[0][1] + values[1][0]
                + values[1][1] + values[2][0] + values[2][1]
                + fixed[0][0] + fixed[0][1] + fixed[2][0] + fixed[2][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(55));
}

#[test]
fn typedef_scalar_row_repeated_rows_replace_and_zero_fill() {
    let program = r#"
        typedef int Row[2];
        int main(void) {
            Row values[] = {[1] = {1, 2}, [1] = {3}};
            int direct[][2] = {[1] = {4, 5}, {6, 7}, [1] = {8}};
            return values[0][0] + values[0][1] + values[1][0] + values[1][1]
                + direct[0][0] + direct[0][1] + direct[1][0] + direct[1][1]
                + direct[2][0] + direct[2][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(24));
}

#[test]
fn typedef_scalar_row_designators_preserve_initializer_source_order() {
    let program = r#"
        int stamp(int value, int *order) {
            *order = *order * 10 + value;
            return value;
        }
        typedef int Row[1];
        int main(void) {
            int order = 0;
            Row values[] = {[2] = {stamp(1, &order)}, [0] = {stamp(2, &order)}, {stamp(3, &order)}};
            return order == 123 && values[0][0] == 2 && values[1][0] == 3 && values[2][0] == 1 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn typedef_scalar_row_large_designator_is_diagnostic_not_panic() {
    for program in [
        "int main(void) { int values[][2] = {[9223372036854775807] = {1}}; return 0; }",
        "int main(void) { int values[][2] = {[500000000000000000] = {1}}; return 0; }",
        "int main(void) { int values[][2] = {[3000000] = {1}}; return 0; }",
    ] {
        let error = interpret(program).unwrap_err().to_string();

        assert!(
            error.contains("overflow") || error.contains("too large"),
            "{error}"
        );
    }
}

#[test]
fn typedef_scalar_row_repeated_field_initializers_zero_previous_rows() {
    let program = r#"
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {.values = {{4}}, .values = {[1] = {2}}};
            return holder.values[0][0] == 0 && holder.values[0][1] == 0
                && holder.values[1][0] == 2 && holder.values[1][1] == 0 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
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
fn typedef_scalar_row_designated_fixture_executes() {
    let program = include_str!("fixtures/compat/valid/designated_inferred_2d_array_declarations.c");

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
            "typedef int Row[2]; int main(void) { Row values[1] = {[1] = {1, 2}}; return 0; }",
            "array designator index 1 out of bounds",
        ),
        (
            "typedef int Row[2]; int main(void) { Row values[2] = {[1] = {1, 2}, {3, 4}}; return 0; }",
            "too many row initializers",
        ),
        (
            "typedef int Row[2]; int main(void) { const Row values[] = {[1] = {1, 2}}; values[0][0] = 3; return 0; }",
            "read-only",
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
