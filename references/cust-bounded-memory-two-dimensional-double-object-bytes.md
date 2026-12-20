# Bounded memory over whole two-dimensional `double` objects

## Supported slice

Standalone named fixed-size `double values[R][C]` objects can be used directly as the destination or source of bounded `memcpy`, `memmove`, `memset`, `memcmp`, and `memchr` calls. The whole flattened row-major object is in scope; a count may cover any prefix of it. Existing selected-row operations remain row-local and do not flatten rows.

The implementation narrows direct `Expr::Var` arguments from the ordinary `PointerValue::Array2DRow` decay result to `PointerValue::ArrayBase` only for these memory-object calls. It reuses flat `ArrayValue.elements`, deterministic eight-byte binary64 cells, owner/lifetime metadata, and existing const, bounds, overlap, and non-evaluating `sizeof` validation. No new storage or pointer variants are introduced.

## Pointer results and arithmetic

`memchr` results and object-byte pointers retain the whole-array `ArrayBase` root instead of rebasing to a row element. Checked byte-cell offsets are validated against the flat allocation while the original root is retained, so chained arithmetic can cross row boundaries without turning a row pointer into a whole-object pointer. Whole-`double` row-zero `ArrayBase`/`Array2DRow` pointers compare equal so memory-function return identity matches C. Existing scalar-array object-byte behavior is unchanged.

## Boundaries

The direct-variable conversion does not broaden ordinary two-dimensional array decay, aggregate-field access, casts, conditional expressions, or general pointer-to-pointer forms. Direct two-dimensional scalar arrays retain their existing scalar-pointer-decay rejection. Union ancestry remains rejected. Overlap rejection for `memcpy`, snapshot behavior for `memmove`, const protection, owner lifetime, and bounds checks reuse the established memory machinery.

## Verification

Focused interpreter tests cover all five intrinsics, cross-row object-byte arithmetic, non-evaluating calls, const and range failures, overlap, and the scalar-array boundary. The warning-free native fixture `bounded_memory_whole_two_dimensional_double_objects.c` is registered in `tests/c_compat.rs`; native and Cust both return 0. See `status/current-state.md` for the run's verification results.
