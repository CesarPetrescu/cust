# Whole row-pointer-array returns

## Supported vertical slice

A typedef such as `typedef int (*RowPtr)[2];` can be used in a hidden row-pointer-array pointer return or local declaration:

```c
RowPtr *select_rows(struct View *view) { return view->rows; }
const RowPtr *select_const_slots(struct View *view) { return view->rows; }
```

The returned object is a pointer to an array of row-pointer slots, not host pointer storage. Cust synthesizes an aggregate type whose field metadata records the element type, row width, slot constness, and pointee constness. Reuse that type for the function signature and local declaration so conversion, indexing, forwarding, and non-evaluating type queries agree.

## Qualification and safety boundaries

- Leading `const` on `RowPtr` qualifies the row-pointer slots (`const RowPtr *`), not the scalar elements reached through a selected row.
- Alias-carried pointee constness is preserved independently from slot constness.
- Volatile/restrict/`_Atomic` qualification and post-star qualifiers remain outside this slice; do not silently discard them.
- Row width and element type must match. Slot bounds, expired owners, and const-discard conversions must be rejected before using the returned slots.
- `sizeof` of a call or indexed expression must classify metadata without evaluating the call or indexes.

Higher dimensions, pointer-to-pointer parameters, and deeper pointer derivatives remain excluded.

## Regression locations

- `tests/row_pointer_array_returns.rs`
- `tests/row_pointer_array_return_const.rs`
- `tests/fixtures/compat/valid/row_pointer_array_returns.c`
- `tests/c_compat.rs`

The native C11 fixture is an external compiler oracle only. It checks warning-free portable behavior and is never Cust's execution path.
