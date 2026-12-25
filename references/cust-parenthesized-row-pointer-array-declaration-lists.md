# Parenthesized row-pointer-array declaration lists

Direct declarators such as `int (*rows[2])[2], (*other[1])[2];` lower to the
existing hidden row-pointer-array storage. The first declarator enters the
ordinary declaration-list wrapper; later parenthesized forms are recognized
only when the name is followed by an inner array length before `)`. This keeps
single-row-pointer and unrelated parenthesized-pointer diagnostics unchanged.

Each declarator gets its own hidden type and initializer validation. Preserve
source-order evaluation, const pointee/slot metadata, owner/path bounds and
lifetime checks, and non-evaluating `sizeof`. Adjusted parameters/returns,
shapes above two dimensions, and recursive pointer derivatives remain excluded.

Use a warning-free native C11 fixture for valid execution and ABI-independent
size relationships. Do not use native out-of-bounds behavior as an oracle:
Cust deliberately diagnoses invalid row indexes while native C may read
undefined storage.
