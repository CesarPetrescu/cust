# Typedef-derived row-pointer array aggregate fields

Cust supports a typedef such as `typedef int (*RowPtr)[2];` used as an
aggregate field array, for example `struct View { RowPtr rows[2]; };`. The
field is lowered to the existing hidden row-pointer-array aggregate storage:
each source element is a row pointer with the alias's element type, row width,
slot constness, and pointee constness. No host pointer or ABI layout is used.

The same lowering applies to direct declarators such as
`int (*rows[2])[2];`. Positional and designated initialization, direct and
arrow/nested element access, assignment, copies, bounds/lifetime checks, and
non-evaluating `sizeof` reuse the existing row-pointer-array paths. Unbraced
positional initializers for a hidden row-pointer-array field are parsed up to
its declared element count so a following outer field initializer remains
available; explicitly braced initializers continue through the general struct
array parser.

Excluded shapes remain deliberate: arrays with more than two dimensions,
recursive/deeper pointer derivatives, unions with unsupported row-pointer
layouts, and whole object byte access through pointer-containing storage.
Alias-spelled objects and declaration lists outside aggregate fields are
covered by [typedef row-pointer array objects](cust-typedef-row-pointer-array-objects.md).
Native compiler checks are limited to warning-free, ABI-independent fixtures;
Cust's deterministic pointer size and interpreter-owned ownership remain
authoritative.
