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
