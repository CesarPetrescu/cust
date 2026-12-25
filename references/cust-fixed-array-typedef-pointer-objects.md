# Fixed-array typedef pointer objects

C declarations such as `typedef int Row[2]; Row *row;` declare a pointer to a
fixed row. They are different from `typedef int (*Row)[2]; Row row;`, which
declares a row pointer through an already-parenthesized typedef.

Cust lowers the array-alias-plus-star form to the existing `Array2DPointer`
object metadata and the existing `Array2D` adjusted-parameter metadata. It does
not introduce host addresses or a general `T **` representation. The explicit
post-star qualifier describes the pointer slot; leading/alias qualification
describes the row elements. Parameter binding must keep those two const
channels separate.

Supported in this slice: file/local objects, comma-separated object
declarators, adjusted parameters and matching prototypes, scalar row element
types, row access/arithmetic through the existing runtime, bounds/lifetime and
const checks, and non-evaluating `sizeof`. Existing `Row *rows[2]` row-pointer
array declarations retain their separate hidden-slot path.

Excluded: pointer-to-row function returns, aggregate fields, deeper pointer
derivatives, and two-dimensional arrays of aggregate elements. The relevant
regressions are `tests/row_pointer_array_fixed_alias_objects.rs` and the
warning-free native fixture
`tests/fixtures/compat/valid/row_pointer_fixed_array_typedef_objects.c`.
