# Pointer-to-row aggregate fields: implementation decision

Status: direct-field and embedded-element slices implemented and verified on 2026-12-19/2026-12-20; direct, arrow, root-element, nested embedded-array, const, bounds, lifetime, and non-evaluating routes have focused coverage. Unions, pointer arrays, recursive derivatives, and whole-object byte access remain excluded.

## Reproducible before-state

The current checkout rejects both of these warning-clean C11 programs at the field declarator with `parenthesized pointer aggregate fields are not supported` at line 1, column 22:

```c
struct View { double (*rows)[2]; };
```

The native compiler accepts the basic initialization/copy/call probe and exits 3; Cust exits 1. The native compiler accepts the embedded-element compound-write probe `views.items[0].rows[-1][1] += 1.0` and exits 4; Cust exits 1 at the same declaration. These probes are in the run scratch directory, not repository fixtures.

The preserved prototype confirms why a storage-only patch is insufficient: it can initialize and copy a direct field, but its parser still has no two-subscript route for `StructFieldArrayElementGet`. That route falls through to generic `Deref(Binary(Subscript))`, while its row-target helper only handles `Direct`, root `Element`, and `Pointer` targets. Adding another storage enum would also repeat the previously observed exhaustive-match fanout.

## Representation decision

Do not add new `StructFieldType`, `StructFieldValue`, or `PointerValue` variants for the first slice.

* Keep a row-pointer field in the existing pointer slot representation: `StructFieldType::Pointer(PointeeType::Scalar(elem_type))` plus `StructFieldValue::Pointer` containing a `PointerValue::Array2DRow` (or `Null`). This is the same runtime representation already used by direct `Array2DPointerDecl` objects.
* Add only field-definition metadata, `StructFieldDef::row_columns: Option<usize>`. `Some(columns)` distinguishes a row-pointer field from an ordinary scalar pointer field; the element type and slot/pointee qualification remain in the existing field fields.
* Convert that metadata to the existing `DeclType::Array2DPointer { elem_type, columns, points_to_const }` at declaration, expression-classification, assignment, and type-query boundaries. Do not infer row-pointer type from `PointeeType::Scalar(CType::Double)` alone: a null row pointer has no runtime row value, and an ordinary double pointer must not be admitted accidentally.
* Keep the existing pointer deep-copy behavior. Copying a `struct View` copies the pointer slot, not the referenced array; writing through either copy therefore writes the caller-owned array, while assigning a different row pointer to one copy's slot does not change the other copy's slot.
* Attach and preserve the existing `ArrayPointerOwner` on initialization/assignment and row arithmetic. Check owner liveness on evaluated access. A copy does not extend the owner's lifetime, and the owner is the underlying array/aggregate root rather than the copied `View` object.

This avoids a new runtime storage variant and preserves the existing aggregate size calculation: the field occupies pointer size, not row-array size.

## Parser and expression routing

1. In aggregate field declarator parsing, recognize `(` `*` [post-star qualifiers] `name` `)` `[` fixed-columns `]` before the generic parenthesized-pointer rejection. Preserve leading pointee qualifiers and post-star slot qualifiers independently. Retain targeted rejection for function pointers, pointer-to-pointer fields, arrays of row pointers, flexible arrays, and more than two dimensions.
2. Use the existing `Array2DFieldTarget::{Direct, Element, Pointer}` routes for direct, arrow, and root-struct-array access. For an embedded aggregate-array element such as `views.items[0].rows`, lower the two subscripts through the existing `AddressOfStructArrayField` carrier plus `Array2DFieldTarget::Pointer`; this reuses the existing pointer-to-selected-element resolution instead of adding another target enum. The synthetic address is only an AST carrier: evaluated access resolves/evaluates the element index once, and non-evaluating classification must use metadata without calling `eval_pointer` or evaluating any index.
3. Preserve the existing embedded `double rows[R][C]` field path as a fallback in the same resolver. Add regression coverage so the new row-pointer route does not change established embedded-array behavior.
4. Use one metadata-first resolver for classification, evaluated reads/writes, assignment, const checks, bounds, and `sizeof`/`_Alignof`. It must handle nested `Struct` and `StructArray` paths and must not use runtime values to prove declared type.

## Const, bounds, and non-evaluation contract

* `double (*rows)[2]`: mutable slot and mutable pointee.
* `double (* const rows)[2]`: const slot, mutable pointee; assigning the slot is rejected, while an already initialized pointee may be written.
* `const double (*rows)[2]`: mutable slot, const pointee; slot assignment is allowed, pointee writes are rejected.
* A const containing aggregate makes the slot non-assignable but does not implicitly make the pointee const. A native oracle confirmed that writing `view.rows[0][0]` through a `const struct View` is valid C; slot assignment is a separate invalid operation.
* Check the declared width against the actual `Array2DRow` dimensions on initialization, assignment, arithmetic, and indexing. Use checked signed base-plus-row arithmetic for negative relative rows; reject absolute rows/columns outside the live array and null dereference/arithmetic through the existing diagnostics.
* Evaluate the containing element index, row index, and column index exactly once in evaluated expressions. `sizeof` and `_Alignof` must not evaluate any of them. Include side-effecting probes in interpreter tests; keep Clang-warning-prone unevaluated side effects out of native `-Werror` fixtures.

## Phased acceptance plan

1. **Smallest safe vertical slice:** add a RED direct-field test for initialization, by-value copy, parameter call, and `rows[1][0]`; implement only the parser metadata plus existing pointer-slot initializer/evaluator route. Expected Cust and native result: 3. Then add the embedded-element parser regression as the next independent slice.
2. **Nested/route closure:** add RED for `views.items[0].rows[-1][1] += 1.0`, direct/arrow/root-element reads and writes, and existing embedded 2D-array fields. Expected native and Cust result for the minimal nested probe: 4. Verify one-time index evaluation and non-evaluating `sizeof`.
3. **Safety and conformance:** add valid/invalid fixtures for all four const combinations, slot reassignment, width mismatch, signed offsets, null, bounds, expired owners, aggregate copies, and `sizeof` relationships. Register only warning-free native oracle fixtures with layout-independent relationships and exit codes below 256.
4. **Release gate:** run focused tests, independent review, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, both Docker Compose gates, and `git diff --check` before committing any implementation.

## Explicit boundaries for the first implementation

The initial semantic slice is fixed-size, two-dimensional scalar row pointers in struct fields, with the demonstrated `double` family as the required conformance target. Do not silently admit unions, pointer arrays, pointer-to-pointer fields, function pointers, whole-object byte access, recursive row-pointer derivatives, or general host-ABI layout emulation. Any broader scalar element type or union support needs its own storage/const/oracle tests. Temporary aggregate row addresses and other already-supported row-address forms remain separate work, not reasons to expand this slice.
