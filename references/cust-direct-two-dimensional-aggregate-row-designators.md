# Direct 2D aggregate row designators

Direct fixed two-dimensional `struct` and `union` arrays now accept C row
designators in declaration initializers:

```c
struct Pair values[3][2] = {
    [1] = {{5, 6}, {7, 8}},
    {{1, 2}, {3, 4}}
};
```

The parser reads the outer designator with the shared bounded integer
designator parser, requires `=`, and parses the existing nested row initializer.
It flattens each selected row to `row * columns + element_index`, then records
`next_row = row + 1` so following positional rows continue in C source order.
Existing nested element designators and zero-filled storage are unchanged.

Supported: outer row designators, positional continuation, nested element
designators, struct and union objects, and checked row bounds. Excluded in this
slice: chained `[row][column]` designators, aggregate row-pointer parameters or
returns, and dimensions above two. The next implementation should reuse the
flattened index path rather than introduce host addresses or new pointer owner
semantics.

Verification: focused interpreter regressions cover struct rows, union nested
designators, zero filling, and out-of-bounds rows. The registered
`direct_two_dimensional_aggregate_designators.c` fixture is checked by
`c_compat` and by a warning-free native C11 compiler oracle.

## Chained element designators

The same direct 2D aggregate initializer path now accepts `[row][column] = { ... }`.
The selected element is flattened to `row * columns + column`; row and column
bounds are checked independently, and a third designator dimension remains
rejected. Nested field designators and zero filling use the existing aggregate
initializer storage.

Positional continuation follows the C11 brace rules probed with a native oracle:
after an element designator, remaining elements in the selected row are filled,
then column zero of each later row. Explicit row or element designators reset
the continuation cursor. Aggregate row-pointer parameters/returns and dimensions
above two remain excluded. Focused interpreter regressions and the registered
warning-free native C11 fixture cover the supported and rejected shapes.
