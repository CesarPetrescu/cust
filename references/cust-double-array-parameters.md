# Direct `double` array parameters

## Before-state

```c
double second(double values[]) { return values[1]; }
```

Cust rejected the parameter with `double array parameters are not supported`, while a strict C11 compiler accepted the program and returned 3. The guard was in the direct scalar array-parameter branch of `parse_params`; explicit `double *` parameters and array decays already used the deterministic binary64 pointer representation.

## Decision

Route direct one-dimensional `double` array declarators through the existing `ParamType::Scalar(CType::Double)` plus `ParamKind::Pointer` path. No new storage variant, host address, or ABI assumption is needed. Fixed lengths and typedef-backed array aliases use the same C array-to-pointer adjustment; two-dimensional arrays retain `ParamKind::Array2D` and their row-width checks.

The focused coverage exercises unsized and fixed-length parameters, mutation through the caller's array, pointer-slot forwarding, a named prototype, a `double` array typedef, const-pointee reads, and non-evaluating `sizeof` of a call. A const source array passed to a mutable parameter still reports `cannot discard const qualifier from pointer target`.

Excluded shapes remain unchanged: pointer arrays, deeper pointer derivatives, unsupported `_Atomic` pointer forms, and whole-object layouts with unsupported two-dimensional `double` storage. Native-oracle fixtures must avoid native struct padding and exact floating-point object representations.

## Verification

```bash
cargo test --test interpreter direct_double_array_parameter -- --nocapture
cargo test --test c_compat -- --nocapture
```

The registered fixture is `tests/fixtures/compat/valid/double_array_parameters.c`.
