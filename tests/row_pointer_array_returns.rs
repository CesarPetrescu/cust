use cust::interpret;

#[test]
fn row_pointer_array_field_return_preserves_slots_and_owner() {
    let source = r#"
typedef int (*RowPtr)[2];
struct View { RowPtr rows[2]; };
RowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values, values + 1};
    RowPtr *rows = select_rows(&view);
    rows[1][0][1] = 9;
    return rows[0][0][1] + values[1][1];
}
"#;
    assert_eq!(interpret(source), Ok(11));
}

#[test]
fn row_pointer_array_return_forwards_without_copying_slots() {
    let source = r#"
typedef int (*RowPtr)[2];
struct View { RowPtr rows[2]; };
RowPtr *select_rows(struct View *view) {
    return view->rows;
}
RowPtr *forward_rows(struct View *view) {
    return select_rows(view);
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values, values + 1};
    RowPtr *rows = forward_rows(&view);
    rows[0] = values + 1;
    return rows[0][0][0] + values[0][0];
}
"#;
    assert_eq!(interpret(source), Ok(4));
}

#[test]
fn row_pointer_array_return_sizeof_is_non_evaluating_and_preserves_types() {
    let source = r#"
typedef int (*RowPtr)[2];
struct View { RowPtr rows[1]; };
RowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {values};
    RowPtr *rows = select_rows(&view);
    int marker = 0;
    if (sizeof(select_rows(&view)) != sizeof(rows)) return 1;
    return 0;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn row_pointer_array_return_subscript_sizeof_does_not_evaluate_call_or_indexes() {
    let source = r#"
typedef int (*RowPtr)[2];
struct View { RowPtr rows[1]; };
RowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {values};
    int marker = 0;
    if (sizeof(select_rows(&view)[marker++][0][marker++]) != sizeof(int)) return 1;
    if (marker != 0) return 2;
    return select_rows(&view)[0][0][1];
}
"#;
    assert_eq!(interpret(source), Ok(7));
}

#[test]
fn row_pointer_array_return_rejects_expired_owner() {
    let source = r#"
typedef int (*RowPtr)[2];
struct View { RowPtr rows[1]; };
RowPtr *select_rows(struct View *view) {
    return view->rows;
}
RowPtr *make_rows(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {{values}};
    return select_rows(&view);
}
int main(void) {
    RowPtr *rows = make_rows();
    return rows[0][0][1];
}
"#;
    let error = interpret(source).expect_err("returned row slots must not outlive their owner");
    assert!(error.to_string().contains("out-of-scope"), "{error}");
}

#[test]
fn row_pointer_array_return_rejects_out_of_bounds_slot() {
    let source = r#"
typedef int (*RowPtr)[2];
struct View { RowPtr rows[1]; };
RowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {{values}};
    RowPtr *rows = select_rows(&view);
    return rows[1][0][0];
}
"#;
    let error = interpret(source).expect_err("row slot indexing must remain bounded");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn row_pointer_array_return_rejects_incompatible_row_width() {
    let source = r#"
typedef int (*RowPtr)[2];
typedef int (*WideRowPtr)[3];
struct View { RowPtr rows[1]; };
WideRowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {{values}};
    WideRowPtr *rows = select_rows(&view);
    return rows[0][0][0];
}
"#;
    let error = interpret(source).expect_err("row width must be preserved");
    assert!(error.to_string().contains("incompatible"), "{error}");
}
