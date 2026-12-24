use cust::interpret;

#[test]
fn block_extern_row_array_uses_lexical_binding() {
    let program = r#"
        int main(void) {
            char r = 0;
            if (r != 0) return 2;
            {
                extern char (*r[2])[3];
                return sizeof(r[0][0]) == 3 ? 0 : 1;
            }
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn block_extern_row_array_does_not_leak_into_later_function() {
    let program = r#"
        int f(void) {
            extern char (*r[2])[3];
            return sizeof(r);
        }
        int main(void) { return sizeof(r); }
    "#;
    assert!(interpret(program).is_err());
}

#[test]
fn block_extern_row_array_sizeof_needs_no_storage() {
    let program = r#"
        int main(void) {
            extern char (*r[2])[3];
            enum { N = sizeof(r) };
            return N == 16 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_array_member_sizeof_works_in_constant_expressions() {
    let program = r#"
        struct V { char (*r[2])[3]; };
        int main(void) {
            struct V v;
            struct V *p = &v;
            enum { A = sizeof(v.r), B = sizeof(p->r[0]) };
            return A == 16 && B == 8 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_array_sizeof_comma_uses_rhs_decay_in_both_contexts() {
    let constant_only = r#"
        char (*r[2])[3];
        int main(void) {
            enum { N = sizeof((0, r[0][0])) };
            return N == 8 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(constant_only), Ok(0));
    let runtime_only = r#"
        char (*r[2])[3];
        int main(void) {
            return sizeof((0, r[0][0])) == 8 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(runtime_only), Ok(0));
}

#[test]
fn row_array_sizeof_rejects_invalid_pointer_arithmetic() {
    let pointer_add = r#"
        int main(void) {
            char (*r[1])[3];
            return sizeof((r + r)[0][0]);
        }
    "#;
    assert!(interpret(pointer_add).is_err());
    let double_index = r#"
        int main(void) {
            char (*r[1])[3];
            return sizeof((r + 1.5)[0][0]);
        }
    "#;
    assert!(interpret(double_index).is_err());
    let comma_lhs = r#"
        int main(void) {
            char (*r[1])[3];
            return sizeof((r + r, r)[0][0]);
        }
    "#;
    assert!(interpret(comma_lhs).is_err());
}

#[test]
fn braced_member_initializer_resumes_at_outer_positional_field() {
    let program = r#"
        struct I { int x; };
        struct M { struct I i; int y; };
        struct O { struct M m; int z; };
        int main(void) {
            struct O o = { .m = { .i = { 1 } }, 9 };
            return o.z == 9 && o.m.y == 0 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn row_slot_designator_preserves_nested_initializer_frames() {
    let program = r#"
        struct I { char (*r[1])[3]; int tag; };
        struct M { struct I v; int tag; };
        struct O { struct M i[1]; int outer; };
        int main(void) {
            struct O o = { .i[0].v.r[0] = 0, 7, 9, 11 };
            return o.i[0].v.tag == 7 && o.i[0].tag == 9 && o.outer == 11 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_struct_array_element_initializer_clears_omitted_fields() {
    let program = r#"
        struct I { char (*r[1])[3]; int tag; };
        struct M { struct I v; int tag; };
        struct O { struct M i[1]; };
        int main(void) {
            char values[1][3] = {{1, 2, 3}};
            struct O o = { .i[0].v.r[0] = values, .i[0] = { .tag = 7 } };
            return o.i[0].v.r[0] == 0 && o.i[0].tag == 7 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}
