# Bounded memory through explicit two-dimensional row pointers

## Scope

Exactly prototyped `memcpy`, `memmove`, `memcmp`, `memset`, and `memchr` accept an explicit `T (*row)[C]` pointer for the existing `int`, `char`, `_Bool`, and `double` row element types. The selected row is converted to an `ArrayElement` at `row * columns`, retaining the backing array, source name, and owner. Byte capacity, overlap, const, and lifetime checks therefore remain local to that row.

Supported routes include direct variables, direct and arrow row-pointer aggregate fields, arithmetic/conditional/comma/`_Generic` derivatives already represented by the evaluator, and non-evaluating `sizeof` calls with side-effecting count or pointer expressions left untouched. Whole two-dimensional objects, direct 2D array-field decay, union-backed row storage, recursive/deeper pointer derivatives, and unsupported function-return derivatives are not implicitly admitted by this slice.

## Implementation

`memory_expr_is_explicit_row_pointer` distinguishes actual row-pointer variables and row-pointer fields from a direct `Array2D` field's decay. `memory_explicit_row_pointer_storage` validates owner liveness and fixed dimensions, checks the scalar element type and union ancestry, and computes the selected row offset with checked multiplication. Runtime memory validation reuses the existing pointer argument checks. Non-evaluating validation uses the same metadata route without evaluating the call.

A request to access the whole backing 2D object through one row is rejected with the existing byte-capacity diagnostic; for example, 32 bytes through a 16-byte `double[2]` row reports `destination argument 1 to function 'memset' requires 32 bytes, but only 16 bytes are available`.

## Tests and oracle

The registered warning-free native C11 fixture `bounded_memory_two_dimensional_explicit_row_pointers.c` covers `int`, `char`, `_Bool`, and `double`, pointer identity, typed copies, comparisons, and zero fills. Interpreter regressions cover all five intrinsics, direct/arrow fields, derived rows, non-evaluation, const discard, overlap, expired owners, and one-row bounds. Existing obsolete rejection assertions were changed to the precise row-local bounds errors; direct 2D array decay remains invalid.

Focused `bounded_memory` (75 tests), `pointer_to_row` (113 tests), full `c_compat`, and full Cargo tests (2,706 interpreter tests) passed. The final canonical gate also passed formatting, warning-denied Clippy, full Cargo tests, both Docker services, and `git diff --check`. Independent Codex review was performed; its findings were investigated with regressions for pointer differences, reverse subscript, array decay, and scalar offsets. No supported-program blocking issue remained.
