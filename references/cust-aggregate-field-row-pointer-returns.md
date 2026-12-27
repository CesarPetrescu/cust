# Aggregate-field row-pointer returns

## Supported slice

Typedef and direct declarator row-pointer fields can be returned from aggregate
objects, including row-pointer array fields (`view->rows[0]`), nested paths,
adjusted parameters, and forwarding. Existing caller-owned/`Array2DRow`
metadata preserves row width, owner/path identity, pointee constness, bounds,
and expiration. `sizeof` remains non-evaluating.

Direct fixed 2D aggregate-array fields such as `struct Pair values[2][2]` are a
separate parser/storage representation and are not part of this slice. Whole
row-pointer-array returns and deeper pointer derivatives also remain excluded.

## Invalid subscript regression

For `typedef int (*Row)[2];`, a function returning `Row`, and
`select_row(&view)[0][0][0]`, native C11 rejects the final subscript because the
selected element is scalar. Cust previously accepted this under `sizeof` and
returned `Ok(8)`. The generic non-evaluating type match treated scalar/scalar
`BinaryOp::Subscript` operands as arithmetic. Rejecting that scalar/scalar
case restores evaluated/unevaluated parity without changing valid row decay or
reverse-subscript pointer/scalar handling.

Focused verification:

```sh
cargo test --test aggregate_field_row_pointer_returns -- --nocapture
cargo test --test c_compat supported_programs_match_c_compiler_exit_codes -- --nocapture
```

The registered valid fixture is
`tests/fixtures/compat/valid/aggregate_row_pointer_field_returns.c`; the invalid
native probe was compiled with `cc -std=c11 -Wall -Wextra -Werror`.
