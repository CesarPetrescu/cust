# Non-evaluating explicit row-pointer bounds validation

## Problem

Bounded byte-memory intrinsics validate constant row offsets while analyzing
`sizeof(call)` without evaluating the call. Explicit row-pointer expressions
could return early when no simple pointer value was available, so an invalid
constant offset was accepted in `sizeof` even though the evaluated call rejected
it. Parser-specialized forms such as `row[N]` and direct 2D array roots had the
same gap.

## Supported slice

The validator derives constant offsets from `Number`, integer casts, unary
plus/minus, and folded addition. It handles:

- direct fixed 2D scalar arrays (`values + N`, `N + values`, `values[N]`, and
  subtraction);
- explicit and fixed-array-typedef row pointers, including aggregate row-pointer
  fields;
- parser-specialized row subscripts and nested/folded offsets.

It reuses `PointerValue::Array2DRow`, checked row addition, owner liveness, and
the existing selected-row-to-scalar-storage conversion. Unknown offsets and
calls are not evaluated. Union-backed field diagnostics, const checks, overlap
checks, row-local ranges, and expired-owner behavior remain on their existing
paths.

## Tests

`tests/scalar_2d_row_memory.rs` contains six focused regressions covering the
native fixture, non-evaluation, const/union/range safety, direct and explicit
routes, valid offsets, and expired owners. The valid fixture is registered in
`tests/c_compat.rs` and compiled with native C11 `-Wall -Wextra -Werror` only as
an external oracle. The focused two-dimensional interpreter suite contains 238
passing tests.

## Review note

The first implementation exposed two regressions: direct array roots were
misclassified as nested field roots, and the new indexed classifier changed an
existing union scalar-storage diagnostic. Both were reproduced and fixed before
the canonical gate. No independent subagent review tool was available in this
runtime; the diff was reviewed manually with focused native and interpreter
oracles.
