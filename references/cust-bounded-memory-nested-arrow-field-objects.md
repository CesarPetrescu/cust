# Bounded-memory nested and arrow field objects

Cust supports whole-object bounded-memory operations on fixed-size two-dimensional `int`, `char`, `_Bool`, and `double` fields selected by nested `StructGet` and `StructPtrGet` expressions. Arrow admission is intentionally limited to a simple pointer variable; complex arrow addresses, pointer arithmetic, casts, and wrappers remain excluded. The five intrinsic entry points reuse the existing `Array2DRow`/`ArrayBase` representation and owner metadata.

The implementation admits the field only when its declared metadata is a supported `Array2D` scalar field. It checks declared union containers along the complete field path, not merely the pointer root. Non-evaluating `sizeof` validation uses type metadata and does not evaluate calls, indices, or side-effecting arguments. Ordinary pointer arguments do not trigger aggregate union-provenance analysis.

Array-field owners are limited to `Value::Struct`; struct-array element owners and struct-array identifiers used with arrow syntax remain excluded in both evaluated and non-evaluating routes. Pointer-provided owners are preserved before fallback owner lookup.

Excluded routes remain deliberate: address-of whole-field forms, union-backed storage, saved row pointers, casts, conditional/comma wrappers, and unrelated recursive derivatives. Focused regressions cover runtime behavior, non-evaluation, const rejection, overlap/bounds, expired owners, union paths, and struct-array element owners. The native compatibility fixture is `tests/fixtures/compat/valid/bounded_memory_nested_arrow_two_dimensional_field_objects.c`.
