# Direct aggregate fixed-array typedef row-pointer declaration lists

For `typedef struct Pair Row[2];`, direct declarator lists such as
`Row *first = values, *second = first + 1;` are supported for file, automatic,
and static objects. The first declarator and each later `*name` entry lower to
the existing `Stmt::PointerDecl` with `row_columns`; the generic declaration-list
tail handles source-order initializers and per-declarator metadata. No host
addresses or additional pointer representation are introduced.

The supported contract preserves row width, owner/path identity, bounds,
pointee constness, pointer-slot constness, static storage duration, and
non-evaluating type queries. Explicit deeper derivatives (`Row *first, **second`),
alias arrays, and higher dimensions remain rejected or outside the subset.

The compatibility fixture also exposed and fixed a non-evaluating correctness
bug: `sizeof(*row)` and `sizeof(*(row + n))` for direct aggregate row-pointer
objects must return the complete row size, not one struct element. The runtime
row-width metadata is combined with the pointee struct type for this calculation.
Existing non-evaluating pointer-arithmetic validation remains in force, so
`sizeof(*(row + other))` and `sizeof(*(row + 1.5))` are rejected without running
the expression. Focused coverage is in
`tests/typedef_aggregate_row_pointer_objects.rs`; the warning-free native C11/Cust
oracle fixture is
`tests/fixtures/compat/valid/direct_aggregate_fixed_array_typedef_row_pointer_lists.c`.
