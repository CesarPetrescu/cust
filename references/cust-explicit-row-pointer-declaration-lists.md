# Explicit two-dimensional row-pointer declaration lists

Direct scalar row-pointer declarator lists such as
`int (*first)[2] = values, (*second)[2] = first + 1;` reuse
`Stmt::Array2DPointerDecl` for every entry. The first parenthesized row
declarator must be parsed without consuming the declaration semicolon so the
shared declaration-list tail can process later entries and their source-order
initializers. Later `(*name)[C]` entries use the ordinary parenthesized-row
lookahead; the row-pointer-array lookahead is only for `(*names[N])[C]`.

Supported coverage includes file, automatic, static, and `for`-initializer
objects; initialized and uninitialized entries; row width, owner identity,
pointer-slot/pointee constness, bounds, and non-evaluating type queries.
Higher-dimensional row pointers remain rejected with the existing targeted
diagnostic.

The warning-free native C11 fixture
`tests/fixtures/compat/valid/explicit_two_dimensional_row_pointer_declaration_lists.c`
uses constant expressions for file/static initializers and avoids
side-effecting `sizeof` operands. Interpreter-only regressions cover
side-effecting indexes in `sizeof` and automatic source-order initializers.
