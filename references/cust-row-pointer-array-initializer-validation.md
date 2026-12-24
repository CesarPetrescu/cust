# Row-pointer-array initializer validation

Cust's bounded row-pointer-array initializer slice uses declaration
predeclaration before deferred constant validations. This is required for
self-`sizeof` initializers: validating before the new binding exists produces
spurious `undefined variable` errors. Install the binding/type metadata first,
then drain and validate deferred checks without evaluating the initializer.

Static pointer initializers accept bounded constant arithmetic and conditional
expressions. Reject runtime array/struct/field reads, dereference/subscript
reads, calls, assignments, side effects, and comma expressions at the validation
boundary. A conditional condition may use native-compatible constant numeric
double arithmetic; GCC and Clang were used only as external C11 oracle checks.

The regression layers are `tests/row_pointer_array_initializers.rs` and the
registered valid fixture `tests/fixtures/compat/valid/row_pointer_array_initializers.c`.
Use interpreter-owned pointer targets and deterministic Cust sizes; never use a
native compiler as Cust's runtime path.
