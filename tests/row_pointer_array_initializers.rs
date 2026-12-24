use cust::interpret;

#[test]
fn direct_row_pointer_array_supports_positional_initializers() {
    let program = r#"
        int main(void) {
            int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
            int (*rows[2])[3] = {values, values + 1};
            return rows[0][1][2] + rows[1][0][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(10));
}

#[test]
fn typedef_derived_row_pointer_array_supports_positional_initializers() {
    let program = r#"
        typedef int Row[3];
        int main(void) {
            int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
            Row *rows[2] = {values, values + 1};
            return rows[0][1][2] + rows[1][0][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(10));
}

#[test]
fn compat_row_pointer_array_initializers() {
    let program = include_str!("fixtures/compat/valid/row_pointer_array_initializers.c");

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_initializers_reject_incompatible_row_widths() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{1, 2}};
            int (*rows[1])[3] = {values};
            return 0;
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "row pointer expected a two-dimensional int array with 3 columns"
    );
}

#[test]
fn row_pointer_array_initializers_preserve_pointee_const() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{1, 2}};
            const int (*rows[1])[2] = {values};
            rows[0][0][0] = 9;
            return 0;
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "cannot assign through pointer to const"
    );
}

#[test]
fn row_pointer_array_initializers_preserve_const_slots() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{1, 2}};
            int (* const rows[1])[2] = {values};
            rows[0] = values;
            return 0;
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "cannot assign to const variable 'rows'"
    );
}

#[test]
fn row_pointer_array_static_initializers_require_static_owners() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{1, 2}};
            static int (*rows[1])[2] = {values};
            return rows[0][0][0];
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "static pointer initializer requires static storage duration"
    );
}

#[test]
fn direct_row_pointer_array_self_sizeof_designator_uses_declared_type() {
    let program = r#"
        int main(void) {
            int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
            int rows[7] = {0};
            int (*local[2])[3] = {[sizeof local / sizeof local[0] - 1] = values + 1};
            return local[1][0][0] + rows[0];
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn typedef_row_pointer_array_self_sizeof_designator_uses_declared_type() {
    let program = r#"
        typedef int Row[3];
        int main(void) {
            int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
            Row *alias[2] = {[sizeof alias / sizeof alias[0] - 1] = values + 1};
            return alias[1][0][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn static_row_pointer_array_rejects_overwritten_automatic_owner() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{1, 2}};
            static int (*rows[1])[2] = {[0] = values, [0] = 0};
            return 0;
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "static pointer initializer requires static storage duration"
    );
}

#[test]
fn row_pointer_array_self_sizeof_works_in_runtime_and_static_initializers() {
    let program = r#"
        typedef int Row[3];
        int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
        int (*global[2])[3] = {
            [sizeof global / sizeof global[0] - 1] = values + 1
        };
        int main(void) {
            int (*local[2])[3] = {
                values + (sizeof local / sizeof local[0] - 1)
            };
            Row *alias[2] = {
                values + (sizeof alias / sizeof alias[0] - 1)
            };
            static int (*saved[2])[3] = {
                [sizeof saved / sizeof saved[0] - 1] = values + 1
            };
            return local[0][0][0] + alias[0][0][0]
                + global[1][0][0] + saved[1][0][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(16));
}

#[test]
fn static_row_pointer_array_rejects_function_call_initializers() {
    let program = r#"
        int values[1][2] = {{1, 2}};
        int (*get_rows(void))[2] { return values; }
        static int (*rows[1])[2] = {get_rows()};
        int main(void) { return 0; }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "static pointer initializer requires a constant expression"
    );
}

#[test]
fn static_row_pointer_array_rejects_evaluated_nonconstant_expressions() {
    let programs = [
        r#"
            int values[1][2] = {{1, 2}};
            int offset;
            int (*rows[1])[2] = {values + offset};
            int main(void) { return 0; }
        "#,
        r#"
            int values[1][2] = {{1, 2}};
            int selector;
            int (*rows[1])[2] = {selector ? values : values + 1};
            int main(void) { return 0; }
        "#,
        r#"
            int values[1][2] = {{1, 2}};
            int (*rows[1])[2] = {values + (0, 1)};
            int main(void) { return 0; }
        "#,
        r#"
            int values[1][2] = {{1, 2}};
            int (*rows[1])[2] = {values + ((int){0} = 1)};
            int main(void) { return 0; }
        "#,
        r#"
            struct Box { int value; };
            int values[1][2] = {{1, 2}};
            int (*rows[1])[2] = {values + (((struct Box){0}).value = 1)};
            int main(void) { return 0; }
        "#,
        r#"
            int values[1][2] = {{1, 2}};
            int (*get_rows(void))[2] { return values; }
            int (*rows[1])[2] = {get_rows() ? values : values};
            int main(void) { return 0; }
        "#,
    ];

    for program in programs {
        assert_eq!(
            interpret(program).unwrap_err().to_string(),
            "static pointer initializer requires a constant expression"
        );
    }
}

#[test]
fn static_row_pointer_array_allows_unevaluated_forbidden_operators() {
    let program = r#"
        int values[2][2] = {{1, 2}, {3, 4}};
        int (*get_rows(void))[2] { return values; }
        int (*and_rows[1])[2] = {values + (0 && get_rows())};
        int (*or_rows[1])[2] = {values + (1 || get_rows())};
        int (*selected[1])[2] = {1 ? values : get_rows()};
        int main(void) {
            return and_rows[0][0][0] == 1 && or_rows[0][0][0] == 3
                && selected[0][0][0] == 1 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn static_row_pointer_array_rejects_indirect_runtime_reads() {
    let programs = [
        r#"
            int values[1][2] = {{1, 2}};
            int offsets[1] = {0};
            int (*rows[1])[2] = {values + offsets[0]};
            int main(void) { return 0; }
        "#,
        r#"
            struct Box { int offset; };
            struct Box box = {1};
            int values[1][2] = {{1, 2}};
            int (*rows[1])[2] = {values + box.offset};
            int main(void) { return 0; }
        "#,
    ];

    for program in programs {
        assert_eq!(
            interpret(program).unwrap_err().to_string(),
            "static pointer initializer requires a constant expression"
        );
    }
}

#[test]
fn static_row_pointer_array_accepts_constant_double_conditions() {
    let program = r#"
        int values[2][2] = {{1, 2}, {3, 4}};
        int (*rows[1])[2] = {(1.5 > 1.0) ? values : values + 1};
        int main(void) { return rows[0][0][0] != 1; }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_designator_preserves_generic_call_validation() {
    let program = r#"
        int get(void) { return 1; } int main(void) { int values[1][2] = {{1,2}}; struct View { int (*rows[1])[2]; } v = { .rows = { [_Generic(0, int: 0, default: get(1))] = values } }; return v.rows[0][0][0]; }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "function 'get' expected 0 arguments, got 1"
    );
}
