# Direct 2D `char`/`_Bool` row-pointer aggregate fields

## Before-state

```c
struct View { char (*rows)[2]; };
struct Bits { _Bool (*rows)[2]; };
```

Both declarations were rejected with `parenthesized pointer aggregate fields are
not supported`, although direct scalar row pointers and the existing `int`/`double`
aggregate-field representation already provided the required storage and safety
metadata.

## Decision

Extend only the aggregate-field row declarator branch to admit `char` and `_Bool`
for structs. Preserve the parsed scalar element type and reuse
`StructFieldDef::row_columns`, pointer slots, and `Array2DRow` owner/path/width
metadata; no new storage or pointer variant is needed.

The shared aggregate parser historically admits `int`/`double` row fields without
a struct-only guard. This slice preserves that existing path and applies the new
struct-only condition only to `char`/`_Bool`, so the new element types do not also
admit union fields. Typedef-derived rows, pointer arrays, recursive derivatives,
and whole-object byte access through row-pointer fields remain excluded.

Supported struct-field behavior includes initialization, by-value copies/calls,
direct and embedded-element reads/writes, row-slot assignment, separate const
slot/pointee behavior, width/bounds/lifetime checks, and non-evaluating `sizeof`.
Copies share the caller-owned array until the slot is assigned; they do not extend
the owner's lifetime. Classifying an access beneath `sizeof` does not evaluate its
indexes.

## Verification

Focused RED runs reproduced the generic parenthesized-pointer rejection for each
new element type. GREEN runs passed after the narrow parser admission. The focused
`pointer_to_row_` suite passed 34 tests, and the full `c_compat` test passed with
the new warning-free fixture:

- `tests/fixtures/compat/valid/pointer_to_row_char_bool_aggregate_fields.c`
- `tests/fixtures/invalid/parenthesized_pointer_aggregate_field.c` now uses a union
  so its original rejection-diagnostic coverage remains valid.

Independent review initially found the obsolete struct fixture; its focused RED/GREEN
regression passed after the fixture correction, and re-review returned
`AI_REVIEW:CLEAR`. The complete canonical gate passed: `cargo fmt --check`, warning-
denied Clippy, `cargo test`, `docker compose run --rm test`, and
`docker compose run --rm cust`.
