# Non-evaluating constant counts for bounded memory row pointers

## Decision

Evaluated bounded-memory calls reject constant counts that exceed the selected
row's byte capacity, but the corresponding `sizeof(call)` path accepted them.
The non-evaluating path now applies the existing count limit and row-local range
check when the count is provable from AST/metadata and the pointer is an explicit
nonzero `Array2DRow` selection.

The constant folder is metadata/syntax based; it does not evaluate calls,
indexes, assignments, increments, or other side effects. Unknown counts retain
the previous behavior. One-dimensional pointers and row-zero/whole-object decay
remain on their established paths, including existing supported `sizeof` cases
for row variables initialized from a whole 2D field.

Covered call sites and diagnostic roles:

- `memset`: destination, operation `fill`.
- `memcpy` and `memmove`: destination and source, operation `copy`.
- `memcmp`: both inputs, operation `comparison`.
- `memchr`: input, operation `search`.

The implementation reuses `validate_memory_operation_count`, the existing
row-to-flat-storage conversion, and `validate_memory_range`; it does not introduce
a second range model or evaluate runtime values.

## Verification

`tests/scalar_2d_row_memory.rs` covers saved direct and aggregate-field rows for
`int`, `char`, `_Bool`, and `double`, all memory-call operand roles, side-effecting
counts, and one-dimensional exclusion. Existing whole-field and bounded-memory
interpreter tests remain the compatibility gate for row-zero behavior. The final
canonical gate also passes formatting, strict Clippy, complete Cargo tests, and
both Docker commands.
