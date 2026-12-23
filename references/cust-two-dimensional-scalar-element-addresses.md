# Fixed 2D scalar element addresses

Cust supports addresses of individual elements in fixed two-dimensional scalar
arrays for the existing `int`, `double`, `char`, and `_Bool` element types.
Examples include `&values[row][column]`, addresses of fixed 2D fields such as
`&table.values[row][column]`, and addresses through direct, embedded-element,
and pointer-field row views such as `&view.rows[row][column]`,
`&views.items[0].rows[row][column]`, and `&view_pointer->rows[row][column]`.

## Implementation boundary

The parser lowers each selected scalar address to the existing checked row
base followed by column addition: `Array2DGet` becomes `ArrayGet(row) + column`,
and `StructArray2DGet` becomes the corresponding direct, embedded-element, or
struct-pointer row-field access plus `column`. This reuses existing row-width,
owner/path, const, bounds, and lifetime metadata; it does not add a pointer
storage variant, host addresses, pointer arrays, or general multi-level pointer
support.

Both indexes are evaluated once at runtime. In non-evaluating `sizeof` contexts
neither index nor a pointer operand is evaluated. Existing checks reject const
writes, row and column bounds violations, and expired owners. Whole-row addresses,
recursive derivatives, pointer arrays, and arbitrary multidimensional objects
remain outside this slice. Existing union-backed fixed 2D scalar fields retain
their supported storage behavior.

## Verification

Focused interpreter regressions cover direct and field writes, all scalar
types, direct/embedded/arrow routes, one-time evaluation, non-evaluation, const,
row/column bounds, expired owners, reversed row subscripts, and invalid-rank
rejection. The registered native C11 fixture
`tests/fixtures/compat/valid/two_dimensional_scalar_element_addresses.c` compares
Cust and a strict warning-enabled native compiler result. Native compilers are
oracles only, never Cust's runtime path. The final `cargo fmt --check`, strict
Clippy, full Cargo test, Docker test, and Docker runtime gate all passed.
