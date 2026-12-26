use cust::interpret;

#[test]
fn direct_2d_aggregate_row_decays_to_bounded_struct_pointer() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[0];
    row[1].x = 9;
    return row[0].y + row[1].x;
}
"#;

    assert_eq!(interpret(source), Ok(11));
}

#[test]
fn direct_2d_aggregate_row_decays_through_struct_pointer_parameter() {
    let source = r#"
struct Pair { int x; int y; };
int sum_row(struct Pair *row) {
    return row[0].x + row[1].y;
}
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return sum_row(values[1]);
}
"#;

    assert_eq!(interpret(source), Ok(13));
}

#[test]
fn direct_2d_aggregate_row_rejects_mutable_pointer_to_const_storage() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    const struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[0];
    return row == 0;
}
"#;

    let error = interpret(source).expect_err("const row must not decay to a mutable pointer");
    let message = error.to_string();
    assert!(message.contains("const"), "{message}");
}

#[test]
fn direct_2d_aggregate_row_pointer_cannot_cross_row_boundary() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[0];
    row[2].x = 9;
    return 0;
}
"#;

    let error = interpret(source).expect_err("row pointer must not index the next row");
    let message = error.to_string();
    assert!(message.contains("out of bounds"), "{message}");
}

#[test]
fn direct_2d_aggregate_row_decays_to_bounded_memory_intrinsic() {
    let source = r#"
struct Pair { int x; int y; };
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair copy[2];
    memcpy(copy, values[1], sizeof(values[1]));
    return copy[1].y;
}
"#;

    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn direct_2d_aggregate_row_memory_intrinsic_cannot_read_past_row() {
    let source = r#"
struct Pair { int x; int y; };
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair copy[2];
    memcpy(copy, values[0], sizeof(values));
    return 0;
}
"#;

    let error = interpret(source).expect_err("whole 2D object must not be read through one row");
    let message = error.to_string();
    assert!(
        message.contains("only") && message.contains("available"),
        "{message}"
    );
}

#[test]
fn direct_2d_aggregate_row_pointer_supports_embedded_array_field_decay() {
    let source = r#"
struct Pair { int x; int y; };
struct Row { struct Pair points[2]; int bias; };
int main(void) {
    struct Row values[2][2] = {{{{{1, 2}, {3, 4}}, 5}, {{{6, 7}, {8, 9}}, 10}}};
    struct Row *row = values[0];
    row->points[1].x = 9;
    return row->points[0].y + row->points[1].x;
}
"#;

    assert_eq!(interpret(source), Ok(11));
}

#[test]
fn direct_2d_aggregate_row_pointer_supports_scalar_field_address() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[0];
    int *field = &row->x;
    *field = 9;
    return row[0].x;
}
"#;

    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn direct_2d_aggregate_row_pointer_retains_struct_element_memory_exclusion() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct Box { int values[2][2]; };
int main(void) {
    struct Box boxes[1][1] = {{{{{1, 2}, {3, 4}}}}};
    struct Box *pointer = boxes[0];
    memset(pointer->values, 0, sizeof(pointer->values));
    return 0;
}
"#;

    interpret(source).expect_err("struct-element arrow field memory exclusion must be preserved");
}

#[test]
fn direct_2d_aggregate_row_pointer_rejects_one_past_embedded_array_field_decay() {
    let source = r#"
struct Pair { int x; int y; };
struct Row { struct Pair points[2]; int bias; };
int main(void) {
    struct Row values[2][2] = {{{{{1, 2}, {3, 4}}, 5}, {{{6, 7}, {8, 9}}, 10}}};
    struct Row *end = values[0] + 2;
    return end->points[0].x;
}
"#;

    let error =
        interpret(source).expect_err("one-past row pointer must not expose embedded fields");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn direct_2d_aggregate_row_pointer_rejects_one_past_scalar_field_address() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *end = values[0] + 2;
    int *field = &end->x;
    return *field;
}
"#;

    let error = interpret(source).expect_err("one-past row pointer must not expose scalar fields");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn direct_2d_aggregate_row_pointer_preserves_element_identity() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[0];
    return row == &values[0][0];
}
"#;

    assert_eq!(interpret(source), Ok(1));
}

#[test]
fn direct_2d_aggregate_row_pointer_allows_one_past_formation_but_not_dereference() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *end = values[0] + 2;
    end = end - 1;
    return end[0].x;
}
"#;

    assert_eq!(interpret(source), Ok(3));
}

#[test]
fn direct_2d_aggregate_row_pointer_rejects_one_past_dereference() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *end = values[0] + 2;
    return end[0].x;
}
"#;

    let error = interpret(source).expect_err("one-past row pointer must not be dereferenced");
    let message = error.to_string();
    assert!(message.contains("out of bounds"), "{message}");
}

#[test]
fn direct_2d_aggregate_row_pointer_subtracts_by_flattened_identity() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *start = values[0];
    struct Pair *end = start + 2;
    return end - start + (&values[0][1] - start);
}
"#;

    assert_eq!(interpret(source), Ok(3));
}

#[test]
fn direct_2d_aggregate_row_decays_to_returned_struct_pointer() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
struct Pair *get_row(void) {
    return values[1];
}
int main(void) {
    struct Pair *row = get_row();
    row[1].x = 9;
    return row[0].y + row[1].x;
}
"#;

    assert_eq!(interpret(source), Ok(15));
}

#[test]
fn direct_2d_aggregate_row_return_from_adjusted_parameter() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair *select_row(struct Pair values[2][2], int row) {
    return values[row];
}
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return select_row(values, 1)[1].x;
}
"#;

    assert_eq!(interpret(source), Ok(7));
}

#[test]
fn direct_2d_aggregate_static_local_row_return_preserves_owner() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair *get_row(void) {
    static struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return values[1];
}
int main(void) {
    struct Pair *row = get_row();
    row[0].x = 9;
    return row[0].x + row[1].y;
}
"#;

    assert_eq!(interpret(source), Ok(17));
}

#[test]
fn direct_2d_aggregate_const_row_return_preserves_pointee_constness() {
    let source = r#"
struct Pair { int x; int y; };
const struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
const struct Pair *get_row(void) {
    return values[1];
}
int main(void) {
    const struct Pair *row = get_row();
    return row[0].y;
}
"#;

    assert_eq!(interpret(source), Ok(6));
}

#[test]
fn direct_2d_aggregate_row_return_rejects_expired_local_owner() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair *get_row(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return values[1];
}
int main(void) {
    struct Pair *row = get_row();
    return row[0].x;
}
"#;

    let error = interpret(source).expect_err("a returned row must not outlive its local array");
    let message = error.to_string();
    assert!(
        message.contains("out-of-scope")
            || message.contains("lifetime")
            || message.contains("expired"),
        "{message}"
    );
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_preserves_distinct_caller_storage_name() {
    let source = r#"
struct Pair { int x; int y; };
int read_row(struct Pair values[2][2]) {
    return values[0][0].x;
}
int main(void) {
    struct Pair storage[2][2] = {{{3, 4}, {5, 6}}, {{7, 8}, {9, 10}}};
    return read_row(storage);
}
"#;

    assert_eq!(interpret(source), Ok(3));
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_returned_row_preserves_distinct_storage_name() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair *select_row(struct Pair values[2][2]) {
    return values[1];
}
int main(void) {
    struct Pair storage[2][2] = {{{3, 4}, {5, 6}}, {{7, 8}, {9, 10}}};
    struct Pair *row = select_row(storage);
    return row->x;
}
"#;

    assert_eq!(interpret(source), Ok(7));
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_allows_mutable_aggregate_element_write() {
    let source = r#"
struct Pair { int x; int y; };
void overwrite(struct Pair values[2][2]) {
    values[0][0] = (struct Pair){9, 9};
}
int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    overwrite(storage);
    return storage[0][0].x + storage[0][0].y;
}
"#;

    assert_eq!(interpret(source), Ok(18));
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_rejects_const_aggregate_element_write() {
    let source = r#"
struct Pair { int x; int y; };
void overwrite(const struct Pair values[2][2]) {
    values[0][0] = (struct Pair){9, 9};
}
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    overwrite(values);
    return values[0][0].x;
}
"#;

    let error =
        interpret(source).expect_err("a const adjusted aggregate element must be protected");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_rejects_const_row_field_write() {
    let source = r#"
struct Pair { int x; int y; };
void clear_row(const struct Pair values[2][2]) {
    struct Pair *row = values[0];
    row[0].x = 9;
}
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    clear_row(values);
    return values[0][0].x;
}
"#;

    let error = interpret(source).expect_err("a const adjusted row must protect its fields");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_rejects_const_pointee_write() {
    let source = r#"
struct Pair { int x; int y; };
void clear_row(const struct Pair values[2][2]) {
    values[0][0].x = 9;
}
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    clear_row(values);
    return values[0][0].x;
}
"#;

    let error = interpret(source).expect_err("a const adjusted parameter must protect its pointee");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_return_rejects_expired_caller_owner() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair *select_row(struct Pair values[2][2], int row) {
    return values[row];
}
struct Pair *make_row(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return select_row(values, 1);
}
int main(void) {
    struct Pair *row = make_row();
    return row->x;
}
"#;

    let error = interpret(source).expect_err("the caller's expired local owner must be rejected");
    assert!(error.to_string().contains("out-of-scope"), "{error}");
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_forwards_caller_storage() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair *select_row(struct Pair values[2][2], int row) {
    return values[row];
}
struct Pair *forward_row(struct Pair values[3][2], int row) {
    values[row][0].x = 9;
    return select_row(values, row);
}
int main(void) {
    struct Pair values[3][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}, {{9, 10}, {11, 12}}};
    struct Pair *row = forward_row(values, 1);
    return row->x + values[1][0].x;
}
"#;

    assert_eq!(interpret(source), Ok(18));
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_supports_prototype_and_const_read() {
    let source = r#"
struct Pair { int x; int y; };
const struct Pair *select_row(const struct Pair values[3][2], int row);
const struct Pair *select_row(const struct Pair values[3][2], int row) {
    return values[row];
}
int main(void) {
    struct Pair values[3][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}, {{9, 10}, {11, 12}}};
    const struct Pair *row = select_row(values, 1);
    return row->y;
}
"#;

    assert_eq!(interpret(source), Ok(6));
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_enforces_row_bounds() {
    let source = r#"
struct Pair { int x; int y; };
int read_row(struct Pair values[2][2]) {
    return values[2][0].x;
}
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return read_row(values);
}
"#;

    let error = interpret(source).expect_err("adjusted parameters retain row bounds");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn direct_2d_aggregate_adjusted_parameter_rejects_column_mismatch() {
    let source = r#"
struct Pair { int x; int y; };
int read_row(struct Pair values[2][2]) {
    return values[0][0].x;
}
int main(void) {
    struct Pair values[2][3] = {{{1, 2}, {3, 4}, {5, 6}}, {{7, 8}, {9, 10}, {11, 12}}};
    return read_row(values);
}
"#;

    let error = interpret(source).expect_err("the adjusted row width must match");
    assert!(error.to_string().contains("columns"), "{error}");
}

#[test]
fn direct_2d_aggregate_row_one_past_pointer_compares_by_flattened_identity() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *end = values[0] + 2;
    return end == &values[1][0];
}
"#;

    assert_eq!(interpret(source), Ok(1));
}
