use cust::interpret;

#[test]
fn typedef_aggregate_array_adds_outer_dimension_and_decays_selected_row() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[3] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}, {{9, 10}, {11, 12}}};
    struct Pair *row = values[1];
    return values[0][1].y + row[0].x;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn typedef_aggregate_array_supports_declaration_lists() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}},
        other[2] = {{{9, 10}, {11, 12}}, {{13, 14}, {15, 16}}};
    struct Pair *row = other[0];
    return values[1][0].y + row[1].y;
}
"#;
    assert_eq!(interpret(source), Ok(18));
}

#[test]
fn typedef_aggregate_array_supports_file_scope_and_sizeof() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
int main(void) {
    struct Pair *row = values[1];
    if (sizeof(values) != 4 * sizeof(struct Pair)) return -1;
    if (sizeof(values[0]) != 2 * sizeof(struct Pair)) return -2;
    return row[1].x;
}
"#;
    assert_eq!(interpret(source), Ok(7));
}

#[test]
fn typedef_aggregate_array_supports_uninitialized_objects() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2];
    values[0][1].y = 7;
    struct Pair *row = values[1];
    row[0].x = 9;
    return values[0][1].y + row[0].x;
}
"#;
    assert_eq!(interpret(source), Ok(16));
}

#[test]
fn typedef_aggregate_array_preserves_const_row_safety() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    const Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[0];
    return row == 0;
}
"#;
    let error = interpret(source).expect_err("const rows must not decay to mutable pointers");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn typedef_aggregate_array_row_pointer_enforces_row_bounds() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[0];
    return row[2].x;
}
"#;
    let error = interpret(source).expect_err("row pointer must not index the next row");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn typedef_aggregate_array_rejects_third_dimension() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2][3];
    return 0;
}
"#;
    let error = interpret(source).expect_err("a third array dimension must be rejected");
    assert!(
        error.to_string().contains("more than two dimensions"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_declaration_list_preserves_later_row_width() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}},
        other[2] = {{{9, 10}, {11, 12}}, {{13, 14}, {15, 16}}};
    struct Pair *row = other[0];
    return row[2].x;
}
"#;
    let error = interpret(source).expect_err("later declarators must retain the alias width");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn typedef_aggregate_array_declaration_list_preserves_unsuffixed_sibling_size() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2], single;
    return sizeof(single) / sizeof(struct Pair);
}
"#;
    assert_eq!(interpret(source), Ok(2));
}

#[test]
fn direct_aggregate_two_dimensional_row_decay_control() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[3][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}, {{9, 10}, {11, 12}}};
    struct Pair *row = values[1];
    return values[0][1].y + row[0].x;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}
