use cust::interpret;

#[test]
fn fixed_array_typedef_row_pointer_array_alias_return_preserves_slots() {
    let program = r#"
        typedef int Row[2];
        typedef Row *Rows[2];
        struct View { Rows rows; };
        Rows *select_rows(struct View *view) {
            return &view->rows;
        }
        Rows *forward_rows(struct View *view) {
            return select_rows(view);
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {{values, values + 1}};
            Rows *rows = forward_rows(&view);
            return (*rows)[1][0][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn fixed_array_typedef_row_pointer_array_alias_return_preserves_width_and_count() {
    let incompatible_width = r#"
        typedef int Row[2];
        typedef int WideRow[3];
        typedef Row *Rows[2];
        typedef WideRow *WideRows[2];
        struct View { Rows rows; };
        WideRows *select_rows(struct View *view) {
            return &view->rows;
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {{values, values + 1}};
            WideRows *rows = select_rows(&view);
            return (*rows)[0][0][0];
        }
    "#;
    let error = interpret(incompatible_width).unwrap_err().to_string();
    assert!(error.contains("incompatible"), "{error}");

    let incompatible_count = r#"
        typedef int Row[2];
        typedef Row *Rows[2];
        typedef Row *OneRow[1];
        struct View { Rows rows; };
        OneRow *select_rows(struct View *view) {
            return &view->rows;
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {{values, values + 1}};
            OneRow *rows = select_rows(&view);
            return (*rows)[0][0][0];
        }
    "#;
    let error = interpret(incompatible_count).unwrap_err().to_string();
    assert!(error.contains("incompatible"), "{error}");
}

#[test]
fn fixed_array_typedef_row_pointer_array_alias_return_preserves_const_and_bounds() {
    let const_program = r#"
        typedef const int Row[2];
        typedef Row *Rows[1];
        struct View { Rows rows; };
        Rows *select_rows(struct View *view) {
            return &view->rows;
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            struct View view = {{values}};
            Rows *rows = select_rows(&view);
            (*rows)[0][0][0] = 9;
            return 0;
        }
    "#;
    let error = interpret(const_program).unwrap_err().to_string();
    assert!(error.contains("const"), "{error}");

    let bounds_program = r#"
        typedef int Row[2];
        typedef Row *Rows[1];
        struct View { Rows rows; };
        Rows *select_rows(struct View *view) {
            return &view->rows;
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            struct View view = {{values}};
            Rows *rows = select_rows(&view);
            return (*rows)[1][0][0];
        }
    "#;
    let error = interpret(bounds_program).unwrap_err().to_string();
    assert!(error.contains("out of bounds"), "{error}");
}

#[test]
fn fixed_array_typedef_row_pointer_array_alias_return_sizeof_is_non_evaluating() {
    let program = r#"
        typedef int Row[2];
        typedef Row *Rows[2];
        struct View { Rows rows; };
        Rows *select_rows(struct View *view);
        Rows *select_rows(struct View *view) {
            return &view->rows;
        }
        Rows *forward_rows(struct View *view) {
            return select_rows(view);
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct View view = {{values, values + 1}};
            Rows *rows = forward_rows(&view);
            int marker = 0;
            if (sizeof(forward_rows(&view)) != sizeof(rows)) return 1;
            if (sizeof(*rows) != sizeof(view.rows)) return 5;
            if (sizeof((*rows)[marker++][0][marker++]) != sizeof(int)) return 2;
            if (marker != 0) return 3;
            return (*rows)[1][0][1];
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}
