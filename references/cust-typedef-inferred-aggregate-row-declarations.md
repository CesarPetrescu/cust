# Typedef-backed aggregate row declarations with inferred outer rows

## Boundary

For `typedef struct Pair Row[2];` (and the corresponding union form), an
object declaration such as `Row values[] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};`
now infers two outer rows. The parser lowers the initializer to the existing
flat `StructArrayDecl` representation with `dimensions = Some((rows, 2))`;
no host addresses or new pointer storage are introduced.

The vertical slice covers positional outer row initializers at file, automatic,
static-local, and `for`-initializer scope, including additional declarators.
It preserves the alias's fixed column count, aggregate element type, source-order
initializer evaluation, constness, owner/path identity, row decay, bounds, and
non-evaluating `sizeof` behavior. Empty outer initializers, missing initializers,
third dimensions, and fixed-row overcounts remain diagnostics. Inferred aggregate
storage is bounded by both the existing element limit and an allocated-storage
budget (including every eagerly allocated union member) before the eager
allocator runs, so oversized rows or member metadata produce a diagnostic rather
than an allocation abort. Allocation-size inspection memoizes named aggregates
by type and path depth, retains the aggregate nesting limit, and avoids
exponential walks over shared type graphs without hiding deeper paths. Every
materialized aggregate contributes metadata cost, persistent scalar-union backing
storage is included, and zero-byte aggregate arrays charge each runtime element's
recursive field cost so nested empty aggregates cannot bypass the storage budget.
Recursive aggregate initializer and field-designator parsing share a bounded
depth guard, including nested 2D field paths. Ordinary unary expressions retain
a small bounded allowance without charging aggregate depth against that budget;
integer-constant, `sizeof`, and array-length paths retain their mixed-stack
checks. Identifier, token, and program-wide initializer-entry limits bound AST
and initializer growth. Outer row designators and inferred row-pointer array
aliases are deliberately rejected in this slice; designator-driven inference,
higher dimensions, and new pointer derivatives remain excluded.

## Verification

Focused tests are in `tests/typedef_2d_aggregate_arrays.rs`. The registered
`tests/fixtures/compat/valid/typedef_inferred_two_dimensional_aggregate_arrays.c`
fixture is compiled by GCC/Clang/`cc` with `-std=c11 -Wall -Wextra -Werror` and
compared with Cust through the actual `c_compat` test function. Native and Cust
exit codes match. The focused suite passes 29/29, including the 2 MiB-stack
child regression and a nested unary-expression regression. The final independent
review returned `AI_REVIEW:CLEAR`; formatting, Clippy, full Cargo tests, both
Docker checks, `git diff --check`, and Docker runtime output `10` pass. The
program-wide limits are 262,144 tokens and 65,536 initializer entries.
