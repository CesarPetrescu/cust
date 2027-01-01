# Inferred outer dimensions for 2D scalar compound literals

Cust supports C11 inferred outer array dimensions for scalar two-dimensional
compound literals, including direct `(int[][3]){{...}}` and typedef-backed
`(Row[])` where `typedef int Row[3];`. The row count comes from the outermost
initializer list. Fixed outer dimensions retain their existing behavior.

The slice covers `int`, `char`, `_Bool`, and `double` rows, row/element access
and addresses, bounds and const checks, and non-evaluating `sizeof`. It does
not add general inferred declarations, aggregate/struct inferred literals, or
higher-dimensional literals. An empty inferred outer initializer is rejected
because Cust cannot safely represent a zero-row result through a row-zero
pointer; fixed-size empty initializers remain accepted.

Native C11 compilers are external oracles only. The compatibility fixture uses
a non-static helper and `calls++` in evaluated code, with a helper call in
`sizeof`, so both GCC and Clang accept it under `-Wall -Wextra -Werror` while
the interpreted non-evaluation check remains meaningful.

Nested compound literals consume more parser stack than a unary expression.
The shared initializer parser therefore enforces a conservative unary-depth
budget before descending, and the focused small-stack regression covers direct,
array-typedef, and fixed-2D-typedef routes. This is a safety boundary, not a
claim that arbitrarily nested literals are supported.
