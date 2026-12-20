# Embedded pointer-to-row aggregate field elements

Use this note when extending `struct View { double (*rows)[C]; };` through embedded
aggregate-array elements such as `views.items[i].rows[r][c]`.

- Classify the final field from `StructFieldDef::row_columns` before lowering a
  two-subscript access. Reuse `Expr::StructPtrArrayGet`,
  `Expr::AddressOfStructArrayField`, `StructFieldValue::Pointer`, and
  `PointerValue::Array2DRow`; do not add a storage variant for this slice.
- Evaluate the selected embedded element once, then offset the stored row pointer
  once and apply the existing signed row/column bounds and owner-lifetime checks.
- Keep pointer-slot constness separate from pointee constness. A const containing
  object makes the slot non-assignable, not its pointee; `const double (*rows)[C]`
  still rejects writes through the row pointer. Slot assignment uses the same
  row-width metadata as direct fields.
- Type queries must use metadata only. In particular, `sizeof` of an embedded
  two-subscript expression returns the element size without evaluating the element,
  row, or column expressions.
- Keep unions, pointer arrays, recursive pointer derivatives, and whole-object byte
  access excluded. Existing embedded 2D scalar-array fields retain their old routes.

Focused acceptance: `cargo test --test interpreter pointer_to_row_aggregate_fields -- --nocapture`
and the registered native-oracle fixture
`tests/fixtures/compat/valid/pointer_to_row_aggregate_field_embedded_elements.c`.
