# Cust direct fixed 2D aggregate-array fields

## Supported slice

Direct and typedef-backed fields such as `struct Pair values[2][2];` and
`typedef struct Pair Row[2]; struct Box { Row values[2]; };` support:

- aggregate initialization and selected-row decay to `struct Pair *`;
- direct object, struct-array element, and struct-pointer field targets;
- scalar field reads/writes, compound writes, increments, and whole-element
  assignment;
- checked row/column bounds, owner/path identity, pointer equality, and
  same-field row subtraction;
- const container/field and expired-owner rejection; and
- non-evaluating `sizeof` for the field, selected row, and selected element.

The representation carries the aggregate element type, column count, selected
row bounds, and optional containing-field path with the row pointer. Rows do not
become general pointer-to-array objects. Whole row-pointer-array returns, higher
dimensions, and deeper pointer derivatives remain outside this slice.

## Recursion regression

The 256 KiB union-provenance depth test exposed a cycle between generic
non-evaluating inference and `array2d_row_pointer_element_type`: analyzing
`Expr::AddressOf(name)` asked the row helper about the same expression. The row
helper now returns before that re-entrant generic path for address-of expressions.
This preserves the existing union-provenance depth diagnostic and does not change
`MAX_UNION_POINTER_PROVENANCE_CALL_DEPTH`,
`MAX_GENERIC_SELECTION_VALIDATION_DEPTH`, `MAX_NON_EVALUATING_TYPE_DEPTH`, or the
test's child stack size.

## Verification

Focused coverage is in `tests/direct_2d_aggregate_field_row_decay.rs`; the
warning-free native C11 oracle fixture is
`tests/fixtures/compat/valid/direct_two_dimensional_aggregate_field_row_decay.c`.
The focused depth regression is
`tests/interpreter.rs::union_provenance_review_analysis_has_a_deterministic_call_depth_limit`.
Formatting, strict Clippy, the complete Cargo suite, and both Docker checks pass.
