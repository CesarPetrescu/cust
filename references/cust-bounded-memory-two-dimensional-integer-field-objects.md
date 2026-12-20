# Bounded memory objects in direct integer aggregate fields

## Before-state and portable oracle

The reproducer `memcpy(box.values, source.values, sizeof(box.values))` for
`struct Box { int values[2][2]; };` was rejected by Cust with
`two-dimensional array 'values' does not decay to a scalar pointer`. The same
program compiled and ran successfully with `cc -std=c11 -Wall -Wextra -Werror`.
The registered fixture also covers `memmove`, `memcmp`, `memset`, and `memchr`,
uses `sizeof` relationships instead of native integer-width constants, and
matches native execution.

## Supported contract

Only a direct `StructGet` selecting exactly one field from a named `struct`
object is accepted. The field declaration metadata must be a fixed-size
`Array2D(CType::Int, rows, columns)` object, and the evaluated decay must be the
row-zero `Array2DRow`. The implementation converts that row to the existing
`ArrayBase` representation with the containing struct as owner, then reuses the
existing bounded-memory range, const, overlap, and owner-lifetime machinery.
Direct named struct fields with multiple array fields retain their field offsets;
for example, copying `pair.left` to `pair.right` does not overlap.

All five bounded memory intrinsics share this path: `memcpy`, `memmove`,
`memcmp`, `memset`, and `memchr`. Const source objects are valid; const
destinations and const array fields remain read-only. `sizeof` call validation is
metadata-only and does not evaluate marker increments.

## Excluded contract

Nested field paths, struct-array elements, arrow access, unions, aggregate
literals and address-of forms, explicit row pointers and other derived pointer
views, pointer-to-row fields, other element types, casts, and general
multi-level pointers remain outside this slice. In particular, `&box.values`
and a saved `int (*row)[2] = box.values` are not silently admitted as
whole-object memory roots. General union layout and host-ABI struct padding are
not emulated.

## Implementation and verification

`direct_integer_field_memory_object` is the shared runtime/non-evaluating
acceptance predicate. `eval_memory_object_pointer` performs the narrow row to
`ArrayBase` conversion. `is_aggregate_field_whole_flat_array_base` permits only
an explicitly owned aggregate integer 2D base in scalar-memory range checks;
other aggregate-owned pointer routes are rejected. The non-evaluating validator
uses field/pointer metadata, including owner fallback for saved row pointers,
and rejects excluded field forms through conditional, comma, assignment,
dereference, pointer-arithmetic, cast, and generic-selection wrappers without
evaluating them.

Focused interpreter tests cover all five operations, multi-field offsets,
non-evaluation, bounds, overlap, const roots/fields, expired owners, and excluded
runtime and `sizeof` routes. The full gate passed: `cargo fmt --check`,
`cargo clippy -- -D warnings`, `cargo test` (2,581 interpreter tests plus the
other suites), `docker compose run --rm test`, and `docker compose run --rm cust`.
The container example printed `10`. Manual diff review found and closed the
pointer-field metadata boundary and non-evaluating wrapper gap; no independent
subagent was available in this cron context.
