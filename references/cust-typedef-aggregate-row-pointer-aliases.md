# Typedef-backed aggregate row-pointer aliases

For `typedef struct Pair Row[2]; typedef Row *RowPtr;`, the typedef parser keeps
an `AggregateArrayPointer` alias with the aggregate type, row width, and pointee
constness. Bare alias object declarations lower to the existing
`Stmt::PointerDecl` representation with `row_columns`, so evaluation reuses the
direct `Row *` owner, bounds, arithmetic, and const paths rather than creating a
second pointer representation.

The bounded slice supports file/local objects, initializers and assignment,
row arithmetic/indexing, field writes, const pointee and const pointer slots,
owner-lifetime and width checks, and non-evaluating `sizeof`. Plain alias
declarator lists are covered separately in
`cust-typedef-aggregate-row-pointer-alias-declaration-lists.md`; function
signatures are covered in `cust-typedef-aggregate-row-pointer-alias-functions.md`.
Alias arrays, non-const qualified aliases, and deeper derivatives remain rejected
explicitly.

`tests/fixtures/compat/valid/typedef_aggregate_row_pointer_aliases.c` is a
warning-free native C11 oracle fixture; native compilation is only an external
comparison, never Cust's runtime path.
