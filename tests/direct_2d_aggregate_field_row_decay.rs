use cust::interpret;

#[test]
fn direct_2d_aggregate_field_supports_chained_element_designators() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][3]; };
int main(void) {
    struct Box box = { .values[1][2] = {21, 22}, .values[0][1] = {3, 4} };
    struct Pair *row = box.values[1];
    row[0].x = 20;
    return box.values[0][1].y + row[0].x + box.values[1][2].y;
}
"#;

    assert_eq!(interpret(source), Ok(46));
}

#[test]
fn direct_2d_aggregate_field_supports_row_designators() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][3]; };
int main(void) {
    struct Box box = { .values[1] = {{1, 2}, [1] = {5, 6}, {7, 8}} };
    return box.values[1][0].x + box.values[1][1].x + box.values[1][2].x;
}
"#;

    assert_eq!(interpret(source), Ok(13));
}

#[test]
fn direct_2d_aggregate_field_designator_bounds_are_checked() {
    for (designator, expected) in [
        (
            ".values[2][0]",
            "array designator index 2 out of bounds for struct array 'values' rows",
        ),
        (
            ".values[0][3]",
            "array designator index 3 out of bounds for struct array 'values' columns",
        ),
        (
            ".values[0][0][0]",
            "multidimensional array designators are not supported",
        ),
    ] {
        let source = format!(
            "struct Pair {{ int x; }}; struct Box {{ struct Pair values[2][3]; }}; int main(void) {{ struct Box box = {{ {designator} = {{1}} }}; return 0; }}"
        );
        let error = interpret(&source).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn direct_2d_aggregate_field_row_designators_preserve_positional_cursor() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][4]; };
int main(void) {
    struct Box box = { .values[1] = {[2] = {9, 10}, {1, 2}} };
    return box.values[1][2].x + box.values[1][3].x;
}
"#;

    assert_eq!(interpret(source), Ok(10));
}

#[test]
fn typedef_2d_aggregate_field_supports_nonsquare_chained_designators() {
    let source = r#"
typedef struct Pair { int x; int y; } Row[3];
struct Box { Row values[2]; };
int main(void) {
    struct Box box = { .values[1][2] = {21, 22}, .values[0][1] = {3, 4} };
    struct Pair *row = box.values[1];
    row[0].x = 20;
    return box.values[0][1].y + row[0].x + box.values[1][2].y;
}
"#;

    assert_eq!(interpret(source), Ok(46));
}

#[test]
fn direct_2d_aggregate_field_selected_row_decays_and_preserves_writes() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Pair *row = box.values[0];
    row[1].x = 9;
    return box.values[0][0].y + row[1].x;
}
"#;

    assert_eq!(interpret(source), Ok(11));
}

#[test]
fn direct_2d_aggregate_field_elements_support_reads_and_writes() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    box.values[1][0].x = 9;
    return box.values[0][0].y + box.values[1][0].x + box.values[1][1].y;
}
"#;

    assert_eq!(interpret(source), Ok(19));
}

#[test]
fn direct_2d_aggregate_field_selected_row_rejects_cross_row_index() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Pair *row = box.values[0];
    return row[2].x;
}
"#;

    let error = interpret(source).expect_err("selected rows must retain their bounds");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn direct_2d_aggregate_field_selected_row_preserves_const() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { const struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Pair *row = box.values[0];
    return row == 0;
}
"#;

    let error = interpret(source).expect_err("const fields must not decay to mutable pointers");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn direct_2d_aggregate_field_writes_preserve_const_containers_and_fields() {
    let sources = [
        r#"
struct Pair { int x; int y; };
struct Box { const struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    box.values[0][0] = (struct Pair){9, 10};
    return 0;
}
"#,
        r#"
struct Pair { int x; int y; };
struct Box { const struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    box.values[0][0].x += 1;
    return 0;
}
"#,
        r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    const struct Box *pointer = &box;
    pointer->values[0][0].x = 9;
    return 0;
}
"#,
        r#"
struct Pair { int x; int y; };
struct Box { const struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Box *pointer = &box;
    pointer->values[0][0].x += 1;
    return 0;
}
"#,
        r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    const struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    box.values[0][0].x = 9;
    return 0;
}
"#,
    ];

    for source in sources {
        let error = interpret(source).expect_err("const aggregate fields must reject writes");
        assert!(error.to_string().contains("const"), "{error}");
    }
}

#[test]
fn direct_2d_aggregate_field_supports_struct_pointer_paths() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box;
    struct Box *pointer = &box;
    struct Pair *row = pointer->values[0];
    row[0].x = 4;
    pointer->values[1][0].x = 6;
    return row[0].x + pointer->values[1][0].x;
}
"#;

    assert_eq!(interpret(source), Ok(10));
}

#[test]
fn direct_2d_aggregate_field_compound_and_increment_writes_through_direct_and_pointer_targets() {
    let direct = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    box.values[1][0].x += 2;
    box.values[1][0].y++;
    return box.values[1][0].x + box.values[1][0].y;
}
"#;
    let pointer = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Box *pointer = &box;
    pointer->values[1][0].x += 2;
    pointer->values[1][0].y++;
    return pointer->values[1][0].x + pointer->values[1][0].y;
}
"#;

    assert_eq!(interpret(direct), Ok(14));
    assert_eq!(interpret(pointer), Ok(14));
}

#[test]
fn direct_2d_aggregate_field_whole_element_assignment_supports_all_targets() {
    let direct = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    box.values[1][0] = (struct Pair){9, 10};
    return box.values[1][0].x + box.values[1][0].y;
}
"#;
    let pointer = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Box *pointer = &box;
    pointer->values[1][0] = (struct Pair){9, 10};
    return pointer->values[1][0].x + pointer->values[1][0].y;
}
"#;
    let element = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box boxes[2];
    boxes[1].values[0][0] = (struct Pair){9, 10};
    return boxes[1].values[0][0].x + boxes[1].values[0][0].y;
}
"#;

    assert_eq!(interpret(direct), Ok(19));
    assert_eq!(interpret(pointer), Ok(19));
    assert_eq!(interpret(element), Ok(19));
}

#[test]
fn direct_2d_aggregate_field_pointer_assignment_evaluates_indices_once() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Box *pointer = &box;
    int row = 0;
    int column = 0;
    pointer->values[row++][column++] = (struct Pair){9, 10};
    return row * 10 + column;
}
"#;

    assert_eq!(interpret(source), Ok(11));
}

#[test]
fn direct_2d_aggregate_field_supports_nested_paths() {
    let source = r#"
struct Pair { int x; int y; };
struct Inner { struct Pair values[2][2]; };
struct Box { struct Inner inner; };
int main(void) {
    struct Box box;
    struct Pair *row = box.inner.values[0];
    row[0].x = 4;
    box.inner.values[1][0].x = 6;
    return row[0].x + box.inner.values[1][0].x;
}
"#;

    assert_eq!(interpret(source), Ok(10));
}

#[test]
fn direct_2d_aggregate_field_supports_array_typedef() {
    let source = r#"
typedef struct Pair { int x; int y; } PairRow[2];
struct Box { PairRow values[2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Pair *row = box.values[0];
    row[1].x = 9;
    box.values[1][0].x = 7;
    return box.values[0][0].y + row[1].x + box.values[1][0].x;
}
"#;

    assert_eq!(interpret(source), Ok(18));
}

#[test]
fn typedef_2d_aggregate_field_supports_pointer_element_assignment() {
    let source = r#"
typedef struct Pair { int x; int y; } PairRow[2];
struct Box { PairRow values[2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Box *pointer = &box;
    struct Pair *row = pointer->values[0];
    row[1].x = 9;
    pointer->values[1][0].x += 2;
    pointer->values[1][0] = (struct Pair){11, 12};
    return row[1].x + pointer->values[1][0].x + pointer->values[1][0].y;
}
"#;

    assert_eq!(interpret(source), Ok(32));
}

#[test]
fn direct_2d_aggregate_field_type_queries_preserve_shapes_and_non_evaluation() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    int row = 0;
    if (sizeof(box.values) != 4 * sizeof(struct Pair)) return -1;
    if (sizeof(box.values[row++]) != 2 * sizeof(struct Pair)) return -2;
    if (sizeof(box.values[0][0]) != sizeof(struct Pair)) return -3;
    struct Box *pointer = &box;
    int arrow_row = 0;
    int arrow_column = 0;
    if (sizeof(pointer->values) != 4 * sizeof(struct Pair)) return -4;
    if (sizeof(pointer->values[arrow_row++]) != 2 * sizeof(struct Pair)) return -5;
    if (sizeof(pointer->values[0][arrow_column++]) != sizeof(struct Pair)) return -6;
    if (sizeof(pointer->values[0][0]) != sizeof(struct Pair)) return -7;
    if (arrow_row != 0 || arrow_column != 0) return -8;
    return row;
}
"#;

    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_elements_reject_invalid_dimensions() {
    let row_source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    return box.values[2][0].x;
}
"#;
    let row_error = interpret(row_source).expect_err("row index must be checked");
    assert!(
        row_error.to_string().contains("out of bounds"),
        "{row_error}"
    );

    let column_source = row_source.replace("values[2][0]", "values[0][2]");
    let column_error = interpret(&column_source).expect_err("column index must be checked");
    assert!(
        column_error.to_string().contains("out of bounds"),
        "{column_error}"
    );
}

#[test]
fn direct_2d_aggregate_field_row_pointers_compare_field_identity() {
    let source = r#"
struct Pair { int x; int y; };
struct Box {
    struct Pair first[2][2];
    struct Pair second[2][2];
};
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}},
                      {{{9, 10}, {11, 12}}, {{13, 14}, {15, 16}}}};
    struct Pair *first = box.first[0];
    struct Pair *same_first = box.first[0];
    struct Pair *second = box.second[0];
    if (first != same_first) return -1;
    if (first == second) return -2;
    return 0;
}
"#;

    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_pointers_subtract_within_one_field() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Pair *first = box.values[0];
    struct Pair *second = box.values[1];
    return (second - first) == 2 ? 0 : -1;
}
"#;

    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn direct_2d_aggregate_field_row_pointers_reject_cross_field_subtraction() {
    let source = r#"
struct Pair { int x; int y; };
struct Box {
    struct Pair first[2][2];
    struct Pair second[2][2];
};
int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}},
                      {{{9, 10}, {11, 12}}, {{13, 14}, {15, 16}}}};
    struct Pair *first = box.first[0];
    struct Pair *second = box.second[0];
    return first - second;
}
"#;

    let error = interpret(source).expect_err("distinct fields must not be subtracted");
    assert!(error.to_string().contains("different arrays"), "{error}");
}

#[test]
fn direct_2d_aggregate_field_row_pointer_rejects_expired_owner() {
    let source = r#"
struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };
struct Pair *get_row(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    return box.values[0];
}
int main(void) {
    struct Pair *row = get_row();
    return row[0].x;
}
"#;

    let error = interpret(source).expect_err("returned row must not outlive its owner");
    assert!(error.to_string().contains("out-of-scope"), "{error}");
}
