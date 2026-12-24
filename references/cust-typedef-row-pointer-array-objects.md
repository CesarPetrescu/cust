# Typedef-derived row-pointer array objects

Cust supports aliases such as `typedef int (*RowPtr)[2];` used as object
arrays outside aggregate fields, for example `RowPtr rows[2];` and declaration
lists such as `RowPtr rows[2], other[1];`. The alias's element type, row width,
pointer-slot constness, and pointee constness are lowered into the existing
hidden row-pointer-array storage. No host address or ABI-dependent layout is
introduced.

The parser reuses the existing row-pointer-array initializer, storage,
assignment, bounds/lifetime, and non-evaluating `sizeof` paths. File-scope and
local objects, independent initializers in declaration lists, `int` and
`double` aliases, const slot/pointee checks, incompatible-row and bounds
rejections, and deeper-dimension diagnostics have focused coverage. A warning-
free native C11 fixture checks the supported execution and size relationships.

Excluded shapes remain deliberate: adjusted parameters/returns, recursive or
deeper pointer derivatives, shapes above the fixed two-dimensional boundary,
and direct parenthesized row-pointer-array declaration lists. Whole-object byte
access through pointer-containing storage remains outside the subset.
