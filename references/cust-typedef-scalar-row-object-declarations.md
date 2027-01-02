# Fixed and inferred outer rows for scalar typedef row objects

## Decision

A fixed-array typedef supplies the row type and column count for an object with
an additional outer dimension. Thus `typedef int Row[3]; Row values[2]` has two
rows of three `int`, while `Row values[] = {{1, 2, 3}, {4, 5, 6}};` infers two
rows from nonempty positional nested initializers. The parser lowers both forms
to the existing `Stmt::Array2DDecl` in initial and comma-list declarators.

The slice covers `int`, `char`, `_Bool`, and `double` at file scope, in blocks,
as static locals, and in `for` initializers. Fixed rows may be uninitialized;
inferred rows require `=` and at least one nested row initializer. Existing
row-width, excess-initializer, bounds, const-write, and higher-dimension
rejections remain intact. Alias-carried and explicit `const` qualification are
preserved. Initializers execute once; row decay and type queries reuse existing
ownership, lifetime, and non-evaluating `sizeof` behavior.

## Excluded shapes

Aggregate row typedefs already have separate `StructArrayDecl` handling and are
not changed by this slice. Designator-driven outer inference, arrays above two
dimensions, pointer-to-array declarators, and deeper pointer derivatives remain
excluded. The implementation is deliberately limited to scalar row aliases.

## Verification

`tests/typedef_scalar_2d_array_declarations.rs` contains seven focused
regressions for fixed/inferred execution, declaration lists and uninitialized
objects, storage scopes and scalar types, row decay and non-evaluating
`sizeof`, alias/explicit const, the native fixture, and invalid boundaries.
`typedef_scalar_2d_array_declarations.c` is registered in `tests/c_compat.rs`;
GCC and Clang accept it with strict C11 warnings as errors, and native and Cust
execution both return 0. Independent review returned `AI_REVIEW:CLEAR`.
Formatting, strict Clippy, the complete host suite and compiler-oracle harness,
both Docker checks, Docker runtime output `10`, and `git diff --check` pass.
