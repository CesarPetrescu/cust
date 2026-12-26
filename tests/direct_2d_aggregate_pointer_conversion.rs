use cust::interpret;

#[test]
fn direct_2d_aggregate_whole_array_does_not_convert_to_struct_pointer() {
    let source = r#"
struct Pair { int x; int y; };
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values + 1;
    return row[0].x;
}
"#;

    let error =
        interpret(source).expect_err("whole 2D aggregate decay must not become a struct pointer");
    let message = error.to_string();
    assert!(message.contains("two-dimensional aggregate"), "{message}");
    assert!(message.contains("struct"), "{message}");
}

#[test]
fn direct_2d_aggregate_whole_array_rejects_typed_pointer_routes() {
    let cases = [
        r#"struct Pair { int x; int y; }; int main(void) { struct Pair values[2][2] = {{{1, 2}}}; struct Pair *row = values; return row == 0; }"#,
        r#"struct Pair { int x; int y; }; int main(void) { struct Pair values[2][2] = {{{1, 2}}}; struct Pair *row = values[0]; row = values; return row == 0; }"#,
        r#"struct Pair { int x; int y; }; int take(struct Pair *row) { return row == 0; } int main(void) { struct Pair values[2][2] = {{{1, 2}}}; return take(values); }"#,
        r#"struct Pair { int x; int y; }; struct Pair *row(struct Pair values[2][2]) { return values; } int main(void) { struct Pair values[2][2] = {{{1, 2}}}; struct Pair *p = row(values); return p == 0; }"#,
    ];
    for (index, source) in cases.into_iter().enumerate() {
        let result = interpret(source);
        assert!(result.is_err(), "route {index} returned {result:?}");
        let message = result.unwrap_err().to_string();
        assert!(
            message.contains("two-dimensional aggregate"),
            "route {index}: {message}"
        );
    }
}

#[test]
fn direct_2d_aggregate_whole_array_void_memory_offset_is_rejected() {
    let source = r#"
struct Pair { int x; int y; };
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    struct Pair source[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair destination[2][2] = {{{0}}};
    memcpy(destination, source + 1, sizeof(source) - sizeof(struct Pair));
    return destination[1][1].y;
}
"#;
    let result = interpret(source);
    assert!(
        result.is_err(),
        "whole-array offset must not become a byte pointer: {result:?}"
    );
}

#[test]
fn direct_2d_aggregate_selected_row_pointer_remains_valid() {
    let source = r#"
struct Pair { int x; int y; };
int sum(struct Pair *row) { return row[0].x + row[1].y; }
int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[0] + 1;
    return row[0].x + sum(values[1]);
}
"#;
    assert_eq!(interpret(source), Ok(16));
}

#[test]
fn direct_2d_union_row_pointer_remains_valid() {
    let source = r#"
union Number { int value; };
int main(void) {
    union Number values[2][2] = {{{1}, {2}}, {{3}, {4}}};
    union Number *row = values[0];
    return row[1].value;
}
"#;
    assert_eq!(interpret(source), Ok(2));
}

#[test]
fn direct_2d_aggregate_whole_array_void_memory_conversion_remains_valid() {
    let source = r#"
struct Pair { int x; int y; };
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    struct Pair source[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair destination[2][2] = {{{0}}};
    memcpy(destination, source, sizeof(source));
    return destination[1][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(8));
}
