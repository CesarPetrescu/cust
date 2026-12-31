use cust::interpret;

#[test]
fn static_memory_call_accepts_declaration_only_array_operand() {
    let source = r#"
void *memset(void *, int, unsigned long int);
char buf[4];
static int n = sizeof(memset(buf, 0, 4));
int main(void) {
    return n == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn memory_count_call_does_not_restart_function_analysis() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int f(void) {
    char a[4];
    return sizeof(memset(a, 0, f()));
}
int main(void) {
    return f() == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn memory_pointer_conditional_rejects_incompatible_branches() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char buf[4];
    return sizeof(memset(1 ? buf : 5, 0, 1));
}
"#;
    assert!(interpret(source).is_err());
}

#[test]
fn memory_count_preserves_double_remainder_rejection() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char buf[4];
    return sizeof(memset(buf, 0, 1.0 % 1));
}
"#;
    assert!(interpret(source).is_err());
}

#[test]
fn memory_count_checks_selected_whole_array_bounds() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    char dst[2][2];
    char src[2][3];
    return sizeof(memcpy(1 ? &dst : &dst, &src, 5));
}
"#;
    let error = interpret(source).unwrap_err().to_string();
    assert!(
        error.contains("requires 5 bytes"),
        "unexpected error: {error}"
    );
}

#[test]
fn memory_count_allows_void_comma_discard() {
    let source = r#"
void *memset(void *, int, unsigned long int);
int main(void) {
    char buf[4];
    return sizeof(memset(buf, 0, ((void)0, 4))) == sizeof(void *) ? 0 : 1;
}
"#;
    assert_eq!(interpret(source), Ok(0));
}

#[test]
fn memory_generic_selection_rejects_one_dimensional_array_address() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    char dst[4];
    char src[6];
    return sizeof(memcpy(_Generic(0, int: &dst), src, 1));
}
"#;
    let error = interpret(source).unwrap_err().to_string();
    assert!(
        error.contains("array 'dst' requires indexed address-of"),
        "unexpected error: {error}"
    );
}

#[test]
fn memory_assignment_result_rejects_one_dimensional_array_address() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    void *p;
    char dst[4];
    char src[4];
    return sizeof(memcpy((p = &dst), src, 1));
}
"#;
    let error = interpret(source).unwrap_err().to_string();
    assert!(
        error.contains("array 'dst' requires indexed address-of"),
        "unexpected error: {error}"
    );
}

#[test]
fn memory_declaration_alias_discard_rejects_one_dimensional_array_address() {
    let source = r#"
void *memcpy(void *, const void *, unsigned long int);
int main(void) {
    char dst[4];
    char src[4];
    void *p = &dst;
    return sizeof(memcpy((0, p), src, 1));
}
"#;
    let error = interpret(source).unwrap_err().to_string();
    assert!(
        error.contains("array 'dst' requires indexed address-of"),
        "unexpected error: {error}"
    );
}
