# Typedef-backed aggregate row-pointer alias declaration lists

For `typedef struct Pair Row[2]; typedef Row *RowPtr;`, plain declarator lists
such as `RowPtr first = values, second = first + 1;` are supported for file,
automatic, and static objects.

Each entry is lowered to the existing `Stmt::PointerDecl` with `row_columns`, so
owner/path identity, row arithmetic, bounds, pointee constness, pointer-slot
constness, and non-evaluating `sizeof` use the established runtime paths. The
parser records each object before parsing the next initializer and preserves
folded constant validations in source order. Static initialization uses the same
aggregate row conversion as ordinary declarations, then enforces static storage
duration and registers row metadata for subsequent indexing.

Explicit deeper derivatives (`RowPtr *`) and alias arrays remain rejected with
targeted diagnostics. Higher-rank pointers, general pointer-to-array syntax, and
non-const qualified aliases are outside this slice.

Focused coverage is in `tests/typedef_aggregate_row_pointer_objects.rs`; the
warning-free native C11/Cust oracle fixture is
`tests/fixtures/compat/valid/typedef_aggregate_row_pointer_alias_declaration_lists.c`,
registered in `tests/c_compat.rs`.
