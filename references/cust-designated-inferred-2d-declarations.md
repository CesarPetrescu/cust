# Designator-driven inferred 2D scalar declarations

Cust now infers the outer row count for direct `T values[][C]` declarations and
scalar row typedef objects such as `typedef int Row[2]; Row values[]` when the
nested initializer uses row designators. The supported slice covers `int`,
`char`, `_Bool`, and `double`, file/block/static/`for` declarations, declaration
lists, fixed outer dimensions, row decay, const checks, and non-evaluating
`sizeof`. Higher dimensions and aggregate row typedefs remain excluded.

Each outer initializer is retained as `{ index, values }` rather than as a
positional vector. The inferred length is the maximum selected row index plus
one. Positional entries continue at `selected_index + 1`; skipped rows remain
zero-filled. Repeated row designators replace the selected row in source order,
and repeated whole aggregate-field initializers clear the previous field value
before applying the replacement. Initializer expressions are still evaluated
once in source order.

Row indexes use the existing integer-constant/designator parser and checked
allocation paths. Oversized indexes produce overflow or storage-size
diagnostics rather than panics. Zero-filled 2D storage is capped at 1,048,576
`i64` elements (8 MiB) so overcommit cannot turn a large designator into an OOM
kill during allocation. The initializer parser also accounts for integer-constant
and mixed-expression depth: deeply nested `sizeof` expressions in row designators
are rejected before host-stack exhaustion. The small-stack regression covers
direct, row-typedef, and fixed-2D-typedef routes.

Verification uses focused interpreter tests plus a registered native C11
fixture compiled with `-std=c11 -Wall -Wextra -Werror`; native executables and
Cust both return zero for the fixture.
