use cust::interpret;

#[test]
fn double_fixed_array_typedef_row_pointer_lists_support_scopes_and_source_order() {
    let program = r#"
        typedef double Row[2];
        double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
        int marker = 0;
        Row *first_row(void) { marker = marker * 10 + 1; return values; }
        Row *second_row(void) { marker = marker * 10 + 2; return values + 1; }
        Row *file_first = values, *file_second = values + 1;
        int main(void) {
            static Row *static_first = values, *static_second = values + 1;
            Row *first = first_row(), *second = second_row();
            if (marker != 12) return 1;
            if (file_first[0][0] != 1.0 || file_second[0][1] != 4.0) return 2;
            if (static_first[0][0] != 1.0 || static_second[0][1] != 4.0) return 3;
            for (Row *loop_first = values, *loop_second = loop_first + 1; 1; ) {
                if (loop_first[0][1] != 2.0 || loop_second[0][0] != 3.0) return 4;
                return (int)(first[0][0] + second[0][1]);
            }
            return 5;
        }
    "#;

    assert_eq!(interpret(program), Ok(5));
}

#[test]
fn double_fixed_array_typedef_row_pointer_alias_lists_and_arrays_are_consistent() {
    let program = r#"
        typedef double Row[2];
        typedef Row *RowPtr;
        int main(void) {
            double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
            RowPtr first = values, second = first + 1;
            Row *rows[2] = {first, second};
            return (int)(rows[0][0][0] + rows[1][0][0]);
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn double_fixed_array_typedef_row_pointer_lists_preserve_safety_boundaries() {
    let const_pointee = r#"
        typedef const double Row[2];
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            Row *first = values, *second = values;
            second[0][0] = 9.0;
            return 0;
        }
    "#;
    assert!(
        interpret(const_pointee)
            .unwrap_err()
            .to_string()
            .contains("read-only")
    );

    let const_slot = r#"
        typedef double Row[2];
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            Row *first = values, *const second = values;
            second = first;
            return 0;
        }
    "#;
    assert_eq!(
        interpret(const_slot).unwrap_err().to_string(),
        "cannot assign to const variable 'second'"
    );

    let bounds = r#"
        typedef double Row[2];
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            Row *first = values, *second = first + 1;
            return second[0][0] == 0.0 ? 0 : 1;
        }
    "#;
    assert!(
        interpret(bounds)
            .unwrap_err()
            .to_string()
            .contains("out of bounds")
    );

    let expired = r#"
        typedef double Row[2];
        int main(void) {
            Row *first, *second;
            {
                double values[1][2] = {{1.0, 2.0}};
                first = values;
                second = first;
            }
            return second[0][0] == 0.0 ? 0 : 1;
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
fn double_fixed_array_typedef_row_pointer_lists_keep_sizeof_non_evaluating() {
    let program = r#"
        typedef double Row[2];
        int main(void) {
            double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
            Row *first = values, *second = first + 1;
            int marker = 0;
            if (sizeof(*first) != sizeof(Row)) return 1;
            if (sizeof(*(second)) != sizeof(Row)) return 2;
            if (sizeof(first[marker++][marker++]) != sizeof(double)) return 3;
            return marker;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));

    let invalid_arithmetic = r#"
        typedef double Row[2];
        int main(void) {
            double values[1][2] = {{1.0, 2.0}};
            Row *row = values, *other = values;
            return sizeof(*(row + other));
        }
    "#;
    assert_eq!(
        interpret(invalid_arithmetic).unwrap_err().to_string(),
        "cannot add two pointers"
    );

    for source in [
        r#"
            typedef double Row[2];
            int main(void) {
                double values[1][2] = {{1.0, 2.0}};
                Row *first = values, **second;
                return 0;
            }
        "#,
        r#"
            typedef double Matrix[2][2];
            int main(void) {
                Matrix *first = 0, *second = 0;
                return 0;
            }
        "#,
    ] {
        assert!(interpret(source).is_err());
    }
}
