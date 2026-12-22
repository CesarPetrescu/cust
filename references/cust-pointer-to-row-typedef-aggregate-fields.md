# Typedef-derived pointer-to-row aggregate fields

Status: implemented and verified on 2026-12-21 for direct struct fields and on
2026-12-22 for single-field unions.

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
remain pointer-to-pointer errors. Single-field unions reuse the same metadata
with union shared-storage semantics; row-pointer array suffixes receive the
targeted pointer-array-field diagnostic instead of a missing-semicolon error.

## Supported and excluded shapes

Supported: direct and embedded struct-element access, initialization, by-value
copies/calls, slot assignment, row arithmetic through the existing field routes,
const slot/pointee separation, width/bounds/lifetime checks, and non-evaluating
`sizeof`. The native fixture covers `int`, `double`, `char`, and `_Bool` aliases.

Excluded: arrays of row pointers, explicit deeper derivatives, recursive
derivatives, multi-field union layout transformation, and whole-object byte
access through row-pointer fields.

## Union fields

`union View { Row rows; };` supports the same scalar row element types as struct
fields. The pointer slot refers to interpreter-owned 2D array storage, so writes
through the union field intentionally update the original array. Direct,
indexed, arrow, embedded-array, copy, slot-assignment, const, bounds/lifetime,
and non-evaluating `sizeof` routes have focused coverage. Non-evaluating
assignment validation returns after specialized `Array2DPointer` checks; it must
not fall through to scalar `double *` rejection. Actual union-backed `double *`
conversions remain rejected.

## Host stack regression

The doubly branching non-evaluating return-storage analysis initially overflowed
the host test-worker stack. Large `DoubleStorageAnalysis` collections are now
boxed, reducing the analysis value from 368 to 88 bytes while preserving the
explicit call and aggregate-inspection depth limits. Focused linear-scaling and
depth-limit regressions pass; independent review returned `AI_REVIEW:CLEAR`.

## Tests and verification

Focused interpreter tests cover the row-pointer union routes and the recursive
analysis stack regression, and the registered native fixture passes strict C11
compilation. The final canonical gate passed `cargo fmt --check`,
`cargo clippy -- -D warnings`, all Cargo tests (2,699 interpreter tests plus the
other suites), `docker compose run --rm test`, `docker compose run --rm cust`
(runtime output `10`), and `git diff --check`.
