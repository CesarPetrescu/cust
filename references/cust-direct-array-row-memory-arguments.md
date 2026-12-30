# Direct 2D array row expressions in bounded memory

## Supported slice

A direct fixed 2D scalar array can be used as a selected row argument to the
bounded memory intrinsics through `values + N` or `N + values`, including when
the other argument is a fixed-array typedef row-pointer aggregate field. The
existing direct `values[N]` row-subscript route remains supported. The storage
conversion uses the selected row's owner, width, constness, lifetime, and
row-local range; it does not turn an offset row into a whole-object pointer.

## Root cause and boundary

`memory_expr_is_explicit_row_pointer` recognized tracked row-pointer variables
but omitted direct `Value::Array` variables with dimensions. Consequently
`values + 1` evaluated to `Array2DRow` and later failed scalar-pointer
conversion instead of reaching the existing row-to-flat-storage conversion.
Classifying that root only in the additive and subscript routes lets the existing
`row * columns` conversion preserve ownership and safety metadata without
changing pointer-difference diagnostics. Union-backed storage, whole-object
access via an offset row, higher dimensions, and deeper pointer derivatives
remain excluded.

The registered `int_fixed_array_typedef_row_pointer_field_memory.c` fixture is
an external native C11 oracle only. Focused interpreter tests cover runtime
routes, reversed addition, non-evaluation, overlap, row bounds, constness, and
expired owners.

## Direct fixed 2D arrays stored in aggregate fields

The same selected-row contract now covers `holder.values + N`,
`holders[i].values + N`, `slot->values + N`, reversed addition, and the existing
row-subscript route when `values` is a direct fixed 2D scalar-array field. The
memory classifier reuses the aggregate-field metadata only for additive and
subscript memory arguments; it does not make pointer differences or deeper
pointer derivatives permissible.

Non-evaluating memory validation reconstructs row metadata without running
indexes, calls, or initializers. Constant row offsets retain row-bound checks,
constant struct-array element indexes retain element-bound checks, and expired
arrow owners are rejected even when the row offset is unknown. Unknown offsets
remain unevaluated and follow the existing conservative fallback. Const fields,
union-backed fields, row-local range/overlap checks, higher dimensions, and
whole-object access through an offset row retain their existing diagnostics.
The focused suite contains twenty-nine regressions and the registered
`direct_2d_aggregate_field_row_memory.c` native C11 compatibility fixture.

Review-driven regressions also require direction-aware classification: scalar-
returning call arguments in an offset are not pointer roots, while pointer-
returning calls retain their argument analysis. Runtime row conversion uses the
evaluated row's captured owner after offset calls. Non-evaluating validation
preserves the null-arrow `sizeof` fallback, checks signed struct-array indexes,
and propagates expired nested-owner diagnostics instead of silently falling back.
The continuation also captures direct and nested arrow owners before offset
evaluation, rejects scalar fields in chained row arithmetic, and validates
checked folds such as `1 + 1` without executing the offset.
