use cust::interpret;

#[test]
fn row_pointer_array_file_scope_and_row_decay_size() {
    let program = r#"
        int (*global_rows[1])[3];
        int main(void) {
            int values[1][3] = {{7, 8, 9}};
            int (*rows[1])[3];
            rows[0] = values;
            global_rows[0] = values;
            if (sizeof(rows) != sizeof(rows[0])) return 1;
            if (sizeof(*rows) != sizeof(rows[0])) return 2;
            if (sizeof(rows[0][0]) != 3 * sizeof(int)) return 3;
            if (sizeof(**rows) != 3 * sizeof(int)) return 4;
            if (global_rows[0][0][2] != 9) return 5;
            return 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_dereference_reads_first_slot() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = values;
            int (*row)[2] = *rows;
            return row[0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_sizeof_in_integer_constant_expression() {
    let program = r#"
        int (*global_rows[1])[2];
        enum { N = sizeof(global_rows) };
        int main(void) {
            int values[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = values;
            global_rows[0] = values;
            if (N != sizeof(global_rows)) return 1;
            return global_rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_conditional_operands_decay_to_compatible_row_pointers() {
    let program = r#"
        int main(void) {
            int left_values[1][2] = {{3, 7}};
            int right_values[1][2] = {{4, 9}};
            int (*left[1])[2];
            int (*right[1])[2];
            left[0] = left_values;
            right[0] = right_values;
            return (1 ? left : right)[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_indexed_struct_object_assignment() {
    let program = r#"
        struct View { int (*rows[2])[3]; };
        int main(void) {
            int values[1][3] = {{7, 8, 9}};
            struct View views[1];
            views[0].rows[0] = values;
            return 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_indexed_struct_object_access() {
    let program = r#"
        struct View { int (*rows[2])[3]; };
        int main(void) {
            int values[1][3] = {{7, 8, 9}};
            struct View views[1];
            views[0].rows[0] = values;
            return views[0].rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(8));
}

#[test]
fn row_pointer_array_pointer_indexed_struct_object_access() {
    let program = r#"
        struct View { int (*rows[1])[2]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct View views[1];
            struct View *slot = views;
            views[0].rows[0] = values;
            return slot[0].rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_pointer_indexed_struct_object_assignment() {
    let program = r#"
        struct View { int (*rows[1])[2]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct View views[1];
            struct View *slot = views;
            slot[0].rows[0] = values;
            return slot[0].rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_pointer_indexed_nested_aggregate_fields() {
    let program = r#"
        struct View { int (*rows[1])[2]; };
        struct Outer { struct View views[1]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer outer = {{{{values}}}};
            struct Outer *slot = &outer;
            slot[0].views[0].rows[0] = values;
            return slot[0].views[0].rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_same_named_nested_aggregate_fields() {
    let program = r#"
        struct Inner { int (*items[1])[2]; };
        struct Outer { struct Inner items[1]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer outer;
            outer.items[0].items[0] = values;
            return outer.items[0].items[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));

    let initialized = r#"
        struct Inner { int (*items[1])[2]; };
        struct Outer { struct Inner items[1]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer outer = {{{{values}}}};
            return outer.items[0].items[0][0][1];
        }
    "#;
    assert_eq!(interpret(initialized), Ok(7));
}

#[test]
fn row_pointer_array_same_named_nested_paths() {
    let program = r#"
        struct View { int (*rows[2])[3]; };
        struct Outer { struct View views[1]; };
        int main(void) {
            int values[1][3] = {{7, 8, 9}};
            struct Outer outer;
            outer.views[0].rows[0] = values;
            return outer.views[0].rows[0][0][2];
        }
    "#;
    assert_eq!(interpret(program), Ok(9));
}

#[test]
fn row_pointer_array_multiple_embedded_array_paths_resolve() {
    let program = r#"
        struct RowView { int (*rows[1])[2]; };
        struct Group { struct RowView views[1]; };
        struct Outer { struct Group groups[1]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer outer;
            outer.groups[0].views[0].rows[0] = values;
            return outer.groups[0].views[0].rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn user_row_named_fields_remain_ordinary_aggregate_fields() {
    let program = r#"
        struct S { int (*__cust_row)[2]; };
        struct T { int (*__cust_row)[2]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct S s;
            struct T t;
            s.__cust_row = values;
            t.__cust_row = values;
            return s.__cust_row[0][1] + t.__cust_row[0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(14));
}

#[test]
fn user_aggregate_row_field_shape_is_not_a_hidden_row_pointer_array() {
    let program = r#"
        struct S { int (*__cust_row)[2]; };
        struct T { int (*__cust_row)[2]; };
        int main(void) {
            struct S s;
            struct T t;
            struct S *left = &s;
            struct T *right = &t;
            return left == right;
        }
    "#;
    let error = interpret(program).unwrap_err();
    assert!(
        format!("{error:?}").contains("cannot compare pointer"),
        "{error:?}"
    );
}

#[test]
fn row_pointer_array_hidden_fields_are_rejected() {
    let direct = r#"
        struct View { int (*rows[1])[2]; };
        int main(void) {
            int values[1][2] = {{1, 2}};
            struct View view;
            view.rows[0] = values;
            view.rows[0].__cust_row = values;
            return 0;
        }
    "#;
    let error = interpret(direct).unwrap_err().to_string();
    assert!(
        error.starts_with("hidden row pointer array fields are not accessible"),
        "{error}"
    );

    let pointer = r#"
        struct View { int (*rows[1])[2]; };
        int main(void) {
            int values[1][2] = {{1, 2}};
            struct View view;
            struct View *slot = &view;
            view.rows[0] = values;
            (view.rows + 0)->__cust_row = values;
            return 0;
        }
    "#;
    let error = interpret(pointer).unwrap_err().to_string();
    assert!(
        error.starts_with("hidden row pointer array fields are not accessible"),
        "{error}"
    );
}

#[test]
fn row_pointer_array_declarations_have_compatible_types() {
    let program = r#"
        int main(void) {
            int (*left[1])[2];
            int (*right[2])[2];
            return (left + 0) == (right + 0) ? 1 : 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_initializers_accept_row_pointer_arrays() {
    let program = r#"
        struct View { int (*rows[2])[2]; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {{values, values + 1}};
            return view.rows[1][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn row_pointer_array_member_element_designators_initialize_selected_slots() {
    let program = r#"
        struct View { int (*rows[2])[2]; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {.rows[1] = values + 1};
            return view.rows[1][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn row_pointer_array_conditional_operands_preserve_selection_and_index_effects() {
    let program = r#"
        int main(void) {
            int left_values[1][2] = {{3, 7}};
            int right_values[1][2] = {{4, 9}};
            int (*left[1])[2];
            int (*right[1])[2];
            int condition_calls = 0;
            int index_calls = 0;
            left[0] = left_values;
            right[0] = right_values;
            int selected = (condition_calls++, 0 ? left : right)[index_calls++ * 0][0][1];
            if (selected != 9 || condition_calls != 1 || index_calls != 1) return 1;
            selected = (condition_calls++, 1 ? left : right)[index_calls++ * 0][0][1];
            if (selected != 7 || condition_calls != 2 || index_calls != 2) return 2;
            return 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_conditional_operands_reject_incompatible_rows() {
    let program = r#"
        int main(void) {
            int (*left[1])[2];
            char (*right[1])[2];
            return (1 ? left : right)[0][0][0];
        }
    "#;
    assert!(interpret(program).is_err());
}

#[test]
fn row_pointer_array_conditional_slot_assignment_preserves_selected_target() {
    let program = r#"
        int main(void) {
            int left_values[1][2] = {{3, 7}};
            int right_values[1][2] = {{4, 9}};
            int (*left[1])[2];
            int (*right[1])[2];
            int pick = 0;
            left[0] = left_values;
            right[0] = right_values;
            (pick ? left : right)[0] = left_values;
            if (left[0][0][1] != 7 || right[0][0][1] != 7) return 1;
            pick = 1;
            (pick ? left : right)[0] = right_values;
            return left[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(9));
}

#[test]
fn row_pointer_array_conditional_operands_reject_pointee_qualification_mismatch() {
    let program = r#"
        int main(void) {
            int left_values[1][2] = {{1, 2}};
            const int right_values[1][2] = {{1, 2}};
            int (*left[1])[2];
            const int (*right[1])[2];
            int pick = 0;
            left[0] = left_values;
            right[0] = right_values;
            (pick ? left : right)[0] = left[0];
            return 0;
        }
    "#;
    let error = interpret(program).unwrap_err();
    assert!(
        format!("{error:?}").contains("conditional branches have incompatible expression types"),
        "{error:?}"
    );
}

#[test]
fn row_pointer_array_equality_rejects_pointee_qualification_mismatch() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{1, 2}};
            const int const_values[1][2] = {{1, 2}};
            int (*left[1])[2];
            const int (*right[1])[2];
            left[0] = values;
            right[0] = const_values;
            return (left + 0) == (right + 0);
        }
    "#;
    let error = interpret(program).unwrap_err();
    assert!(
        format!("{error:?}").contains("cannot compare pointer"),
        "{error:?}"
    );
}

#[test]
fn row_pointer_array_conditional_slot_compound_assignment_preserves_selected_target() {
    let program = r#"
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 7}};
            int (*left[1])[2];
            int (*right[1])[2];
            int pick = 0;
            left[0] = values;
            right[0] = values;
            (pick ? left : right)[0] += 1;
            if (left[0][0][1] != 2 || right[0][0][1] != 7) return 1;
            return 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_conditional_operands_sizeof_preserves_non_evaluation() {
    let program = r#"
        int main(void) {
            int calls = 0;
            int (*left[1])[2];
            int (*right[1])[2];
            if (sizeof((1 ? left : right)[calls++ * 0][0][1]) != sizeof(int)) return 1;
            return calls;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_conditional_member_slots_preserve_selected_target() {
    let program = r#"
        struct View { int (*rows[1])[2]; };
        int main(void) {
            int left_values[1][2] = {{3, 7}};
            int right_values[1][2] = {{4, 9}};
            struct View views[2];
            int pick = 0;
            views[0].rows[0] = left_values;
            views[1].rows[0] = right_values;
            (pick ? views[0].rows : views[1].rows)[0] = left_values;
            if (views[0].rows[0][0][1] != 7 || views[1].rows[0][0][1] != 7) return 1;
            pick = 1;
            (pick ? views[0].rows : views[1].rows)[0] = right_values;
            return views[0].rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(9));
}

#[test]
fn different_aggregate_types_can_select_compatible_row_pointer_slots() {
    let program = r#"
        struct S { int (*a[1])[2]; };
        struct T { int marker; int (*b[2])[2]; };
        int main(void) {
            int left_values[1][2] = {{3, 7}};
            int right_values[1][2] = {{4, 9}};
            struct S s;
            struct T t;
            int pick = 0;
            int calls = 0;
            s.a[0] = left_values;
            t.b[0] = right_values;
            if (sizeof((calls++ ? s.a : t.b)[calls++][0]) != 2 * sizeof(int)) return 1;
            if (calls != 0 || (pick ? s.a : t.b)[0][0][1] != 9) return 2;
            (pick ? s.a : t.b)[calls++ + 1] = left_values;
            (1 ? s.a : t.b)[0] = right_values;
            if (calls != 1 || t.b[0][0][1] != 9 || t.b[1][0][1] != 7 || s.a[0][0][1] != 9) return 3;
            return 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn user_scalar_field_with_reserved_spelling_remains_accessible() {
    let program = r#"
        struct S { int __cust_row; };
        int main(void) {
            struct S s;
            s.__cust_row = 7;
            return s.__cust_row;
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_nested_pointer_path_reads_selected_row() {
    let program = r#"
        struct View { int (*rows[1])[2]; };
        struct Outer { struct View views[1]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer outer;
            struct Outer *slot = &outer;
            slot->views[0].rows[0] = values;
            return slot->views[0].rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn nested_conditional_subscripts_evaluate_each_condition_and_index_once() {
    let mut index = "indices++ * 0".to_string();
    for level in 0..3 {
        index = format!("(conditions[{level}]++ ? left : right)[{index}][0][0]");
    }
    let program = format!(
        r#"
        int main(void) {{
            int values[1][2] = {{{{0, 7}}}};
            int (*left[1])[2];
            int (*right[1])[2];
            int conditions[3] = {{0, 0, 0}};
            int indices = 0;
            left[0] = values;
            right[0] = values;
            if (sizeof({index}) != sizeof(int) || conditions[0] || conditions[1] || conditions[2] || indices) return 1;
            if ({index} != 0 || conditions[0] != 1 || conditions[1] != 1 || conditions[2] != 1 || indices != 1) return 2;
            return 0;
        }}
        "#
    );
    assert_eq!(interpret(&program), Ok(0));
}

#[test]
fn sizeof_validates_scalar_conditions_without_evaluating_them() {
    let invalid = r#"
        struct Flag { int set; };
        int main(void) {
            struct Flag flag = {1};
            return sizeof(flag ? 1 : 2);
        }
    "#;
    assert_eq!(
        interpret(invalid).unwrap_err().to_string(),
        "struct value used as scalar expression"
    );
    let invalid_hidden_arrays = invalid.replace(
        "return sizeof(flag ? 1 : 2);",
        "int (*left[1])[2]; int (*right[1])[2]; return sizeof(flag ? left : right);",
    );
    assert_eq!(
        interpret(&invalid_hidden_arrays).unwrap_err().to_string(),
        "struct value used as scalar expression"
    );

    let valid = r#"
        int main(void) {
            int (*left[1])[2];
            int (*right[1])[2];
            int calls = 0;
            if (sizeof(calls++ ? 1 : 2) != sizeof(int)) return 1;
            if (sizeof(left ? left : right) != sizeof(&left[0])) return 2;
            if (sizeof((calls++ ? left : right)[calls++][0]) != 2 * sizeof(int)) return 3;
            return calls;
        }
    "#;
    assert_eq!(interpret(valid), Ok(0));
}

#[test]
fn row_named_user_fields_work_through_postfix_receivers() {
    let program = r#"
        struct Scalar { int __cust_row; };
        struct Outer { struct Scalar inner; };
        struct RowField { int (*__cust_row)[3]; };
        int main(void) {
            struct Scalar items[1];
            struct Scalar *p = &items[0];
            struct Outer outer;
            int values[1][3] = {{3, 7, 9}};
            struct RowField row;
            struct RowField *pr = &row;
            p->__cust_row = 4;
            outer.inner.__cust_row = items[0].__cust_row + 1;
            pr->__cust_row = values;
            int calls = 0;
            if (sizeof(items[calls++].__cust_row) != sizeof(int)) return 1;
            if (sizeof(pr->__cust_row[calls++]) != 3 * sizeof(int)) return 2;
            return outer.inner.__cust_row + pr->__cust_row[0][1] + calls;
        }
    "#;
    assert_eq!(interpret(program), Ok(12));
}

#[test]
fn source_written_row_slot_conditionals_are_not_assignment_targets() {
    for operator in ["= values", "+= 1"] {
        let program = format!(
            r#"
            int main(void) {{
                int values[2][2] = {{{{3, 7}}, {{4, 9}}}};
                int (*left[1])[2];
                int (*right[1])[2];
                left[0] = values;
                right[0] = values;
                (1 ? left[0] : right[0]) {operator};
                return 0;
            }}
            "#
        );
        let error = interpret(&program).unwrap_err().to_string();
        let expected = if operator.starts_with('+') {
            "invalid compound assignment target"
        } else {
            "invalid assignment target"
        };
        assert!(error.starts_with(expected), "{error}");
    }
}

#[test]
fn offset_row_slot_dereference_preserves_row_width_and_pointee() {
    let program = r#"
        int main(void) {
            int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
            int (*rows[2])[3];
            rows[0] = values;
            rows[1] = values + 1;
            int calls = 0;
            if (sizeof(**(rows + 1 + calls++)) != sizeof(rows[1][0])) return 1;
            if (sizeof(**(rows + 1)) != 3 * sizeof(int)) return 2;
            if (calls != 0 || (*(*(rows + 1)))[2] != 6) return 3;
            return 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn offset_member_slots_resolve_the_element_and_reject_outer_fields() {
    let prefix = r#"
        struct View { int tag; int (*rows[2])[3]; };
        int main(void) {
            int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
            struct View views[1];
            views[0].tag = 11;
            views[0].rows[1] = values + 1;
    "#;
    let valid = format!(
        "{prefix} if (sizeof(views[0].rows[1][0]) != 3 * sizeof(int)) return 1;
         if (sizeof(**(views[0].rows + 1)) != sizeof(views[0].rows[1][0])) return 2;
         return views[0].tag + (*(views[0].rows + 1))[0][2]; }}"
    );
    assert_eq!(interpret(&valid), Ok(17));
    for access in ["(views[0].rows[1]).tag", "sizeof((views[0].rows[1]).tag)"] {
        let program = format!("{prefix} return {access}; }}");
        let error = interpret(&program).unwrap_err().to_string();
        assert!(
            error.starts_with("invalid struct field access target"),
            "{access}: {error}"
        );
    }
}

#[test]
fn chained_arrow_row_pointer_array_members_preserve_index_and_field_types() {
    let program = r#"
        struct View { int tag; int (*rows[2])[3]; };
        struct Outer { struct View *view; };
        int main(void) {
            int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
            struct View views[2];
            struct Outer nodes[1];
            struct Outer *outer = &nodes[0];
            nodes[0].view = &views[0];
            outer->view->tag = 11;
            outer->view->rows[1] = values + 1;
            nodes[0].view[1].rows[0] = values;
            int calls = 0;
            if (sizeof(outer->view->rows[calls++][0]) != 3 * sizeof(int)) return 1;
            if (sizeof(nodes[0].view->rows[calls++][0][2]) != sizeof(int)) return 2;
            return outer->view->tag + outer->view->rows[1][0][2]
                + nodes[0].view[1].rows[0][0][2] + calls;
        }
    "#;
    assert_eq!(interpret(program), Ok(20));
}

#[test]
fn file_scope_extern_row_pointer_array_is_typed_before_its_definition() {
    let program = r#"
        extern int (*rows[2])[3];
        int main(void) {
            int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
            rows[1] = values + 1;
            int calls = 0;
            if (sizeof(rows[calls++][0]) != 3 * sizeof(int)) return 1;
            return rows[1][0][2] + calls;
        }
        int (*rows[2])[3];
    "#;
    assert_eq!(interpret(program), Ok(6));

    let undefined = r#"
        extern int (*rows[1])[3];
        int main(void) { return rows[0][0][0]; }
    "#;
    let error = interpret(undefined).unwrap_err().to_string();
    assert!(
        error.contains("undefined") && error.contains("rows"),
        "{error}"
    );
}

#[test]
fn conditional_const_slots_allow_reads_and_pointee_writes() {
    let program = r#"
        struct View { int (*const rows[1])[2]; };
        int main(void) {
            int left_values[1][2] = {{3, 7}};
            int right_values[1][2] = {{4, 9}};
            int (*left[1])[2];
            int (*const unused[1])[2];
            struct View right = {{right_values}};
            int calls = 0;
            left[0] = left_values;
            if (sizeof((calls++ ? left : unused)[calls++][0]) != 2 * sizeof(int)) return 1;
            if (sizeof((calls++ ? left : right.rows)[calls++][0]) != 2 * sizeof(int)) return 2;
            if ((1 ? left : right.rows)[0][0][1] != 7) return 3;
            if ((0 ? left : right.rows)[0][0][1] != 9) return 4;
            (0 ? left : right.rows)[0][0][1] = 12;
            return right_values[0][1] + calls;
        }
    "#;
    assert_eq!(interpret(program), Ok(12));
}

#[test]
fn conditional_slots_reject_incompatible_metadata_and_const_writes() {
    for (right_type, right_width, slot_qualifier, aggregate_qualifier, expected) in [
        (
            "char",
            2,
            "",
            "",
            "conditional branches have incompatible expression types",
        ),
        (
            "int",
            3,
            "",
            "",
            "conditional branches have incompatible expression types",
        ),
        (
            "const int",
            2,
            "",
            "",
            "conditional branches have incompatible expression types",
        ),
        ("int", 2, "const", "", "const"),
        ("int", 2, "", "const", "const"),
    ] {
        for operation in [
            "(1 ? left.rows : right.rows)[0] = values",
            "(1 ? left.rows : right.rows)[0] += 1",
            "sizeof((1 ? left.rows : right.rows)[0] = values)",
            "sizeof((1 ? left.rows : right.rows)[0] += 1)",
        ] {
            let program = format!(
                r#"
                struct S {{ int (*rows[1])[2]; }};
                struct T {{ {right_type} (*{slot_qualifier} rows[1])[{right_width}]; }};
                int main(void) {{
                    int values[2][2] = {{{{1, 2}}, {{3, 4}}}};
                    struct S left = {{{{values}}}};
                    {aggregate_qualifier} struct T right;
                    {operation};
                    return 0;
                }}
                "#
            );
            let error = interpret(&program).unwrap_err().to_string();
            assert!(
                error.contains(expected),
                "{right_type}[{right_width}] {slot_qualifier} {aggregate_qualifier} {operation}: {error}"
            );
        }
    }
}

#[test]
fn generic_receiver_cannot_write_a_hidden_row_field() {
    let program = r#"
        int main(void) {
            int v[2][2] = {{3, 7}, {4, 9}};
            int (*rows[1])[2];
            rows[0] = v;
            _Generic(0, int: rows)->__cust_row = v + 1;
            return rows[0][0][1];
        }
    "#;
    let error = interpret(program).unwrap_err().to_string();
    assert!(
        error.starts_with("hidden row pointer array fields are not accessible"),
        "{error}"
    );
}

#[test]
fn conditional_receiver_cannot_read_a_hidden_row_field() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            return (1 ? rows : 0)->__cust_row[0][1];
        }
    "#;
    let error = interpret(program).unwrap_err().to_string();
    assert!(
        error.starts_with("hidden row pointer array fields are not accessible"),
        "{error}"
    );
}

#[test]
fn reversed_subscript_cannot_expose_a_hidden_row_field() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            return 0[rows].__cust_row[0][1];
        }
    "#;
    let error = interpret(program).unwrap_err().to_string();
    assert!(
        error.starts_with("hidden row pointer array fields are not accessible"),
        "{error}"
    );
}

#[test]
fn computed_receivers_can_access_user_declared_row_fields() {
    let program = r#"
        struct S { int __cust_row; };
        int main(void) {
            struct S items[1] = {{7}};
            _Generic(0, int: items)->__cust_row = 9;
            return (1 ? items : 0)->__cust_row;
        }
    "#;
    assert_eq!(interpret(program), Ok(9));
}

#[test]
fn block_scope_extern_row_pointer_array_is_typed_before_its_definition() {
    let program = r#"
        int main(void) {
            extern int (*rows[1])[2];
            if (sizeof(rows[0][0][1]) != sizeof(int)) return 1;
            int v[1][2] = {{3, 7}};
            rows[0] = v;
            return rows[0][0][1];
        }
        int (*rows[1])[2];
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn file_scope_extern_enum_row_pointer_array_is_typed_before_its_definition() {
    let program = r#"
        enum E { X };
        extern enum E (*rows[1])[2];
        int main(void) {
            return sizeof(rows[0][0][1]) == sizeof(int) ? 0 : 1;
        }
        enum E (*rows[1])[2];
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_slot_sizeof_folds_in_integer_constant_expressions() {
    let program = r#"
        int (*rows[2])[3];
        enum { N = sizeof(rows[0]) };
        int main(void) {
            return N == sizeof(rows[0]) ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn extern_row_pointer_array_supports_non_evaluating_sizeof() {
    let program = r#"
        extern int (*rows[2])[3];
        int main(void) {
            return sizeof(rows) == 2 * sizeof(rows[0]) ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn generic_selected_null_void_pointer_preserves_row_pointer_array_subscripting() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = values;
            return (1 ? rows : _Generic(0, int: (void *)0))[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn conditional_row_pointer_array_subscript_accepts_a_null_branch() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            return (1 ? rows : 0)[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn conditional_row_pointer_array_subscript_accepts_a_folded_null_branch() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            return (1 ? rows : 1 - 1)[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn conditional_row_pointer_array_subscript_accepts_null_void_pointer_branch() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            return (1 ? rows : (void *)0)[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn conditional_row_pointer_array_subscript_preserves_unqualified_void_null_type() {
    for expression in ["1 ? rows : (void *)0", "0 ? (void *)0 : rows"] {
        let program = format!(
            r#"
            int main(void) {{
                int v[1][2] = {{{{3, 7}}}};
                int (*rows[1])[2];
                rows[0] = v;
                return _Generic({expression}, void *: 1, default: 7);
            }}
            "#
        );
        assert_eq!(interpret(&program), Ok(7), "expression: {expression}");
    }
}

#[test]
fn conditional_row_pointer_array_subscript_preserves_qualified_void_null_type() {
    for (condition, expression) in [
        ("1", "1 ? rows : (const void *)0"),
        ("0", "0 ? (const void *)0 : rows"),
    ] {
        let program = format!(
            r#"
            int main(void) {{
                int v[1][2] = {{{{3, 7}}}};
                int (*rows[1])[2];
                rows[0] = v;
                return _Generic({expression}, const void *: 2, default: 7);
            }}
            "#
        );
        assert_eq!(interpret(&program), Ok(2), "condition: {condition}");
    }
}

#[test]
fn conditional_row_pointer_array_subscript_rejects_qualified_void_null_branch() {
    for expression in [
        "(1 ? rows : (const void *)0)",
        "(0 ? (const void *)0 : rows)",
    ] {
        let program = format!(
            r#"
            int main(void) {{
                int v[1][2] = {{{{3, 7}}}};
                int (*rows[1])[2];
                rows[0] = v;
                return {expression}[0][0][1];
            }}
            "#
        );
        let error = interpret(&program).expect_err("qualified void conditional must not subscript");
        assert_eq!(
            error.to_string(),
            "pointer to void arithmetic is not supported",
            "expression: {expression}"
        );
    }
}

#[test]
fn generic_row_pointer_array_subscript_keeps_the_selected_row_type() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            return _Generic(0, int: rows)[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn generic_row_pointer_array_subscript_uses_address_of_controlling_expression() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            return _Generic(&v[0][0], int *: rows)[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn generic_row_pointer_array_subscript_uses_decayed_row_controlling_type() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            return _Generic(v[0], int *: rows)[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn generic_row_pointer_array_subscript_matches_runtime_pointer_arithmetic_type() {
    let program = r#"
        int main(void) {
            int v[1] = {7};
            int *p = v;
            int (*rows[1])[2];
            return _Generic(p + 0, int: rows, int *: v)[0];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn generic_row_pointer_array_subscript_ignores_const_pointer_slot() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*const p)[2] = v;
            int (*rows[1])[2];
            rows[0] = v;
            return _Generic(&p[0][0], int *: rows)[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_equality_allows_different_slot_qualification() {
    let program = r#"
        int main(void) {
            int (*a[1])[2];
            int (*const b[1])[2];
            return a == b;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn reversed_row_pointer_array_subscript_uses_the_array_operand() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            return 0[rows][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn reversed_row_pointer_array_subscript_accepts_an_identifier_index() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            int i = 0;
            return i[rows][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn reversed_row_pointer_array_subscript_assignment_updates_the_selected_slot() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{3, 7}};
            int (*rows[1])[2];
            int i = 0;
            i[rows] = values;
            return i[rows][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_member_designator_resumes_at_the_next_slot() {
    let program = r#"
        struct View {
            int (*rows[3])[2];
            int marker;
        };
        int main(void) {
            int values[1][2] = {{11, 22}};
            int other[1][2] = {{33, 44}};
            struct View view = {.rows[1] = values, other, 55};
            return view.rows[1][0][1] == 22
                && view.rows[2][0][1] == 44
                && view.marker == 55 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_whole_member_initializer_replaces_earlier_slots() {
    let program = r#"
        struct View { int (*rows[3])[2]; };
        int main(void) {
            int values[1][2] = {{11, 22}};
            int other[1][2] = {{33, 44}};
            struct View view = {.rows[1] = values, .rows = {other}};
            return view.rows[0][0][1] == 44
                && view.rows[1] == 0
                && view.rows[2] == 0 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn oversized_row_pointer_array_reports_an_error_instead_of_panicking() {
    let program = r#"
        int (*rows[9223372036854775807])[2];
        int main(void) { return 0; }
    "#;
    let result = std::panic::catch_unwind(|| interpret(program));
    assert!(
        matches!(result, Ok(Err(_))),
        "oversized row-pointer array must return a Cust error, got {result:?}"
    );
}

#[test]
fn row_pointer_array_comma_sizeof_preserves_pointer_result() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{3, 7}};
            int (*rows[2])[2];
            rows[0] = values;
            rows[1] = values;
            if (sizeof((0, rows)) != sizeof(rows[0])) return 1;
            enum { N = sizeof((0, rows)) };
            return N == sizeof(rows[0]) ? 0 : 2;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_slot_addresses_preserve_array_identity() {
    for expression in ["&rows[0] == rows", "&*rows == rows"] {
        let program = format!(
            r#"
            int main(void) {{
                int v[1][2] = {{{{3, 7}}}};
                int (*rows[1])[2];
                rows[0] = v;
                return {expression};
            }}
            "#
        );
        assert_eq!(interpret(&program), Ok(1), "{expression}");
    }
}

#[test]
fn comma_row_pointer_array_subscript_preserves_result_type_and_side_effects() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = v;
            int i = 0;
            int result = (i++, rows)[0][0][1];
            if (i != 1) return 1;
            return result;
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_difference_has_integer_result_type() {
    let program = r#"
        int main(void) {
            int (*rows[1])[2];
            int values[1] = {7};
            return (rows - rows)[values];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_members_of_aggregate_expression_results_work() {
    let call_program = r#"
        struct View { int (*rows[1])[2]; };
        struct View copy(struct View value) { return value; }
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct View view = {{values}};
            return copy(view).rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(call_program), Ok(7));

    let literal_program = r#"
        struct View { int (*rows[1])[2]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            return ((struct View){{values}}).rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(literal_program), Ok(7));
}

#[test]
fn nested_computed_row_pointer_array_subscripts_evaluate_once() {
    let program = r#"
        int main(void) {
            int v[1][2] = {{3, 7}};
            int (*rows[1])[2];
            char (*other[1])[3];
            int control = 0, pick = 0, slot = 0, row = 0, column = 1;
            rows[0] = v;
            int result = _Generic(control++, int: (pick++ ? 0 : rows), default: other)
                [slot++][row++][column++];
            if (control != 0 || pick != 1 || slot != 1 || row != 1 || column != 2) return 1;
            return result;
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_equality_rejects_different_shapes() {
    for (element, width) in [("char", 2), ("int", 3), ("const int", 2)] {
        let program = format!(
            r#"
            int main(void) {{
                int (*a[1])[2];
                {element} (*const b[1])[{width}];
                return a == b;
            }}
        "#
        );
        let error = interpret(&program).unwrap_err().to_string();
        assert!(error.contains("cannot compare pointer"), "{error}");
    }
}

#[test]
fn extern_row_pointer_array_declarations_do_not_allocate_storage() {
    for program in [
        r#"
            int main(void) {
                extern int (*rows[1])[2];
                return rows[0][0][0];
            }
        "#,
        r#"
            enum E { X };
            extern enum E (*rows[1])[2];
            int main(void) { return rows[0][0][0]; }
        "#,
    ] {
        let error = interpret(program).unwrap_err().to_string();
        assert!(
            error.contains("undefined") && error.contains("rows"),
            "{error}"
        );
    }
}

#[test]
fn block_scope_extern_row_pointer_array_binding_skips_shadowing_local() {
    let program = r#"
        int (*rows[1])[2];
        int main(void) {
            int local[1][2] = {{3, 7}};
            int global[1][2] = {{4, 9}};
            int (*rows[1])[2];
            rows[0] = local;
            {
                extern int (*rows[1])[2];
                rows[0] = global;
            }
            return rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn switch_skipped_extern_row_pointer_array_binding_skips_shadowing_local() {
    let program = r#"
        int (*rows[1])[2];
        int main(void) {
            int v[1][2] = {{3, 7}};
            int other[1][2] = {{1, 2}};
            int (*rows[1])[2];
            rows[0] = other;
            switch (1) {
            case 0:
                ;
                extern int (*rows[1])[2];
            case 1:
                rows[0] = v;
            }
            return rows[0][0][1] == 2 ? 7 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn dereferenced_row_pointer_array_slots_support_standalone_assignments() {
    for (assignment, expected) in [("*rows = values;", 7), ("*rows += 0;", 7)] {
        let program = format!(
            r#"
            int main(void) {{
                int values[1][2] = {{{{3, 7}}}};
                int (*rows[1])[2];
                rows[0] = values;
                {assignment}
                return (*rows)[0][1];
            }}
            "#
        );
        assert_eq!(interpret(&program), Ok(expected), "{assignment}");
    }
}

#[test]
fn row_pointer_array_sizeof_rejects_invalid_pointer_arithmetic() {
    for expression in ["rows + rows", "rows + 1.5", "*(rows + 1.5)"] {
        let program = format!(
            r#"
            int main(void) {{
                int values[1][2] = {{{{3, 7}}}};
                int (*rows[1])[2];
                rows[0] = values;
                return sizeof({expression});
            }}
            "#
        );
        assert!(interpret(&program).is_err(), "{expression}");
    }
}

#[test]
fn row_pointer_array_member_slot_address_preserves_identity() {
    let program = r#"
        struct View { int (*rows[1])[2]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct View view;
            view.rows[0] = values;
            return &view.rows[0] == view.rows;
        }
    "#;
    assert_eq!(interpret(program), Ok(1));
}

#[test]
fn row_pointer_array_slot_address_supports_subscripting() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = values;
            return (&rows[0])[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn reversed_row_pointer_array_compound_assignment_updates_slot() {
    let program = r#"
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[2])[2];
            rows[0] = values;
            rows[1] = values + 1;
            int i = 0;
            i[rows] += 1;
            return rows[0][0][0];
        }
    "#;
    assert_eq!(interpret(program), Ok(3));
}

#[test]
fn row_pointer_array_extern_rejects_conflicting_declarations() {
    let program = r#"
        int (*rows[1])[2];
        extern int (*rows[2])[2];
        int main(void) { return 0; }
    "#;
    assert!(interpret(program).is_err());
}

#[test]
fn row_pointer_array_generic_uses_computed_controlling_type() {
    let program = r#"
        int main(void) {
            int values[1][2] = {{3, 7}};
            int (*rows[1])[2];
            rows[0] = values;
            int *p = values[0];
            return _Generic((p + 0)[0], int: rows)[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_member_through_nested_struct_address() {
    let program = r#"
        struct View { int (*rows[1])[2]; };
        struct Outer { struct View view; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer outer;
            outer.view.rows[0] = values;
            return (&outer.view)->rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_row_size_in_integer_constant_expression() {
    let program = r#"
        char (*rows[2])[3];
        enum { N = sizeof(rows[0][0]) };
        int main(void) { return N == 3 * sizeof(char) ? 0 : 1; }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_member_of_generic_selected_struct() {
    let program = r#"
        struct View { int (*rows[1])[2]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct View view;
            view.rows[0] = values;
            return _Generic(0, int: view).rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn row_pointer_array_nested_designator_continues_at_next_slot() {
    let program = r#"
        struct View { int (*rows[2])[2]; };
        struct Outer { struct View view; int other; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct Outer outer = {.view.rows[0] = values, values + 1};
            return outer.view.rows[0][0][0] == 1
                && outer.view.rows[1][0][0] == 3 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn generic_dereference_uses_the_dereferenced_type() {
    let program = r#"
        struct One { int a[2]; };
        struct Two { int a[1][2]; };
        int main(void) {
            int i = 0;
            int *p = &i;
            struct One one = {{0, 1}};
            struct Two two = {{{3, 7}}};
            return *&_Generic(*p, int: &two, int *: &one)->a[0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn nested_row_pointer_array_designator_resumes_at_next_inner_field() {
    let program = r#"
        struct Inner { int (*rows[1])[2]; int tag; };
        struct Outer { struct Inner inner; int other; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer outer = {.inner.rows[0] = values, 7};
            return outer.inner.rows[0][0][1] == 7
                && outer.inner.tag == 7 && outer.other == 0 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn nested_row_pointer_array_designator_resumes_at_next_outer_field() {
    let program = r#"
        struct Inner { int (*rows[1])[2]; int tag; };
        struct Outer { struct Inner inner; int other; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer outer = {.inner.rows[0] = values, 7, 9};
            return outer.inner.tag == 7 && outer.other == 9 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn constant_sizeof_supports_block_extern_row_pointer_arrays() {
    let program = r#"
        int main(void) {
            extern int (*rows[2])[3];
            enum { N = sizeof(rows) };
            return N == 2 * sizeof(rows[0]) ? 0 : 1;
        }
        int (*rows[2])[3];
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn constant_sizeof_supports_row_pointer_array_members() {
    let program = r#"
        struct View { int (*rows[2])[3]; };
        int main(void) {
            struct View view;
            enum { N = sizeof(view.rows[0]) };
            return N * 2 == sizeof(view.rows) ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn constant_sizeof_comma_row_decay_preserves_pointer_size() {
    let program = r#"
        int main(void) {
            int (*rows[1])[3];
            enum { N = sizeof((0, rows[0][0])) };
            return N == sizeof(&rows[0][0][0]) ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn nested_row_pointer_array_designator_continues_through_intermediate_structs() {
    let program = r#"
        struct G2 { int (*rows[1])[2]; int tag2; };
        struct G1 { struct G2 g2; int g1tag; };
        struct Outer { struct G1 g1; int outertag; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer o = {.g1.g2.rows[0] = values, 7, 9, 11};
            return (o.g1.g2.tag2 == 7 && o.g1.g1tag == 9 && o.outertag == 11) ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn braced_nested_row_pointer_array_initializer_continues_at_outer_field() {
    let program = r#"
        struct Inner { int (*rows[1])[2]; int tag; };
        struct Outer { struct Inner inner; int other; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct Outer outer = {.inner = {.rows[0] = values}, 9};
            return outer.inner.tag == 0 && outer.other == 9 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_definition_after_extern_rejects_conflicting_declaration() {
    let program = r#"
        extern int (*rows[1])[2];
        int (*rows[1])[3];
        int main(void) { return 0; }
    "#;
    let error = interpret(program).unwrap_err().to_string();
    assert!(
        error.contains("conflicts with previous declaration"),
        "{error}"
    );
}

#[test]
fn new_designator_clears_row_pointer_array_continuation() {
    let program = r#"
        struct I { int (*r[1])[2]; int x, y; };
        struct O { struct I i; int a, b; };
        int main(void) {
            struct O o = {.i.r[0] = 0, 7, .a = 9, 11};
            return o.b == 11 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn chained_designator_preserves_braced_struct_boundary() {
    let program = r#"
        struct I { int (*r[1])[2]; int tag; };
        struct M { struct I i; int next; };
        struct O { struct M m; };
        int main(void) {
            struct O o = {.m.i = {.r[0] = 0}, 9};
            return o.m.i.tag == 0 && o.m.next == 9 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn struct_array_designator_continues_in_selected_element() {
    let program = r#"
        struct I { int (*r[1])[2]; int tag; };
        struct O { struct I i[1]; };
        int main(void) {
            struct O o = {.i[0].r[0] = 0, 7};
            return o.i[0].tag == 7 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn later_whole_struct_initializer_clears_omitted_row_slots() {
    let program = r#"
        struct I { int (*r[1])[2]; int tag; };
        struct O { struct I i; };
        int main(void) {
            int v[1][2];
            struct O o = {.i.r[0] = v, .i = {.tag = 7}};
            return o.i.r[0] == 0 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_extern_conflicts_use_file_linkage() {
    let extern_first = r#"
        extern int (*r[1])[2];
        int r;
        int main(void) { return 0; }
    "#;
    let definition_first = r#"
        int main(void) { extern int (*r[1])[2]; return 0; }
        int (*r[1])[3];
    "#;
    for program in [extern_first, definition_first] {
        let error = interpret(program).unwrap_err().to_string();
        assert!(
            error.contains("conflicts with previous declaration"),
            "{error}"
        );
    }

    let valid_shadow = r#"
        int (*r[1])[3];
        int main(void) {
            int (*r[1])[2];
            { extern int (*r[1])[3]; return 0; }
        }
    "#;
    assert_eq!(interpret(valid_shadow), Ok(0));
}

#[test]
fn row_pointer_array_sizeof_works_for_extern() {
    let program = r#"
        int main(void) {
            extern char (*r[1])[3];
            return sizeof(r[0][0]) == 3 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_pointer_array_sizeof_works_for_enum_constants() {
    let program = r#"
        struct S { char (*r[1])[3]; };
        int main(void) {
            struct S s;
            enum { N = sizeof(s.r[0][0]) };
            return N == 3 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}
