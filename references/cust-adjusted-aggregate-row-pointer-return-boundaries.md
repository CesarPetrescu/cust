# Adjusted aggregate row-pointer return boundaries

Cust represents a pointer to a fixed 2D aggregate row array and a pointer to
one selected row with the same storage family but different metadata:

- `row_metadata: Some(...)` denotes a row-array pointer. Pointer arithmetic
  advances whole rows, and byte ranges are limited to that row array.
- `row_metadata: None` denotes a selected-row/element view. Arithmetic uses
  element units and remains bounded by that selected row.

A selected row decayed from a returned row pointer is not a row-array pointer.
Do not promote it during initialization merely because its flattened index is
row-aligned. The explicit exception is taking the address of the selected row,
which does produce a pointer to the row array.

Direct 2D aggregate array variables are a separate case for bounded memory
intrinsics: their ordinary pointer decay is row-based, but a direct variable
used as a byte-object argument denotes the whole array object. Preserve that
whole-object range without weakening row-pointer range checks.

Regression coverage lives in
`tests/typedef_aggregate_row_pointer_objects.rs` for selected-row re-upgrade
rejection and row-array byte-range rejection, and in
`tests/direct_2d_aggregate_pointer_conversion.rs` for whole-array memory
conversion. Native compilers are oracle-only; Cust's deterministic aggregate
sizes and storage are not host ABI addresses.
