# Bounded memory for direct two-dimensional aggregate objects

Cust now accepts the address of a direct fixed-rank `struct` or `union` array
object as a pointer argument to the existing bounded `memcpy`, `memmove`,
`memcmp`, `memset`, and `memchr` intrinsics.  The whole object is copied or
inspected using Cust's deterministic, unpadded aggregate layout.

The runtime lowers `&object` only inside `eval_memory_object_pointer` to the
existing first-element `PointerValue::StructElement`.  It does not make general
`&object` a supported pointer expression outside those intrinsics.  The existing
whole-struct byte readers, writers, range checks, overlap checks, and liveness
checks therefore retain ownership by scope/name/index and reject expired owners.
Const roots and const aggregate fields keep their existing diagnostics.  The
non-evaluating memory validators recognize the same whole-object form, so
`sizeof(memcpy(...))` does not execute the copy.

Supported shapes are direct fixed two-dimensional aggregate objects and the
struct/union storage layouts already accepted by the whole-struct memory
helpers.  Pointer-bearing or otherwise unsupported union layouts retain the
existing whole-struct memory diagnostics.  This slice does not add general
pointer-to-row parameters or returns, and it does not change array decay for
ordinary assignments or calls.

Coverage is in
`tests/fixtures/compat/valid/bounded_memory_whole_two_dimensional_aggregate_objects.c`
and the focused interpreter tests for whole two-dimensional aggregate object
bytes. The fixture covers struct and union objects, all five intrinsics,
return identity, and non-evaluating `sizeof` calls. Focused interpreter tests
cover bounds, const destinations, const fields, and overlap. Native C11
compilation is used only as the external compiler oracle.
