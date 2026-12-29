# Fixed-array typedef row-pointer fields

`typedef int Row[2]; struct View { Row *row; };` is a fixed-array typedef used
as a row-pointer field declarator. The aggregate-field parser retains the
alias's column count in `row_columns` and lowers the field to the existing
pointer-slot representation. It does not introduce host addresses or a new
storage variant.

The focused slice covers direct and arrow access, assignment, row-pointer field
arrays, bounds and owner lifetime, pointer-slot versus pointee constness, and
non-evaluating `sizeof`. The native C11 fixture is
`tests/fixtures/compat/valid/row_pointer_fixed_array_typedef_fields.c`.
Higher-dimensional and deeper pointer derivatives remain excluded; the existing
`double` and aggregate/array safety boundaries remain deliberate.

A `const` containing struct qualifies the pointer slot, not the pointee. Do not
add a root-variable mutability rejection to the row-pointer-field path: C
explicitly permits `const View view; view.row[0][0] = value` when the pointee
itself is mutable. Pointee constness is checked from field metadata instead.
