use cust::interpret;

#[test]
fn fixed_array_typedef_row_pointer_field_return_forwards_adjusted_parameter_owner() {
    let source = r#"
typedef int Row[2];
struct View { Row *row; };
Row *select_row(struct View *view) {
    return view->row;
}
Row *forward_row(struct View views[1]) {
    return select_row(views);
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View views[1] = {{values}};
    Row *row = forward_row(views);
    row[1][1] = 8;
    return row[0][0] + values[1][1];
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn fixed_array_typedef_row_pointer_return_supports_prototypes_const_and_sizeof() {
    let source = r#"
typedef const int Row[2];
struct View { Row *row; };
Row *select_row(struct View *view);
Row *select_row(struct View *view) {
    return view->row;
}
int main(void) {
    const int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    int marker = 0;
    if (sizeof(select_row(&view)) != sizeof(int *)) return 1;
    if (sizeof(select_row(&view)[marker++][marker++]) != sizeof(int)) return 2;
    if (marker != 0) return 3;
    return select_row(&view)[1][1];
}
"#;
    assert_eq!(interpret(source), Ok(4));
}

#[test]
fn fixed_array_typedef_row_pointer_return_rejects_const_discard() {
    let source = r#"
typedef const int Row[2];
typedef int MutableRow[2];
struct View { Row *row; };
MutableRow *select_row(struct View *view) {
    return view->row;
}
int main(void) {
    const int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    return select_row(&view)[0][0];
}
"#;
    let error = interpret(source).expect_err("return must not discard pointee const");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn fixed_array_typedef_row_pointer_return_rejects_expired_owner() {
    let source = r#"
typedef int Row[2];
struct View { Row *row; };
Row *escape(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    return view.row;
}
int main(void) {
    return escape()[0][0];
}
"#;
    let error = interpret(source).expect_err("escaped row pointer must not outlive its owner");
    assert!(error.to_string().contains("scope"), "{error}");
}

#[test]
fn fixed_array_typedef_row_pointer_return_enforces_width_and_bounds() {
    let incompatible = r#"
typedef int Row[2];
typedef int WideRow[3];
struct View { Row *row; };
WideRow *select_row(struct View *view) {
    return view->row;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    return select_row(&view)[0][0];
}
"#;
    let error = interpret(incompatible).expect_err("row width must be preserved");
    assert!(error.to_string().contains("row pointer"), "{error}");

    let out_of_bounds = r#"
typedef int Row[2];
struct View { Row *row; };
Row *select_row(struct View *view) {
    return view->row;
}
int main(void) {
    int values[1][2] = {{1, 2}};
    struct View view = {values};
    return select_row(&view)[1][0];
}
"#;
    let error = interpret(out_of_bounds).expect_err("returned row pointer must retain bounds");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn fixed_array_typedef_row_pointer_return_rejects_unsupported_qualifiers() {
    let source = r#"
typedef volatile int Row[2];
Row *make_row(void) {
    return 0;
}
int main(void) {
    return make_row() != 0;
}
"#;
    let error = interpret(source).expect_err("qualified row pointer returns remain unsupported");
    assert!(
        error.to_string().contains("qualified row pointer"),
        "{error}"
    );
}

#[test]
fn aggregate_row_pointer_field_return_preserves_owner_and_width() {
    let source = r#"
typedef int (*Row)[2];
struct View { Row rows; };
Row select_row(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    Row row = select_row(&view);
    row[1][0] = 9;
    return row[0][1] + values[1][0];
}
"#;
    assert_eq!(interpret(source), Ok(11));
}

#[test]
fn aggregate_row_pointer_field_return_forwards_adjusted_parameter_owner() {
    let source = r#"
typedef int (*Row)[2];
struct View { Row rows; };
Row select_row(struct View *view) {
    return view->rows;
}
Row forward_row(struct View views[1]) {
    return select_row(views);
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View views[1] = {{values}};
    Row row = forward_row(views);
    row[1][1] = 8;
    return row[0][0] + values[1][1];
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn direct_aggregate_row_pointer_field_return_preserves_width() {
    let source = r#"
struct View { int (*rows[1])[2]; };
int (*select_row(struct View *view))[2] {
    return view->rows[0];
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {{values}};
    int (*row)[2] = select_row(&view);
    row[1][0] = 9;
    return row[0][1] + values[1][0];
}
"#;
    assert_eq!(interpret(source), Ok(11));
}

#[test]
fn aggregate_row_pointer_array_field_element_return_preserves_owner() {
    let source = r#"
typedef int (*Row)[2];
struct View { Row rows[1]; };
struct Outer { struct View views[1]; };
Row select_row(struct Outer *outer) {
    return outer->views[0].rows[0];
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct Outer outer;
    outer.views[0].rows[0] = values;
    Row row = select_row(&outer);
    row[1][1] = 8;
    return row[0][0] + values[1][1];
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn aggregate_row_pointer_field_return_rejects_expired_owner() {
    let source = r#"
typedef int (*Row)[2];
struct View { Row rows; };
Row escape(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    return view.rows;
}
int main(void) {
    return escape()[0][0];
}
"#;
    let error = interpret(source).expect_err("escaped row pointer must not outlive its owner");
    assert!(error.to_string().contains("scope"), "{error}");
}

#[test]
fn aggregate_row_pointer_field_return_sizeof_is_non_evaluating() {
    let source = r#"
typedef int (*Row)[2];
struct View { Row rows; };
Row select_row(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    int marker = 0;
    if (sizeof(select_row(&view)) != sizeof(Row)) return 1;
    if (sizeof(select_row(&view)[marker++][marker++]) != sizeof(int)) return 2;
    if (marker != 0) return 3;
    return select_row(&view)[1][1];
}
"#;
    assert_eq!(interpret(source), Ok(4));
}

#[test]
fn aggregate_row_pointer_field_return_preserves_pointee_const() {
    let source = r#"
typedef const int (*ConstRow)[2];
struct View { ConstRow rows; };
ConstRow select_row(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    ConstRow row = select_row(&view);
    row[0][0] = 9;
    return 0;
}
"#;
    let error = interpret(source).expect_err("returned const row pointer must remain read-only");
    assert!(error.to_string().contains("read-only"), "{error}");
}

#[test]
fn aggregate_row_pointer_field_return_rejects_const_discard() {
    let source = r#"
typedef const int (*ConstRow)[2];
typedef int (*Row)[2];
struct View { ConstRow rows; };
Row select_row(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    Row row = select_row(&view);
    row[0][0] = 9;
    return 0;
}
"#;
    let error = interpret(source).expect_err("return must not discard pointee const");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn adjusted_row_pointer_array_parameter_returns_selected_row() {
    let source = r#"
int (*select_row(int (*rows[1])[2]))[2] {
    return rows[0];
}
int (*forward_row(int (*rows[1])[2]))[2] {
    return select_row(rows);
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    int (*rows[1])[2] = {values};
    int (*row)[2] = forward_row(rows);
    row[1][1] = 8;
    return row[0][0] + values[1][1];
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn aggregate_row_pointer_field_return_rejects_extra_subscript_under_sizeof() {
    let source = r#"
typedef int (*Row)[2];
struct View { Row rows; };
Row select_row(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    return sizeof(select_row(&view)[0][0][0]);
}
"#;
    let result = interpret(source);
    assert!(
        result.is_err(),
        "scalar subscript must be rejected: {result:?}"
    );
}

#[test]
fn plain_scalar_subscript_under_sizeof_is_rejected() {
    let source = "int main(void) { int value = 1; return sizeof(value[0]); }";
    let result = interpret(source);
    assert!(
        result.is_err(),
        "plain scalar subscript must be rejected: {result:?}"
    );
}

#[test]
fn aggregate_row_pointer_field_return_rejects_extra_subscript_when_evaluated() {
    let source = r#"
typedef int (*Row)[2];
struct View { Row rows; };
Row select_row(struct View *view) {
    return view->rows;
}
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values};
    return select_row(&view)[0][0][0];
}
"#;
    let result = interpret(source);
    assert!(
        result.is_err(),
        "evaluated scalar subscript must be rejected: {result:?}"
    );
}
