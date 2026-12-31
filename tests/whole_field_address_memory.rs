use cust::interpret;

#[test]
fn whole_aggregate_field_address_supports_memset() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { char values[2][3]; };
        int main(void) {
            struct Holder holder = {{{{0}}}};
            if (memset(&holder.values, 65, sizeof(holder.values)) != &holder.values) return 1;
            return holder.values[1][2] == 65 ? 0 : 2;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_aggregate_field_address_sizeof_preserves_non_evaluation() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        int marker;
        int mark(void) { marker += 1; return 0; }
        struct Holder { char values[2][3]; };
        int main(void) {
            struct Holder holder = {{{{65}}}};
            marker = 0;
            if (sizeof(memset(&holder.values, mark(), mark())) != sizeof(void *)) return 1;
            return marker != 0 || holder.values[0][0] != 65 || holder.values[1][2] != 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_aggregate_field_address_supports_all_intrinsics() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        void *memcpy(void *, const void *, unsigned long int);
        void *memmove(void *, const void *, unsigned long int);
        int memcmp(const void *, const void *, unsigned long int);
        void *memchr(const void *, int, unsigned long int);
        struct Holder { char source[2][2]; char copied[2][2]; char moved[2][2]; char compared[2][2]; };
        int main(void) {
            struct Holder holder = {{{1, 2}, {3, 4}}, {{0}}, {{0}}, {{1, 2}, {3, 4}}};
            (void)memset(&holder.copied, 0, sizeof(holder.copied));
            if (holder.copied[0][0] != 0 || holder.copied[1][1] != 0) return 1;
            if (memcpy(&holder.copied, &holder.source, sizeof(holder.source)) != &holder.copied) return 2;
            if (holder.copied[0][1] != 2 || holder.copied[1][0] != 3) return 3;
            if (memmove(&holder.moved, &holder.source, sizeof(holder.source)) != &holder.moved) return 4;
            if (holder.moved[0][1] != 2 || holder.moved[1][0] != 3) return 5;
            if (memcmp(&holder.compared, &holder.source, sizeof(holder.source)) != 0) return 6;
            void *found = memchr(&holder.source, 2, sizeof(holder.source));
            if (found == 0) return 7;
            return 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_aggregate_field_address_supports_scalar_field_types() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Chars { char values[2][2]; };
        struct Bools { _Bool values[2][2]; };
        struct Ints { int values[2][2]; };
        struct Doubles { double values[2][2]; };
        int main(void) {
            struct Chars chars = {{{{1}}}};
            struct Bools bools = {{{{1}}}};
            struct Ints ints = {{{{1}}}};
            struct Doubles doubles = {{{{1.0}}}};
            (void)memset(&chars.values, 0, sizeof(chars.values));
            (void)memset(&bools.values, 0, sizeof(bools.values));
            (void)memset(&ints.values, 0, sizeof(ints.values));
            (void)memset(&doubles.values, 0, sizeof(doubles.values));
            return chars.values[1][1] == 0 && bools.values[1][1] == 0 && ints.values[1][1] == 0 && doubles.values[1][1] == 0.0 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_aggregate_field_address_tracks_struct_array_element_owner() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { char values[2][2]; };
        int main(void) {
            struct Holder holders[2] = {{{{0}}}};
            (void)memset(&holders[1].values, 65, sizeof(holders[1].values));
            return holders[0].values[0][0] == 0 && holders[1].values[1][1] == 65 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_aggregate_field_address_sizeof_rejects_overcount() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { char values[2][2]; };
        int main(void) {
            struct Holder holder = {{{{0}}}};
            return sizeof(memset(&holder.values, 0, sizeof(holder.values) + 1));
        }
    "#;
    let error = interpret(program)
        .expect_err("whole-field overcount must be rejected")
        .to_string();
    assert!(
        error.contains("requires 5 bytes, but only 4 bytes are available"),
        "{error}"
    );
}

#[test]
fn whole_aggregate_field_address_rejects_const_destination() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { const char values[2][2]; };
        int main(void) {
            struct Holder holder = {{{{0}}}};
            (void)memset(&holder.values, 0, sizeof(holder.values));
            return 0;
        }
    "#;
    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "cannot discard const qualifier from pointer target"
    );
}

#[test]
fn whole_aggregate_field_address_supports_nested_fields() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Inner { char values[2][2]; };
        struct Outer { struct Inner inner; };
        int main(void) {
            struct Outer outer = {{{{0}}}};
            (void)memset(&outer.inner.values, 65, sizeof(outer.inner.values));
            return outer.inner.values[1][1] == 65 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_aggregate_field_address_rejects_element_out_of_bounds() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { char values[2][2]; };
        int main(void) {
            struct Holder holders[2] = {{{{0}}}};
            (void)memset(&holders[2].values, 0, sizeof(holders[2].values));
            return 0;
        }
    "#;
    assert!(interpret(program).is_err());
}

#[test]
fn whole_aggregate_field_address_rejects_union_backed_storage() {
    let runtime = r#"
        void *memset(void *, int, unsigned long int);
        union Holder { char values[2][2]; };
        int main(void) {
            union Holder holder = {{{{0}}}};
            (void)memset(&holder.values, 0, sizeof(holder.values));
            return 0;
        }
    "#;
    assert!(interpret(runtime).is_err());

    let sizeof = r#"
        void *memset(void *, int, unsigned long int);
        union Holder { char values[2][2]; };
        int main(void) {
            union Holder holder = {{{{0}}}};
            return sizeof(memset(&holder.values, 0, sizeof(holder.values)));
        }
    "#;
    assert!(interpret(sizeof).is_err());
}

#[test]
fn whole_aggregate_field_address_supports_constant_expression_element_index() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { char values[2][2]; };
        int main(void) {
            struct Holder holders[2] = {{{{0}}}};
            (void)memset(&holders[1 - 0].values, 65, sizeof(holders[1 - 0].values));
            return holders[0].values[0][0] == 0 && holders[1].values[1][1] == 65 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_aggregate_field_address_supports_integer_constant_expression_element_indexes() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { char values[2][2]; };
        int main(void) {
            struct Holder holders[2] = {{{{0}}}};
            enum { index = 1 };
            (void)memset(&holders[index].values, 65, sizeof(holders[index].values));
            (void)memset(&holders[!0].values, 66, sizeof(holders[!0].values));
            return holders[0].values[0][0] == 0 && holders[1].values[1][1] == 66 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn whole_aggregate_field_address_rejects_enum_shadowed_destination() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        struct Holder { char values[2][2]; };
        int main(void) {
            struct Holder holder = {{{{0}}}};
            {
                enum { holder = 0 };
                (void)memset(&holder.values, 65, 4);
            }
            return 0;
        }
    "#;
    assert!(interpret(program).is_err());
}

#[test]
fn whole_aggregate_field_address_supports_chained_memory_calls() {
    let program = r#"
        void *memset(void *, int, unsigned long int);
        void *memchr(const void *, int, unsigned long int);
        struct Holder { char values[2][2]; };
        int main(void) {
            struct Holder holder = {{{{0}}}};
            void *found = memchr(memset(&holder.values, 65, sizeof(holder.values)), 65, sizeof(holder.values));
            return found == 0 ? 1 : 0;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}
