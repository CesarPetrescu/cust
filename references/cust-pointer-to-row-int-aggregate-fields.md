# Direct 2D `int` row-pointer aggregate fields

## Before-state

```c
struct View { int (*rows)[2]; };
```

Cust rejected the field with `parenthesized pointer aggregate fields are not supported`, although direct 2D `int` row pointers and the analogous `double` field representation already worked. A strict C11 compiler accepted initialization, copy/call, embedded-element writes, and qualified views.

## Decision

Extend only the existing aggregate-field row declarator branch from `double` to `int | double`, and preserve the parsed scalar element type when lowering the field to the existing pointer-slot representation. Keep `StructFieldDef::row_columns` and the existing `Array2DRow` owner/path/width metadata; no new storage or pointer variant is needed.

The supported slice covers direct `struct View { int (*rows)[C]; };` fields, by-value struct copies and calls, direct and embedded-aggregate-element reads/writes, row-pointer slot assignment, separate const slot/pointee behavior, width/bounds/lifetime checks, and non-evaluating `sizeof`. The registered warning-free C11 fixture matches native execution.

Unions, pointer arrays, typedef-derived row fields, char/_Bool row-pointer fields, recursive pointer derivatives, and whole-object byte access through row-pointer fields remain excluded.

## Verification

```bash
cargo test --test interpreter pointer_to_row_int_aggregate_fields -- --nocapture
cargo test --test interpreter pointer_to_row -- --nocapture
cargo test --test c_compat -- --nocapture
```

The native fixture is `tests/fixtures/compat/valid/pointer_to_row_int_aggregate_fields.c`.
