use cust::interpret;

#[test]
fn typedef_row_pointer_array_object_supports_initializer() {
    let program = r#"
        typedef int (*RowPtr)[2];
        int main(void) {
            int values[1][2] = {{3, 7}};
            RowPtr rows[1] = {values};
            return rows[0][0][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn typedef_row_pointer_array_declaration_lists_support_independent_initializers() {
    let program = r#"
        typedef int (*RowPtr)[2];
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            RowPtr rows[2] = {values, values + 1}, other[1] = {values + 1};
            if (rows[1][0][1] != 4) return 1;
            return other[0][0][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(3));
}

#[test]
fn typedef_row_pointer_array_file_scope_object_executes() {
    let program = r#"
        typedef int (*RowPtr)[2];
        RowPtr rows[1];
        int main(void) {
            int values[1][2] = {{5, 9}};
            rows[0] = values;
            return rows[0][0][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(9));
}

#[test]
fn typedef_row_pointer_array_objects_preserve_const_and_non_evaluation() {
    let valid = r#"
        typedef int (*RowPtr)[2];
        int main(void) {
            int values[1][2] = {{2, 6}};
            RowPtr rows[1] = {values};
            int marker = 0;
            if (sizeof(rows) != sizeof(rows[0])) return 1;
            if (sizeof(rows[0][0]) != 2 * sizeof(int)) return 2;
            if (sizeof(rows[marker++][0][marker++]) != sizeof(int)) return 3;
            if (marker != 0) return 4;
            return rows[0][0][1] == 6 ? 0 : 5;
        }
    "#;
    assert_eq!(interpret(valid), Ok(0));

    let const_slot = r#"
        typedef int (* const RowPtr)[2];
        int main(void) {
            int values[1][2] = {{1, 2}};
            RowPtr rows[1];
            rows[0] = values;
            return 0;
        }
    "#;
    assert!(
        interpret(const_slot)
            .unwrap_err()
            .to_string()
            .contains("const")
    );

    let const_pointee = r#"
        typedef const int (*RowPtr)[2];
        int main(void) {
            int values[1][2] = {{1, 2}};
            RowPtr rows[1] = {values};
            rows[0][0][0] = 9;
            return 0;
        }
    "#;
    assert_eq!(
        interpret(const_pointee).unwrap_err().to_string(),
        "cannot assign through pointer to const"
    );
}

#[test]
fn typedef_row_pointer_array_objects_reject_deeper_dimensions() {
    let program = r#"
        typedef int (*RowPtr)[2];
        int main(void) {
            RowPtr rows[1][2];
            return 0;
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "row pointer arrays with more than two dimensions are not supported at line 4, column 27"
    );
}

#[test]
fn typedef_row_pointer_array_objects_reject_incompatible_rows_and_bounds() {
    let incompatible = r#"
        typedef int (*RowPtr)[2];
        int main(void) {
            int values[1][3] = {{1, 2, 3}};
            RowPtr rows[1] = {values};
            return 0;
        }
    "#;
    assert!(
        interpret(incompatible)
            .unwrap_err()
            .to_string()
            .contains("row")
    );

    let bounds = r#"
        typedef int (*RowPtr)[2];
        int main(void) {
            int values[1][2] = {{1, 2}};
            RowPtr rows[1] = {values};
            return rows[0][1][0];
        }
    "#;
    assert!(
        interpret(bounds)
            .unwrap_err()
            .to_string()
            .contains("out of bounds")
    );
}

#[test]
fn parenthesized_row_pointer_array_declaration_lists_support_independent_initializers() {
    let program = r#"
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[2])[2] = {values, values + 1}, (*other[1])[2] = {values + 1};
            if (rows[1][0][1] != 4) return 1;
            return other[0][0][0];
        }
    "#;

    assert_eq!(interpret(program), Ok(3));
}

#[test]
fn parenthesized_row_pointer_array_declaration_lists_evaluate_initializers_once_in_source_order() {
    let program = r#"
        int main(void) {
            int marker = 0;
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*first[1])[2] = {values + (marker = marker + 1, marker - 1)},
                (*second[1])[2] = {values + (marker = marker + 1, marker - 1)};
            return marker * 100 + first[0][0][0] * 10 + second[0][0][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(214));
}

#[test]
fn parenthesized_row_pointer_array_declaration_lists_preserve_const_and_non_evaluation() {
    let valid = r#"
        int main(void) {
            int values[1][2] = {{2, 6}};
            int (*rows[1])[2] = {values}, (*other[1])[2] = {values};
            int marker = 0;
            if (sizeof(rows) != sizeof(rows[0])) return 1;
            if (sizeof(rows[marker++][0][marker++]) != sizeof(int)) return 2;
            if (marker != 0) return 3;
            return rows[0][0][1] == 6 && other[0][0][0] == 2 ? 0 : 4;
        }
    "#;
    assert_eq!(interpret(valid), Ok(0));

    let const_pointee = r#"
        int main(void) {
            int values[1][2] = {{1, 2}};
            const int (*rows[1])[2] = {values}, (*other[1])[2] = {values};
            other[0][0][0] = 9;
            return 0;
        }
    "#;
    assert!(
        interpret(const_pointee)
            .unwrap_err()
            .to_string()
            .contains("cannot assign through pointer to const")
    );
}

#[test]
fn parenthesized_row_pointer_array_declaration_lists_reject_deeper_dimensions() {
    let program = r#"
        int main(void) {
            int (*rows[1])[2], (*other[1])[2][3];
            return 0;
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "row pointer arrays with more than two dimensions are not supported at line 3, column 46"
    );
}
