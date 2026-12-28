# Fixed-array typedef row-pointer-array aliases

## Supported vertical slice

For a scalar fixed-array typedef such as `typedef int Row[2]`, an explicit pointer
declarator can now form a row-pointer alias and an array alias in one declaration:

```c
typedef Row *RowPtr;
typedef Row *Rows[2];
```

`Rows` is an array of two row pointers. File/local objects, comma-separated
declarations, initializers, aggregate fields, and non-evaluating `sizeof` reuse
the hidden row-pointer-array representation already used by direct row-pointer
arrays. Slot constness (`Row * const Rows[N]`) and pointee constness
(`const Row *Rows[N]` or a const array alias) remain distinct.

## Representation and boundaries

The typedef parser first lowers `DeclType::Array(PointeeType::Scalar(element),
columns)` plus `*` to `TypeAlias::Array2DPointer`. An array suffix then calls
`make_row_pointer_array_type` and lowers the alias to
`TypeAlias::Array(PointeeType::Struct(hidden_type), len)`. This reuses existing
aggregate-array storage, initializer, field-access, const, bounds, and owner
checks rather than introducing another pointer representation.

Aggregate fixed-array element typedefs, adjusted parameters, function returns,
higher dimensions, and deeper pointer derivatives remain outside this slice.
The registered native C11 fixture is an external compiler oracle only; Cust's
interpreter-owned storage and deterministic sizes remain authoritative.

## Regression locations

- `tests/row_pointer_array_typedef_alias_objects.rs`
- `tests/fixtures/compat/valid/row_pointer_array_typedef_alias_objects.c`
- `tests/c_compat.rs`
