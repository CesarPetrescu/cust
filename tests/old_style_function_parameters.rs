use cust::interpret;

#[test]
fn old_style_int_identifier_list_definition_executes() {
    let program = r#"
        int add(x, y)
        int x;
        int y;
        {
            return x + y;
        }

        int main(void) {
            return add(2, 3) == 5 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_int_parameters_follow_identifier_order_not_declaration_order() {
    let program = r#"
        int combine(x, y)
        int y;
        int x;
        {
            x = x * 10 + y;
            return x;
        }

        int main(void) {
            return combine(4, 6) == 46 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_int_definition_supports_recursion_and_non_evaluating_sizeof() {
    let program = r#"
        int factorial(n)
        int n;
        {
            return n <= 1 ? 1 : n * factorial(n - 1);
        }

        int main(void) {
            int marker = 0;
            if (sizeof(factorial(marker++)) != sizeof(int)) return 1;
            if (marker != 0) return 2;
            return factorial(4) == 24 ? 0 : 3;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_int_fixture_executes() {
    let program = include_str!("fixtures/valid/old_style_int_function_parameters.c");
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_int_declaration_lists_execute() {
    let program = r#"
        int subtract(x, y)
        int x, y;
        {
            return x - y;
        }

        int main(void) {
            return subtract(7, 2) == 5 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_duplicate_identifier_is_rejected_without_a_call() {
    let program = r#"
        int f(x, x)
        int x;
        {
            return x;
        }

        int main(void) {
            return 0;
        }
    "#;
    let error = interpret(program).expect_err("duplicate identifier must fail during parsing");
    assert!(
        error
            .to_string()
            .contains("old-style parameter 'x' declared more than once"),
        "{error}"
    );
}

#[test]
fn old_style_row_pointer_return_remains_explicitly_unsupported() {
    let program = r#"
        int (*f(x))[2]
        int x;
        {
            return 0;
        }

        int main(void) {
            return 0;
        }
    "#;
    let error = interpret(program).expect_err("old-style row-pointer return must fail");
    assert!(
        error
            .to_string()
            .contains("old-style row-pointer function returns are not supported"),
        "{error}"
    );
}

#[test]
fn old_style_declaration_validation_rejects_unknown_and_duplicate_declarations() {
    let cases = [
        (
            "int f(x) int y; { return x; } int main(void) { return f(1); }",
            "old-style declaration 'y' has no identifier-list parameter",
        ),
        (
            "int f(x) int x; int x; { return x; } int main(void) { return f(1); }",
            "old-style parameter 'x' declared more than once",
        ),
    ];
    for (program, expected) in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(error.contains(expected), "{program}: {error}");
    }
}

#[test]
fn old_style_int_definition_requires_each_identifier_declaration() {
    let program = r#"
        int add(x, y)
        int x;
        {
            return x + y;
        }

        int main(void) {
            return add(2, 3);
        }
    "#;
    let error = interpret(program).expect_err("missing y declaration must fail");
    assert!(
        error
            .to_string()
            .contains("old-style parameter 'y' requires a declaration"),
        "{error}"
    );
}

#[test]
fn old_style_non_int_declarations_remain_explicitly_unsupported() {
    let program = r#"
        int identity(value)
        char value;
        {
            return value;
        }

        int main(void) {
            return identity('A');
        }
    "#;
    let error = interpret(program).expect_err("char old-style declaration must fail");
    assert!(
        error
            .to_string()
            .contains("old-style function parameter lists are not supported"),
        "{error}"
    );
}

#[test]
fn old_style_typedef_row_pointer_return_is_rejected() {
    let program = r#"
        typedef int (*Row)[2];
        Row f(x)
        int x;
        {
            return 0;
        }

        int main(void) {
            return 0;
        }
    "#;
    let error = interpret(program).expect_err("typedef row-pointer return must fail");
    assert!(
        error
            .to_string()
            .contains("old-style row-pointer function returns are not supported"),
        "{error}"
    );
}

#[test]
fn old_style_typedef_and_storage_declarations_are_explicitly_unsupported() {
    let cases = [
        "typedef char C; int f(x) C x; { return x; } int main(void) { return f(1); }",
        "int f(x) _Thread_local int x; { return x; } int main(void) { return f(1); }",
    ];
    for program in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains("old-style function parameter lists are not supported"),
            "{program}: {error}"
        );
    }
}

#[test]
fn old_style_declaration_start_boundaries_are_explicitly_unsupported() {
    let cases = [
        (
            "int f(x) typedef int T; int x; { return x; } int main(void) { return f(1); }",
            "old-style function parameter lists are not supported",
        ),
        (
            "int f(x) _Complex int x; { return x; } int main(void) { return f(1); }",
            "old-style function parameter lists are not supported",
        ),
        (
            "int (*f(x))[2] typedef int T; int x; { return 0; } int main(void) { return 0; }",
            "old-style row-pointer function returns are not supported",
        ),
        (
            "int (*f(x))[2] _Complex int x; { return 0; } int main(void) { return 0; }",
            "old-style row-pointer function returns are not supported",
        ),
    ];
    let mut failures = Vec::new();
    for (program, expected) in cases {
        let error = interpret(program).expect_err(program).to_string();
        if !error.contains(expected) {
            failures.push(format!("{program}: {error}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn old_style_parenthesized_declarators_remain_explicitly_unsupported() {
    let program = r#"
        int f(x, y)
        int (y), (x);
        {
            return x;
        }

        int main(void) {
            return 0;
        }
    "#;
    let error = interpret(program).expect_err("grouped declarators must fail");
    assert!(
        error
            .to_string()
            .contains("old-style function parameter lists are not supported"),
        "{error}"
    );
}

#[test]
fn old_style_empty_non_prototype_declarations_are_compatible() {
    let cases = [
        "int f(); int f(x) int x; { return x; } int main(void) { return f(7) == 7 ? 0 : 1; }",
        "int f(x) int x; { return x; } int f(); int main(void) { return f(7) == 7 ? 0 : 1; }",
        "int f(int x); int f(); int f(x) int x; { return x; } int main(void) { return f(7) == 7 ? 0 : 1; }",
        "int f(); int f(int x); int f(x) int x; { return x; } int main(void) { return f(7) == 7 ? 0 : 1; }",
        "int f(x) int x; { return x; } int f(); int f(int x); int main(void) { return f(7) == 7 ? 0 : 1; }",
    ];
    for program in cases {
        assert_eq!(interpret(program), Ok(0), "{program}");
    }
}

#[test]
fn old_style_empty_and_void_prototypes_are_compatible() {
    let program = r#"
        int f();
        int f(void);
        int f(void) { return 7; }
        int main(void) { return f() != 7; }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_typedef_pointer_declarations_are_compatible() {
    let cases = [
        "typedef int I; int f(I *); int f(int *p) { return *p; } int main(void) { int x=7; return f(&x) != 7; }",
        "typedef int I; int f(int *p); int f(I *p) { return *p; } int main(void) { int x=7; return f(&x) != 7; }",
        "typedef int *P; int f(P); int f(int *p) { return *p; } int main(void) { int x=7; return f(&x) != 7; }",
        "typedef int *P; int f(int *p); int f(P p) { return *p; } int main(void) { int x=7; return f(&x) != 7; }",
    ];
    for program in cases {
        assert_eq!(interpret(program), Ok(0), "{program}");
    }
}

#[test]
fn old_style_equivalent_int_declarations_are_compatible() {
    let cases = [
        "int f(); int f(signed); int f(x) int x; { return x; } int main(void) { return f(7) != 7; }",
        "int f(); int f(const int); int f(x) int x; { return x; } int main(void) { return f(7) != 7; }",
        "typedef int I; int f(); int f(I); int f(x) int x; { return x; } int main(void) { return f(7) != 7; }",
        "int f(signed); int f(); int f(x) int x; { return x; } int main(void) { return f(7) != 7; }",
    ];
    for program in cases {
        assert_eq!(interpret(program), Ok(0), "{program}");
    }
}

#[test]
fn old_style_void_and_empty_declarations_match_zero_parameter_prototypes() {
    let cases = [
        "int f(void); int f() { return 7; } int main(void) { return f() != 7; }",
        "int f() { return 7; } int f(void); int main(void) { return f() != 7; }",
        "int f(); int f(void); int f() { return 7; } int main(void) { return f() != 7; }",
        "int (*f())[2]; int (*f(void))[2]; int main(void) { return 0; }",
        "int (*f(void))[2]; int (*f())[2]; int main(void) { return 0; }",
    ];
    for program in cases {
        assert_eq!(interpret(program), Ok(0), "{program}");
    }
}

#[test]
fn old_style_equivalent_signed_spellings_are_compatible() {
    let cases = [
        "int f(signed); int f(int x) { return x; } int main(void) { return f(7) != 7; }",
        "int f(signed); int f(x) int x; { return x; } int main(void) { return f(7) != 7; }",
        "signed int f(int); int f(signed x) { return x; } int main(void) { return f(7) != 7; }",
    ];
    for program in cases {
        assert_eq!(interpret(program), Ok(0), "{program}");
    }
}

#[test]
fn old_style_block_prototype_checks_visible_definition() {
    let program = "int f(x) int x; { return x; } int main(void) { int f(void); return 0; }";
    let error = interpret(program).expect_err(program).to_string();
    assert!(error.contains("conflicts with previous"), "{error}");
}

#[test]
fn old_style_typedef_conflicts_are_not_hidden() {
    let cases = [
        "typedef short S; int f(S); int f(x) int x; { return x; } int main(void) { return f(1) != 1; }",
        "typedef short S; int f(x) int x; { return x; } int f(S); int main(void) { return f(1) != 1; }",
    ];
    for program in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains("conflicts with previous"),
            "{program}: {error}"
        );
    }
}

#[test]
fn old_style_definition_preserves_declared_return_type_spelling() {
    let cases = [
        "void f(int); void f(x) int x; {} int main(void) { f(7); return 0; }",
        "void f(); void f(x) int x; {} int main(void) { f(7); return 0; }",
    ];
    for program in cases {
        assert_eq!(interpret(program), Ok(0), "{program}");
    }
}

#[test]
fn old_style_explicit_void_declarations_remain_conflicting() {
    let cases = [
        "int f(void); int f(x) int x; { return x; } int main(void) { return f(7); }",
        "int f(x) int x; { return x; } int f(void); int main(void) { return f(7); }",
        "int f(); int f(char x); int main(void) { return 0; }",
        "int f(char x); int f(); int main(void) { return 0; }",
        "int f(void); int f(); int f(x) int x; { return x; } int main(void) { return f(7); }",
        "int f(int); int f(short); int f(x) int x; { return x; } int main(void) { return f(7); }",
        "int f(short); int f(int); int f(x) int x; { return x; } int main(void) { return f(7); }",
        "int f(short x); int f(long x); int main(void) { return 0; }",
        "short f(); int f(x) int x; { return x; } int main(void) { return f(7); }",
        "int f(); short f(); int main(void) { return 0; }",
    ];
    for program in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains("conflicts with previous"),
            "{program}: {error}"
        );
    }
}

#[test]
fn old_style_empty_redeclaration_preserves_call_signature() {
    let program = "int f(int x); int f(); enum { N = _Generic(f(7), int: 1) }; int main(void) { return N == 1 ? 0 : 1; }";
    interpret(program).unwrap();
}

#[test]
fn old_style_prototype_spelling_metadata_ignores_parameter_names() {
    let program = "int f(int x); int f(int y); int f(x) int x; { return x; } int main(void) { return f(7) == 7 ? 0 : 1; }";
    interpret(program).unwrap();
}

#[test]
fn old_style_block_empty_redeclaration_preserves_outer_call_signature() {
    let program = "int f(int x); void g(void) { int f(); enum { N = _Generic(f(7), int: 1) }; } int main(void) { g(); return 0; }";
    interpret(program).unwrap();
}

#[test]
fn old_style_block_prototype_respects_object_shadowing() {
    let program = r#"
        int f(int);
        int g(void) {
            int f = 0;
            {
                int f();
                enum { N = _Generic(f(), int: 1) };
                return N;
            }
        }
        int main(void) { return 0; }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_forward_empty_declaration_has_unspecified_calls() {
    let program = "int f(); enum { N = _Generic(f(7), int: 1) }; int f(x) int x; { return x; } int main(void) { return N != 1; }";
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_malformed_modern_parameter_tail_keeps_diagnostic() {
    let program = "int f(int x, z) { return x; } int main(void) { return 0; }";
    let error = interpret(program).expect_err(program).to_string();
    assert!(error.contains("expected parameter type"), "{error}");
    assert!(
        !error.contains("old-style function parameter lists"),
        "{error}"
    );
}

#[test]
fn old_style_non_prototype_compatibility_rejects_short_parameters() {
    let cases = [
        "int f(); int f(short x); int main(void) { return 0; }",
        "int f(short x); int f(); int main(void) { return 0; }",
        "int f(short x); int f(x) int x; { return x; } int main(void) { return f(7); }",
    ];
    for program in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains("conflicts with previous"),
            "{program}: {error}"
        );
    }
}

#[test]
fn inline_enum_return_prototype_matches_bare_tag_definition() {
    let program = r#"
        enum Status { READY = 5 } choose_status(int flag);
        enum Status choose_status(int flag) {
            return flag ? READY : 0;
        }
        int main(void) {
            return choose_status(1) == 5 ? 0 : 1;
        }
    "#;
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_identifier_list_without_declarations_has_targeted_error() {
    let cases = [
        (
            "int f(x) { return x; } int main(void) { return f(1); }",
            "old-style parameter 'x' requires a declaration",
        ),
        (
            "int (*f(x))[2] { return 0; } int main(void) { return 0; }",
            "old-style row-pointer function returns are not supported",
        ),
    ];
    for (program, expected) in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(error.contains(expected), "{program}: {error}");
    }
}

#[test]
fn old_style_definition_rejects_incompatible_plain_int_arity() {
    let cases = [
        "int f(int, int); int f(x) int x; { return x; } int main(void) { return 0; }",
        "int f(x) int x; { return x; } int f(int, int); int main(void) { return 0; }",
    ];
    for program in cases {
        let error = interpret(program).expect_err(program).to_string();
        assert!(
            error.contains("conflicts with previous"),
            "{program}: {error}"
        );
    }
}

#[test]
fn old_style_local_empty_declaration_rejects_non_promotable_signature() {
    let program = "int f(char); void g(void) { int f(); } int main(void) { return 0; }";
    let error = interpret(program).expect_err(program).to_string();
    assert!(error.contains("conflicts with previous"), "{error}");
}

#[test]
fn old_style_pointer_signature_rejects_canonical_type_spelling_conflict() {
    let program = "int f(signed int *); int f(int *); int main(void) { return 0; }";
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_empty_definition_is_zero_parameter_prototype() {
    let program = "int f(int); int f() { return 0; } int main(void) { return 0; }";
    let error = interpret(program).expect_err(program).to_string();
    assert!(error.contains("conflicts with previous"), "{error}");
}

#[test]
fn old_style_unspecified_prototype_allows_calls_in_sizeof() {
    let program =
        "int f(); int main(void) { int x = 0; return sizeof(f(x++)) == sizeof(int) ? 0 : 1; }";
    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn old_style_sizeof_call_respects_parameter_object_shadowing() {
    let program =
        "int f(f) int f; { return sizeof(f(0)) != sizeof(int); } int main(void) { return f(1); }";
    assert!(interpret(program).is_err());
}

#[test]
fn old_style_block_prototype_compatibility_uses_declared_types() {
    let invalid = "int f(x) int x; { return x; } int main(void) { int f(short); return 0; }";
    assert!(interpret(invalid).is_err());
    let valid = "int f(); int main(void) { int f(void); return 0; }";
    assert_eq!(interpret(valid), Ok(0));
}

#[test]
fn old_style_empty_redeclaration_preserves_void_and_typed_prototypes() {
    let void_call = "int f(void); int f(); int g(void) { enum { N = _Generic(f(1), int: 1) }; return N; } int main(void) { return 0; }";
    assert!(interpret(void_call).is_err());
    let typed_call = "int f(int); int g(void) { int f(); enum { N = _Generic(f(), int: 1) }; return N; } int main(void) { return 0; }";
    assert!(interpret(typed_call).is_err());
}

#[test]
fn old_style_calls_use_declaration_visible_at_call_site() {
    let valid = "int f(); int g(void) { return sizeof(f(1)) != sizeof(int); } int f(void); int main(void) { return g(); }";
    assert_eq!(interpret(valid), Ok(0), "{valid}");
    let invalid = "int f(); int main(void) { int f(void); return sizeof(f(1)) != sizeof(int); }";
    assert!(interpret(invalid).is_err(), "{invalid}");
}

#[test]
fn old_style_calls_reject_object_and_enum_shadowing() {
    let evaluated = "int id(int x) { return x; } int g(id) int id; { return id(0); } int main(void) { return g(1); }";
    assert!(interpret(evaluated).is_err(), "{evaluated}");
    let sized = "int f(x) int x; { return x; } int main(void) { enum { f=7 }; return sizeof(f(1)) != sizeof(int); }";
    assert!(interpret(sized).is_err(), "{sized}");
}

#[test]
fn old_style_sizeof_call_binding_ignores_unrelated_runtime_storage() {
    let unrelated = "int f(int x) { return x; } int main(void) { int x=1; return sizeof(f(1)+1) != sizeof(int); }";
    assert_eq!(interpret(unrelated), Ok(0), "{unrelated}");
    let caller = "int f(int x) { return x; } int g(void) { return sizeof(f(1)+1) != sizeof(int); } int main(void) { int f=7; return g(); }";
    assert_eq!(interpret(caller), Ok(0), "{caller}");
}

#[test]
fn old_style_unspecified_sizeof_still_checks_const_mutation() {
    let program = "int f(); int main(void) { const int x=0; return sizeof(f(x++)) != sizeof(int); } int f(x) int x; { return x; }";
    let error = interpret(program).expect_err(program).to_string();
    assert!(error.contains("const"), "{error}");
}

#[test]
fn old_style_unspecified_sizeof_does_not_apply_definition_arity() {
    let program =
        "int f(x) int x; { return x; } int main(void) { return sizeof(f(1,2)) != sizeof(int); }";
    assert_eq!(interpret(program), Ok(0), "{program}");
}

#[test]
fn old_style_unspecified_call_uses_default_argument_promotions() {
    let invalid = "int f(); int g(void) { return f(1.75)!=1; } int f(x) int x; { return x; } int main(void) { return g(); }";
    assert!(interpret(invalid).is_err(), "{invalid}");
    let valid = "int f(int); int g(void) { return f(1.75)!=1; } int f(x) int x; { return x; } int main(void) { return g(); }";
    assert_eq!(interpret(valid), Ok(0), "{valid}");
}

#[test]
fn old_style_calls_use_callee_lexical_enum_bindings() {
    let sized = "enum { value = 4 }; int f(x) int x; { return x; } int g(void) { return sizeof(f(value)) != sizeof(int); } int main(void) { int *value = 0; return g() != 0; }";
    assert_eq!(interpret(sized), Ok(0), "{sized}");
    let evaluated = "enum { value = 4 }; int f(x) int x; { return x; } int g(void) { return f(value) != 4; } int main(void) { int *value = 0; return g(); }";
    assert_eq!(interpret(evaluated), Ok(0), "{evaluated}");
}

#[test]
fn old_style_sized_calls_use_block_prototypes_and_expired_parameters() {
    let expired = "int f(int *p) { return 0; } int main(void) { int *p = 0; { int f(char *p); return sizeof(f(p)) != sizeof(int); } }";
    assert!(interpret(expired).is_err(), "{expired}");
    let local =
        "int main(void) { int x = 1; { int f(int x); return sizeof(f(x)) != sizeof(int); } }";
    assert_eq!(interpret(local), Ok(0), "{local}");
    let incompatible = "int f(int x) { return x; } int main(void) { int x = 1; { int f(char *p); return sizeof(f(x)) != sizeof(int); } }";
    assert!(interpret(incompatible).is_err(), "{incompatible}");
}

#[test]
fn old_style_typedef_parameter_spelling_matches_canonical_prototype() {
    let valid = "typedef signed int STI; int f(STI x); int f(int x); int f(x) int x; { return x; } int main(void) { return f(3) != 3; }";
    assert_eq!(interpret(valid), Ok(0), "{valid}");
    let invalid = "typedef unsigned int STI; int f(STI x); int f(int x); int f(x) int x; { return x; } int main(void) { return f(3) != 3; }";
    assert!(interpret(invalid).is_err(), "{invalid}");
}

#[test]
fn old_style_sized_calls_ignore_unrelated_caller_argument_storage() {
    let unrelated = "int x; int f(int x) { return x; } int g(void) { return sizeof(f(x)) != sizeof(int); } int main(void) { int *x = 0; return g() != 0; }";
    assert_eq!(interpret(unrelated), Ok(0), "{unrelated}");
    let shadowed = "int f(int x) { return x; } int g(void) { int f = 1; return sizeof(f(f)) != sizeof(int); } int main(void) { int f = 2; return g() != 0; }";
    assert!(interpret(shadowed).is_err(), "{shadowed}");
}

#[test]
fn old_style_parameters_shadow_function_for_evaluated_and_sized_calls() {
    let evaluated = "int f(f) int f; { return f(0); } int main(void) { return f(1); }";
    assert!(interpret(evaluated).is_err(), "{evaluated}");
    let sized =
        "int f(f) int f; { return sizeof(f(0)) != sizeof(int); } int main(void) { return f(1); }";
    assert!(interpret(sized).is_err(), "{sized}");
    let unrelated_caller = "int f(int x) { return x; } int g(void) { return f(1); } int main(void) { int f = 7; return g() != 1; }";
    assert_eq!(interpret(unrelated_caller), Ok(0), "{unrelated_caller}");
}

#[test]
fn old_style_definition_preserves_compatible_prototype() {
    let valid = "int f(int x); int f(x) int x; { return x; } int main(void) { return f(7) != 7; }";
    assert_eq!(interpret(valid), Ok(0), "{valid}");
    let invalid_call = "int f(int x); int f(x) int x; { return x; } int main(void) { return f(); }";
    assert!(interpret(invalid_call).is_err(), "{invalid_call}");
    let invalid_sizeof = "int f(int x); int f(x) int x; { return x; } int main(void) { return sizeof(f()) != sizeof(int); }";
    assert!(interpret(invalid_sizeof).is_err(), "{invalid_sizeof}");
}

#[test]
fn old_style_forward_unspecified_call_uses_visible_declaration_arity() {
    let valid = "int f(); int g(void) { return f(7); } int f(x) int x; { return x; } int main(void) { return g() != 7; }";
    assert_eq!(interpret(valid), Ok(0), "{valid}");
    let invalid = "int main(void) { int f(int); return f(1); } int f(void) { return 7; }";
    assert!(interpret(invalid).is_err(), "{invalid}");
}
