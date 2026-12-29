# Fixed-array typedef row-pointer returns

For `typedef int Row[2]; struct View { Row *row; };`, a function may declare
`Row *select_row(struct View *view)` and return `view->row`. The function-return
parser lowers the fixed-array alias plus `*` to the existing `Array2DPointer`
return representation with the alias's column count and pointee constness. The
adjusted `struct View views[1]` parameter path reuses caller-owned storage; no
host addresses or new pointer storage are introduced.

The slice covers prototypes, forwarding, row-width and bounds checks, const
discard rejection, expired-owner rejection, and non-evaluating `sizeof` through
the returned pointer. The registered native C11 fixture is
`tests/fixtures/compat/valid/row_pointer_fixed_array_typedef_returns.c`.

Double fixed-array typedef returns remain rejected as before. Higher
dimensions, deeper derivatives, qualified non-const aliases, and post-star
qualifiers remain unsupported. `sizeof(Row *)` is a separate pointer-to-array
type-name boundary; tests use `sizeof(select_row(...)) == sizeof(int *)` and
check that indexes in an unevaluated subscript are not executed.
