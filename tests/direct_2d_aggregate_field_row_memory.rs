use cust::interpret;

#[test]
fn direct_2d_aggregate_field_row_memory_accepts_selected_row() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            (void)memset(holder.values + 1, 0, sizeof(holder.values[0]));
            return holder.values[0][0] != 1 || holder.values[1][0] != 0;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_ignores_unrelated_null_arrow_field() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { char bytes[4]; };
        int main(void) {
            struct Holder *slot = 0;
            return sizeof(memset(slot->bytes + 1, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_validates_indexed_and_arrow_row_subscripts() {
    let cases = [
        (
            r#"
                void *memset(void *, int, unsigned long int);
                struct Holder { int values[2][2]; };
                int main(void) {
                    struct Holder holders[1] = {{{{1, 2}, {3, 4}}}};
                    return sizeof(memset(holders[1].values[0], 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "struct array 'holders' index 1 out of bounds for length 1",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                struct Holder { int values[2][2]; };
                int main(void) {
                    struct Holder *saved;
                    {
                        struct Holder holder = {{{1, 2}, {3, 4}}};
                        saved = &holder;
                    }
                    return sizeof(memset(saved->values[0], 0, 1)) == sizeof(void *) ? 0 : 1;
                }
            "#,
            "pointer to out-of-scope variable 'holder'",
        ),
    ];
    for (program, expected) in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains(expected),
            "expected {expected:?}, got {error:?}"
        );
    }
}

#[test]
fn direct_2d_aggregate_field_row_memory_rejects_chained_row_addition() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            return sizeof(memset((holder.values + 0) + 2, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array") || error.contains("pointer"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_allows_scalar_union_member_offset() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        union Offset { int row; };
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            union Offset offset = {1};
            return sizeof(memset(holder.values + offset.row, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_validates_reversed_row_subscript() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            return sizeof(memset(2[holder.values], 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array row pointer index 2 out of bounds for length 2"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_checks_row_offset_with_unknown_element_index() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holders[1] = {{{{1, 2}, {3, 4}}}};
            int i = 7;
            return sizeof(memset(holders[i].values + 2, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array row pointer index 2 out of bounds for length 2"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_rejects_dereferenced_chained_row_derivative() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            return sizeof(memset(*((holder.values + 0) + 2), 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array") || error.contains("pointer"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_rejects_comma_wrapped_chained_row_addition() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            return sizeof(memset((0, holder.values + 0) + 2, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array") || error.contains("pointer"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_rejects_expired_arrow_in_reversed_addition() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; int offset; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}, 0};
            struct Holder *saved;
            {
                struct Holder other = {{{1, 2}, {3, 4}}, 0};
                saved = &other;
            }
            return sizeof(memset(holder.offset + saved->values, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("pointer to out-of-scope variable 'other'"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_rejects_expired_arrow_in_reversed_subscript() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder *saved;
            {
                struct Holder other = {{{1, 2}, {3, 4}}};
                saved = &other;
            }
            return sizeof(memset(1[saved->values], 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("pointer to out-of-scope variable 'other'"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_rejects_deeper_row_derivatives() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            return sizeof(memset((holder.values + 1) - 1, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array") || error.contains("pointer"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_validates_row_subscript_bounds() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            return sizeof(memset(holder.values[2], 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array row pointer index 2 out of bounds for length 2"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_validates_constant_row_bounds() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            return sizeof(memset(holder.values + 2, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array row pointer index 2 out of bounds for length 2"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_accepts_indexed_arrow_and_reversed_routes() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holders[1] = {{{{1, 2}, {3, 4}}}};
            struct Holder holder = {{{1, 2}, {3, 4}}};
            struct Holder *slot = &holder;
            (void)memset(holders[0].values + 1, 0, sizeof(holders[0].values[0]));
            (void)memset(slot->values + 1, 0, sizeof(slot->values[0]));
            (void)memset(1 + holder.values, 0, sizeof(holder.values[0]));
            (void)memset(holder.values[1], 0, sizeof(holder.values[0]));
            if (sizeof(memset(holders[0].values + 1, 0, 1)) != sizeof(void *)) return 1;
            if (sizeof(memset(slot->values + 1, 0, 1)) != sizeof(void *)) return 2;
            if (sizeof(memset(holder.values[1], 0, 1)) != sizeof(void *)) return 3;
            return holders[0].values[0][0] != 1 || holder.values[0][0] != 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_does_not_evaluate_routes() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int marker;
        int mark(void) { marker += 1; return 0; }
        int main(void) {
            struct Holder holders[1] = {{{{1, 2}, {3, 4}}}};
            struct Holder holder = {{{1, 2}, {3, 4}}};
            struct Holder *slot = &holder;
            marker = 0;
            if (sizeof(memset(holder.values + marker++, 0, marker++)) != sizeof(void *)) return 1;
            if (sizeof(memset(holders[0].values + marker++, 0, 0)) != sizeof(void *)) return 2;
            if (sizeof(memset(slot->values + marker++, 0, mark())) != sizeof(void *)) return 3;
            return marker != 0 || holder.values[0][0] != 1 || holders[0].values[0][0] != 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_rejects_bad_struct_array_element() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holders[1] = {{{{1, 2}, {3, 4}}}};
            return sizeof(memset(holders[1].values + 0, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("struct array 'holders' index 1 out of bounds for length 1"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_rejects_expired_arrow_owner() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder *saved;
            {
                struct Holder holder = {{{1, 2}, {3, 4}}};
                saved = &holder;
            }
            return sizeof(memset(saved->values + 1, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("pointer to out-of-scope variable 'holder'"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_rejects_expired_arrow_owner_with_unknown_offset() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder *saved;
            {
                struct Holder holder = {{{1, 2}, {3, 4}}};
                saved = &holder;
            }
            int i = 0;
            return sizeof(memset(saved->values + i, 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("pointer to out-of-scope variable 'holder'"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_uses_captured_arrow_owner_after_offset_call() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        struct Holder holder = {{{1, 2}, {3, 4}}};
        struct Holder holders[1] = {{{{5, 6}, {7, 8}}}};
        struct Holder *slot;
        int change_target(void) { slot = &holders[0]; return 1; }
        int main(void) {
            slot = &holder;
            (void)memset(slot->values + change_target(), 0, sizeof(holder.values[0]));
            return holder.values[1][0] != 0 || holders[0].values[1][0] != 7;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_explicit_row_pointer_ignores_field_in_scalar_offset() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef int Row[2];
        struct Holder { int values[2][2]; };
        int idx(Row *arg) { return arg[0][0]; }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct Holder holder = {{{1, 6}, {7, 8}}};
            Row *row = values;
            (void)memset(row + idx(holder.values), 0, sizeof(values[0]));
            if (values[0][0] != 1 || values[1][0] != 0) return 1;
            return sizeof(memset(row + idx(holder.values), 0, 1)) == sizeof(void *) ? 0 : 2;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_rejects_expired_nested_owner_in_reversed_subscript()
{
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        struct Outer { struct Holder member; };
        int main(void) {
            struct Holder *slot;
            {
                struct Outer outer = { {{{1, 2}, {3, 4}}} };
                slot = &outer.member;
            }
            return sizeof(memset(0[slot->values], 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("pointer to out-of-scope variable 'outer'"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_preserves_null_arrow_row_subscript_fallback() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder *slot = 0;
            return sizeof(memset(slot->values[0], 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_rejects_negative_struct_array_element() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holders[1] = {{{{1, 2}, {3, 4}}}};
            return sizeof(memset(holders[-1].values[0], 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("struct array 'holders' index -1 out of bounds for length 1"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_explicit_row_ignores_scalar_pointer_difference_offset() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef int Row[2];
        struct Holder { int values[2][2]; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct Holder holder = {{{1, 6}, {7, 8}}};
            Row *row = values;
            (void)memset(row + (holder.values - holder.values), 0, sizeof(values[0]));
            if (values[0][0] != 0 || values[1][0] != 3) return 1;
            return sizeof(memset(row + (holder.values - holder.values), 0, 1)) == sizeof(void *) ? 0 : 2;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_uses_captured_nested_arrow_owner_after_offset_call() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        struct Outer { struct Holder member; };
        struct Outer outer = { {{{1, 2}, {3, 4}}} };
        struct Holder holders[1] = {{{{5, 6}, {7, 8}}}};
        struct Holder *slot;
        int retarget(void) { slot = &holders[0]; return 1; }
        int main(void) {
            slot = &outer.member;
            (void)memset(slot->values + retarget(), 0, sizeof(outer.member.values[0]));
            if (outer.member.values[1][0] != 0 || holders[0].values[1][0] != 7) return 1;
            slot = &outer.member;
            return sizeof(memset(slot->values + retarget(), 0, 1)) == sizeof(void *) ? 0 : 2;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_memory_rejects_scalar_field_in_chained_row_arithmetic() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; int offset; };
        struct Holder holder = {{{1, 2}, {3, 4}}, 1};
        struct Holder *slot = &holder;
        int main(void) {
            (void)memset((slot->values + 0) + holder.offset, 0, 1);
            return 0;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array") || error.contains("pointer"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_sizeof_checks_folded_row_offset() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { int values[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}};
            return sizeof(memset(holder.values + (1 + 1), 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("two-dimensional array row pointer index 2 out of bounds for length 2"),
        "{error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_memory_preserves_const_union_and_range_safety() {
    let cases = [
        (
            r#"
                void *memset(void *, int, unsigned long int);
                struct Holder { int values[2][2]; };
                int main(void) {
                    const struct Holder holder = {{{1, 2}, {3, 4}}};
                    (void)memset(holder.values + 1, 0, sizeof(holder.values[0]));
                    return 0;
                }
            "#,
            "cannot discard const qualifier from pointer target",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                union Holder { int values[2][2]; };
                int main(void) {
                    union Holder holder = {{{1, 2}, {3, 4}}};
                    (void)memset(holder.values + 1, 0, sizeof(holder.values[0]));
                    return 0;
                }
            "#,
            "two-dimensional array",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                struct Holder { int values[2][2]; };
                int main(void) {
                    struct Holder holder = {{{1, 2}, {3, 4}}};
                    (void)memset(holder.values + 1, 0, sizeof(holder.values));
                    return 0;
                }
            "#,
            "only 16 bytes are available",
        ),
        (
            r#"
                void *memcpy(void *, const void *, unsigned long int);
                struct Holder { int values[2][2]; };
                int main(void) {
                    struct Holder holder = {{{1, 2}, {3, 4}}};
                    (void)memcpy(holder.values + 1, holder.values + 1, sizeof(holder.values[0]));
                    return 0;
                }
            "#,
            "overlapping source and destination ranges",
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
