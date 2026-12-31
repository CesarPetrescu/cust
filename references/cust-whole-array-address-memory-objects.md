# Whole-array addresses for bounded memory objects

Cust now accepts `&values` as the whole flat object of a direct fixed 2D scalar
array (`_Bool`, `char`, `int`, or `double`) only at the pointer operand of the
prototyped bounded-memory intrinsics `memset`, `memcpy`, `memmove`, `memcmp`, and
`memchr`. For example, `memset(&values, 0, sizeof(values))` clears all rows.

The memory-specific conversion produces the existing `ArrayBase` pointer with
the array owner, so const checks, byte-capacity checks, overlap rules, and
out-of-scope diagnostics remain centralized. It does not make general
`int *p = &values;` valid, does not change ordinary array decay or pointer
arithmetic, and does not enable one-dimensional `&values` memory operands.

Non-evaluating `sizeof` validation uses the same metadata-only conversion and
preserves whole-object capacity and side-effect suppression. `sizeof(memcpy(...))`
returns the pointer size after the existing intrinsic declaration and argument
validation; incompatible or absent declarations still take their established
errors.

Coverage is in `tests/scalar_2d_row_memory.rs` and the registered native-oracle
fixture `tests/fixtures/compat/valid/bounded_memory_whole_two_dimensional_array_addresses.c`.
The fixture checks the double object's zero fill with `memchr`; it does not assume
that an all-zero `double` object representation is a positive zero.

## Review closure

Independent review found three non-evaluating `sizeof` gaps: one-dimensional
array addresses were accepted through `memcpy`, comma RHS typing rejected a
valid whole-array copy, and a preceding comma side effect suppressed a known
whole-array overcount. Focused RED/GREEN regressions cover all three. A
`c_compat` regression also caught an over-broad address check for existing
aggregate whole-array objects; the final guard is limited to scalar `Value::Array`
objects. The complete focused suite and native compiler-oracle suite pass after
these fixes.

Continuation review closed nested runtime-alias propagation for generic
selections, assignment results, and declaration-alias discard routes. The
runtime fallback is limited to expressions containing a direct whole-array
`&name`; conditional embedded-field exclusions and supported row arithmetic
remain covered. The final nine-test review suite, 90-test scalar/2D suite,
`c_compat`, and all five canonical checks pass.
