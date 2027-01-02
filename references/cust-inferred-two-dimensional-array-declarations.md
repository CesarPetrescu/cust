# Inferred outer rows for direct scalar 2D object declarations

## Decision

Direct scalar declarations such as `int values[][3] = {{1, 2, 3}, {4, 5, 6}};`
now infer the outer row count from the positional nested row initializers. The
fixed column count remains part of the type, and the resulting `Array2DDecl`
stores the inferred row count so existing evaluation, bounds, const, ownership,
and `sizeof` paths work unchanged.

The implementation covers direct `int`, `char`, `_Bool`, and `double` object
declarations at file scope, in blocks, as static locals, and in `for`
initializers. It also covers inferred declarators before or after other entries
in a declaration list. Both the initial declarator parser and the
additional-declarator parser recognize the omitted first bracket length.

Supported initializers are nonempty positional nested row lists. Empty inferred
initializers and missing `=`/initializers produce source-located diagnostics.
Existing row-width, excess-initializer, bounds, const-write, and higher-dimension
rejections remain intact. Initializers execute once at declaration; type queries
do not repeat them.

## Excluded shapes

This slice does not admit typedef-row object declarations such as
`typedef int Row[3]; Row values[];`, aggregate 2D object literals, designator-
driven outer inference, or arrays above two dimensions. Those require separate
representation and parser work rather than broadening this direct-scalar slice.

## Verification

`tests/inferred_2d_array_declarations.rs` contains nine focused regressions for
execution, declaration lists, storage scopes, scalar types, `sizeof`, empty and
missing initializers, bounds/const/higher-dimension boundaries, and the valid
fixture. `inferred_two_dimensional_scalar_array_declarations.c` is registered in
`tests/c_compat.rs`; the complete compatibility harness passes with the native
C11 compiler. Independent review returned `AI_REVIEW:CLEAR` after formatting.
Formatting, strict Clippy, the full host suite, both Docker checks, the Docker
runtime output `10`, and `git diff --check` pass.
