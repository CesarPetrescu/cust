# Typedef-backed aggregate row-pointer returns

`typedef struct T Row[C]; Row *get_row(void)` is a distinct return shape from an ordinary `struct T *` or a scalar 2D row pointer. The parser records `AggregateRowPointerReturn { type_name, columns, points_to_const }`; direct pointer-to-array returns and deeper derivatives remain rejected.

Runtime values reuse `PointerValue::StructArray2DRowElement` with boxed `RowPointerMetadata`. Return conversion and forwarding preserve the element type, row width, pointee constness, and owner/path identity; no host address is created. Direct subscripting, selected-row decay, row arithmetic, and dereference decay use the checked element-selection helper so row/column bounds and storage-width validation are not bypassed.

Non-evaluating `sizeof` uses return metadata rather than evaluating the call: dereferencing a returned row pointer has the row-array size, while a selected element has the aggregate element size. The non-evaluating call-type analysis is extracted into a non-inlined helper to preserve the 256 KiB recursive call-depth regression. Focused regressions cover prototypes, forwarding, static/local owners, const discard, incompatible type/width, bounds, direct arithmetic, and side-effect-free `sizeof`.

Verification commands:

```bash
cargo test --test typedef_aggregate_row_pointer_objects -- --nocapture
cargo test --test c_compat -- --nocapture
cargo fmt --check
cargo clippy -- -D warnings
```
