# Typedef-derived fixed 2D scalar aggregate fields

C declarator composition can turn a one-dimensional array alias into a
two-dimensional aggregate field:

```c
typedef int Row[2];
struct Sample { Row values[3]; }; /* int values[3][2] */
```

Cust now lowers the field suffix in `parse_aggregate_definition_body_after_keyword`
from `StructFieldType::Array(element, columns)` plus the outer length to the
existing `StructFieldType::Array2D(element, rows, columns)`. The parser does not
create a new storage representation or host-address path. Existing aggregate
initialization, deep-copy, field access, const, bounds, lifetime, row decay, and
non-evaluating `sizeof` machinery therefore remains shared with direct 2D fields.

Supported element types are Cust's fixed scalar `int`, `double`, `char`, and
`_Bool`. Supported shapes are fixed positive lengths in either the alias or the
field suffix. Excluded shapes remain deliberate errors: more than two
dimensions, arrays of aggregates, pointer arrays, and row-pointer arrays. In
particular, an already-2D alias followed by another field suffix and a
struct-array alias followed by a suffix must not reach `unreachable!()`.

Acceptance coverage includes all four scalar types, initialization and writes,
non-evaluating row `sizeof`, const field and const-pointee routes, dimension-
specific bounds, deeper-shape diagnostics, and a warning-free native C11 fixture
registered in `tests/c_compat.rs`.
