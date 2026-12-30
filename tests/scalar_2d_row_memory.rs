use cust::interpret;

#[test]
fn scalar_2d_row_memory_matches_native_fixture() {
    let program = include_str!("fixtures/compat/valid/scalar_2d_row_memory.c");
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn scalar_2d_row_memory_sizeof_preserves_non_evaluation() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef char CharRow[2];
        typedef _Bool BoolRow[2];
        struct Flags { _Bool values[2][2]; };
        struct CharView { CharRow *row; };
        struct BoolView { BoolRow *row; };
        int marker;
        int mark(void) { marker += 1; return 0; }
        int main(void) {
            struct Flags flags = {{{1, 1}, {1, 1}}};
            struct Flags *slot = &flags;
            char chars[2][2] = {{'A', 'B'}, {'C', 'D'}};
            struct CharView char_view = {chars};
            _Bool bools[2][2] = {{1, 1}, {1, 1}};
            struct BoolView bool_view = {bools};
            marker = 0;
            if (sizeof(memset(flags.values + marker++, 0, marker++)) != sizeof(void *)) return 1;
            if (sizeof(memset(slot->values + marker++, 0, mark())) != sizeof(void *)) return 2;
            if (sizeof(memset(char_view.row + marker++, 0, marker++)) != sizeof(void *)) return 3;
            if (sizeof(memset(mark() + bool_view.row, 0, 0)) != sizeof(void *)) return 4;
            return marker != 0 || flags.values[0][0] != 1 || chars[0][0] != 'A' || bools[0][0] != 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn scalar_2d_row_memory_preserves_const_union_and_range_safety() {
    let cases = [
        (
            r#"
                void *memset(void *, int, unsigned long int);
                struct Flags { _Bool values[2][2]; };
                int main(void) {
                    const struct Flags flags = {{{1, 1}, {1, 1}}};
                    (void)memset(flags.values + 1, 0, 2);
                    return 0;
                }
            "#,
            "cannot discard const qualifier from pointer target",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                typedef const char Row[2];
                struct View { Row *row; };
                int main(void) {
                    char values[2][2] = {{'A', 'B'}, {'C', 'D'}};
                    struct View view = {values};
                    (void)memset(view.row, 0, 2);
                    return 0;
                }
            "#,
            "cannot discard const qualifier from pointer target",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                union Flags { _Bool values[2][2]; };
                int main(void) {
                    union Flags flags = {{{1, 1}, {1, 1}}};
                    (void)memset(flags.values + 1, 0, 2);
                    return 0;
                }
            "#,
            "two-dimensional array",
        ),
        (
            r#"
                void *memcpy(void *, const void *, unsigned long int);
                typedef _Bool Row[2];
                struct View { Row *row; };
                int main(void) {
                    _Bool values[2][2] = {{1, 1}, {1, 1}};
                    struct View view = {values};
                    (void)memcpy(view.row, view.row, 2);
                    return 0;
                }
            "#,
            "overlapping source and destination ranges",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                struct Flags { _Bool values[2][2]; };
                int main(void) {
                    struct Flags flags = {{{1, 1}, {1, 1}}};
                    (void)memset(flags.values + 1, 0, sizeof(flags.values));
                    return 0;
                }
            "#,
            "only 2 bytes are available",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                typedef char Row[2];
                struct View { Row *row; };
                int main(void) {
                    char values[2][2] = {{'A', 'B'}, {'C', 'D'}};
                    struct View view = {values};
                    return sizeof(memset(view.row + 2, 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "two-dimensional array row pointer index 2 out of bounds for length 2",
        ),
    ];
    for (program, expected) in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains(expected),
            "expected {expected:?}, got {error:?} for {program}"
        );
    }
}

#[test]
fn scalar_2d_row_memory_sizeof_validates_direct_and_explicit_row_routes() {
    let cases = [
        (
            r#"
                void *memset(void *, int, unsigned long int);
                int main(void) {
                    char values[2][2] = {{'A', 'B'}, {'C', 'D'}};
                    return sizeof(memset(values + 2, 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "two-dimensional array row pointer index 2 out of bounds for length 2",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                int main(void) {
                    _Bool values[2][2] = {{1, 1}, {1, 1}};
                    return sizeof(memset(values[2], 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "two-dimensional array row pointer index 2 out of bounds for length 2",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                int main(void) {
                    int values[2][2] = {{1, 2}, {3, 4}};
                    int (*row)[2] = values;
                    return sizeof(memset(2 + row, 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "two-dimensional array row pointer index 2 out of bounds for length 2",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                int main(void) {
                    double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
                    double (*row)[2] = values;
                    return sizeof(memset(row[2], 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "two-dimensional array row pointer index 2 out of bounds for length 2",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                typedef char Row[2];
                int main(void) {
                    char values[2][2] = {{'A', 'B'}, {'C', 'D'}};
                    Row *row = values;
                    return sizeof(memset(row - 2, 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "two-dimensional array row pointer index -2 out of bounds for length 2",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                typedef _Bool Row[2];
                struct View { Row *row; };
                int main(void) {
                    _Bool values[2][2] = {{1, 1}, {1, 1}};
                    struct View view = {values};
                    return sizeof(memset(view.row[2], 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "two-dimensional array row pointer index 2 out of bounds for length 2",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                int main(void) {
                    char values[2][2] = {{'A', 'B'}, {'C', 'D'}};
                    char (*row)[2] = values;
                    return sizeof(memset(row + (1 + 1), 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "two-dimensional array row pointer index 2 out of bounds for length 2",
        ),
    ];
    for (program, expected) in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains(expected),
            "expected {expected:?}, got {error:?} for {program}"
        );
    }
}

#[test]
fn scalar_2d_row_memory_sizeof_accepts_valid_explicit_row_offsets_without_evaluation() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef char CharRow[2];
        typedef _Bool BoolRow[2];
        int marker;
        int mark(void) { marker += 1; return 0; }
        int main(void) {
            char chars[2][2] = {{'A', 'B'}, {'C', 'D'}};
            char (*char_row)[2] = chars;
            _Bool bools[2][2] = {{1, 1}, {1, 1}};
            BoolRow *bool_row = bools;
            marker = 0;
            if (sizeof(memset(chars + 1, 0, 1)) != sizeof(void *)) return 1;
            if (sizeof(memset(1 + char_row, 0, 1)) != sizeof(void *)) return 2;
            if (sizeof(memset(char_row[1], 0, 1)) != sizeof(void *)) return 3;
            if (sizeof(memset(bool_row + 1, 0, 1)) != sizeof(void *)) return 4;
            if (sizeof(memset(bool_row[1], 0, 1)) != sizeof(void *)) return 5;
            if (sizeof(memset(char_row + mark(), 0, mark())) != sizeof(void *)) return 6;
            return marker != 0 || chars[0][0] != 'A' || bools[0][0] != 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn scalar_2d_row_memory_preserves_expired_owner_diagnostics() {
    let cases = [
        r#"
            void *memset(void *, int, unsigned long int);
            struct Flags { _Bool values[2][2]; };
            int main(void) {
                struct Flags *saved;
                {
                    struct Flags flags = {{{1, 1}, {1, 1}}};
                    saved = &flags;
                }
                int i = 0;
                return sizeof(memset(saved->values + i, 0, 1)) == sizeof(void *) ? 0 : 1;
            }
        "#,
        r#"
            void *memset(void *, int, unsigned long int);
            typedef char Row[2];
            struct View { Row *row; };
            int main(void) {
                Row *saved;
                {
                    char values[2][2] = {{'A', 'B'}, {'C', 'D'}};
                    struct View view = {values};
                    saved = view.row;
                }
                (void)memset(saved, 0, 1);
                return 0;
            }
        "#,
    ];
    for program in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains("pointer to out-of-scope variable"),
            "{error:?} for {program}"
        );
    }
}

#[test]
fn explicit_saved_rows_reject_constant_overcount_in_sizeof() {
    for (element_type, initializer, expected) in [
        (
            "int",
            "{{1, 2}, {3, 4}}",
            "requires 32 bytes, but only 16 bytes are available",
        ),
        (
            "char",
            "{{1, 2}, {3, 4}}",
            "requires 4 bytes, but only 2 bytes are available",
        ),
        (
            "double",
            "{{1.0, 2.0}, {3.0, 4.0}}",
            "requires 32 bytes, but only 16 bytes are available",
        ),
    ] {
        let source = format!(
            "void *memset(void *, int, unsigned long int);\n\
             int main(void) {{\n\
                 {element_type} values[2][2] = {initializer};\n\
                 {element_type} (*saved)[2] = values + 1;\n\
                 return sizeof(memset(saved, 0, sizeof(values))) == sizeof(void *) ? 0 : 1;\n\
             }}\n"
        );
        let error = interpret(&source)
            .expect_err("constant over-count must be rejected")
            .to_string();
        assert!(
            error.contains(expected),
            "unexpected diagnostic for {element_type}: {error}"
        );
    }
}

#[test]
fn non_evaluating_memory_count_preserves_side_effects() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    int (*saved)[2] = values + 1;
    int calls = 0;
    sizeof(memset(saved, 0, (calls += 1, 4)));
    return calls;
}
"#;
    assert_eq!(
        interpret(source).expect("count expression must remain unevaluated"),
        0
    );
}

#[test]
fn non_evaluating_memory_count_ignores_non_row_pointer_storage() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char values[4] = {1, 2, 3, 4};
    char *saved = values + 2;
    return sizeof(memset(saved, 0, sizeof(values))) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(
        interpret(source).expect("one-dimensional pointers are outside row validation"),
        0
    );
}

#[test]
fn non_evaluating_memory_calls_reject_constant_row_overcount() {
    let cases = [
        (
            "memcpy destination",
            "void *memcpy(void *, const void *, unsigned long int); int main(void) { char source[2][2] = {{1, 2}, {3, 4}}; char destination[2][2] = {{5, 6}, {7, 8}}; char (*saved)[2] = destination + 1; return sizeof(memcpy(saved, source, sizeof(destination))) == sizeof(void *) ? 0 : 1; }",
            "destination argument 1 to function 'memcpy' requires 4 bytes, but only 2 bytes are available",
        ),
        (
            "memcpy source",
            "void *memcpy(void *, const void *, unsigned long int); int main(void) { char source[2][2] = {{1, 2}, {3, 4}}; char destination[2][2] = {{5, 6}, {7, 8}}; char (*saved)[2] = source + 1; return sizeof(memcpy(destination, saved, sizeof(source))) == sizeof(void *) ? 0 : 1; }",
            "source argument 2 to function 'memcpy' requires 4 bytes, but only 2 bytes are available",
        ),
        (
            "memmove destination",
            "void *memmove(void *, const void *, unsigned long int); int main(void) { char source[2][2] = {{1, 2}, {3, 4}}; char destination[2][2] = {{5, 6}, {7, 8}}; char (*saved)[2] = destination + 1; return sizeof(memmove(saved, source, sizeof(destination))) == sizeof(void *) ? 0 : 1; }",
            "destination argument 1 to function 'memmove' requires 4 bytes, but only 2 bytes are available",
        ),
        (
            "memmove source",
            "void *memmove(void *, const void *, unsigned long int); int main(void) { char source[2][2] = {{1, 2}, {3, 4}}; char destination[2][2] = {{5, 6}, {7, 8}}; char (*saved)[2] = source + 1; return sizeof(memmove(destination, saved, sizeof(source))) == sizeof(void *) ? 0 : 1; }",
            "source argument 2 to function 'memmove' requires 4 bytes, but only 2 bytes are available",
        ),
        (
            "memcmp first input",
            "int memcmp(const void *, const void *, unsigned long int); int main(void) { char left[2][2] = {{1, 2}, {3, 4}}; char right[2][2] = {{1, 2}, {3, 4}}; char (*saved)[2] = left + 1; return sizeof(memcmp(saved, right, sizeof(left))) == sizeof(int) ? 0 : 1; }",
            "input argument 1 to function 'memcmp' requires 4 bytes, but only 2 bytes are available",
        ),
        (
            "memcmp second input",
            "int memcmp(const void *, const void *, unsigned long int); int main(void) { char left[2][2] = {{1, 2}, {3, 4}}; char right[2][2] = {{1, 2}, {3, 4}}; char (*saved)[2] = right + 1; return sizeof(memcmp(left, saved, sizeof(right))) == sizeof(int) ? 0 : 1; }",
            "input argument 2 to function 'memcmp' requires 4 bytes, but only 2 bytes are available",
        ),
        (
            "memchr input",
            "void *memchr(const void *, int, unsigned long int); int main(void) { char values[2][2] = {{1, 2}, {3, 4}}; char (*saved)[2] = values + 1; return sizeof(memchr(saved, 1, sizeof(values))) == sizeof(void *) ? 0 : 1; }",
            "input argument 1 to function 'memchr' requires 4 bytes, but only 2 bytes are available",
        ),
    ];
    for (label, source, expected) in cases {
        let error = interpret(source).expect_err(label).to_string();
        assert!(error.contains(expected), "{label}: {error}");
    }
}

#[test]
fn bool_saved_field_row_rejects_whole_object_count_in_sizeof() {
    let evaluated = r#"
        void *memset(void *, int, unsigned long int);
        struct Flags { _Bool values[2][2]; };
        int main(void) {
            struct Flags flags = {{{0, 1}, {1, 0}}};
            _Bool (*saved)[2] = flags.values + 1;
            (void)memset(saved, 0, sizeof(flags.values));
            return 0;
        }
    "#;
    let non_evaluating = r#"
        void *memset(void *, int, unsigned long int);
        struct Flags { _Bool values[2][2]; };
        int main(void) {
            struct Flags flags = {{{0, 1}, {1, 0}}};
            _Bool (*saved)[2] = flags.values + 1;
            return sizeof(memset(saved, 0, sizeof(flags.values))) == sizeof(void *) ? 0 : 1;
        }
    "#;

    for program in [evaluated, non_evaluating] {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains("requires 4 bytes, but only 2 bytes are available"),
            "{error:?} for {program}"
        );
    }
}
