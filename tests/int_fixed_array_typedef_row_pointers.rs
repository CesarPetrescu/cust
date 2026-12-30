use cust::interpret;

#[test]
fn int_fixed_array_typedef_row_pointer_field_accepts_direct_array_row_argument() {
    let program = r#"
        void *memcpy(void *, const void *, unsigned long int);
        typedef int Row[2];
        struct View { Row *row; };
        int main(void) {
            int values[3][2] = {{1, 2}, {3, 4}, {5, 6}};
            struct View view = {values};
            return memcpy(view.row, values + 1, sizeof(values[0])) == view.row ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn int_fixed_array_typedef_row_pointer_field_accepts_direct_array_subscript_argument() {
    let program = r#"
        void *memcpy(void *, const void *, unsigned long int);
        typedef int Row[2];
        struct View { Row *row; };
        int main(void) {
            int values[3][2] = {{1, 2}, {3, 4}, {5, 6}};
            struct View view = {values};
            (void)memcpy(view.row, values[1], sizeof(values[0]));
            return values[0][0] != 3 || values[0][1] != 4;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn int_fixed_array_typedef_row_pointer_field_memory_routes_match_compiler_oracle_fixture() {
    let program =
        include_str!("fixtures/compat/valid/int_fixed_array_typedef_row_pointer_field_memory.c");
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn int_fixed_array_typedef_row_pointer_direct_array_rows_are_non_evaluating() {
    let program = r#"
        void *memcpy(void *, const void *, unsigned long int);
        void *memset(void *, int, unsigned long int);
        typedef int Row[2];
        struct View { Row *row; };
        int marker;
        int mark(void) { marker += 1; return 0; }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {values};
            marker = 0;
            if (sizeof(memset(values + marker++, 0, marker++)) != sizeof(void *)) return 1;
            if (sizeof(memcpy(view.row, values + marker++, mark())) != sizeof(void *)) return 2;
            if (sizeof(memset(marker++ + values, 0, 0)) != sizeof(void *)) return 3;
            return marker != 0 || values[0][0] != 1 || values[1][0] != 3;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn int_fixed_array_typedef_row_pointer_direct_array_rows_preserve_safety() {
    let cases = [
        (
            r#"
                void *memcpy(void *, const void *, unsigned long int);
                int main(void) {
                    int values[2][2] = {{1, 2}, {3, 4}};
                    (void)memcpy(values + 1, values + 1, sizeof(values[0]));
                    return 0;
                }
            "#,
            "overlapping source and destination ranges passed to function 'memcpy'",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                int main(void) {
                    int values[2][2] = {{1, 2}, {3, 4}};
                    (void)memset(values + 1, 0, sizeof(values));
                    return 0;
                }
            "#,
            "only 16 bytes are available",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                typedef const int Row[2];
                struct View { Row *row; };
                int main(void) {
                    int values[1][2] = {{1, 2}};
                    struct View view = {values};
                    (void)memset(view.row, 0, sizeof(values[0]));
                    return 0;
                }
            "#,
            "cannot discard const qualifier from pointer target",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                typedef int Row[2];
                struct View { Row *row; };
                int main(void) {
                    Row *saved;
                    {
                        int values[1][2] = {{1, 2}};
                        struct View view = {values};
                        saved = view.row;
                    }
                    (void)memset(saved, 0, 1);
                    return 0;
                }
            "#,
            "pointer to out-of-scope variable 'values'",
        ),
    ];
    for (program, expected) in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains(expected),
            "expected {expected:?} for {program}, got {error:?}"
        );
    }
}
