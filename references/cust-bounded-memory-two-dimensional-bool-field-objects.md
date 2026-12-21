# Bounded memory objects in direct 2D `_Bool` aggregate fields

## Before-state and oracle

A direct named-struct field such as `struct Flags { _Bool values[2][2]; };` rejected
whole-field decay in `memset(flags.values, 0, sizeof(flags.values))` with
`two-dimensional array 'values' does not decay to a scalar pointer`. The same
warning-free C11 program compiled with `cc -std=c11 -Wall -Wextra -Werror` and
returned 0. The registered fixture exercises all five bounded memory intrinsics
and returns 0 under Cust and the native compiler oracle.

## Supported contract

Only a direct `StructGet` selecting exactly one field from a named `struct` object
is admitted. The field metadata must be a fixed-size `Array2D` with `_Bool`
elements. Cust's deterministic one-byte `_Bool` cells are reused as the existing
flat array-byte representation owned by the containing struct; no host ABI layout
or host address is introduced. `memcpy`, `memmove`, `memcmp`, `memset`, and `memchr`
reuse the existing range, const, overlap, and owner-lifetime checks. Separate
fields retain separate storage, const sources are valid, and const destinations
or const fields remain read-only. The fixture uses canonical zero/one `_Bool`
object representations; it does not claim support for non-canonical raw `_Bool`
representations.

Non-evaluating `sizeof` call validation admits the same direct field shape without
evaluating pointer, index, value, or count expressions. Excluded aggregate routes
remain rejected in both evaluated and non-evaluating paths.

## Excluded contract

Standalone 2D `_Bool` whole-object access is covered by the separate
`cust-bounded-memory-two-dimensional-bool-object-bytes.md` slice. Nested field
paths, struct-array elements, arrow access, unions, aggregate literals and
address-of forms, explicit row pointers and saved row views, casts, and general
multi-level pointers remain outside this slice. `&flags.values` is not substituted
for the supported direct field decay.

## Verification

Added `bounded_memory_whole_two_dimensional_bool_field_objects.c` to the actual
`c_compat` harness. Focused interpreter tests cover the native fixture, all five
non-evaluating call forms, bounds, overlap, const roots/fields, expired owners,
and excluded runtime/`sizeof` routes. The shared 2D bounded-memory focused suite
passes 26 tests; the complete host/Docker gate is recorded in `status/current-state.md`.
