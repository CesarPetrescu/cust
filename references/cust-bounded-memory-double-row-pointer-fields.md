# Bounded memory through fixed-array typedef `double` row-pointer fields

## Supported slice

For `typedef double Row[N]`, aggregate fields declared as `Row *row` or
`Row *rows[M]` can be passed to Cust's bounded `memcpy`, `memmove`, `memcmp`,
`memset`, and `memchr` intrinsics when they select one row of a fixed 2D
`double` object. Direct objects, struct-array elements, struct pointers,
pointer into aggregate arrays, and row-pointer field arrays use the existing
`Array2DRow` owner/path metadata.

The memory-argument path converts the selected row to an `ArrayElement` at
`row * columns`. This preserves the backing array, owner, row-local capacity,
const checks, overlap checks, and typed result identity. It does not admit a
whole 2D object through one row: a count larger than the selected row is
rejected by the existing range checks.

## Non-evaluating and safety routes

`sizeof` and other non-evaluating memory-argument validation must inspect the
stored pointer field metadata without evaluating indexes, calls, or initializers.
The metadata helpers cover direct fields, struct-array elements, pointer
fields, pointer-array elements, and embedded row-pointer field arrays. Unknown
or out-of-bounds indexes must fall back to the normal validator rather than
indexing host storage and panicking.

Union-backed row-pointer storage remains unsupported. The memory-specific
union classifier follows direct fields, pointer fields, pointer-array fields,
address-of forms, and casts. It must not mark an ordinary `double *` field in a
union as union-backed merely because of its declared container; that field can
point to independent scalar storage. Unions, whole-object access through a row,
higher dimensions, and deeper pointer derivatives remain excluded.

## Verification

The focused interpreter suite covers valid operations, all safety boundaries,
non-evaluation, nested/arrow/cast routes, and adjacent unsupported forms. The
registered `double_fixed_array_typedef_row_pointer_field_array_memory.c` fixture
is compiled and run by a native C11 compiler only as an external oracle; Cust
does not use a native compiler at runtime.
