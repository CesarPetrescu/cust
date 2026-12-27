use cust::interpret;

#[test]
fn row_pointer_array_return_preserves_pointee_const_for_reads() {
    let source = r#"
typedef const int (*ConstRowPtr)[2];
struct View { ConstRowPtr rows[1]; };
ConstRowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {values};
    ConstRowPtr *rows = select_rows(&view);
    return rows[0][0][1];
}
"#;
    assert_eq!(interpret(source), Ok(7));
}

#[test]
fn row_pointer_array_return_rejects_pointee_const_write() {
    let source = r#"
typedef const int (*ConstRowPtr)[2];
struct View { ConstRowPtr rows[1]; };
ConstRowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {values};
    ConstRowPtr *rows = select_rows(&view);
    rows[0][0][0] = 9;
    return 0;
}
"#;
    let error = interpret(source).expect_err("const row elements must remain read-only");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn row_pointer_array_return_rejects_pointee_const_discard() {
    let source = r#"
typedef const int (*ConstRowPtr)[2];
typedef int (*RowPtr)[2];
struct View { ConstRowPtr rows[1]; };
RowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {values};
    RowPtr *rows = select_rows(&view);
    return rows[0][0][1];
}
"#;
    let error = interpret(source).expect_err("return must not discard pointee const");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn row_pointer_array_return_preserves_const_slots() {
    let source = r#"
typedef int (* const ConstSlotRowPtr)[2];
struct View { ConstSlotRowPtr rows[1]; };
ConstSlotRowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {values};
    ConstSlotRowPtr *rows = select_rows(&view);
    return rows[0][0][1];
}
"#;
    assert_eq!(interpret(source), Ok(7));
}

#[test]
fn row_pointer_array_return_rejects_const_slot_assignment() {
    let source = r#"
typedef int (* const ConstSlotRowPtr)[2];
struct View { ConstSlotRowPtr rows[2]; };
ConstSlotRowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values, values + 1};
    ConstSlotRowPtr *rows = select_rows(&view);
    rows[0] = values + 1;
    return 0;
}
"#;
    let error = interpret(source).expect_err("const row-pointer slots must remain read-only");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn row_pointer_array_return_rejects_const_container_discard() {
    let source = r#"
typedef int (*RowPtr)[2];
struct View { RowPtr rows[1]; };
RowPtr *select_rows(const struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {values};
    RowPtr *rows = select_rows(&view);
    return rows[0][0][1];
}
"#;
    let error = interpret(source).expect_err("return must not discard container const");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn row_pointer_array_return_accepts_explicit_const_slots() {
    let source = r#"
typedef int (*RowPtr)[2];
struct View { RowPtr rows[1]; };
const RowPtr *select_rows(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {{values}};
    const RowPtr *rows = select_rows(&view);
    return rows[0][0][1];
}
"#;
    assert_eq!(interpret(source), Ok(7));
}

#[test]
fn row_pointer_array_local_accepts_explicit_const_slots() {
    let source = r#"
typedef int (*RowPtr)[2];
struct View { RowPtr rows[1]; };
int main(void) {
    int values[1][2] = {{3, 7}};
    struct View view = {{values}};
    const RowPtr *rows = view.rows;
    return rows[0][0][1];
}
"#;
    assert_eq!(interpret(source), Ok(7));
}
