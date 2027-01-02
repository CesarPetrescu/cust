use cust::interpret;

#[test]
fn typedef_aggregate_array_infers_positional_outer_rows() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
int main(void) {
    Row values[] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[1];
    if (sizeof(values) != 4 * sizeof(struct Pair)) return 1;
    if (sizeof(values[0]) != 2 * sizeof(struct Pair)) return 2;
    return values[0][1].y + row[0].x;
}
"#;
    assert_eq!(interpret(source), Ok(9));
}

#[test]
fn typedef_aggregate_array_inferred_rows_reject_excessive_storage() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2000000];
int main(void) {
    Row values[] = {{{1, 2}}};
    return 0;
}
"#;
    let error = interpret(source)
        .expect_err("inferred aggregate storage must be bounded")
        .to_string();
    assert!(
        error.contains("two-dimensional aggregate array storage is too large"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_inferred_rows_reject_aggregate_storage_budget() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[100000];
int main(void) {
    Row values[] = {{{1, 2}}};
    return 0;
}
"#;
    let error = interpret(source)
        .expect_err("aggregate element metadata must fit the storage budget")
        .to_string();
    assert!(
        error.contains("two-dimensional aggregate array storage is too large"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_inferred_rows_budget_counts_union_members() {
    let mut source = "union U0 { char data[65536]; };".to_string();
    for index in 1..=7 {
        source.push_str(&format!(
            "union U{index} {{ union U{} left; union U{} right; }};",
            index - 1,
            index - 1
        ));
    }
    source.push_str("typedef union U7 Row[1]; int main(void) { Row values[] = {{}}; return 0; }");
    let error = interpret(&source)
        .expect_err("allocated union members must fit the storage budget")
        .to_string();
    assert!(
        error.contains("two-dimensional aggregate array storage is too large")
            || error.contains("array storage is too large"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_inferred_rows_bound_shared_allocation_graph() {
    let mut source = "struct S0 { char data; };".to_string();
    for index in 1..=26 {
        source.push_str(&format!(
            "struct S{index} {{ struct S{} left; struct S{} right; }};",
            index - 1,
            index - 1
        ));
    }
    source.push_str(
        "typedef struct S26 Row[1]; int main(void) { if (0) { Row values[] = {{}}; } return 0; }",
    );

    let started = std::time::Instant::now();
    let error = interpret(&source)
        .expect_err("shared aggregate storage must be bounded")
        .to_string();
    assert!(
        error.contains("two-dimensional aggregate array storage is too large"),
        "{error}"
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "shared aggregate storage traversal exceeded the linear-time budget"
    );
}

#[test]
fn typedef_aggregate_array_inferred_rows_count_nested_empty_aggregate_elements() {
    let source = r#"
struct Empty {};
struct Nested { struct Empty items[1048577]; };
typedef struct Nested Row[1];
int main(void) {
    if (0) {
        Row values[] = {{}};
    }
    return 0;
}
"#;
    let error = interpret(source)
        .expect_err("nested empty aggregate elements still consume storage metadata")
        .to_string();
    assert!(
        error.contains("two-dimensional aggregate array storage is too large"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_inferred_rows_count_empty_aggregate_fields_recursively() {
    let source = r#"
struct Empty {};
struct Pair { struct Empty left; struct Empty right; };
struct Nested { struct Pair items[600000]; };
typedef struct Nested Row[1];
int main(void) {
    if (0) {
        Row values[] = {{}};
    }
    return 0;
}
"#;
    let error = interpret(source)
        .expect_err("each empty field still consumes recursively allocated metadata")
        .to_string();
    assert!(
        error.contains("two-dimensional aggregate array storage is too large"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_inferred_rows_preserve_depth_limit_with_shared_types() {
    let mut source = String::from("struct S0 { char data; };\n");
    for index in 1..=130 {
        source.push_str(&format!(
            "struct S{index} {{ struct S{} nested; }};\n",
            index - 1
        ));
    }
    source.push_str("struct Root {\n");
    for index in 0..=130 {
        source.push_str(&format!("    struct S{index} field{index};\n"));
    }
    source.push_str("};\ntypedef struct Root Row[1];\nint main(void) { if (0) { Row values[] = {{}}; } return 0; }\n");

    let error = interpret(&source)
        .expect_err("cached shared types must not bypass the nesting limit")
        .to_string();
    assert!(
        error.contains("aggregate storage nesting limit exceeded"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_inferred_rows_include_persistent_union_storage() {
    let source = r#"
union Bits { _Bool value; };
typedef union Bits Row[500000];
int main(void) {
    if (0) {
        Row values[] = {{{1}}};
    }
    return 0;
}
"#;
    let error = interpret(source)
        .expect_err("persistent union backing storage also consumes the budget")
        .to_string();
    assert!(
        error.contains("two-dimensional aggregate array storage is too large"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_inferred_rows_reject_deep_initializers_before_recursion() {
    let mut source = String::from("struct S0 { char data; };\n");
    for index in 1..=130 {
        source.push_str(&format!(
            "struct S{index} {{ struct S{} nested; }};\n",
            index - 1
        ));
    }
    let initializer = format!("{}0{}", "{".repeat(131), "}".repeat(131));
    source.push_str(&format!(
        "struct S130 value = {initializer};\nint main(void) {{ return 0; }}\n"
    ));
    let error = interpret(&source)
        .expect_err("deep initializers must be rejected before recursive parsing")
        .to_string();
    assert!(
        error.contains("aggregate initializer nesting limit exceeded"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_allows_unary_expressions_at_nested_depth() {
    let mut source = String::from("struct S0 { int value; };\n");
    for index in 1..=12 {
        source.push_str(&format!(
            "struct S{index} {{ struct S{} nested; }};\n",
            index - 1
        ));
    }
    let mut initializer = "-1".to_string();
    for _ in 0..12 {
        initializer = format!("{{{initializer}}}");
    }
    source.push_str(&format!(
        "int main(void) {{ if (0) {{ struct S12 value = {initializer}; }} return 0; }}\n"
    ));
    assert_eq!(interpret(&source), Ok(0));
}

#[test]
fn typedef_aggregate_array_rejects_oversized_element_storage() {
    let cases = [
        r#"
struct Pair { char data[2305843009213693952]; };
typedef struct Pair Row[1];
int main(void) {
    Row values[] = {{{{0}}}};
    return 0;
}
"#,
        r#"
struct Pair { char data[2305843009213693952]; };
typedef struct Pair Row[1];
int main(void) {
    Row values[1] = {{{{0}}}};
    return 0;
}
"#,
        r#"
struct Pair { char data[2305843009213693952]; };
typedef struct Pair Row[1];
int main(void) {
    Row values[1], other[] = {{{{0}}}};
    return 0;
}
"#,
    ];
    for source in cases {
        let error = interpret(source)
            .expect_err("oversized aggregate storage must be rejected")
            .to_string();
        assert!(
            error.contains("array storage is too large") || error.contains("array size overflow"),
            "{error}"
        );
    }
}

#[test]
fn typedef_aggregate_array_inferred_rows_cover_storage_scopes_and_lists() {
    let source = r#"
struct Pair { int x; int y; };
typedef struct Pair Row[2];
Row file_values[] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
int stamp(int value, int *order) {
    *order = *order * 10 + value;
    return value;
}
int main(void) {
    int order = 0;
    Row values[] = {{{stamp(1, &order), 2}, {3, 4}}, {{stamp(5, &order), 6}, {7, 8}}},
        other[] = {{{9, 10}, {11, 12}}};
    static Row static_values[] = {{{13, 14}, {15, 16}}};
    if (order != 15) return 1;
    if (sizeof(file_values) != 4 * sizeof(struct Pair)) return 2;
    if (sizeof(values) != 4 * sizeof(struct Pair)) return 3;
    if (sizeof(other) != 2 * sizeof(struct Pair)) return 4;
    if (sizeof(static_values) != 2 * sizeof(struct Pair)) return 5;
    for (Row loop[] = {{{17, 18}, {19, 20}}}; order == 0; order = 1) {
        if (sizeof(loop) != 2 * sizeof(struct Pair)) return 6;
    }
    return values[1][0].x + other[0][1].y + static_values[0][0].x + file_values[0][1].y;
}
"#;
    assert_eq!(interpret(source), Ok(34));
}

#[test]
fn typedef_aggregate_array_inferred_rows_reject_invalid_boundaries() {
    let cases = [
        (
            "typedef struct Pair Row[2]; int main(void) { Row values[]; return 0; }",
            "expected '=' after inferred typedef row array declaration",
        ),
        (
            "typedef struct Pair Row[2]; int main(void) { Row values[] = {}; return 0; }",
            "inferred two-dimensional array initializer requires at least one row initializer",
        ),
        (
            "typedef struct Pair Row[2]; int main(void) { Row values[] = {[1] = {{1, 2}}}; return 0; }",
            "designator-driven inferred aggregate row initializers are not supported",
        ),
        (
            "typedef struct Pair Row[2]; int main(void) { Row values[1] = {{{1, 2}}, {{3, 4}}}; return 0; }",
            "too many initializers",
        ),
        (
            "typedef struct Pair Row[2]; int main(void) { const Row values[] = {{{1, 2}}}; values[0][0].x = 3; return 0; }",
            "const",
        ),
        (
            "typedef struct Pair Row[2]; int main(void) { Row values[] = {{{1, 2}}}; struct Pair *row = values[0]; return row[2].x; }",
            "out of bounds",
        ),
    ];
    for (program, expected) in cases {
        let program = format!("struct Pair {{ int x; int y; }}; {program}");
        let error = interpret(&program).expect_err(&program).to_string();
        assert!(
            error.contains(expected),
            "expected {expected:?}, got {error:?}"
        );
    }
}

#[test]
fn typedef_inferred_rows_reject_row_pointer_array_aliases() {
    let cases = [
        "typedef int Row[2]; typedef Row *Rows[2]; int main(void) { int src[1][2] = {{1, 2}}; Rows slots[] = {{src, src}}; slots[0] = src; return 0; }",
        "typedef int Row[2]; typedef Row *Rows[2]; int main(void) { int src[1][2] = {{1, 2}}; Rows first[1], slots[] = {{src, src}}; slots[0] = src; return 0; }",
    ];
    for source in cases {
        let error = interpret(source)
            .expect_err("inferred row pointers must remain outside this slice")
            .to_string();
        assert!(error.contains("row pointer"), "{error}");
    }
}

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

#[test]
fn typedef_aggregate_array_rejects_deep_field_designators() {
    let mut source = String::from("struct S0 { char data; };\n");
    for index in 1..=130 {
        source.push_str(&format!(
            "struct S{index} {{ struct S{} nested; }};\n",
            index - 1
        ));
    }
    let designator = format!("{}.data = 0", ".nested".repeat(130));
    source.push_str(&format!(
        "struct S130 value = {{{designator}}};\nint main(void) {{ return 0; }}\n"
    ));
    let error = interpret(&source)
        .expect_err("deep field designators must be rejected before recursive parsing")
        .to_string();
    assert!(
        error.contains("aggregate initializer nesting limit exceeded"),
        "{error}"
    );
}

#[test]
fn typedef_aggregate_array_rejects_deep_nested_2d_fields_on_small_stack() {
    const CHILD: &str = "CUST_TYPEDEF_AGGREGATE_2D_FIELD_DEPTH_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let mut source = String::from("struct S0 { char data; };\n");
        for index in 1..=100 {
            source.push_str(&format!(
                "struct S{index} {{ struct S{} items[1][1]; }};\n",
                index - 1
            ));
        }
        let mut initializer = ".data = 0".to_string();
        for _ in 0..100 {
            initializer = format!(".items[0][0] = {{{initializer}}}");
        }
        source.push_str(&format!(
            "struct S100 value = {{{initializer}}};\nint main(void) {{ return 0; }}\n"
        ));
        let result = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || interpret(&source).map_err(|error| error.to_string()))
            .unwrap()
            .join()
            .unwrap();
        let error = result.expect_err("deep nested 2D fields must be rejected");
        assert!(
            error.contains("aggregate initializer nesting limit exceeded"),
            "{error}"
        );

        let mut positional = format!("{}0{}", "(".repeat(40), ")".repeat(40));
        for _ in 0..100 {
            positional = format!("{{{{{positional}}}}}");
        }
        let mut positional_source = String::from("struct S0 { char data; };\n");
        for index in 1..=100 {
            positional_source.push_str(&format!(
                "struct S{index} {{ struct S{} items[1][1]; }};\n",
                index - 1
            ));
        }
        positional_source.push_str(&format!(
            "struct S100 value = {{{positional}}};\nint main(void) {{ return 0; }}\n"
        ));
        let result = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(move || interpret(&positional_source).map_err(|error| error.to_string()))
            .unwrap()
            .join()
            .unwrap();
        let error = result
            .expect_err("nested positional initializers with grouped expressions must be rejected");
        assert!(
            error.contains("nesting limit") || error.contains("limit exceeded"),
            "{error}"
        );
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "typedef_aggregate_array_rejects_deep_nested_2d_fields_on_small_stack",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .env_remove("RUST_MIN_STACK")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn typedef_aggregate_array_bounds_owned_field_names() {
    let field_name = "f".repeat(4097);
    let source = format!(
        "struct Pair {{ int {field_name}; }}; typedef struct Pair Row[1]; int main(void) {{ if (0) {{ Row values[] = {{{{{{0}}}}}}; }} return 0; }}"
    );
    let error = interpret(&source)
        .expect_err("owned aggregate field names must have a bounded length")
        .to_string();
    assert!(error.contains("identifier exceeds 4096 bytes"), "{error}");
}

#[test]
fn typedef_aggregate_array_bounds_owned_type_identifier_lengths() {
    let type_name = "T".repeat(4097);
    let source = format!(
        "typedef struct {{ int value; }} {type_name}; {type_name} values[] = {{{{0}}}}; int main(void) {{ return 0; }}"
    );
    let error = interpret(&source)
        .expect_err("owned aggregate type identifiers must have a bounded length")
        .to_string();
    assert!(error.contains("identifier exceeds 4096 bytes"), "{error}");
}
