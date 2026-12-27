# Two-dimensional aggregate field designators

Direct and typedef-backed fields such as `struct Pair values[2][3]` use the
same flattened `StructArray` storage as their whole-object initializers. A field
designator `.values[row][column]` must parse the first bracket without the
generic “multidimensional designator” rejection, then select
`row * columns + column`. A row designator `.values[row]` initializes one row;
when converting its row-relative initializers, preserve the positional cursor
after designated columns and preserve each initializer's whole-element flag.

For `typedef struct Pair Row[3]; struct Box { Row values[2]; };`, the shape is
`(rows, columns) == (2, 3)`: the outer declarator count is rows and the alias
length is columns. A third designator dimension remains unsupported. Use a
warning-free native C11 fixture to check initializer arithmetic; do not use
native struct sizes as Cust ABI expectations.
