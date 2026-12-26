use cust::interpret;

#[test]
fn typedef_aggregate_row_pointer_supports_selected_row_field_access() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = &values[1];
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_rejects_selected_row_decay_as_row_pointer_initializer() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = values[1];
    return 0;
}
"#;
    let error = interpret(source)
        .expect_err("a selected row decays to a struct pointer, not a pointer to the row array");
    assert!(error.to_string().contains("incompatible"), "{}", error);
}

#[test]
fn typedef_aggregate_row_pointer_supports_whole_array_row_arithmetic() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = values + 1;
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_supports_file_scope_objects() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row *selected;
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    selected = values + 1;
    return selected[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_supports_field_writes() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = values;
    row[0][1].y = 9;
    return values[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn typedef_aggregate_row_pointer_supports_compound_and_increment_writes() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    Row *row = values;
    row[0][1].y += 2;
    row[0][0].x++;
    return row[0][0].x + row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_sizeof_assignment_is_non_evaluating() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    Row *row = values;
    int size = sizeof(row[0][1].y = 9);
    return values[0][1].y + (size == sizeof(int));
}
"#;
    assert_eq!(interpret(source), Ok(5));
}

#[test]
fn typedef_aggregate_row_pointer_supports_non_evaluating_field_access() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = values;
    return sizeof(row[0][1].y) == sizeof(int) ? 1 : 0;
}
"#;
    assert_eq!(interpret(source), Ok(1));
}

#[test]
fn typedef_aggregate_row_pointer_supports_reassignment_row_arithmetic() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[3] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}, {{9, 10}, {11, 12}}};
    Row *row = values;
    row = row + 1;
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_rejects_pointee_mutation() {
    let source = r#"
struct Pair { int x; int y; };
typedef const struct Pair Row[2];
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = values;
    row[0][0].x = 9;
    return 0;
}
"#;
    let error = interpret(source).expect_err("const row elements must reject mutation");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_rejects_bounds_and_expired_owners() {
    let out_of_bounds = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = values;
    return row[2][0].x;
}
"#;
    let expired = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row *row;
    {
        Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
        row = values;
    }
    return row[0][0].x;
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
fn typedef_aggregate_row_pointer_parameters_use_caller_owned_rows() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int read_row(Row *row) {
    return row[0][1].y;
}
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return read_row(values + 1);
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_parameters_reject_incompatible_row_width() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int read_row(Row *row) {
    return row[0][0].x;
}
int main(void) {
    struct Pair values[2][3] = {{{1, 2}, {3, 4}, {5, 6}}, {{7, 8}, {9, 10}, {11, 12}}};
    return read_row(values);
}
"#;
    let error = interpret(source).expect_err("row width must match the alias");
    assert!(error.to_string().contains("incompatible"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_subtraction_uses_row_units() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[3] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}, {{9, 10}, {11, 12}}};
    Row *start = values;
    Row *end = start + 2;
    return end - start;
}
"#;
    assert_eq!(interpret(source), Ok(2));
}

#[test]
fn typedef_aggregate_row_pointer_rejects_one_past_row_subscript() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = values + 2;
    return row[0][0].x;
}
"#;
    let error = interpret(source).expect_err("one-past row subscript must fail");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_parameters_reject_pointee_mutation() {
    let source = r#"
struct Pair { int x; int y; };
typedef const struct Pair Row[2];
int write_row(Row *row) {
    row[0][0].x = 9;
    return 0;
}
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    return write_row(values);
}
"#;
    let error = interpret(source).expect_err("const pointee mutation must fail");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_parameters_reject_const_slot_reassignment() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int move_row(Row * const row, Row *other) {
    row = other;
    return 0;
}
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    return move_row(values, values);
}
"#;
    let error = interpret(source).expect_err("const pointer slot reassignment must fail");
    assert!(error.to_string().contains("const"), "{error}");
}
