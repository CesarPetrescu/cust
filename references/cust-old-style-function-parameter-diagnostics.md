# Old-style function parameters

2027-01-01 bounded plain-`int` slice.

Cust supports nonempty old-style identifier lists only with plain, unparenthesized
`int` declarations, including comma-separated declaration lists:

```c
int add(x, y)
int x, y;
{
    return x + y;
}
```

Parameters bind in identifier-list order, independently of declaration order.
Recursion and non-evaluating `sizeof` calls are supported. Duplicate or unknown
declarations and missing declarations are diagnosed. Other declaration types,
storage classes, grouped declarators, and explicit or typedef-derived row-pointer
returns remain excluded.

The lookahead recognizes declaration-specifier starts including `typedef`,
`_Complex`, and the other declaration keywords. An identifier list immediately
followed by a body reports the missing declaration; row-pointer returns retain
their dedicated unsupported diagnostic. Empty `()` declarations are distinguished
from explicit `(void)` prototypes. Compatibility metadata records exact plain-`int` source spellings rather than
Cust's lowered `CType::Int` alone, so `short` and other non-plain spellings do
not become falsely compatible. Empty redeclarations preserve an existing typed
call signature and avoid rescanning nonempty parameter lists. Conflicts for
`char`, other types, and `void` remain errors.

The old-style fixture is interpreter-only. Clang's required `-Werror` flags reject
identifier-list definitions (`-Wdeprecated-non-prototype`) and side effects in
`sizeof` (`-Wunevaluated-expression`); do not register that fixture in the
compiler-neutral `c_compat` list or weaken the shared warning flags.

Focused verification:

```bash
cargo test --test old_style_function_parameters -- --nocapture
cargo test --test interpreter old_style -- --nocapture
cargo test --test interpreter reports_missing_parameter_types_before_parameter_names -- --nocapture
cargo test --test c_compat -- --nocapture
```
