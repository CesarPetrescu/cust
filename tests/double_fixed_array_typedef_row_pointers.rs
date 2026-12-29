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
