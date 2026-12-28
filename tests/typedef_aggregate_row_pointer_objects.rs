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
fn typedef_aggregate_row_pointer_supports_returned_row() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
Row *get_row(void) {
    return values + 1;
}
int main(void) {
    Row *row = get_row();
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_return_supports_prototype_and_forwarding() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
Row *get_row(void);
Row *forward_row(Row *row) {
    return row;
}
Row *get_row(void) {
    return values + 1;
}
int main(void) {
    Row *row = forward_row(get_row());
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_return_supports_direct_subscript() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
Row *get_row(void) {
    return values + 1;
}
int main(void) {
    return get_row()[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_return_supports_row_arithmetic() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    Row *row = get_row() + 1;
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_return_supports_direct_row_arithmetic_subscript() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    return (get_row() + 1)[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_return_supports_truthiness() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[1] = {{{1, 2}, {3, 4}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    if (get_row()) {
        return get_row()[0][1].y;
    }
    return 0;
}
"#;
    assert_eq!(interpret(source), Ok(4));
}

#[test]
fn typedef_aggregate_row_pointer_return_supports_selected_row_decay() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[1] = {{{1, 2}, {3, 4}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    struct Pair *element = get_row()[0];
    return element[1].y;
}
"#;
    assert_eq!(interpret(source), Ok(4));
}

#[test]
fn typedef_aggregate_row_pointer_return_sizeof_dereference_is_non_evaluating() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[1] = {{{1, 2}, {3, 4}}};
int marker;
Row *get_row(void) {
    marker = 1;
    return values;
}
int main(void) {
    int row_size = sizeof(*get_row());
    int element_size = sizeof(get_row()[0][1]);
    if (marker != 0) return 3;
    if (row_size != 2 * sizeof(struct Pair)) return 4;
    if (element_size != sizeof(struct Pair)) return 5;
    return 0;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn typedef_aggregate_row_pointer_return_supports_direct_dereference_decay() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[1] = {{{1, 2}, {3, 4}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    struct Pair *element = *get_row();
    return element[1].y;
}
"#;
    assert_eq!(interpret(source), Ok(4));
}

#[test]
fn typedef_aggregate_row_pointer_return_direct_subscript_checks_bounds() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[1] = {{{1, 2}, {3, 4}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    return get_row()[1][0].x;
}
"#;
    let error = interpret(source).expect_err("a returned row must enforce row bounds");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_return_supports_direct_subscript_field_writes() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row *get_row(void) {
    static Row values[1] = {{{1, 2}, {3, 4}}};
    return values;
}
int main(void) {
    get_row()[0][1].y = 9;
    return get_row()[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn typedef_aggregate_row_pointer_return_sizeof_is_non_evaluating() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[1] = {{{1, 2}, {3, 4}}};
int marker;
Row *get_row(void) {
    marker = 1;
    return values;
}
int main(void) {
    return sizeof(get_row()) == sizeof(int *) && marker == 0 ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn typedef_aggregate_row_pointer_return_preserves_static_local_owner() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row *get_row(void) {
    static Row values[1] = {{{1, 2}, {3, 4}}};
    return values;
}
int main(void) {
    Row *row = get_row();
    row[0][1].y = 9;
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn typedef_aggregate_row_pointer_return_rejects_expired_local_owner() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row *get_row(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    return values;
}
int main(void) {
    Row *row = get_row();
    return row[0][0].x;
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
fn typedef_aggregate_row_pointer_return_rejects_const_discard() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
const struct Pair values[1][2] = {{{1, 2}, {3, 4}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    Row *row = get_row();
    return row[0][0].x;
}
"#;
    let error = interpret(source).expect_err("returning a mutable row pointer must preserve const");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_return_preserves_const_pointee() {
    let source = r#"
struct Pair { int x; int y; };
typedef const struct Pair Row[2];
Row values[1] = {{{1, 2}, {3, 4}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    Row *row = get_row();
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(4));
}

#[test]
fn typedef_aggregate_row_pointer_return_direct_subscript_rejects_const_writes() {
    let source = r#"
struct Pair { int x; int y; };
typedef const struct Pair Row[2];
Row values[1] = {{{1, 2}, {3, 4}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    get_row()[0][0].x = 9;
    return 0;
}
"#;
    let error = interpret(source).expect_err("a const returned row must reject direct writes");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_return_alias_const_is_not_discarded() {
    let source = r#"
struct Pair { int x; int y; };
typedef const struct Pair Row[2];
Row values[1] = {{{1, 2}, {3, 4}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    Row *row = get_row();
    row[0][0].x = 9;
    return 0;
}
"#;
    let error = interpret(source).expect_err("an alias-const row must reject mutable writes");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_return_rejects_incompatible_row_width() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
struct Pair values[2][3] = {{{1, 2}, {3, 4}, {5, 6}}, {{7, 8}, {9, 10}, {11, 12}}};
Row *get_row(void) {
    return values;
}
int main(void) {
    Row *row = get_row();
    return row[0][0].x;
}
"#;
    let error = interpret(source).expect_err("return row width must match the typedef");
    assert!(error.to_string().contains("incompatible"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_return_rejects_different_aggregate_type() {
    let source = r#"
struct Pair { int x; int y; };
struct Other { int x; int y; };
typedef struct Pair Row[2];
typedef struct Other OtherRow[2];
OtherRow values[1] = {{{1, 2}, {3, 4}}};
OtherRow *get_other(void) {
    return values;
}
Row *get_row(void) {
    return get_other();
}
int main(void) {
    Row *row = get_row();
    return row[0][0].x;
}
"#;
    let error =
        interpret(source).expect_err("same-width rows of different aggregates must not forward");
    assert!(
        error.to_string().contains("incompatible")
            || error.to_string().contains("cannot convert pointer"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_row_pointer_return_rejects_selected_row_decay() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
Row *get_row(void) {
    return values[1];
}
int main(void) {
    Row *row = get_row();
    return row[0][0].x;
}
"#;
    let error = interpret(source).expect_err("a selected row is not a pointer to a row array");
    assert!(error.to_string().contains("incompatible"), "{error}");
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

#[test]
fn direct_aggregate_row_pointer_return_supports_direct_declarator() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
struct Pair (*get_row(void))[2] {
    return values + 1;
}
int main(void) {
    return get_row()[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn direct_aggregate_row_pointer_return_preserves_adjusted_parameter_caller_storage() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair (*get_row(struct Pair values[2][2]))[2] {
    return values + 1;
}
int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return get_row(storage)[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn direct_aggregate_row_pointer_return_preserves_static_caller_storage() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair (*get_row(struct Pair values[2][2]))[2] {
    return values + 1;
}
struct Pair (*make_row(void))[2] {
    static struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return get_row(storage);
}
int main(void) {
    return make_row()[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_return_preserves_adjusted_parameter_forwarding() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row *get_row(struct Pair values[2][2]) {
    return values;
}
Row *forward_row(struct Pair values[2][2]) {
    return get_row(values);
}
int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return forward_row(storage)[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(4));
}

#[test]
fn direct_aggregate_row_pointer_return_preserves_const_and_non_evaluating_sizeof() {
    let source = r#"
struct Pair { int x; int y; };
int marker;
const struct Pair (*get_row(struct Pair values[2][2]))[2] {
    marker = 1;
    return values;
}
int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    if (sizeof(*get_row(storage)) != 2 * sizeof(struct Pair)) return 1;
    if (marker != 0) return 2;
    const struct Pair *row = get_row(storage)[0];
    if (marker != 1) return 3;
    if (row->y != 2) return 4;
    return 0;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn direct_aggregate_row_pointer_return_rejects_adjusted_parameter_const_pointee_write() {
    let source = r#"
struct Pair { int x; int y; };
const struct Pair (*get_row(struct Pair values[2][2]))[2] {
    return values;
}
int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    get_row(storage)[0][0].x = 9;
    return 0;
}
"#;
    let error = interpret(source).expect_err("const returned rows must protect their elements");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn direct_aggregate_row_pointer_return_preserves_expired_caller_owner() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair (*get_row(struct Pair values[2][2]))[2] {
    return values;
}
struct Pair (*make_row(void))[2] {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return get_row(storage);
}
int main(void) {
    return make_row()[0][0].x;
}
"#;
    let error = interpret(source).expect_err("the caller's local storage must expire");
    let message = error.to_string();
    assert!(
        message.contains("out-of-scope") && message.contains("storage"),
        "{error}"
    );
}

#[test]
fn direct_aggregate_row_pointer_return_rejects_adjusted_parameter_width_and_type_mismatch() {
    let wrong_width = r#"
struct Pair { int x; int y; int z; };
struct Pair (*get_row(struct Pair values[2][3]))[2] {
    return values;
}
int main(void) {
    struct Pair values[2][3] = {{{1, 2, 3}, {4, 5, 6}}, {{7, 8, 9}, {10, 11, 12}}};
    return get_row(values)[0][0].x;
}
"#;
    let wrong_type = r#"
struct Pair { int x; int y; };
struct Other { int x; int y; };
struct Other (*get_row(struct Pair values[2][2]))[2] {
    return values;
}
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return get_row(values)[0][0].x;
}
"#;
    for source in [wrong_width, wrong_type] {
        let error = interpret(source).expect_err("incompatible row storage must be rejected");
        assert!(error.to_string().contains("incompatible"), "{error}");
    }
}

#[test]
fn direct_aggregate_row_pointer_return_supports_prototype_and_forwarding() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
struct Pair (*get_row(void))[2];
struct Pair (*forward_row(Row *row))[2] {
    return row;
}
struct Pair (*get_row(void))[2] {
    return values + 1;
}
int main(void) {
    Row *row = forward_row(get_row());
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn direct_aggregate_row_pointer_return_sizeof_is_non_evaluating() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair values[1][2] = {{{1, 2}, {3, 4}}};
int marker;
struct Pair (*get_row(void))[2] {
    marker = 1;
    return values;
}
int main(void) {
    int row_size = sizeof(*get_row());
    int element_size = sizeof(get_row()[0][1]);
    if (marker != 0) return 3;
    if (row_size != 2 * sizeof(struct Pair)) return 4;
    if (element_size != sizeof(struct Pair)) return 5;
    return 0;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn direct_aggregate_row_pointer_return_preserves_const_pointee() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair values[1][2] = {{{1, 2}, {3, 4}}};
const struct Pair (*get_row(void))[2] {
    return values;
}
int main(void) {
    get_row()[0][0].x = 9;
    return 0;
}
"#;
    let error = interpret(source).expect_err("const returned row must reject writes");
    assert!(error.to_string().contains("const"), "{error}");
}

#[test]
fn direct_aggregate_row_pointer_return_rejects_incompatible_row_width() {
    let source = r#"
struct Pair { int x; int y; int z; };
struct Pair values[1][3] = {{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}}};
struct Pair (*get_row(void))[2] {
    return values;
}
int main(void) {
    return get_row()[0][0].x;
}
"#;
    let error = interpret(source).expect_err("returned row width must match the declarator");
    assert!(error.to_string().contains("incompatible"), "{error}");
}

#[test]
fn direct_aggregate_row_pointer_return_preserves_bounds_and_owner_lifetime() {
    let out_of_bounds = r#"
struct Pair { int x; int y; };
struct Pair values[1][2] = {{{1, 2}, {3, 4}}};
struct Pair (*get_row(void))[2] {
    return values;
}
int main(void) {
    return get_row()[1][0].x;
}
"#;
    let expired = r#"
struct Pair { int x; int y; };
struct Pair (*get_row(void))[2] {
    struct Pair values[1][2] = {{{1, 2}, {3, 4}}};
    return values;
}
int main(void) {
    return get_row()[0][0].x;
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
fn direct_union_aggregate_row_pointer_return_supports_direct_declarator() {
    let source = r#"
union Number { int value; };
union Number values[1][2] = {{{1}, {4}}};
union Number (*get_row(void))[2] {
    return values;
}
int main(void) {
    return get_row()[0][1].value;
}
"#;
    assert_eq!(interpret(source), Ok(4));
}

#[test]
fn direct_aggregate_row_pointer_return_adjusted_parameter_allows_one_past_row() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair (*get_row(struct Pair values[2][1]))[1] {
    return values + 2;
}
int main(void) {
    struct Pair storage[2][1] = {{{1, 2}}, {{3, 4}}};
    return get_row(storage) == 0;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn direct_aggregate_row_pointer_return_adjusted_parameter_rejects_invalid_intermediate_offset() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair (*get_row(struct Pair values[2][2]))[2] {
    return (values + 3) - 2;
}
int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    return get_row(storage)[0][0].x;
}
"#;
    let error = interpret(source).expect_err("an invalid intermediate row offset must be rejected");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn direct_aggregate_row_pointer_return_decay_cannot_cross_row_boundary() {
    let source = r#"
struct Pair { int x; int y; };
struct Pair (*get_row(struct Pair values[2][2]))[2] {
    return values;
}
int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = get_row(storage)[0];
    row[2].x = 9;
    return storage[1][0].x;
}
"#;
    let error = interpret(source).expect_err("returned row decay must retain row bounds");
    assert!(error.to_string().contains("out of bounds"), "{error}");
}

#[test]
fn direct_aggregate_row_pointer_return_rejects_selected_row_reupgrade() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row *get_row(struct Pair values[2][2]) {
    return values;
}
int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = get_row(storage)[0];
    return row[0][0].x;
}
"#;
    let error = interpret(source)
        .expect_err("a selected row decays to a struct pointer, not a row-array pointer");
    assert!(error.to_string().contains("incompatible"), "{error}");
}

#[test]
fn direct_aggregate_row_pointer_return_byte_range_stays_within_row_array() {
    let source = r#"
void *memset(void *, int, unsigned long int);
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row *get_row(struct Pair values[2][2]) {
    return values;
}
int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = get_row(storage);
    memset(row, 0, 3 * sizeof(struct Pair));
    return storage[0][0].x;
}
"#;
    let error =
        interpret(source).expect_err("a row-array byte range cannot extend into the next row");
    assert!(
        error.to_string().contains("requires") && error.to_string().contains("available"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_row_pointer_alias_supports_object_field_access() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    RowPtr row = &values[1];
    return row[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_alias_supports_file_objects_and_non_evaluating_sizeof() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
RowPtr file_row;
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    RowPtr row = &values[1];
    file_row = row;
    if (file_row[0][1].y != 8) return 1;
    if (sizeof(file_row) != sizeof(struct Pair *)) return 2;
    int marker = 0;
    if (sizeof(file_row[marker++][marker++].y) != sizeof(int)) return 3;
    return marker;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn typedef_aggregate_row_pointer_alias_enforces_const_width_and_bounds() {
    let const_source = r#"
struct Pair { int x; int y; };
typedef const struct Pair Row[2];
typedef Row *RowPtr;
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    RowPtr row = &values[0];
    row[0][0].x = 9;
    return 0;
}
"#;
    let error = interpret(const_source).unwrap_err().to_string();
    assert!(
        error.contains("read-only") || error.contains("const"),
        "{error}"
    );

    let width_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
typedef struct Pair OtherRow[3];
typedef OtherRow *OtherRowPtr;
int main(void) {
    Row rows[1] = {{{1, 2}, {3, 4}}};
    OtherRow other[1] = {{{1, 2}, {3, 4}, {5, 6}}};
    RowPtr row = &rows[0];
    OtherRowPtr other_row = &other[0];
    row = other_row;
    return 0;
}
"#;
    let error = interpret(width_source).unwrap_err().to_string();
    assert!(
        error.contains("incompatible aggregate row pointer initializer"),
        "{error}"
    );

    let bounds_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    RowPtr row = &values[0];
    return row[1][0].x;
}
"#;
    let error = interpret(bounds_source).unwrap_err().to_string();
    assert!(error.contains("out of bounds"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_alias_supports_function_calls() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
RowPtr get_row(void);
RowPtr forward_row(RowPtr row);
int read_row(RowPtr);
RowPtr forward_row(RowPtr row) { return row; }
RowPtr get_row(void) { return values + 1; }
int read_row(RowPtr row) { return row[0][1].y; }
int main(void) {
    RowPtr row = forward_row(get_row());
    return read_row(row);
}
"#;
    assert_eq!(interpret(source), Ok(8));
}

#[test]
fn typedef_aggregate_row_pointer_alias_function_shapes_preserve_const_and_non_evaluation() {
    let source = r#"
struct Pair { int x; int y; };
typedef const struct Pair Row[2];
typedef Row *RowPtr;
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
RowPtr get_row(void) {
    return values + 1;
}
int read_row(RowPtr row) { return row[0][1].y; }
int main(void) {
    int marker = 0;
    if (sizeof(get_row()[marker++][marker++].x) != sizeof(int)) return 1;
    if (marker != 0) return 2;
    RowPtr row = get_row();
    if (read_row(row) != 8) return 3;
    return 0;
}
"#;
    assert_eq!(interpret(source), Ok(0));

    let const_slot_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row * const RowPtr;
Row values[1] = {{{1, 2}, {3, 4}}};
int move_row(RowPtr row, RowPtr other) {
    row = other;
    return 0;
}
int main(void) { return move_row(values, values); }
"#;
    let error = interpret(const_slot_source).unwrap_err().to_string();
    assert!(error.contains("const"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_alias_function_shapes_reject_bad_conversions_and_expiry() {
    let width_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
typedef struct Pair OtherRow[3];
typedef OtherRow *OtherRowPtr;
OtherRow other[1] = {{{1, 2}, {3, 4}, {5, 6}}};
OtherRowPtr get_row(void) { return other; }
int main(void) {
    RowPtr row = get_row();
    return row[0][0].x;
}
"#;
    let error = interpret(width_source).unwrap_err().to_string();
    assert!(
        error.contains("incompatible aggregate row pointer initializer"),
        "{error}"
    );

    let expiry_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
RowPtr get_row(void) {
    Row local[1] = {{{1, 2}, {3, 4}}};
    return local;
}
int main(void) {
    RowPtr row = get_row();
    return row[0][0].x;
}
"#;
    let error = interpret(expiry_source).unwrap_err().to_string();
    assert!(error.contains("out-of-scope"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_alias_rejects_pointer_derivatives() {
    let return_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
RowPtr *get_row(void);
int main(void) { return 0; }
"#;
    let error = interpret(return_source).unwrap_err().to_string();
    assert!(error.contains("pointer-to-pointer"), "{error}");

    let parameter_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
int read_row(RowPtr *row) { return 0; }
int main(void) { return 0; }
"#;
    let error = interpret(parameter_source).unwrap_err().to_string();
    assert!(error.contains("pointer-to-pointer"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_alias_rejects_unsupported_derived_forms() {
    let array_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtrs[2];
int main(void) { return 0; }
"#;
    let error = interpret(array_source).unwrap_err().to_string();
    assert!(
        error.contains("aggregate row pointer array typedef aliases are not supported"),
        "{error}"
    );

    let qualified_return_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef volatile Row *RowPtr;
RowPtr make_row(void);
int main(void) { return 0; }
"#;
    let error = interpret(qualified_return_source).unwrap_err().to_string();
    assert!(
        error.contains("qualified aggregate row pointer typedef aliases are not supported"),
        "{error}"
    );

    let qualified_parameter_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef volatile Row *RowPtr;
int read_row(RowPtr row) { return row[0][0].x; }
int main(void) { return 0; }
"#;
    let error = interpret(qualified_parameter_source)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("qualified aggregate row pointer typedef aliases are not supported"),
        "{error}"
    );
}

#[test]
fn direct_aggregate_fixed_array_typedef_row_pointer_declaration_lists() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *first = values, *second = first + 1;
    return first[0][0].x + second[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn direct_aggregate_fixed_array_typedef_row_pointer_lists_support_for_initializers() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    for (Row *first = values, *second = first + 1; 1; ) {
        return first[0][0].x + second[0][1].y;
    }
    return 0;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn direct_aggregate_fixed_array_typedef_row_pointer_lists_support_file_and_static_objects() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
Row *file_first = values, *file_second = values + 1;
int main(void) {
    static Row *first = values, *second = values + 1;
    first[0][0].x = 9;
    if (file_first[0][0].x != 9) return 1;
    if (file_second[0][1].y != 8) return 2;
    return second[0][0].x;
}
"#;
    assert_eq!(interpret(source), Ok(5));
}

#[test]
fn direct_aggregate_fixed_array_typedef_row_pointer_lists_preserve_const_and_non_evaluation() {
    let const_pointee_source = r#"
struct Pair { int x; int y; };
typedef const struct Pair Row[2];
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    Row *first = values, *second = values;
    second[0][0].x = 9;
    return 0;
}
"#;
    let error = interpret(const_pointee_source).unwrap_err().to_string();
    assert!(
        error.contains("read-only") || error.contains("const"),
        "{error}"
    );

    let const_slot_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    Row *first = values, *const second = values;
    second = first;
    return 0;
}
"#;
    let error = interpret(const_slot_source).unwrap_err().to_string();
    assert!(error.contains("const"), "{error}");

    let non_evaluating_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    Row *first = values, *second = values;
    int marker = 0;
    if (sizeof(first[marker++][marker++].x) != sizeof(int)) return 1;
    if (sizeof(second[marker++][marker++].y) != sizeof(int)) return 2;
    return marker;
}
"#;
    assert_eq!(interpret(non_evaluating_source), Ok(0));
}

#[test]
fn direct_aggregate_fixed_array_typedef_row_pointer_lists_reject_deeper_derivatives() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    Row *first = values, **second;
    return 0;
}
"#;
    let error = interpret(source).unwrap_err().to_string();
    assert!(error.contains("pointer-to-pointer"), "{error}");
}

#[test]
fn direct_aggregate_fixed_array_typedef_row_pointer_sizeof_dereference_uses_row_width() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *first = values, *second = first + 1;
    int marker = 0;
    if (sizeof(*first) != sizeof(Row)) return 1;
    if (sizeof(*(first + 1)) != sizeof(Row)) return 2;
    if (sizeof(*second) != sizeof(Row)) return 3;
    if (sizeof(first[marker++][marker++].x) != sizeof(int)) return 4;
    return marker;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn direct_aggregate_fixed_array_typedef_row_pointer_sizeof_rejects_invalid_arithmetic() {
    let pointer_add = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    Row *row = values, *other = values;
    return sizeof(*(row + other));
}
"#;
    assert!(interpret(pointer_add).is_err());

    let double_index = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    Row *row = values, *other = values;
    return sizeof(*(row + 1.5));
}
"#;
    assert!(interpret(double_index).is_err());
}

#[test]
fn typedef_aggregate_row_pointer_alias_supports_declaration_lists() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
int main(void) {
    Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    RowPtr first = values, second = first + 1;
    return first[0][0].x + second[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn typedef_aggregate_row_pointer_alias_declaration_lists_support_file_and_static_objects() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
Row values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
RowPtr file_first = values, file_second = values + 1;
int main(void) {
    static RowPtr first = values, second = values + 1;
    first[0][0].x = 9;
    if (file_first[0][0].x != 9) return 1;
    if (file_second[0][1].y != 8) return 2;
    return first[0][0].x;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn typedef_aggregate_row_pointer_alias_declaration_lists_preserve_const_and_non_evaluation() {
    let const_pointee_source = r#"
struct Pair { int x; int y; };
typedef const struct Pair Row[2];
typedef Row *RowPtr;
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    RowPtr first = values, second = values;
    second[0][0].x = 9;
    return 0;
}
"#;
    let error = interpret(const_pointee_source).unwrap_err().to_string();
    assert!(
        error.contains("read-only") || error.contains("const"),
        "{error}"
    );

    let const_slot_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row * const RowPtr;
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    RowPtr first = values, second = values;
    second = first;
    return 0;
}
"#;
    let error = interpret(const_slot_source).unwrap_err().to_string();
    assert!(error.contains("const"), "{error}");

    let non_evaluating_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    RowPtr first = values, second = values;
    int marker = 0;
    if (sizeof(first[marker++][marker++].x) != sizeof(int)) return 1;
    if (sizeof(second[marker++][marker++].y) != sizeof(int)) return 2;
    return marker;
}
"#;
    assert_eq!(interpret(non_evaluating_source), Ok(0));
}

#[test]
fn typedef_aggregate_row_pointer_alias_declaration_lists_reject_unsupported_derivatives() {
    let pointer_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    RowPtr first = values, *second;
    return 0;
}
"#;
    let error = interpret(pointer_source).unwrap_err().to_string();
    assert!(error.contains("pointer-to-pointer"), "{error}");

    let array_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
int main(void) {
    RowPtr first[2], second;
    return 0;
}
"#;
    let error = interpret(array_source).unwrap_err().to_string();
    assert!(
        error.contains("aggregate row pointer alias arrays are not supported"),
        "{error}"
    );

    let static_storage_source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    static RowPtr first = values, second = values;
    return 0;
}
"#;
    let error = interpret(static_storage_source).unwrap_err().to_string();
    assert!(error.contains("static storage duration"), "{error}");
}

#[test]
fn typedef_aggregate_row_pointer_alias_preserves_const_slot() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row * const RowPtr;
int main(void) {
    Row values[1] = {{{1, 2}, {3, 4}}};
    Row other[1] = {{{5, 6}, {7, 8}}};
    RowPtr row = values;
    row = other;
    return 0;
}
"#;
    let error = interpret(source).unwrap_err().to_string();
    assert!(error.contains("const"), "{error}");
}
