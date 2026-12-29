use cust::interpret;

#[test]
fn fixed_array_typedef_row_pointer_field_executes() {
    let program = r#"
        typedef int Row[2];
        struct View { Row *row; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {values};
            return view.row[1][0];
        }
    "#;
    assert_eq!(interpret(program), Ok(3));
}

#[test]
fn fixed_array_typedef_row_pointer_fields_support_direct_and_arrow_assignment() {
    let program = r#"
        typedef int Row[2];
        struct View { Row *row; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view;
            view.row = values;
            struct View *slot = &view;
            slot->row = values + 1;
            return slot->row[0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn fixed_array_typedef_row_pointer_fields_preserve_constness() {
    let const_slot = r#"
        typedef int Row[2];
        struct View { Row * const row; };
        int main(void) {
            int values[1][2] = {{1, 2}};
            struct View view;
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

    let const_pointee = r#"
        typedef const int Row[2];
        struct View { Row *row; };
        int main(void) {
            int values[1][2] = {{1, 2}};
            struct View view;
            view.row = values;
            view.row[0][0] = 9;
            return 0;
        }
    "#;
    assert_eq!(
        interpret(const_pointee).unwrap_err().to_string(),
        "cannot assign through pointer to const"
    );
}

#[test]
fn fixed_array_typedef_row_pointer_fields_preserve_bounds_lifetime_and_sizeof() {
    let valid = r#"
        typedef int Row[2];
        struct View { Row *row; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {values};
            int marker = 0;
            if (sizeof(view.row[marker++][marker++]) != sizeof(int)) return 1;
            if (marker != 0) return 2;
            view.row[1][0] = 7;
            return values[1][0] == 7 && view.row[0][1] == 2 ? 0 : 3;
        }
    "#;
    assert_eq!(interpret(valid), Ok(0));

    for (source, expected) in [
        (
            "typedef int Row[2]; struct View { Row *row; }; int main(void) { int values[1][2] = {{1, 2}}; struct View view = {values}; return view.row[1][0]; }",
            "out of bounds",
        ),
        (
            "typedef int Row[2]; struct View { Row *row; }; struct View escape(void) { int values[1][2] = {{1, 2}}; struct View view = {values}; return view; } int main(void) { return escape().row[0][0]; }",
            "out-of-scope",
        ),
    ] {
        let error = interpret(source).expect_err(source).to_string();
        assert!(error.contains(expected), "{source}: {error}");
    }
}

#[test]
fn fixed_array_typedef_row_pointer_field_arrays_keep_row_width() {
    let program = r#"
        typedef int Row[2];
        struct View { Row *rows[2]; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view;
            view.rows[0] = values;
            view.rows[1] = values + 1;
            return view.rows[1][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn typedef_row_pointer_array_field_executes() {
    let program = r#"
        typedef int (*RowPtr)[2];
        struct View { RowPtr rows[1]; };
        int main(void) {
            int values[1][2] = {{3, 7}};
            struct View view;
            view.rows[0] = values;
            return view.rows[0][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(7));
}

#[test]
fn typedef_row_pointer_array_field_initializers_execute() {
    let program = r#"
        typedef int (*RowPtr)[2];
        struct View { RowPtr rows[2]; int tag; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {values, values + 1, 5};
            if (view.tag != 5) return 1;
            return view.rows[1][0][1];
        }
    "#;
    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn typedef_row_pointer_array_fields_preserve_size_const_and_bounds() {
    let valid = r#"
        typedef int (*RowPtr)[2];
        struct View { RowPtr rows[2]; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {values, values + 1};
            int marker = 0;
            if (sizeof(view.rows) != 2 * sizeof(view.rows[0])) return 1;
            if (sizeof(view.rows[0][0]) != 2 * sizeof(int)) return 2;
            if (sizeof(view.rows[marker++][0][marker++]) != sizeof(int)) return 3;
            if (marker != 0) return 4;
            return view.rows[1][0][1] == 4 ? 0 : 5;
        }
    "#;
    assert_eq!(interpret(valid), Ok(0));

    let const_slot = r#"
        typedef int (* const RowPtr)[2];
        struct View { RowPtr rows[1]; };
        int main(void) {
            int values[1][2] = {{1, 2}};
            struct View view;
            view.rows[0] = values;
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
        struct View { RowPtr rows[1]; };
        int main(void) {
            int values[1][2] = {{1, 2}};
            struct View view = {values};
            view.rows[0][0][0] = 9;
            return 0;
        }
    "#;
    assert_eq!(
        interpret(const_pointee).unwrap_err().to_string(),
        "cannot assign through pointer to const"
    );

    let bounds = r#"
        typedef int (*RowPtr)[2];
        struct View { RowPtr rows[1]; };
        int main(void) {
            int values[1][2] = {{1, 2}};
            struct View view = {values};
            return view.rows[0][1][0];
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
fn typedef_row_pointer_array_fields_support_designators_and_nested_elements() {
    let program = r#"
        typedef int (*RowPtr)[2];
        struct View { RowPtr rows[2]; };
        struct Outer { struct View views[1]; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {.rows[1] = values + 1};
            if (view.rows[1][0][1] != 4) return 1;
            struct Outer outer;
            outer.views[0].rows[0] = values;
            outer.views[0].rows[1] = values + 1;
            struct Outer *slot = &outer;
            slot->views[0].rows[1] = values;
            return slot->views[0].rows[1][0][1] == 2 ? 0 : 2;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}
