# Fixed 2D scalar-array compound literals

Cust supports fixed-size two-dimensional compound literals for `int`, `char`, and
`_Bool`, including direct type names and fixed 2D typedef aliases. Supported uses
include element reads and writes, element addresses, and initialization of an
explicit row-pointer view. The new AST node stores the scalar element type, fixed
row/column counts, nested initializers, a parse-time literal ID, and `read_only`
metadata.

The parser handles the direct scalar suffix route, the `DeclType::Array` route,
and the existing `DeclType::Array2D` typedef route. A one-dimensional typedef
with an additional suffix is interpreted in C order: `typedef int Scores[2]`
followed by `(Scores[3])` denotes three rows of two elements. Evaluation reuses
`make_two_dimensional_array_value` and `PointerValue::Array2DRow` with hidden
current-scope storage. Reevaluating the same literal in one enclosing block
reinitializes the same allocation, preserving pointer identity and aliases while
retaining block-expiry checks. Selection expressions use the enclosing block;
`while`, `do`, and `for` use one scope for the complete iteration statement, so
their literals survive iterations but expire when the statement exits. This
follows C11 N1570 §§6.5.2.5 and 6.8.5 rather than treating each controlling
expression as a temporary C++-style object. Pointer classification, const
propagation, `sizeof` (including row, element, and static-assert routes), and
non-evaluating initializer validation are kept in parity with the existing
array-literal implementation.

This slice does not add general multidimensional casts, arrays above two
dimensions, inferred outer dimensions, struct/union array literals, or partial
`double` compound-literal support. Existing `double[...][...]` rejection remains
in place. Native compilers are used only to check the registered C11 fixture;
Cust continues to use interpreter-owned row-major storage.

Focused interpreter tests cover indexing, addressing, row decay, mutation,
`sizeof` non-evaluation and row/element/static-assert routes, same-block
reevaluation identity, selection/iteration lifetime, invalid initializers,
row-pointer const preservation, const discard, expired storage, and row bounds.
The native compatibility fixture is `tests/fixtures/compat/valid/two_dimensional_scalar_array_compound_literals.c`.
