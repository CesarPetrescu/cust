# Cust static row-pointer initializer storage metadata

## Boundary

Static direct scalar row pointers (`int (*row)[C]`) require constant initializers;
an automatic array owner is not a constant expression and produces
`static pointer initializer requires a constant expression`. Row-pointer arrays
and typedef-backed aggregate row pointers retain
`static pointer initializer requires static storage duration` when their owner
is automatic.

## Implementation pattern

The declaration-only function-body walk records `declared_type` and a separate
`metadata_static_storage` flag for automatic and static declarations. It does
not evaluate expressions or change runtime static-local ID tables. Validation
uses explicit modes so direct scalar row pointers, row-pointer arrays, and
existing aggregate outputs keep their distinct diagnostics.

Cover file-static, local-static, and declarations in skipped branches, plus
valid static owners and non-evaluated `sizeof` expressions. Native C11 compilers
are compatibility oracles only; Cust remains the runtime.
