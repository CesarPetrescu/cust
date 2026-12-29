# Fixed-array typedef row-pointer-array alias returns

## Supported vertical slice

For `typedef int Row[2]; typedef Row *Rows[2];`, an aggregate field and its
adjusted pointer can be returned through `Rows *`:

```c
typedef int Row[2];
typedef Row *Rows[2];
struct View { Rows rows; };
Rows *select_rows(struct View *view) { return &view->rows; }
```

The hidden alias metadata records the row width and outer slot count separately
from the existing uncounted row-pointer-array representation. Function parameter,
return, field-access, conversion, and forwarding paths reuse the existing
interpreter-owned pointer and aggregate-array storage.

## Safety and non-evaluation

- Row element type, column width, and outer count must match at conversion and
  forwarding boundaries; incompatible shapes are rejected.
- Owner/path identity, bounds, expired-owner checks, and const slot/pointee
  separation remain enforced through direct and arrow field routes.
- Row-pointer-array arithmetic and indexing retain their existing checks.
- `sizeof(*rows)` is `N * sizeof(Row *)`; `sizeof` of calls, dereferences, and
  indexed expressions classifies metadata without evaluating side effects.

Higher dimensions, deeper pointer derivatives, and existing double/aggregate
safety boundaries remain excluded. The registered C11 fixture is an external
compiler oracle only; Cust's deterministic interpreter model is authoritative.

## Regression locations

- `tests/row_pointer_array_alias_parameters_returns.rs`
- `tests/fixtures/compat/valid/row_pointer_fixed_array_typedef_array_returns.c`
- `tests/c_compat.rs`
