# Whole two-dimensional `_Bool` object bytes

Date: 2026-12-21

## Before-state and supported contract

A direct standalone object such as `_Bool values[2][2]` was rejected by
`memset(values, 0, sizeof(values))` with `two-dimensional array 'values' does not
decay to a scalar pointer`. A strict C11 compiler accepted the corresponding
program and returned 0.

The bounded `memcpy`, `memmove`, `memcmp`, `memset`, and `memchr` intrinsics now
accept direct, standalone, fixed-size `_Bool values[R][C]` objects as whole-object
byte ranges. The direct-root restriction is intentional: explicit row pointers,
aggregate-field/address routes, unions, aggregate literals, casts, and general
multi-level pointers are not admitted by this slice. Direct named-struct fields
already have their own bounded-memory support and remain a separate route.

## Representation and safety

Cust's deterministic one-byte `_Bool` cells reuse the existing flat `ArrayValue`
storage and scalar-object byte machinery. Direct row-zero decay narrows to the
existing `ArrayBase` representation only for these memory-object calls; no host
addresses, native padding, or host `_Bool` representation assumptions are added.
The native oracle uses canonical zero/one values and ABI-independent `sizeof`
counts, not non-canonical raw `_Bool` representations.

Existing owner liveness, const qualification, range/overlap checks, deep value
semantics, and non-evaluating `sizeof` validation remain in force. Memory results
retain the flat root for cross-row object-byte arithmetic and can convert to a
matching row-zero pointer when the element type and column count agree. Explicit
row-pointer arguments and incompatible result row widths remain rejected.

## Verification

Added `bounded_memory_whole_two_dimensional_bool_objects.c` to the actual
`c_compat` harness. Focused interpreter coverage includes all five intrinsics,
result conversion, cross-row byte arithmetic, non-evaluation, bounds, overlap,
const writes, expired owners, and excluded roots. The focused 68-test
`bounded_memory_` suite and the complete `c_compat` harness passed after the
change; the canonical host/Docker gate is recorded in `status/current-state.md`.
