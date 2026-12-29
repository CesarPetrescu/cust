# Fixed-array typedef `double` row-pointer-array alias returns

## Coverage-only closure

For `typedef double Row[2]; typedef Row *Rows[2];`, aggregate fields and `Rows *`
returns already reuse the generic hidden row-pointer-array representation. The
2026-12-29 probe found no parser or runtime defect, so this slice adds executable
conformance coverage rather than introducing a new storage representation.

`tests/double_row_pointer_array_alias_parameters_returns.rs` covers returned
field-backed pointers, row width and outer-count mismatches, const-pointee
writes, bounds, expired owners, and non-evaluating `sizeof` with side-effecting
indexes. The registered C11 fixture also covers adjusted `Rows rows` parameters
and compares Cust with a warning-free native compiler result.

The supported boundary remains one-dimensional fixed-array `double` row aliases
and one-level row-pointer-array aliases. Multi-field union overlap, multidimensional
aliases, deeper pointer derivatives, and qualified non-const return forms remain
excluded. No host addresses or native ABI assumptions are used.
