# Adjusted row-pointer-array parameters

Use this note when completing C array adjustment for arrays of pointers to fixed
rows, such as `int (*rows[2])[2]` and `typedef int (*RowPtr)[2]; RowPtr rows[2]`.

- Adjust the outer array to a pointer to a mutable row-pointer slot without
  copying the caller's slot array. Reuse the hidden `__cust_row_pointer_array#...`
  aggregate metadata for the row width, element type, pointee qualification, and
  slot qualification; never manufacture host addresses or by-value hidden-array
  copies.
- Keep three qualifications distinct. Pointee `const` describes the row elements,
  an explicit post-star/alias `const` describes each row-pointer slot, and the
  C99 bracket qualifier on an adjusted parameter describes the parameter object
  itself. Thus `typedef const int (*RowPtr)[2]; RowPtr rows[1]` still permits
  `rows[0] = values`, while `int (*rows[const 1])[2]` rejects `rows = other` but
  still permits `rows[0] = values`.
- Validate argument and prototype metadata before accepting a conversion.
  Reject different row element types or widths, removal of pointee `const`, and
  removal of slot `const`; do not confuse these with the bracket-qualified
  parameter object's own reassignment check.
- Route named parameter slot reads, writes, and compound assignments through the
  hidden slot representation so forwarding and mutation affect caller-owned
  storage. Preserve bounds, owner lifetime, and non-evaluating `sizeof` behavior.
- Native C11 compilation is only an external oracle for accepted fixtures and
  expected diagnostics. Never use a native compiled program as Cust's runtime
  path.
