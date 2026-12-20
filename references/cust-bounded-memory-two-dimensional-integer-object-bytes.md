# Whole two-dimensional integer object bytes

Status: implemented and verified on 2026-12-20 for direct standalone fixed-size `int values[R][C]` arrays.

## Before-state and boundary

`memcpy(destination, source, sizeof(source))` for direct `int source[2][2]` / `destination[2][2]` failed with `two-dimensional array 'destination' does not decay to a scalar pointer`; a strict C11 compiler accepted and ran the same fixture with exit 0. The slice admits only direct standalone fixed-size two-dimensional `int` objects as whole flat byte roots for the existing bounded `memcpy`, `memmove`, `memcmp`, `memset`, and `memchr` machinery. Explicit row pointers, aggregate fields/addresses, unions, other element types, and recursive pointer derivatives remain excluded.

## Representation and safety

Reuse the existing flat `ArrayValue.elements` storage and scalar-object byte routines. Cust's deterministic `int` size is 8 bytes, so object-byte offsets use the existing `CType::Int` size and little-endian byte helpers; no host addresses or native layout assumptions are introduced. Direct-variable memory arguments convert the row-zero view to `ArrayBase`, while `is_direct_whole_flat_array_base` keeps aggregate-owned roots out of this path. Existing owner liveness, const checks, overlap/range validation, deep value semantics, and non-evaluating `sizeof` call handling are retained. Object-byte results retain the whole-array root so checked arithmetic can cross rows.

The registered warning-free C11 fixture uses `sizeof(source)` / `sizeof(destination)` rather than native `sizeof(int)` constants, so native and Cust execution compare the same operations despite their different deterministic ABI sizes. Focused interpreter coverage exercises all five operations, row-pointer result conversion, identity, cross-row object-byte arithmetic, non-evaluation, bounds, overlap, const, aggregate-root rejection, expired owners, and explicit-row-pointer rejection.
