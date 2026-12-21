# Typedef-derived pointer-to-row aggregate fields

Status: implemented and verified on 2026-12-21 for direct struct fields.

## Before-state

```c
typedef int (*Row)[2];
struct View { Row rows; };
```

was rejected with `pointer-to-row aggregate fields are not supported`, although
the equivalent direct declarator and standalone `Row` object were supported.
A native C11 probe returned 3 while Cust exited 1.

## Representation decision

`DeclType::Array2DPointer` now lowers in aggregate-field parsing to the existing
`StructFieldType::Pointer(PointeeType::Scalar(elem_type))` plus
`StructFieldDef::row_columns`. This reuses `Array2DRow` ownership, width, bounds,
lifetime, copy, and non-evaluating type-query behavior without adding a storage
or pointer enum variant.

The alias's pointee constness comes from its `Array2DPointer` metadata. The
existing declaration const path preserves pointer-slot constness, including
`typedef int (* const Row)[2]` and `const Row` fields. Explicit `Row *` fields
remain pointer-to-pointer errors. Union fields remain rejected in this slice;
row-pointer array suffixes now receive the targeted pointer-array-field
diagnostic instead of falling through to a missing-semicolon error.

## Supported and excluded shapes

Supported: direct and embedded struct-element access, initialization, by-value
copies/calls, slot assignment, row arithmetic through the existing field routes,
const slot/pointee separation, width/bounds/lifetime checks, and non-evaluating
`sizeof`. The native fixture covers `int`, `double`, `char`, and `_Bool` aliases.

Excluded: unions, arrays of row pointers, explicit deeper derivatives, recursive
derivatives, and whole-object byte access through row-pointer fields.

## Tests and verification

Five focused interpreter tests cover direct access, copies/calls/embedded
access, const aliases, safety/non-evaluation, and the registered native fixture.
`tests/fixtures/compat/valid/pointer_to_row_typedef_aggregate_fields.c` passes
`cc -std=c11 -Wall -Wextra -Werror` and exits 0, matching Cust. The focused
`pointer_to_row` suite passed 38 tests and `c_compat` passed. The canonical gate
passed `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (2,623
interpreter tests plus the other suites), `docker compose run --rm test`, and
`docker compose run --rm cust` (runtime output `10`).
