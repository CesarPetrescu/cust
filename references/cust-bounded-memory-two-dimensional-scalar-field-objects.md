# Bounded memory objects in direct scalar aggregate fields

## Before-state and portable oracle

A direct named-struct field such as `struct Chars { char values[2][2]; };` or
`struct Reals { double values[2][2]; };` rejected whole-field decay in
`memcpy(destination.values, source.values, sizeof(source.values))` with
`two-dimensional array 'values' does not decay to a scalar pointer`. Strict C11
compilation and execution of the registered fixture returned 0. The fixture uses
`sizeof` relationships and byte-level checks rather than native integer widths or
all-zero floating-point value assumptions.

## Supported contract

Only a direct `StructGet` selecting exactly one field from a named `struct` object
is admitted. The field metadata must be a fixed-size `Array2D` with element type
`char`, `double`, or `int`; the evaluated row-zero `Array2DRow` is converted to the
existing flat `ArrayBase` representation owned by the containing struct. All five
bounded memory intrinsics (`memcpy`, `memmove`, `memcmp`, `memset`, and `memchr`)
reuse the existing range, const, overlap, and owner-lifetime machinery. Separate
fields retain their own storage and offsets; const sources are valid, while const
destinations and const fields remain read-only.

Non-evaluating `sizeof` call validation accepts the same direct field shape without
evaluating pointer, index, value, or count expressions. The previous integer-only
non-evaluating exclusion predicate was generalized to the same three scalar types
so excluded aggregate routes remain rejected consistently at runtime and under
`sizeof`.

## Excluded contract

Nested field paths, struct-array elements, arrow access, unions, aggregate literals
and address-of forms, explicit row pointers and other derived pointer views,
pointer-to-row fields, other element types, casts, and general multi-level pointers
remain outside this slice. In particular, `&box.values` and a saved
`T (*row)[C] = box.values` are not admitted as whole-object memory roots. Cust does
not synthesize host ABI padding or expose host addresses.

## Verification

The registered warning-free C11 fixture covers all five operations for direct char
and double fields, const sources, separate fields, and ABI-independent comparisons.
Focused interpreter tests cover runtime behavior, metadata-only non-evaluation,
bounds, overlap, const roots/fields, expired owners, and excluded runtime/`sizeof`
routes. The pre-existing character-object exclusion for a direct field was updated
because that exact route is now intentionally supported. Focused 2D field tests and
the actual `c_compat` harness pass; the canonical host/Docker gate is recorded in
`status/current-state.md`.
