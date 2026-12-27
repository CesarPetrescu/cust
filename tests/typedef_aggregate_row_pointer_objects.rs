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
