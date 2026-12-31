# Non-evaluating comma side effects in bounded-memory validation

## Problem

A bounded-memory call beneath `sizeof` could be inside a comma expression whose
left operand assigns to a condition used by a conditional pointer argument.
The nested intrinsic validation walk reached the call before the direct
`sizeof_expr` comma branch, so row-range inference could use conditional
provenance that depended on an assignment which must remain unevaluated.

## Supported slice

Track a scoped side-effect context while validating the right operand of a
comma in both the nested intrinsic walk and direct `sizeof_expr` route. A
non-inert left operand suppresses only unreliable row-range inference for the
right operand. The context is restored after success or error. Literal,
type-query, and cast-wrapped inert left operands retain the existing metadata
route. No expression is evaluated and no parser state is accessed.

## Tests and boundaries

`review_sizeof_comma_does_not_use_mutated_condition_for_range_check` is the
RED/GREEN regression. The focused suite also covers conditional, generic,
cast, field, parameter, owner, const, and row-zero provenance routes. Unknown
or side-effecting expressions remain unevaluated; this does not admit deeper
pointer derivatives or whole-object access through an offset row.

Verification: 66 focused tests, `c_compat`, formatting, strict Clippy, complete
Cargo tests, and both Docker commands pass.
