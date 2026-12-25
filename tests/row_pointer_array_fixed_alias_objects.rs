use cust::interpret;

#[test]
fn fixed_array_typedef_pointer_object_supports_row_access() {
    let program = r#"
        typedef int Row[2];
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            Row *row = values + 1;
            return row[0][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn fixed_array_typedef_pointer_declaration_lists_keep_independent_rows() {
    let program = r#"
        typedef int Row[2];
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            Row *first = values, *second = values + 1;
            return first[0][1] + second[0][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(5));
}

#[test]
fn fixed_array_typedef_pointer_objects_work_at_file_scope() {
    let program = r#"
        typedef int Row[2];
        Row *selected;
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            selected = values + 1;
            return selected[0][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn fixed_array_typedef_pointer_objects_preserve_pointee_const() {
    let program = r#"
        typedef const int Row[2];
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            Row *row = values + 1;
            return row[0][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn fixed_array_typedef_pointer_objects_reject_pointee_mutation() {
    let program = r#"
        typedef const int Row[2];
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            Row *row = values;
            row[0][0] = 9;
            return 0;
        }
    "#;

    let error = interpret(program).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("read-only"), "{message}");
}

#[test]
fn fixed_array_typedef_pointer_objects_reject_const_slot_reassignment() {
    let program = r#"
        typedef int Row[2];
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            Row * const row = values;
            row = values + 1;
            return 0;
        }
    "#;

    let error = interpret(program).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("const variable 'row'"), "{message}");
}

#[test]
fn fixed_array_typedef_pointer_sizeof_is_non_evaluating() {
    let program = r#"
        typedef int Row[2];
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            Row *row = values;
            int size = sizeof(row[0][0] = 9);
            return values[0][0] + (size == sizeof(int));
        }
    "#;

    assert_eq!(interpret(program), Ok(2));
}

#[test]
fn fixed_array_typedef_pointer_objects_support_scalar_element_types() {
    let program = r#"
        typedef char CharRow[2];
        typedef _Bool BoolRow[2];
        typedef double DoubleRow[2];
        int main(void) {
            char chars[2][2] = {{1, 2}, {3, 4}};
            _Bool bools[2][2] = {{0, 1}, {1, 0}};
            double doubles[2][2] = {{1, 2}, {3, 4}};
            CharRow *char_row = chars + 1;
            BoolRow *bool_row = bools;
            DoubleRow *double_row = doubles + 1;
            return char_row[0][1] + bool_row[0][0] + (int)double_row[0][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(8));
}

#[test]
fn fixed_array_typedef_pointer_parameters_use_caller_owned_rows() {
    let program = r#"
        typedef int Row[2];
        int read(Row *row);
        int read(Row *row) {
            return row[0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            return read(values + 1);
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn fixed_array_typedef_pointer_parameters_distinguish_slot_and_pointee_const() {
    let program = r#"
        typedef int Row[2];
        typedef const int ConstRow[2];
        int write_through(ConstRow *row) {
            row = row + 1;
            return row[0][0];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            return write_through(values);
        }
    "#;

    assert_eq!(interpret(program), Ok(3));
}

#[test]
fn fixed_array_typedef_pointer_parameters_reject_const_slot_reassignment() {
    let program = r#"
        typedef int Row[2];
        int read(Row * const row) {
            row = row + 1;
            return row[0][0];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            return read(values);
        }
    "#;

    let error = interpret(program).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("const variable 'row'"), "{message}");
}

#[test]
fn fixed_array_typedef_pointer_parameters_reject_incompatible_row_width() {
    let program = r#"
        typedef int Row[2];
        int read(Row *row) {
            return row[0][0];
        }
        int main(void) {
            int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
            return read(values);
        }
    "#;

    let error = interpret(program).unwrap_err().to_string();
    assert!(error.contains("row"), "{error}");
}

#[test]
fn fixed_array_typedef_pointer_objects_reject_bounds_and_expired_owners() {
    let out_of_bounds = r#"
        typedef int Row[2];
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            Row *row = values;
            return row[2][0];
        }
    "#;
    let expired = r#"
        typedef int Row[2];
        int main(void) {
            Row *row;
            {
                int values[2][2] = {{1, 2}, {3, 4}};
                row = values;
            }
            return row[0][0];
        }
    "#;

    assert!(
        interpret(out_of_bounds)
            .unwrap_err()
            .to_string()
            .contains("out of bounds")
    );
    assert!(
        interpret(expired)
            .unwrap_err()
            .to_string()
            .contains("scope")
    );
}

#[test]
fn fixed_array_typedef_pointer_parameters_preserve_write_constness() {
    let mutable = r#"
        typedef int Row[2];
        int write(Row *row) {
            row[0][0] = 9;
            return row[0][0];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            return write(values);
        }
    "#;
    let constant = r#"
        typedef const int Row[2];
        int write(Row *row) {
            row[0][0] = 9;
            return 0;
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            return write(values);
        }
    "#;

    assert_eq!(interpret(mutable), Ok(9));
    assert!(
        interpret(constant)
            .unwrap_err()
            .to_string()
            .contains("read-only")
    );
}
