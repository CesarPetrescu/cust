# Typedef aggregate row-pointer aliases in function signatures

## Supported slice

For `typedef struct Pair Row[2]; typedef Row *RowPtr;`, Cust now accepts `RowPtr` as a function return type, prototype/definition return type, and named or unnamed parameter type. Returns and parameters reuse `AggregateRowPointerReturn` and `ParamType::StructArray2D`; calls, forwarding, row arithmetic, bounds, owner lifetime, and pointee/slot constness use the existing row-pointer runtime rather than a parallel representation.

A const array typedef (`typedef const struct Pair Row[2]; typedef Row *RowPtr;`) preserves pointee constness. A const pointer-slot typedef (`typedef Row * const RowPtr;`) preserves parameter-slot constness. Explicitly qualified alias spellings and non-const qualified aliases remain rejected at the alias token. Pointer-to-pointer derivatives (`RowPtr *`) and alias arrays remain unsupported.

`sizeof` does not evaluate returned-row calls or their indexes. Aggregate returned-row dereference/subscript type inference now recovers the selected aggregate element type, including field access such as `get_row()[row][column].field`.

## Verification

Focused coverage is in `tests/typedef_aggregate_row_pointer_objects.rs`; the warning-free native/Cust oracle fixture is `tests/fixtures/compat/valid/typedef_aggregate_row_pointer_alias_functions.c`, registered in `tests/c_compat.rs`.

```bash
cargo test --test typedef_aggregate_row_pointer_objects typedef_aggregate_row_pointer_alias -- --nocapture
cargo test --test c_compat -- --nocapture
cc -std=c11 -Wall -Wextra -Werror tests/fixtures/compat/valid/typedef_aggregate_row_pointer_alias_functions.c
```

Object declaration lists are covered in
`cust-typedef-aggregate-row-pointer-alias-declaration-lists.md`; higher-rank
pointers, general pointer-to-array syntax, and unrelated qualified-alias forms
are outside this slice.
