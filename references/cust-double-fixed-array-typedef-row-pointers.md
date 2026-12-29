# Fixed-array typedef `double` row pointers

## Completed surface

- `typedef double Row[N]; Row *row` now works for local objects, adjusted function parameters, prototypes/definitions, and chained returns.
- `struct View { Row *row; };` and `struct Views { Row *rows[M]; };` preserve row width and owner/path metadata through direct/arrow access, aggregate copies, initialization, and field-backed forwarding.
- Existing `Array2DRow` storage supplies binary64 reads/writes, row arithmetic, const slot/pointee separation, checked row/column bounds, lexical lifetime, and non-evaluating `sizeof`.
- Multidimensional aliases, deeper pointer derivatives, union-backed storage, and qualified non-const return forms remain excluded.

## Implementation and verification

The parser already lowered one-dimensional scalar array aliases to `DeclType::Array(PointeeType::Scalar(elem_type), columns)` and the runtime already modeled row pointers. The slice removes only the two obsolete `double` rejection guards in function-return and aggregate-field parsing; no host addresses or new storage representation are introduced.

`tests/double_fixed_array_typedef_row_pointers.rs` covers fields, field arrays, objects, parameters, chained returns, aggregate copies, const rejection, incompatible widths, bounds, expired owners, non-evaluating `sizeof`, and excluded derivatives. `tests/fixtures/compat/valid/double_fixed_array_typedef_row_pointers.c` is registered in `tests/c_compat.rs` and passes GCC/Clang C11 `-Wall -Wextra -Werror` with matching exit 0. Independent review is clear, and `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `docker compose run --rm test`, and `docker compose run --rm cust` all pass.
