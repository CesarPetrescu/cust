use cust::interpret;

#[test]
fn double_fixed_array_typedef_supports_row_pointer_fields() {
    let program = r#"
        typedef double Row[3];
        struct View { Row *row; };
        int main(void) {
            double values[2][3] = {{1.5, 2.5, 3.5}, {4.5, 5.5, 6.5}};
            struct View view = {values + 1};
            struct View *slot = &view;
            if (view.row[0][2] != 6.5) return 1;
            slot->row[0][0] = 7.5;
            if (values[1][0] != 7.5) return 2;
            struct View copy = view;
            copy.row[0][1] = 8.5;
            return values[1][1] == 8.5 ? 0 : 3;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn double_fixed_array_typedef_supports_row_pointer_field_arrays() {
    let program = r#"
        typedef double Row[3];
        struct View { Row *rows[2]; };
        int main(void) {
            double values[2][3] = {{1.5, 2.5, 3.5}, {4.5, 5.5, 6.5}};
            struct View view = {{values, values + 1}};
            if (view.rows[1][0][2] != 6.5) return 1;
            view.rows[0] = values + 1;
            if (view.rows[0][0][0] != 4.5) return 2;
            if (sizeof(view.rows) != 2 * sizeof(view.rows[0])) return 3;
            return 0;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn double_fixed_array_typedef_row_pointer_field_array_supports_bounded_memory() {
    let program = include_str!(
        "fixtures/compat/valid/double_fixed_array_typedef_row_pointer_field_array_memory.c"
    );
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn double_fixed_array_typedef_row_pointer_field_array_memory_is_non_evaluating() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[1]; };
        int marker;
        int mark(void) { marker += 1; return 0; }
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct View view;
            view.rows[0] = values;
            marker = 0;
            if (sizeof(memset(view.rows[marker++], mark(), marker++)) != sizeof(void *)) return 1;
            return marker != 0 || values[0][0] != 1.0;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn double_fixed_array_typedef_row_pointer_field_array_rejects_union_storage() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        union View { Row *rows[1]; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            union View view;
            view.rows[0] = values;
            (void)memset(view.rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "union-backed row pointer object storage is not supported"
    );

    let nested = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        union View { Row *rows[1]; };
        struct Outer { union View views[1]; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            outer.views[0].rows[0] = values;
            (void)memset(outer.views[0].rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;
    assert_eq!(
        interpret(nested).unwrap_err().to_string(),
        "union-backed row pointer object storage is not supported"
    );
}

#[test]
fn double_fixed_array_typedef_row_pointer_field_array_rejects_union_array_element_address() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        union UView { Row *rows[1]; };
        struct SView { Row *rows[1]; };
        struct Outer { union UView views[1]; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            ((struct SView *)&outer.views[0])->rows[0] = values;
            (void)memset(((struct SView *)&outer.views[0])->rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "union-backed row pointer object storage is not supported"
    );

    let arrow = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        union UView { Row *rows[1]; };
        struct SView { Row *rows[1]; };
        struct Outer { union UView views[1]; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            struct Outer *slot = &outer;
            (void)memset(((struct SView *)&slot->views[0])->rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;
    assert_eq!(
        interpret(arrow).unwrap_err().to_string(),
        "union-backed row pointer object storage is not supported"
    );

    let arrow_sizeof = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        union UView { Row *rows[1]; };
        struct SView { Row *rows[1]; };
        struct Outer { union UView views[1]; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            struct Outer *slot = &outer;
            if (sizeof(memset(((struct SView *)&slot->views[0])->rows[0], 0, sizeof(values[0]))) != sizeof(void *)) return 1;
            return 0;
        }
    "#;
    let arrow_sizeof_error = interpret(arrow_sizeof).unwrap_err().to_string();
    assert!(
        arrow_sizeof_error.contains("union-backed row pointer object storage"),
        "unexpected sizeof diagnostic: {arrow_sizeof_error:?}"
    );
    let embedded_arrow = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[1]; };
        union Layer { struct View views[1]; };
        struct Outer { union Layer layer; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            struct Outer *slot = &outer;
            outer.layer.views[0].rows[0] = values;
            (void)memset(slot->layer.views[0].rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;
    assert_eq!(
        interpret(embedded_arrow).unwrap_err().to_string(),
        "union-backed row pointer object storage is not supported"
    );
    let subscripted_arrow = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[1]; };
        union Layer { struct View views[1]; };
        struct Outer { union Layer layer; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer[1];
            struct Outer *slot = outer;
            outer[0].layer.views[0].rows[0] = values;
            (void)memset(slot[0].layer.views[0].rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;
    assert_eq!(
        interpret(subscripted_arrow).unwrap_err().to_string(),
        "union-backed row pointer object storage is not supported"
    );
}

#[test]
fn double_fixed_array_typedef_row_pointer_field_array_call_uses_callee_type() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[1]; };
        struct Holder { struct View view; };
        struct Outer { struct Holder holder; };
        union OuterUnion { struct Holder holder; };
        struct View *select_view(struct Outer *slot) {
            return &slot->holder.view;
        }
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            outer.holder.view.rows[0] = values;
            union OuterUnion *slot = 0;
            (void)memset(select_view(&outer)->rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));

    let compound_pointer = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[1]; };
        struct Holder { struct View view; };
        struct Outer { struct Holder holder; };
        union OuterUnion { struct Holder holder; };
        struct View *select_view(struct Outer *slot) {
            return &(slot + 0)->holder.view;
        }
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            outer.holder.view.rows[0] = values;
            union OuterUnion *slot = 0;
            (void)memset(select_view(&outer)->rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;
    assert_eq!(interpret(compound_pointer), Ok(0));

    let compound_member_pointer = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[1]; };
        struct Holder { struct View view; };
        struct Outer { struct Holder holder; };
        union OuterUnion { struct Holder holder; };
        struct Node { struct Outer *next; };
        struct CallerNode { union OuterUnion *next; };
        struct View *select_view(struct Node *slot) {
            return &(slot->next + 0)->holder.view;
        }
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            struct Node node;
            struct CallerNode *slot = 0;
            outer.holder.view.rows[0] = values;
            node.next = &outer;
            (void)memset(select_view(&node)->rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;
    assert_eq!(interpret(compound_member_pointer), Ok(0));

    let nested_address_member_pointer = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[1]; };
        struct Holder { struct View view; };
        union UnionHolder { struct View view; };
        struct Outer { struct Holder holder; };
        struct CallerOuter { union UnionHolder holder; };
        struct View *select_view(struct Outer *slot) {
            return &(&slot->holder)->view;
        }
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            struct CallerOuter *slot = 0;
            outer.holder.view.rows[0] = values;
            (void)memset(select_view(&outer)->rows[0], 0, sizeof(values[0]));
            return 0;
        }
    "#;
    assert_eq!(interpret(nested_address_member_pointer), Ok(0));
}

#[test]
fn double_fixed_array_typedef_row_pointer_field_array_union_offset_does_not_taint_struct_pointer() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[1]; };
        struct Holder { struct View view; };
        struct Outer { struct Holder holder; };
        union Offset { int value; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct Outer outer;
            union Offset offset;
            struct Outer *slot = &outer;
            offset.value = 0;
            outer.holder.view.rows[0] = values;
            (void)memset((slot + offset.value)->holder.view.rows[0], 0, sizeof(values[0]));
            if (sizeof(memset((slot + offset.value)->holder.view.rows[0], 0, sizeof(values[0]))) != sizeof(void *)) return 1;
            return 0;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn double_fixed_array_typedef_row_pointer_field_array_memory_preserves_safety() {
    let cases = [
        (
            r#"
                void *memset(void *, int, unsigned long int);
                typedef const double Row[2];
                struct View { Row *rows[1]; };
                int main(void) {
                    double values[1][2] = {{1.0, 2.0}};
                    struct View view;
                    view.rows[0] = values;
                    (void)memset(view.rows[0], 0, sizeof(values[0]));
                    return 0;
                }
            "#,
            "cannot discard const qualifier from pointer target",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                typedef double Row[2];
                struct View { Row *rows[1]; };
                int main(void) {
                    double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
                    struct View view;
                    view.rows[0] = values;
                    (void)memset(view.rows[0], 0, sizeof(values));
                    return 0;
                }
            "#,
            "requires 32 bytes, but only 16 bytes are available",
        ),
        (
            r#"
                void *memset(void *, int, unsigned long int);
                typedef double Row[2];
                struct View { Row *rows[1]; };
                int main(void) {
                    Row *saved;
                    {
                        double values[1][2] = {{1.0, 2.0}};
                        struct View view;
                        view.rows[0] = values;
                        saved = view.rows[0];
                    }
                    (void)memset(saved, 0, 1);
                    return 0;
                }
            "#,
            "pointer to out-of-scope variable 'values'",
        ),
        (
            r#"
                void *memcpy(void *, const void *, unsigned long int);
                typedef double Row[2];
                struct View { Row *rows[1]; };
                int main(void) {
                    double values[1][2] = {{1.0, 2.0}};
                    struct View view;
                    view.rows[0] = values;
                    (void)memcpy(view.rows[0], view.rows[0], sizeof(values[0]));
                    return 0;
                }
            "#,
            "overlapping source and destination ranges passed to function 'memcpy'",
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

#[test]
fn double_fixed_array_typedef_row_pointer_field_array_sizeof_rejects_expired_owner() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[1]; };
        int main(void) {
            struct View view;
            {
                double values[1][2] = {{1.0, 2.0}};
                view.rows[0] = values;
            }
            return sizeof(memset(view.rows[0], 0, 1)) == sizeof(void *) ? 0 : 1;
        }
    "#;

    let error = interpret(program).expect_err(program).to_string();
    assert!(
        error.contains("pointer to out-of-scope variable 'values'"),
        "{error}"
    );
}

#[test]
fn double_fixed_array_typedef_row_pointer_scalar_field_in_struct_array_supports_bounded_memory() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *row; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct View views[1];
            views[0].row = values;
            (void)memset(views[0].row, 0, sizeof(values[0]));
            return values[0][0] != 0.0;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn double_fixed_array_typedef_row_pointer_fields_forward_through_returns() {
    let program = r#"
        typedef double Row[3];
        struct View { Row *row; };
        double values[2][3] = {{1.5, 2.5, 3.5}, {4.5, 5.5, 6.5}};
        Row *select_row(struct View *view) { return view->row; }
        Row *forward_row(struct View *view) { return select_row(view); }
        double read_row(Row *row) { return row[0][2]; }
        int main(void) {
            struct View view = {values + 1};
            Row *row = forward_row(&view);
            if (row[0][2] != 6.5) return 1;
            if (read_row(row) != 6.5) return 2;
            row[0][0] = 9.5;
            return values[1][0] == 9.5 ? 0 : 3;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn double_fixed_array_typedef_row_pointers_preserve_const_and_safety() {
    let const_pointee = r#"
        typedef const double Row[3];
        struct View { Row *row; };
        int main(void) {
            double values[1][3] = {{1.5, 2.5, 3.5}};
            struct View view = {values};
            view.row[0][0] = 9.5;
            return 0;
        }
    "#;
    assert_eq!(
        interpret(const_pointee).unwrap_err().to_string(),
        "cannot assign through pointer to const"
    );

    let const_slot = r#"
        typedef double Row[3];
        struct View { Row * const row; };
        int main(void) {
            double values[1][3] = {{1.5, 2.5, 3.5}};
            struct View view = {values};
            view.row = values;
            return 0;
        }
    "#;
    assert!(
        interpret(const_slot)
            .unwrap_err()
            .to_string()
            .contains("const")
    );

    let incompatible = r#"
        typedef double Row[3];
        typedef double WideRow[4];
        struct View { Row *row; };
        int main(void) {
            double values[1][4] = {{1.5, 2.5, 3.5, 4.5}};
            struct View view = {values};
            return 0;
        }
    "#;
    assert!(
        interpret(incompatible)
            .unwrap_err()
            .to_string()
            .contains("3 columns")
    );

    let bounds = r#"
        typedef double Row[3];
        int main(void) {
            double values[1][3] = {{1.5, 2.5, 3.5}};
            Row *row = values;
            return row[1][0] == 0.0 ? 0 : 1;
        }
    "#;
    assert!(
        interpret(bounds)
            .unwrap_err()
            .to_string()
            .contains("out of bounds")
    );

    let expired = r#"
        typedef double Row[3];
        int main(void) {
            Row *row;
            {
                double values[1][3] = {{1.5, 2.5, 3.5}};
                row = values;
            }
            return row[0][0] == 0.0 ? 0 : 1;
        }
    "#;
    assert!(
        interpret(expired)
            .unwrap_err()
            .to_string()
            .contains("out-of-scope")
    );
}

#[test]
fn double_fixed_array_typedef_row_pointer_sizeof_is_non_evaluating() {
    let program = r#"
        typedef double Row[3];
        int main(void) {
            double values[1][3] = {{1.5, 2.5, 3.5}};
            Row *row = values;
            int marker = 0;
            if (sizeof(row[marker++][marker++]) != sizeof(double)) return 1;
            if (sizeof(row) != sizeof(double *)) return 2;
            return marker == 0 ? 0 : 3;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn double_fixed_array_typedef_row_pointers_keep_deeper_derivatives_excluded() {
    let multidimensional_field = r#"
        typedef double Matrix[2][3];
        struct View { Matrix *row; };
        int main(void) { return 0; }
    "#;
    assert!(
        interpret(multidimensional_field)
            .unwrap_err()
            .to_string()
            .contains("pointer-to-array struct fields are not supported")
    );

    let multidimensional_return = r#"
        typedef double Matrix[2][3];
        Matrix *select_row(void);
        int main(void) { return 0; }
    "#;
    assert!(
        interpret(multidimensional_return)
            .unwrap_err()
            .to_string()
            .contains("pointer-to-array return types are not supported")
    );

    let deeper_field = r#"
        typedef double Row[3];
        struct View { Row **row; };
        int main(void) { return 0; }
    "#;
    assert!(
        interpret(deeper_field)
            .unwrap_err()
            .to_string()
            .contains("pointer-to-pointer struct fields are not supported")
    );
}

#[test]
fn double_fixed_array_typedef_row_pointer_sizeof_allows_ordinary_target_of_union_pointer_field() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *row; };
        union Link { struct View *view; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct View view = {values};
            union Link link;
            link.view = &view;
            struct Link *slot = &link;
            if (sizeof(memset(slot->view->row, 0, sizeof(values[0]))) != sizeof(void *)) return 1;
            return 0;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn double_fixed_array_typedef_row_pointer_field_in_union_array_rejects_bounded_memory() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        union View { Row *row; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            union View views[1];
            views[0].row = values;
            (void)memset(views[0].row, 0, sizeof(values[0]));
            return 0;
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "union-backed row pointer object storage is not supported"
    );
}

#[test]
fn double_fixed_array_typedef_row_pointer_field_array_sizeof_unknown_index_ignores_unselected_expired_slot()
 {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        typedef double Row[2];
        struct View { Row *rows[2]; };
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            struct View view;
            view.rows[0] = values;
            {
                double expired[1][2] = {{3.0, 4.0}};
                view.rows[1] = expired;
            }
            int i = 0;
            if (sizeof(memset(view.rows[i], 0, sizeof(values[0]))) != sizeof(void *)) return 1;
            return 0;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}
