# Bounded raw memory over whole two-dimensional character objects

Date: 2026-12-20

## Scope

The bounded `memcpy`, `memmove`, `memcmp`, `memset`, and `memchr` intrinsics also accept direct, standalone, fixed-size `char values[R][C]` objects as whole-object byte ranges. This is the character counterpart of the existing whole-object `double` slice. It does not flatten explicit row pointers, aggregate fields, unions, other scalar element types, or general multi-level pointers; selected-row operations remain row-local as described in `cust-bounded-memory-two-dimensional-character-rows.md`.

## Representation and safety

Direct whole-array memory arguments use the existing flat `ArrayValue` storage and narrow `Array2DRow` to `ArrayBase` conversion. Existing owner liveness, const qualification, object-size bounds, overlap, and non-evaluating `sizeof` checks remain in force. Character and binary64 flat roots share the object-byte machinery without changing their element sizes.

Only a direct standalone array root is admitted as a whole flat object. The direct-root check prevents addresses or views of aggregate fields from being broadened into whole-object access. An offset-zero whole-array result can convert back to a matching row-zero pointer when the declared row pointer has the same element type and column count. Object-byte equality uses backing identity and byte offset across `ArrayBase`, `ArrayElement`, `Array2DRow`, and `ObjectByte` representations, making equivalent views transitive while keeping distinct storage distinct. Nested logical equality also accepts the C-compatible `void *`/row-pointer pairing during static type analysis; non-void pointer compatibility checks are unchanged.

## Verification

Focused interpreter tests cover copying, row-pointer result conversion, transitive and logical pointer identity, cross-row object-byte arithmetic, bounds/overlap/const/lifetime safety, excluded roots, non-evaluation, and a registered warning-free C11 fixture. Run `cargo test --test interpreter bounded_memory_ -- --nocapture` and the actual `cargo test --test c_compat -- --nocapture` harness before the full host and Docker gates.
