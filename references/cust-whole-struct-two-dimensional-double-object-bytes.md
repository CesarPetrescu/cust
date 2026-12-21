# Whole-struct fixed 2D `double` object bytes

Date: 2026-12-21

## Supported slice

A supported struct containing a fixed-size `double values[R][C]` field can be
used as a direct whole-object argument to `memcpy`, `memmove`, `memcmp`,
`memset`, and `memchr`. The implementation removes only the
`validate_whole_struct_memory_layout` rejection for `Array2D(CType::Double, ..)`.
The existing flattened `StructFieldValue::Array` representation and binary64
byte readers/writers provide deterministic storage without a new pointer or
aggregate variant.

Direct whole-object pointers and the existing non-evaluating alias/cast paths
retain owner, lifetime, const, bounds, overlap, and non-evaluation checks.
Character pointer casts remain rejected by
`validate_whole_struct_character_pointer_layout`; pointer fields, unions, and
general pointer-derived views are not admitted by this change.

## Verification

The first focused `memset` regression failed with the former double-storage
error before the guard was removed. The final focused coverage includes all
five intrinsics, direct and `(void *)` non-evaluating calls, const fields,
bounds, pointer fields, overlap, side-effect suppression, and a registered
warning-free native C11 fixture. The preserved broader pointer/cast experiment
was not reused because this slice does not need its additional representation
changes.
