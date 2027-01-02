use cust::interpret;

#[test]
fn inferred_outer_dimension_declaration_executes() {
    let program = r#"
        int main(void) {
            int values[][3] = {{1, 2, 3}, {4, 5, 6}};
            return values[1][2] == 6 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn inferred_outer_dimension_declaration_fixture_executes() {
    let program =
        include_str!("fixtures/valid/inferred_two_dimensional_scalar_array_declarations.c");

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn inferred_outer_dimension_declaration_list_executes() {
    let program = r#"
        int main(void) {
            int values[][2] = {{1, 2}, {3, 4}}, fixed[1][1] = {{5}};
            return values[1][0] + fixed[0][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(8));
}

#[test]
fn inferred_outer_dimension_declarations_preserve_storage_scopes() {
    let program = r#"
        int global[][2] = {{1, 2}, {3, 4}};
        int main(void) {
            static int local[][2] = {{5, 6}};
            int sum = 0;
            for (int values[][2] = {{7, 8}, {9, 10}}; sum == 0; sum = 1) {
                return global[1][1] + local[0][1] + values[1][0];
            }
            return 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(19));
}

#[test]
fn inferred_outer_dimension_declarations_support_scalar_types() {
    let program = r#"
        int main(void) {
            char letters[][2] = {{'A', 'B'}};
            _Bool flags[][2] = {{1, 0}, {2, 3}};
            double reals[][2] = {{1.5, 2.5}};
            return letters[0][1] - 'A' + flags[1][1] + (reals[0][1] == 2.5);
        }
    "#;

    assert_eq!(interpret(program), Ok(3));
}

#[test]
fn inferred_outer_dimension_follows_fixed_declaration() {
    let program = r#"
        int main(void) {
            int fixed[1][1] = {{5}}, values[][2] = {{1, 2}, {3, 4}};
            return values[1][0] + fixed[0][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(8));
}

#[test]
fn empty_inferred_outer_dimension_declaration_is_diagnostic() {
    let program = "int main(void) { int values[][2] = {}; return 0; }";
    let error = interpret(program).unwrap_err().to_string();

    assert!(
        error.contains(
            "inferred two-dimensional array initializer requires at least one row initializer"
        ),
        "{error}"
    );
}

#[test]
fn inferred_outer_dimension_declarations_preserve_type_queries() {
    let program = r#"
        int main(void) {
            int marker = 0;
            int values[][2] = {{marker = marker + 1, 2}, {3, 4}};
            int size = sizeof(values);
            int row_size = sizeof(values[0]);
            return marker == 1 && size == 4 * sizeof(int)
                && row_size == 2 * sizeof(int) ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn inferred_outer_dimension_declarations_preserve_invalid_boundaries() {
    for (program, expected) in [
        (
            "int main(void) { int values[][2]; return 0; }",
            "expected '=' after inferred two-dimensional array declaration",
        ),
        (
            "int main(void) { int values[][2] = {{1, 2}}; return values[1][0]; }",
            "out of bounds for length 1",
        ),
        (
            "int main(void) { const int values[][2] = {{1, 2}}; values[0][0] = 3; return 0; }",
            "cannot modify read-only array 'values'",
        ),
        (
            "int main(void) { int values[][2][3] = {{{{1}}}}; return 0; }",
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
