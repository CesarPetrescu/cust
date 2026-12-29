use cust::interpret;

#[test]
fn static_direct_row_pointers_reject_nonconstant_initializers_in_all_scopes() {
    let programs = [
        r#"
            int values[2][2] = {{1, 2}, {3, 4}};
            int choose(int value) { return value; }
            int (*row)[2] = values + choose(0);
            int main(void) { return 0; }
        "#,
        r#"
            int values[2][2] = {{1, 2}, {3, 4}};
            int choose(int value) { return value; }
            int main(void) {
                static int (*row)[2] = values + choose(0);
                return 0;
            }
        "#,
        r#"
            int values[2][2] = {{1, 2}, {3, 4}};
            int choose(int value) { return value; }
            int main(void) {
                if (0) {
                    static int (*row)[2] = values + choose(0);
                }
                return 0;
            }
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
fn static_direct_row_pointers_reject_automatic_and_compound_storage() {
    let programs = [
        (
            r#"
                int main(void) {
                    int automatic[2][2] = {{1, 2}, {3, 4}};
                    static int (*row)[2] = automatic;
                    return 0;
                }
            "#,
            "static pointer initializer requires a constant expression",
        ),
        (
            r#"
                int values[2][2] = {{1, 2}, {3, 4}};
                int main(void) {
                    int automatic[2][2] = {{1, 2}, {3, 4}};
                    if (0) {
                        static int (*row)[2] = automatic;
                    }
                    return 0;
                }
            "#,
            "static pointer initializer requires a constant expression",
        ),
        (
            r#"
                int main(void) {
                    if (0) {
                        static int (*row)[2] = (int[2][2]){{1, 2}, {3, 4}};
                    }
                    return 0;
                }
            "#,
            "static pointer initializer requires static storage duration",
        ),
    ];

    for (program, expected) in programs {
        assert_eq!(interpret(program).unwrap_err().to_string(), expected);
    }
}

#[test]
fn static_direct_row_pointer_declaration_lists_reject_calls_in_every_scope() {
    let programs = [
        r#"
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*get_row(void))[2] { return values; }
            int (*row)[2] = get_row();
            int main(void) { return 0; }
        "#,
        r#"
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*get_row(void))[2] { return values; }
            int (*first)[2] = values, (*second)[2] = get_row();
            int main(void) { return 0; }
        "#,
        r#"
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*get_row(void))[2] { return values; }
            int main(void) {
                static int (*first)[2] = values, (*second)[2] = get_row();
                return 0;
            }
        "#,
        r#"
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*get_row(void))[2] { return values; }
            int main(void) {
                if (0) {
                    static int (*first)[2] = values, (*second)[2] = get_row();
                }
                return 0;
            }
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
fn static_direct_row_pointers_accept_constant_and_unevaluated_expressions() {
    let programs = [
        r#"
            int values[2][2] = {{1, 2}, {3, 4}};
            int choose(int value) { return value; }
            int main(void) {
                static int (*row)[2] = values + (sizeof(choose(0)) * 0);
                return row[0][0] == 1 ? 0 : 1;
            }
        "#,
        r#"
            int values[2][2] = {{1, 2}, {3, 4}};
            int choose(int value) { return value; }
            int main(void) {
                if (0) {
                    static int (*row)[2] = values + (1 ? 0 : choose(0));
                }
                return 0;
            }
        "#,
        r#"
            int main(void) {
                static int values[2][2] = {{1, 2}, {3, 4}};
                if (0) {
                    static int (*row)[2] = values;
                }
                return 0;
            }
        "#,
    ];

    for program in programs {
        assert_eq!(interpret(program), Ok(0));
    }
}
