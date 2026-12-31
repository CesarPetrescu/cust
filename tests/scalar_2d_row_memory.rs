use cust::interpret;

#[test]
fn whole_two_dimensional_array_address_memory_object_accepts_memset() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            (void)memset(&values, 0, sizeof(values));
            return values[0][0] == 0 && values[1][1] == 0 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_sizeof_preserves_non_evaluation() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        int marker;
        int mark(void) { marker += 1; return 0; }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            marker = 0;
            if (sizeof(memset(&values, mark(), mark())) != sizeof(void *)) return 1;
            return marker != 0 || values[0][0] != 1 || values[1][1] != 4;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_sizeof_rejects_overcount() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            return sizeof(memset(&values, 0, sizeof(values) + 1));
        }
    "#;
    let error = interpret(program).expect_err("whole-object overcount must be rejected");
    assert!(
        error
            .to_string()
            .contains("requires 33 bytes, but only 32 bytes are available"),
        "{error}"
    );
}

#[test]
fn whole_two_dimensional_array_address_memory_object_supports_all_intrinsics() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        void *memcpy(void *, const void *, unsigned long int);
        void *memmove(void *, const void *, unsigned long int);
        int memcmp(const void *, const void *, unsigned long int);
        void *memchr(const void *, int, unsigned long int);
        int main(void) {
            int source[2][2] = {{1, 2}, {3, 4}};
            int copied[2][2] = {{0}};
            int moved[2][2] = {{0}};
            int compared[2][2] = {{1, 2}, {3, 4}};
            (void)memset(&copied, 0, sizeof(copied));
            if (copied[0][0] != 0 || copied[1][1] != 0) return 1;
            if (memcpy(&copied, &source, sizeof(source)) != copied) return 2;
            if (copied[0][1] != 2 || copied[1][0] != 3) return 3;
            if (memmove(&moved, &source, sizeof(source)) != moved) return 4;
            if (moved[0][1] != 2 || moved[1][0] != 3) return 5;
            if (memcmp(&compared, &source, sizeof(source)) != 0) return 6;
            char *found = memchr(&source, 2, sizeof(source));
            if (found == 0) return 7;
            return 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_rejects_const_destination() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        int main(void) {
            const int values[2][2] = {{1, 2}, {3, 4}};
            (void)memset(&values, 0, sizeof(values));
            return 0;
        }
    "#;
    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "cannot discard const qualifier from pointer target"
    );
}

#[test]
fn whole_array_address_memory_object_keeps_one_dimensional_and_general_address_of_rejected() {
    let cases = [
        r#"
            void *memset(void *, int, unsigned long int);
            int main(void) {
                int values[2] = {1, 2};
                (void)memset(&values, 0, sizeof(values));
                return 0;
            }
        "#,
        r#"
            int main(void) {
                int values[2][2] = {{1, 2}, {3, 4}};
                int *pointer = &values;
                return pointer != 0;
            }
        "#,
    ];
    for program in cases {
        assert_eq!(
            interpret(program).unwrap_err().to_string(),
            "array 'values' requires indexed address-of"
        );
    }
}

#[test]
fn whole_two_dimensional_array_address_memory_object_preserves_owner_lifetime() {
    let program = r#"
        void *memchr(const void *, int, unsigned long int);
        void *expired(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            return memchr(&values, 2, sizeof(values));
        }
        int main(void) {
            return memchr(expired(), 2, 1) != 0;
        }
    "#;
    let error = interpret(program).unwrap_err().to_string();
    assert!(
        error.contains("pointer to out-of-scope variable"),
        "{error}"
    );
}

#[test]
fn whole_two_dimensional_array_address_memory_object_supports_scalar_types() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        void *memcpy(void *, const void *, unsigned long int);
        int main(void) {
            _Bool flags[2][2] = {{1, 0}, {0, 1}};
            char bytes[2][2] = {{1, 2}, {3, 4}};
            double numbers[2][2] = {{1.5, 2.5}, {3.5, 4.5}};
            double source[2][2] = {{5.5, 6.5}, {7.5, 8.5}};
            (void)memset(&flags, 0, sizeof(flags));
            (void)memset(&bytes, 0, sizeof(bytes));
            (void)memset(&numbers, 0, sizeof(numbers));
            if (flags[0][0] != 0 || bytes[1][1] != 0 || numbers[1][1] != 0.0) return 1;
            if (sizeof(memcpy(&numbers, &source, sizeof(source))) != sizeof(void *)) return 2;
            return 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_sizeof_rejects_one_dimensional_address() {
    let program = r#"
        void *memcpy(void *, const void *, unsigned long int);
        int main(void) {
            char dst[2] = {0};
            char src[2] = {0};
            return sizeof(memcpy(&dst, src, 2));
        }
    "#;
    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "array 'dst' requires indexed address-of"
    );
}

#[test]
fn whole_two_dimensional_array_address_memory_object_sizeof_comma_preserves_copy() {
    let program = r#"
        void *memcpy(void *, const void *, unsigned long int);
        int main(void) {
            char dst[2][2] = {{1, 2}, {3, 4}};
            char src[2][2] = {{5, 6}, {7, 8}};
            if (sizeof((0, memcpy(&dst, &src, 4))) != sizeof(void *)) return 1;
            return dst[0][0] != 1 || dst[1][1] != 4;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_sizeof_comma_keeps_fixed_bounds() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        int main(void) {
            char dst[2][2] = {{0}};
            int marker = 0;
            return sizeof((marker++, (void)memset(&dst, 0, 5), 0));
        }
    "#;
    let error = interpret(program).expect_err("fixed whole-array capacity must remain known");
    assert!(
        error
            .to_string()
            .contains("requires 5 bytes, but only 4 bytes are available"),
        "{error}"
    );
}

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
fn non_evaluating_memory_calls_reject_constant_row_zero_overcount() {
    let cases = [
        (
            "direct addition",
            "int values[2][2] = {{1, 2}, {3, 4}};",
            "values + 0",
            "sizeof(values)",
        ),
        (
            "direct subscript",
            "int values[2][2] = {{1, 2}, {3, 4}};",
            "values[0]",
            "sizeof(values)",
        ),
        (
            "aggregate field addition",
            "struct Box { int values[2][2]; }; struct Box box = {{{1, 2}, {3, 4}}};",
            "box.values + 0",
            "sizeof(box.values)",
        ),
        (
            "aggregate field subscript",
            "struct Box { int values[2][2]; }; struct Box box = {{{1, 2}, {3, 4}}};",
            "box.values[0]",
            "sizeof(box.values)",
        ),
        (
            "saved direct row",
            "int values[2][2] = {{1, 2}, {3, 4}}; int (*saved)[2] = values + 0;",
            "saved",
            "sizeof(values)",
        ),
        (
            "saved field row",
            "struct Box { int values[2][2]; }; struct Box box = {{{1, 2}, {3, 4}}}; int (*saved)[2] = box.values + 0;",
            "saved",
            "sizeof(box.values)",
        ),
    ];
    for (label, declarations, pointer, count) in cases {
        let source = format!(
            "void *memset(void *, int, unsigned long int); int main(void) {{ {declarations} return sizeof(memset({pointer}, 0, {count})) == sizeof(void *) ? 0 : 1; }}"
        );
        let error = interpret(&source).expect_err(label).to_string();
        assert!(
            error.contains("requires 32 bytes, but only 16 bytes are available"),
            "{label}: {error}"
        );
    }
}

#[test]
fn non_evaluating_memory_count_tracks_row_zero_reassignment() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    int (*saved)[2] = values;
    saved = values + 0;
    return sizeof(memset(saved, 0, sizeof(values))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("explicit row reassignment must be row-local")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );

    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    int (*saved)[2] = values + 0;
    saved = values;
    return sizeof(memset(saved, 0, sizeof(values))) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn non_evaluating_memory_count_tracks_row_zero_parameters() {
    let explicit = r#"
void *memset(void *, int, unsigned long int);
int check(int (*row)[2]) {
    return sizeof(memset(row, 0, 32)) == sizeof(void *) ? 0 : 1;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    return check(values + 0);
}
"#;
    let error = interpret(explicit)
        .expect_err("explicit row parameter must be row-local")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );

    let whole = r#"
void *memset(void *, int, unsigned long int);
int check(int (*row)[2]) {
    return sizeof(memset(row, 0, 32)) == sizeof(void *) ? 0 : 1;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    return check(values);
}
"#;
    assert_eq!(interpret(whole), Ok(0));
}

#[test]
fn non_evaluating_memory_count_tracks_typedef_and_static_row_zero() {
    let typedef_row = r#"
void *memset(void *, int, unsigned long int);
typedef int Row[2];
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    Row *saved = values + 0;
    return sizeof(memset(saved, 0, sizeof(values))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(typedef_row)
        .expect_err("typedef row pointer must retain explicit row provenance")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );

    let static_row = r#"
void *memset(void *, int, unsigned long int);
int values[2][2] = {{1, 2}, {3, 4}};
int main(void) {
    static int (*saved)[2] = values + 0;
    return sizeof(memset(saved, 0, sizeof(values))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(static_row)
        .expect_err("static row pointer must retain explicit row provenance")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_tracks_row_zero_assignment_expression() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    int (*saved)[2] = values;
    (void)(saved = values + 0);
    return sizeof(memset(saved, 0, sizeof(values))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("row assignment expression must retain explicit row provenance")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_tracks_field_row_zero() {
    let explicit = r#"
void *memset(void *, int, unsigned long int);
struct View { int (*row)[2]; };
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values + 0};
    return sizeof(memset(view.row, 0, sizeof(values))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(explicit)
        .expect_err("field-stored explicit row must be row-local")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );

    let whole = r#"
void *memset(void *, int, unsigned long int);
struct View { int (*row)[2]; };
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    return sizeof(memset(view.row, 0, sizeof(values))) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(whole), Ok(0));
}

#[test]
fn compound_pointer_updates_preserve_row_provenance() {
    let cases = [
        ("values", "v.row += 0;", false),
        ("values + 0", "v.row += 0;", true),
        ("values", "v.row += 1;", true),
    ];
    for (initial, update, expect_error) in cases {
        let source = r#"void *memset(void *, int, unsigned long int); typedef int Row[2]; struct View { Row *row; }; int main(void) { int values[2][2] = {{1, 2}, {3, 4}}; struct View v = {INITIAL}; UPDATE return sizeof(memset(v.row, 0, 32)) == sizeof(void *) ? 0 : 1; }"#;
        let source = source.replace("INITIAL", initial).replace("UPDATE", update);
        let result = interpret(&source);
        if expect_error {
            let error = result.expect_err("compound row selection").to_string();
            assert!(
                error.contains("requires 32 bytes, but only 16 bytes are available"),
                "{error}"
            );
        } else {
            assert_eq!(result, Ok(0), "{source}");
        }
    }
}

#[test]
fn non_evaluating_memory_count_tracks_row_address_initializer() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct Box { int values[2][2]; };
int main(void) {
    struct Box box = {{{1, 2}, {3, 4}}};
    int (*row)[2] = &box.values[0];
    return sizeof(memset(row, 0, sizeof(box.values))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("row address initializer")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_tracks_struct_array_field_row_zero() {
    for (initial, expect_error) in [("values + 0", true), ("values", false)] {
        let source = r#"void *memset(void *, int, unsigned long int); typedef int Row[2]; struct View { Row *row; }; struct Holder { struct View views[1]; }; int main(void) { int values[2][2] = {{1, 2}, {3, 4}}; struct Holder holder = {{{INITIAL}}}; return sizeof(memset(holder.views[0].row, 0, sizeof(values))) == sizeof(void *) ? 0 : 1; }"#;
        let source = source.replace("INITIAL", initial);
        let result = interpret(&source);
        if expect_error {
            let error = result.expect_err("struct array field row-zero").to_string();
            assert!(
                error.contains("requires 32 bytes, but only 16 bytes are available"),
                "{error}"
            );
        } else {
            assert_eq!(result, Ok(0), "{source}");
        }
    }
}

#[test]
fn non_evaluating_memory_count_tracks_dereferenced_row_zero() {
    let cases = [("", "*(values + 0)"), ("Row *row = values + 0;", "*(row)")];
    for (declaration, argument) in cases {
        let source = format!(
            "void *memset(void *, int, unsigned long int); typedef int Row[2]; int main(void) {{ int values[2][2] = {{{{1, 2}}, {{3, 4}}}}; {declaration} return sizeof(memset({argument}, 0, sizeof(values))) == sizeof(void *) ? 0 : 1; }}"
        );
        let error = interpret(&source)
            .expect_err("dereferenced row-zero argument")
            .to_string();
        assert!(
            error.contains("requires 32 bytes, but only 16 bytes are available"),
            "{error}"
        );
    }
}

#[test]
fn non_evaluating_memory_count_tracks_comma_assignment_result() {
    let cases = [
        ("box.values + 0", "box.values", false),
        ("values", "box.values + 0", true),
    ];
    for (initial, assigned, expect_error) in cases {
        let source = format!(
            "void *memset(void *, int, unsigned long int); typedef int Row[2]; struct Box {{ int values[2][2]; }}; int main(void) {{ int values[2][2] = {{{{1, 2}}, {{3, 4}}}}; struct Box box = {{{{{{1, 2}}, {{3, 4}}}}}}; Row *a = {initial}; Row *b = (a = {assigned}, a); return sizeof(memset(b, 0, sizeof(box.values))) == sizeof(void *) ? 0 : 1; }}"
        );
        let result = interpret(&source);
        if expect_error {
            let error = result.expect_err("explicit comma result").to_string();
            assert!(
                error.contains("requires 32 bytes, but only 16 bytes are available"),
                "{error}"
            );
        } else {
            assert_eq!(result, Ok(0), "{source}");
        }
    }
}

#[test]
fn non_evaluating_memory_count_preserves_scalar_union_fields() {
    let cases = [
        "return sizeof(memset(u.data, 0, sizeof(int))) == sizeof(void *) ? 0 : 1;",
        "(void)memset(u.data, 0, sizeof(int)); return 0;",
    ];
    for body in cases {
        let source = format!(
            "void *memset(void *, int, unsigned long int); int values[2][2] = {{{{1, 2}}, {{3, 4}}}}; union U {{ int *data; }}; int main(void) {{ union U u; u.data = values[0]; {body} }}"
        );
        assert_eq!(interpret(&source), Ok(0), "{source}");
    }
}

#[test]
fn non_evaluating_memory_count_preserves_scalar_pointer_casts() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    int (*p)[2] = values + 1;
    return sizeof(memset((int *)p + 1, 0, sizeof(int))) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn non_evaluating_memory_count_tracks_field_row_read_routes() {
    let routes = [
        ("direct", "view.row", ""),
        ("arrow", "slot->row", "struct View *slot = &view;"),
        ("pointer array", "slot[0].row", "struct View *slot = &view;"),
        (
            "struct element",
            "views[0].row",
            "struct View views[1] = {{INITIAL}};",
        ),
    ];
    for (route, pointer, extra) in routes {
        for (initial, expect_error) in [("values + 0", true), ("values", false)] {
            let extra = extra.replace("INITIAL", initial);
            let source = format!(
                "void *memset(void *, int, unsigned long int); struct View {{ int (*row)[2]; }}; int main(void) {{ int values[2][2] = {{{{1, 2}}, {{3, 4}}}}; struct View view = {{{initial}}}; {extra} return sizeof(memset({pointer}, 0, sizeof(values))) == sizeof(void *) ? 0 : 1; }}"
            );
            let result = interpret(&source);
            if expect_error {
                let error = result
                    .expect_err(&format!("{route} explicit row"))
                    .to_string();
                assert!(
                    error.contains("requires 32 bytes, but only 16 bytes are available"),
                    "{route}: {error}"
                );
            } else {
                assert_eq!(result, Ok(0), "{route} whole row: {source}");
            }
        }
    }
}

#[test]
fn non_evaluating_memory_count_tracks_field_row_assignment() {
    let cases = [
        (
            "direct explicit to whole",
            "values + 0",
            "view.row = values;",
            false,
        ),
        (
            "direct whole to explicit",
            "values",
            "view.row = values + 0;",
            true,
        ),
        (
            "arrow explicit to whole",
            "values + 0",
            "slot->row = values;",
            false,
        ),
        (
            "arrow whole to explicit",
            "values",
            "slot->row = values + 0;",
            true,
        ),
    ];
    for (label, initial, assignment, expect_error) in cases {
        let source = format!(
            "void *memset(void *, int, unsigned long int); struct View {{ int (*row)[2]; }}; int main(void) {{ int values[2][2] = {{{{1, 2}}, {{3, 4}}}}; struct View view = {{{initial}}}; struct View *slot = &view; {assignment} return sizeof(memset(view.row, 0, sizeof(values))) == sizeof(void *) ? 0 : 1; }}"
        );
        let result = interpret(&source);
        if expect_error {
            let error = result.expect_err(label).to_string();
            assert!(
                error.contains("requires 32 bytes, but only 16 bytes are available"),
                "{label}: {error}"
            );
        } else {
            assert_eq!(result, Ok(0), "{label}: {source}");
        }
    }
}

#[test]
fn non_evaluating_memory_count_preserves_field_row_through_copies() {
    let cases = [
        (
            "explicit initializer",
            "values + 0",
            "struct View copy = {view.row};",
            true,
        ),
        (
            "whole initializer",
            "values",
            "struct View copy = {view.row};",
            false,
        ),
        (
            "explicit assignment",
            "values + 0",
            "struct View copy = {values}; copy = view;",
            true,
        ),
        (
            "whole assignment",
            "values",
            "struct View copy = {values + 0}; copy = view;",
            false,
        ),
    ];
    for (label, initial, copy, expect_error) in cases {
        let source = format!(
            "void *memset(void *, int, unsigned long int); struct View {{ int (*row)[2]; }}; int main(void) {{ int values[2][2] = {{{{1, 2}}, {{3, 4}}}}; struct View view = {{{initial}}}; {copy} return sizeof(memset(copy.row, 0, sizeof(values))) == sizeof(void *) ? 0 : 1; }}"
        );
        let result = interpret(&source);
        if expect_error {
            let error = result.expect_err(label).to_string();
            assert!(
                error.contains("requires 32 bytes, but only 16 bytes are available"),
                "{label}: {error}"
            );
        } else {
            assert_eq!(result, Ok(0), "{label}: {source}");
        }
    }
}

#[test]
fn non_evaluating_memory_count_preserves_whole_object_decay() {
    let cases = [
        (
            "direct whole object",
            "int values[2][2] = {{1, 2}, {3, 4}};",
            "values",
            "sizeof(values)",
        ),
        (
            "aggregate field whole object",
            "struct Box { int values[2][2]; }; struct Box box = {{{1, 2}, {3, 4}}};",
            "box.values",
            "sizeof(box.values)",
        ),
    ];
    for (label, declarations, pointer, count) in cases {
        for (mode, body) in [
            (
                "evaluated",
                format!("(void)memset({pointer}, 0, {count}); return 0;"),
            ),
            (
                "sizeof",
                format!("return sizeof(memset({pointer}, 0, {count})) == sizeof(void *) ? 0 : 1;"),
            ),
        ] {
            let source = format!(
                "void *memset(void *, int, unsigned long int); int main(void) {{ {declarations} {body} }}"
            );
            assert_eq!(interpret(&source), Ok(0), "{label} {mode}: {source}");
        }
    }
}

#[test]
fn non_evaluating_memory_count_tracks_comma_assignment_through_void_cast() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    int a[2][2] = {{1, 2}, {3, 4}};
    int (*p)[2] = a + 0;
    int (*q)[2] = ((void)(p = a), p);
    return sizeof(memset(q, 0, sizeof(a))) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn non_evaluating_memory_count_tracks_compound_update_back_to_row_zero() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    int a[2][2] = {{1, 2}, {3, 4}};
    int (*p)[2] = a;
    p += 1;
    p -= 1;
    return sizeof(memset(p, 0, sizeof(a))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("compound updates must retain explicit row provenance")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_tracks_dereferenced_bare_array_row_zero() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    int a[2][2] = {{1, 2}, {3, 4}};
    return sizeof(memset(*a, 0, sizeof(a))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("dereferencing a bare 2D array selects its first row")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_preserves_dereferenced_row_byte_arithmetic() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[1][2] = {{1, 2}};
    return sizeof(memset(*a + 1, 0, 1)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn non_evaluating_memory_count_tracks_increment_back_to_row_zero() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    char (*p)[2] = a;
    ++p;
    --p;
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("increment/decrement must retain explicit row provenance")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_tracks_selected_conditional_row() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    int i = 1;
    char (*p)[2] = i ? a + 0 : a;
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("selected explicit conditional branch must be row-local")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_preserves_selected_row_byte_offsets() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[1][4] = {{1, 2, 3, 4}};
    char (*p)[4] = a + 0;
    return sizeof(memset(a[0] + 2, 0, 1)) == sizeof(void *)
        && sizeof(memset(p[0] + 2, 0, 1)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn non_evaluating_memory_count_tracks_saved_whole_decay_dereference() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    char (*p)[2] = a;
    return sizeof(memset(*p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("dereferencing a saved row pointer must select its row")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_tracks_constant_conditional_row() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    char (*p)[2] = a + 0;
    return sizeof(memset(1 ? p : p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("a constant conditional must retain selected row provenance")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_tracks_constant_offset_subtraction() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    return sizeof(memset(a + (1 - 1), 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("constant subtraction must retain explicit row provenance")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_tracks_comma_condition_after_assignment() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    int i = 0;
    char (*p)[2] = (i = 1, i ? a + 0 : a);
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("the comma assignment must update conditional provenance")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_preserves_whole_branch_after_assignment() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    int i = 1;
    char (*p)[2] = (i = 0, i ? a + 0 : a);
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn non_evaluating_memory_count_tracks_assignment_expression_initializer() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    char (*p)[2] = a;
    char (*q)[2] = (p = a + 0);
    return sizeof(memset(q, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("an assignment expression must retain the assigned row provenance")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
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
fn non_evaluating_memory_count_folds_constant_row_offsets() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char values[2][2] = {{1, 2}, {3, 4}};
    char (*saved)[2] = values + 1;
    return sizeof(memset(saved + (2 * 0), 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("a constant multiplication offset must retain row-local capacity")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_checks_comma_wrapped_pointers() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char values[2][2] = {{1, 2}, {3, 4}};
    char (*saved)[2] = values + 1;
    return sizeof(memset((0, saved), 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("a comma-wrapped explicit row must retain row-local capacity")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn non_evaluating_memory_count_tracks_conditional_direct_field_rows() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct Box { int values[2][2]; };
int main(void) {
    struct Box box = {{{0}}};
    struct Box other = {{{0}}};
    return sizeof(memset(1 ? box.values + 1 : other.values + 1, 0, sizeof(box.values))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("a selected direct-field row must retain row-local capacity")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );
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

#[test]
fn review_scalar_offset_through_comma_remains_byte_offset() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[1][2] = {{0}};
    return sizeof(memset((0, a[0]) + 1, 0, 1)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_comma_assignment_skips_stale_row_bounds_inference() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    char (*p)[2] = a + 1;
    return sizeof(memset((p = a, p + 1), 0, 1)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_conditional_provenance_uses_selected_branch_after_assignment() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    int a[2][2] = {{1, 2}, {3, 4}};
    int (*p)[2] = a + 0;
    int i = 1;
    p = (i = 0, i ? a + 0 : a);
    return sizeof(memset(p, 0, sizeof(a))) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_negative_double_zero_selects_false_conditional_branch() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    double a[2][2] = {{0}};
    double (*p)[2] = a + 1;
    double d = -0.0;
    return sizeof(memset(d ? p + 1 : p, 0, 1)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_generic_selection_checks_selected_row_capacity() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{1, 2}, {3, 4}};
    char (*p)[2] = a + 1;
    return sizeof(memset(_Generic(0, int: p), 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("the selected generic association must retain row-local capacity")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn review_standalone_row_address_retains_row_local_capacity() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    double a[2][2] = {{0}};
    double (*p)[2] = &a[0];
    return sizeof(memset(p, 0, sizeof(a))) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("a standalone 2D row address must retain row-local capacity")
        .to_string();
    assert!(
        error.contains("requires 32 bytes, but only 16 bytes are available"),
        "{error}"
    );
}

#[test]
fn review_generic_scalar_row_offset_remains_byte_offset() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[1][2] = {{0}};
    return sizeof(memset(_Generic(0, int: a[0]) + 1, 0, 1)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_field_row_provenance_follows_sequenced_assignment() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct V { char (*p)[2]; };
int main(void) {
    char a[2][2] = {{0}};
    struct V v = {a};
    int i = 1;
    v.p = (i = 0, i ? a + 0 : a);
    return sizeof(memset(v.p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_parameter_row_provenance_follows_sequenced_assignment() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int f(char (*p)[2]) {
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
int main(void) {
    char a[2][2] = {{0}};
    int i = 1;
    return f((i = 0, i ? a + 0 : a));
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_mixed_conditional_uses_selected_row_capacity() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{0}};
    return sizeof(memset(1 ? a + 0 : a, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    let error = interpret(source)
        .expect_err("the selected explicit row must retain row-local capacity")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn review_nested_pointer_assignment_uses_post_evaluation_provenance() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{0}};
    char (*p)[2] = a;
    int i = 1;
    char (*q)[2] = (p = (i = 0, i ? a + 0 : a));
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_nested_struct_field_assignment_uses_post_evaluation_provenance() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct V { char (*p)[2]; };
int main(void) {
    char a[2][2] = {{0}};
    struct V v = {a};
    int i = 1;
    char (*q)[2] = (v.p = (i = 0, i ? a + 0 : a));
    return sizeof(memset(v.p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_nested_arrow_field_assignment_uses_post_evaluation_provenance() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct V { char (*p)[2]; };
int main(void) {
    char a[2][2] = {{0}};
    struct V v = {a};
    struct V *slot = &v;
    int i = 1;
    char (*q)[2] = (slot->p = (i = 0, i ? a + 0 : a));
    return sizeof(memset(slot->p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_nested_aggregate_field_assignment_uses_post_evaluation_provenance() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct V { char (*p)[2]; };
int main(void) {
    char a[2][2] = {{0}};
    int i = 1;
    char (*p)[2] = (((struct V){a}).p = (i = 0, i ? a + 0 : a));
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_generic_wrapped_scalar_cast_remains_byte_offset() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[1][2] = {{0}};
    return sizeof(memset(_Generic(0, int: (char *)a[0]) + 1, 0, 1)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_parameter_selected_bare_array_after_condition_mutation() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int f(char (*p)[2]) {
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
int main(void) {
    char a[2][2] = {{0}};
    int i = 1;
    return f(i ? (i = 0, a) : a + 0);
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_parameter_selected_explicit_row_after_condition_mutation() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int f(char (*p)[2]) {
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
int main(void) {
    char a[2][2] = {{0}};
    int i = 0;
    return f(i ? a : (i = 1, a + 0));
}
"#;
    let error = interpret(source)
        .expect_err("the selected explicit row must retain row-local capacity")
        .to_string();
    assert!(
        error.contains("requires 4 bytes, but only 2 bytes are available"),
        "{error}"
    );
}

#[test]
fn review_declaration_selected_bare_array_after_condition_mutation() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{0}};
    int i = 1;
    char (*p)[2] = i ? (i = 0, a) : a + 0;
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_field_conditional_rhs_uses_selected_provenance() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct View { char (*p)[2]; };
int main(void) {
    char a[2][2] = {{0}};
    struct View v = {a};
    int i = 1;
    v.p = i ? (i = 0, a) : a + 0;
    return sizeof(memset(v.p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_generic_parameter_conditional_uses_selected_provenance() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int check(char (*p)[2]) {
    return sizeof(memset(p, 0, 4)) == sizeof(void *) ? 0 : 1;
}
int main(void) {
    char a[2][2] = {{0}};
    char (*whole)[2] = a;
    char (*row)[2] = a + 0;
    int i = 1;
    return check(_Generic(0, int: i ? (i = 0, whole) : row));
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_generic_wrapped_pointer_cast_does_not_change_row_arithmetic() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[1][4] = {{0}};
    char (*p)[4] = a;
    return sizeof(memset(_Generic(0, int: (char *)p) + 2, 0, 1)) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn review_sizeof_comma_does_not_use_mutated_condition_for_range_check() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char a[2][2] = {{0}};
    int i = 1;
    return sizeof((i = 0, memset(i ? a + 0 : a, 0, 4))) == sizeof(void *) || i != 1 ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_nested_sizeof_comma_preserves_copy() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    char dst[2][2] = {{0}};
    char src[2][2] = {{1}};
    int marker = 0;
    if (sizeof((marker++, (0, memcpy(&dst, &src, 4)))) != sizeof(void *)) return 1;
    return marker != 0 || dst[0][0] != 0;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_static_sizeof_preserves_copy() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
char dst[2][2] = {{0}};
char src[2][2] = {{1}};
static int n = sizeof(memcpy(&dst, &src, 4));
int main(void) {
    if (n != sizeof(void *)) return 1;
    return dst[0][0] != 0;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_static_sizeof_uses_array_size_metadata() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
char dst[2][2] = {{0}};
char src[2][2] = {{1}};
static int n = sizeof(memcpy(&dst, &src, sizeof(dst)));
int main(void) {
    return n == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_static_sizeof_rejects_sizeof_overcount() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
char dst[2][2] = {{0}};
char src[2][2] = {{1}};
static int n = sizeof(memcpy(&dst, &src, sizeof(dst) + 1));
int main(void) {
    return n;
}
"#;
    let error = interpret(source)
        .expect_err("sizeof-based whole-array overcount must remain known")
        .to_string();
    assert!(
        error
            .to_string()
            .contains("requires 5 bytes, but only 4 bytes are available"),
        "{error}"
    );
}

#[test]
fn whole_object_memory_sizeof_static_preserves_aggregate_array_compatibility() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct Pair { int left; int right; };
struct Pair values[2] = {{1, 2}, {3, 4}};
static int n = sizeof(memset(&values, 0, 32));
int main(void) {
    return n == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_local_static_sizeof_preserves_copy() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    static char dst[2][2] = {{0}};
    static char src[2][2] = {{1}};
    static int n = sizeof(memcpy(&dst, &src, 4));
    if (n != sizeof(void *)) return 1;
    return dst[0][0] != 0;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn whole_two_dimensional_array_address_memory_object_local_static_sizeof_rejects_overcount() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    static char dst[2][2] = {{0}};
    static char src[2][2] = {{1}};
    static int n = sizeof(memcpy(&dst, &src, 5));
    return n;
}
"#;
    let error = interpret(source)
        .expect_err("local static whole-array capacity must remain known")
        .to_string();
    assert!(
        error
            .to_string()
            .contains("requires 5 bytes, but only 4 bytes are available"),
        "{error}"
    );
}

#[test]
fn whole_two_dimensional_array_address_memory_object_static_sizeof_rejects_const_destination() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
const char dst[2][2] = {{0}};
char src[2][2] = {{1}};
static int n = sizeof(memcpy(&dst, &src, 4));
int main(void) {
    return n;
}
"#;
    assert_eq!(
        interpret(source).unwrap_err().to_string(),
        "cannot discard const qualifier from pointer target"
    );
}

#[test]
fn whole_two_dimensional_array_address_memory_object_static_sizeof_rejects_one_dimensional_address()
{
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
char dst[4] = {0};
char src[4] = {0};
static int n = sizeof(memcpy(&dst, src, 4));
int main(void) {
    return n;
}
"#;
    assert_eq!(
        interpret(source).unwrap_err().to_string(),
        "array 'dst' requires indexed address-of"
    );
}

#[test]
fn whole_two_dimensional_array_address_memory_object_static_sizeof_rejects_conditional_overcount() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
char dst[2][2] = {{0}};
char src[2][2] = {{1}};
static int n = sizeof(memcpy(1 ? &dst : &dst, &src, 5));
int main(void) {
    return n;
}
"#;
    let error = interpret(source)
        .expect_err("conditional whole-array capacity must remain known")
        .to_string();
    assert!(
        error
            .to_string()
            .contains("requires 5 bytes, but only 4 bytes are available"),
        "{error}"
    );
}

#[test]
fn whole_two_dimensional_array_address_memory_object_static_sizeof_rejects_comma_overcount() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
char dst[2][2] = {{0}};
char src[2][2] = {{1}};
static int n = sizeof(memcpy((0, &dst), &src, 5));
int main(void) {
    return n;
}
"#;
    let error = interpret(source)
        .expect_err("comma whole-array capacity must remain known")
        .to_string();
    assert!(
        error
            .to_string()
            .contains("requires 5 bytes, but only 4 bytes are available"),
        "{error}"
    );
}

#[test]
fn whole_two_dimensional_array_address_memory_object_static_sizeof_rejects_overcount() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
char dst[2][2] = {{0}};
char src[2][2] = {{1}};
static int n = sizeof(memcpy(&dst, &src, 5));
int main(void) {
    return n;
}
"#;
    let error = interpret(source)
        .expect_err("static whole-array capacity must remain known")
        .to_string();
    assert!(
        error
            .to_string()
            .contains("requires 5 bytes, but only 4 bytes are available"),
        "{error}"
    );
}

#[test]
fn whole_two_dimensional_array_address_memory_object_sizeof_rejects_conditional_one_dimensional_address()
 {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    char dst[4] = {0};
    char src[4] = {0};
    return sizeof(memcpy(1 ? &dst : &dst, src, 4));
}
"#;
    let error = interpret(source)
        .expect_err("conditional one-dimensional array addresses must remain rejected")
        .to_string();
    assert!(
        error.contains("array 'dst' requires indexed address-of"),
        "{error}"
    );
}
