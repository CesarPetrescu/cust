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
