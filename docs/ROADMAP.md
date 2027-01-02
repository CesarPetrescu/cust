# Cust product scope and roadmap

Cust's product is an independently executed, deterministic **C subset** with explicit supported shapes and safe, intelligible failure for unsupported ones. It is not an ISO C implementation, a host-ABI emulator, a general libc, or a security sandbox. The [README](../README.md) describes the current public surface; [`status/missing-features.md`](../status/missing-features.md) and [`status/todo.md`](../status/todo.md) are the mutable evidence/backlog ledger. Historical checked items are not the product strategy.

## Selection rule

Choose work by user-visible semantic value, not by the next number in a diagnostic queue. Fix a failing build/test or an active correctness/safety blocker first. Otherwise prefer a coherent missing C behavior, type/storage boundary, or demonstrated conformance mismatch that can be finished and verified as a vertical slice. A completed queue item or exact-error audit alone is not evidence that Cust gained a capability. The status queue is a candidate pool, **not** an obligation to exhaust sequentially; when it disagrees with this roadmap, revise its top recommendation and preserve the old record as history.

Before implementation, name (1) an example C program currently rejected or handled incorrectly, (2) the intended supported and excluded shapes, (3) the ownership/const/lifetime and non-evaluation consequences, and (4) the tests that would establish completion. Compare portable behavior with a C11 compiler when useful, but never execute user programs by compiling them as Cust's runtime. Reject a candidate that only inventories more syntax tokens without a real fallback or capability gap. A diagnostic fix is appropriate when a concrete malformed input currently produces a misleading, generic, or unsafe result; it should not become a sequence of speculative token-by-token audits.

## Completed semantic slice: inferred outer rows for typedef-backed aggregate arrays

For `typedef struct Pair Row[2];` (and the corresponding union form), an object
declaration such as `Row values[] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};` now
infers two outer rows. Positional row initializers work at file, automatic,
static-local, and `for`-initializer scope, including declaration lists. The
existing flat aggregate-array storage preserves fixed column counts, constness,
owner/path identity, row decay, bounds, initializer order, and non-evaluating
`sizeof`. Allocation inspection is depth-aware and bounded, including persistent
union backing and recursive empty-aggregate metadata. Parser depth, identifier,
token, and initializer-entry limits reject resource-exhaustion inputs safely.
Outer row designators, inferred row-pointer array aliases, and higher dimensions
remain excluded. Twenty-nine focused regressions, a registered native C11
fixture, independent `AI_REVIEW:CLEAR`, and the complete host/Docker gate pass.
See [`references/cust-typedef-inferred-aggregate-row-declarations.md`](../references/cust-typedef-inferred-aggregate-row-declarations.md).

## Completed semantic slice: inferred outer rows for direct scalar 2D declarations

Direct `T values[][C] = {{...}}` object declarations now infer the outer row
count from nonempty positional nested row initializers. The slice covers `int`,
`char`, `_Bool`, and `double` at file scope, in blocks and static locals, in
`for` initializers, and in declaration lists. Fixed column counts and the
existing `Array2DDecl` storage preserve bounds, constness, ownership, initializer
execution, and non-evaluating `sizeof`. Typedef-row object declarations,
aggregate 2D literals, designator-driven outer inference, and higher dimensions
remain excluded. Nine focused regressions, a registered native C11 fixture, an
independent `AI_REVIEW:CLEAR`, and the complete host/Docker gate pass. See
[`references/cust-inferred-two-dimensional-array-declarations.md`](../references/cust-inferred-two-dimensional-array-declarations.md).

## Completed semantic slice: direct 2D array row expressions in bounded memory

A direct fixed 2D scalar array used as `values + N` or `N + values` now reaches
Cust's bounded memory intrinsics as a selected row, including when the other
argument is a fixed-array typedef row-pointer aggregate field. The classifier
recognizes direct array roots only in additive/subscript routes, preserving the
existing pointer-difference diagnostics. Owner, row width, constness, lifetime,
overlap/range checks, and non-evaluating `sizeof` reuse the existing storage
metadata. Union-backed storage, whole-object access through an offset row,
higher dimensions, and deeper derivatives remain excluded. Five focused
int regressions, a registered native C11 fixture, and the complete host/Docker
gate pass. See
[`references/cust-direct-array-row-memory-arguments.md`](../references/cust-direct-array-row-memory-arguments.md).

## Completed semantic slice: direct 2D aggregate-field rows in bounded memory

Direct fixed 2D scalar-array fields now support the existing bounded selected-row
memory contract through `holder.values + N`, indexed struct-array fields,
`slot->values + N`, reversed addition, and row subscripts. The implementation
reuses `Array2DRow` ownership/path metadata and centralized row-local capacity,
constness, lifetime, bounds, and overlap checks. Non-evaluating memory validation
handles constant bounds and expired arrow owners without evaluating unknown
indexes or side effects. Union-backed storage, whole-object access through an
offset row, higher dimensions, and deeper pointer derivatives remain excluded.
Twenty-nine focused regressions and the registered native C11 fixture
`direct_2d_aggregate_field_row_memory.c` pass; the complete local gate passes.
Review regressions cover direction-aware offset classification, captured direct
and nested arrow owners after offset calls, scalar-field chained arithmetic,
and constant-folded row offsets in non-evaluating `sizeof`.

## Completed semantic slice: bounded memory through fixed-array typedef `double` row-pointer fields

`typedef double Row[N]` fields declared as `Row *row` or `Row *rows[M]` now
support the bounded `memcpy`, `memmove`, `memcmp`, `memset`, and `memchr`
intrinsics for one selected row of a fixed 2D `double` object. Direct objects,
struct-array elements, struct pointers, pointer-array routes, nested fields,
and casts reuse the existing `Array2DRow` owner/path metadata and convert the
selected row to flat storage without losing row-local bounds, const, overlap,
lifetime, or non-evaluation behavior. Union-backed storage, whole-2D-object
access through one row, higher dimensions, and deeper derivatives remain
excluded. Twelve focused regressions and a registered warning-free native C11
fixture pass with the complete host/Docker gate. See
[`references/cust-bounded-memory-double-row-pointer-fields.md`](../references/cust-bounded-memory-double-row-pointer-fields.md).

## Completed conformance slice: fixed-array typedef `double` row-pointer-array alias returns

`typedef double Row[N]; typedef Row *Rows[M];` already reuses the generic hidden
row-pointer-array representation for aggregate fields and `Rows *` returns. The
2026-12-29 probe confirmed field-backed forwarding, adjusted `Rows` parameters,
row-width/outer-count checks, const and lifetime safety, and non-evaluating
`sizeof`; no production change was needed. Four focused regressions and a
warning-free native C11 fixture now close this coverage gap. Multi-field union
overlap, higher dimensions, deeper derivatives, and qualified non-const returns
remain excluded. See `references/cust-double-fixed-array-typedef-row-pointer-array-alias-returns.md`.

## Completed semantic slice: fixed-array typedef `double` row pointers

`typedef double Row[N]; Row *row` now supports local objects, adjusted parameters,
prototypes/definitions, and chained returns. Alias-derived aggregate fields and
arrays of row-pointer fields reuse the existing `Array2DRow` representation,
preserving binary64 access, row width, owner/path identity, constness, bounds,
lifetime, aggregate copies, and non-evaluating `sizeof`. Six focused regressions
and a warning-free native C11 fixture pass. Multidimensional aliases, deeper
pointer derivatives, union-backed storage, and qualified non-const returns remain
excluded. See
[`references/cust-double-fixed-array-typedef-row-pointers.md`](../references/cust-double-fixed-array-typedef-row-pointers.md).

## Completed semantic slice: fixed-array typedef row-pointer-array alias returns

`typedef int Row[2]; typedef Row *Rows[2];` now supports `Rows *` adjusted
parameters and function returns through `struct View { Rows rows; }`, including
field-backed forwarding. Distinct hidden alias metadata preserves row width and
outer slot count; existing owner/path, const, bounds, lifetime, arithmetic, and
non-evaluating `sizeof` paths are reused. Four focused regressions and a
warning-free native C11 fixture pass with the complete host/Docker gate. Higher
dimensions, deeper derivatives, and existing double/aggregate boundaries remain
excluded. See
[`references/cust-fixed-array-typedef-row-pointer-array-alias-returns.md`](../references/cust-fixed-array-typedef-row-pointer-array-alias-returns.md).

## Completed semantic slice: fixed-array typedef row-pointer returns

`typedef int Row[2]; struct View { Row *row; };` now supports `Row *`
prototypes and definitions, adjusted `struct View views[1]` parameters, and
forwarding of field-backed row pointers. The parser reuses the existing
`Array2DPointer` return representation, preserving row width, caller-owned
storage, constness, bounds/lifetime checks, and non-evaluating `sizeof`. Added
focused valid/invalid regressions and a warning-free native C11 fixture; the
complete host/Docker gate passes. Double returns, higher dimensions, deeper
derivatives, qualified non-const aliases, and the separate `sizeof(Row *)`
type-name boundary remain excluded. See
`references/cust-fixed-array-typedef-row-pointer-returns.md`.

## Completed semantic slice: fixed-array typedef row-pointer aggregate fields

`typedef int Row[2]; struct View { Row *row; };` now retains the alias's row
width in aggregate-field metadata and reuses the existing row-pointer storage,
owner, bounds, lifetime, const, and non-evaluating `sizeof` paths. Direct and
arrow access, assignment, row-pointer field arrays, and a registered native C11
fixture are covered. Higher-dimensional/deeper derivatives and existing double
and aggregate/array safety boundaries remain excluded. Explicit scalar
row-pointer declaration lists also evaluate call initializers exactly once in
source order, while static initializers reject calls. See
[`references/cust-fixed-array-typedef-row-pointer-fields.md`](../references/cust-fixed-array-typedef-row-pointer-fields.md).

## Completed semantic slice: explicit scalar row-pointer declaration lists

Direct scalar row-pointer declarator lists such as
`int (*first)[2] = values, (*second)[2] = first + 1;` now parse at file,
automatic, static, and `for`-initializer scope. Every entry retains row width,
owner identity, source-order initializer behavior, pointer-slot and pointee
constness, bounds, and non-evaluating type queries; uninitialized entries and
deeper-dimension diagnostics are covered. Existing row-pointer-array list
behavior remains intact. Direct aggregate fixed-array typedef row-pointer
lists in `for` initializers also have focused coverage. Higher-dimensional row
pointers remain excluded. See
`references/cust-explicit-row-pointer-declaration-lists.md`.

## Completed semantic slice: direct aggregate fixed-array typedef row-pointer declaration lists

For `typedef struct Pair Row[2];`, declarator lists such as
`Row *first = values, *second = first + 1;` now work for file, automatic,
and static objects. Each entry retains independent initializer evaluation,
row width, owner/path identity, pointee constness, and pointer-slot constness.
The slice also corrects non-evaluating `sizeof(*row)` and `sizeof(*(row + n))`
to use the row width rather than a single aggregate element, while rejecting
invalid pointer arithmetic without evaluating the expression. Alias arrays,
explicit deeper pointer derivatives, and higher dimensions remain excluded.
See `references/cust-direct-aggregate-fixed-array-row-pointer-lists.md`.

## Completed semantic slice: typedef-backed aggregate row-pointer alias declaration lists

Plain declarator lists such as `RowPtr first = values, second = first + 1;`
now support file, automatic, and static objects. Each declarator has independent
initializer evaluation and retains row width, owner/path identity, pointee
constness, and pointer-slot constness. Static initialization preserves the same
owner and storage-duration checks as ordinary declarations, and non-evaluating
`sizeof` leaves indexes untouched. Explicit deeper pointer derivatives and alias
arrays remain excluded. Added focused valid/invalid regressions and a warning-free
native C11 fixture; see `references/cust-typedef-aggregate-row-pointer-alias-declaration-lists.md`.

## Completed semantic slice: typedef-backed aggregate row-pointer aliases

`typedef struct Pair Row[2]; typedef Row *RowPtr;` now supports file/local
objects, initializers and assignment, row arithmetic/indexing, field writes,
const pointee and const pointer slots, width/bounds/owner checks, and
non-evaluating `sizeof` through the existing row-pointer declaration runtime.
Alias arrays, declaration lists, parameters/prototypes/returns, non-const
qualified aliases, and deeper derivatives remain outside this slice. Added five
focused regressions and a warning-free native C11 fixture; see
[`references/cust-typedef-aggregate-row-pointer-aliases.md`](../references/cust-typedef-aggregate-row-pointer-aliases.md).

## Completed semantic slice: fixed-array typedef row-pointer-array aliases

`typedef int Row[2]; typedef Row *Rows[2];` now supports file/local objects,
declaration lists, initializers, aggregate fields, and non-evaluating `sizeof`
through the existing hidden row-pointer-array representation. Slot and pointee
constness, row width, bounds, and owner lifetime remain enforced. Five focused
regressions and a warning-free native C11 fixture pass with the complete host and
Docker gate. Adjusted parameters, function returns, aggregate element types,
higher dimensions, and deeper pointer derivatives remain outside this slice. See
[`references/cust-row-pointer-array-typedef-alias-objects.md`](../references/cust-row-pointer-array-typedef-alias-objects.md).

## Completed semantic slice: whole row-pointer-array returns

Typedef-backed row-pointer arrays such as `RowPtr *select_rows(...)` now support
hidden return and local pointer declarations, forwarding, indexing, const slot
and pointee preservation, bounds and owner-lifetime checks, incompatible-width
and const-discard diagnostics, and non-evaluating `sizeof` call/index
classification. Qualified non-const and deeper-pointer derivatives remain
outside this slice. Added 15 focused regressions, a warning-free native C11
fixture, and implementation notes; the complete host/Docker gate passes. See
[`references/cust-whole-row-pointer-array-returns.md`](../references/cust-whole-row-pointer-array-returns.md)
for the representation and boundary.

## Completed semantic slice: two-dimensional aggregate-field designators

Direct and typedef-backed fixed 2D `struct`/`union` fields now support
`.values[row][column]` and `.values[row]` initialization with flattened element
storage, checked bounds, row-relative positional continuation, and preserved
whole-element flags. The typedef declarator shape now uses outer rows by alias
columns for nonsquare fields. Third dimensions and other higher-dimensional
forms remain excluded. Added five focused regressions and a warning-free
native C11 fixture; the complete host/Docker gate passes.

## Completed semantic slice: direct fixed 2D aggregate-array fields

Direct and typedef-backed fixed 2D `struct`/`union` fields such as
`struct Pair values[2][2]` now support parser/storage integration, selected-row
decay, direct/element/pointer element access, whole-element assignment, row
identity and subtraction, const/lifetime checks, bounds, and non-evaluating
`sizeof`. The 256 KiB recursion regression reaches the existing deterministic
union-provenance diagnostic without weakening depth limits. Added 18 focused
regressions and a warning-free native C11 fixture; the complete host/Docker gate
passes. Whole row-pointer-array returns, higher dimensions, and deeper pointer
derivatives remain outside this slice. See
[`references/cust-direct-fixed-two-dimensional-aggregate-array-fields.md`](../references/cust-direct-fixed-two-dimensional-aggregate-array-fields.md)
for the representation and recursion notes.

## Completed semantic slice: aggregate-field row-pointer returns

Typedef and direct declarator row-pointer fields now have focused return
coverage for single fields, row-pointer array fields, nested paths, adjusted
parameters, forwarding, const preservation, expired-owner rejection, and
non-evaluating `sizeof`. The same slice closes a demonstrated conformance
defect: an extra subscript through a returned scalar row pointer was accepted
in non-evaluating `sizeof` because the generic type match treated two scalar
operands as valid subscript arithmetic. Scalar/scalar `Subscript` nodes are now
rejected in evaluated and unevaluated routes. Whole row-pointer-array returns
remain a separate representation boundary; direct fixed 2D aggregate-array fields
such as `struct Pair values[2][2]` are covered by the completed slice above.
Added focused regressions and a warning-free native C11 fixture; the complete host/Docker gate passes. See
[`references/cust-aggregate-field-row-pointer-returns.md`](../references/cust-aggregate-field-row-pointer-returns.md)
for the representation and regression boundary.

## Completed semantic slice: direct aggregate row-pointer returns

Direct fixed 2D `struct`/`union` row-pointer returns now accept declarators
such as `struct Pair (*get_row(void))[2]` and `union Number (*get_row(void))[2]`,
alongside the typedef-backed `Row *get_row(void)` form. Return evaluation,
prototypes, forwarding, direct subscripting, selected-row decay, row arithmetic,
dereference decay, and non-evaluating `sizeof` preserve aggregate type, row
width, owner/path identity, const qualification, bounds, and lifetime checks.
General pointer-to-array returns, higher dimensions, and deeper pointer
derivatives remain excluded; direct fixed 2D aggregate-array fields are covered
separately above. Added focused valid/invalid regressions and warning-free native
C11 fixtures; the complete host/Docker gate passes.

## Completed semantic slice: direct 2D aggregate row decay

Direct fixed `struct`/`union` `[rows][columns]` objects now decay a selected row
such as `values[row]` to a bounded pointer to the aggregate element type. The
slice covers initialization and forwarding to `struct T *` parameters, scalar
and embedded-array field access, bounded memory intrinsics, const/lifetime
checks, flattened pointer identity, pointer arithmetic/subtraction, and valid
one-past-row formation without dereference. Row boundaries remain enforced for
field addresses and nested field decay; general row-pointer arrays, deeper
pointer derivatives, and whole row-pointer-array returns remain separate
boundaries. Direct fixed 2D aggregate-array fields are covered by the completed
slice above. Added focused valid/invalid regressions and a warning-free native
C11 fixture; the complete host and Docker gate passes.

## Completed semantic slice: two-dimensional aggregate type queries

Direct named and anonymous `struct`/`union` fixed `[rows][columns]` type names
now work in `sizeof` and `_Alignof`, including constant-expression dimensions.
The implementation reuses recursive aggregate size/alignment metadata and does
not introduce runtime storage or host addresses. Higher dimensions, pointer-to-
array suffixes, casts, and typedef-declarator composition remain separate
boundaries. Focused valid/invalid tests and a warning-free native C11 fixture
cover the slice.

## First investigation: `double` pointer-to-row typedefs (completed)

The previously rejected `typedef double (*Row)[2];` over an existing fixed two-dimensional `double` object is now supported:

```c
typedef double (*Row)[2];
int main(void) {
    double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
    Row row = values;
    return (int)row[1][0];
}
```

Cust previously reported `double pointer-to-row typedef aliases are not supported` at the typedef; a C11 compiler accepts this sample and it returns 3. The existing typed row-pointer metadata now admits `double` aliases without host addresses. Local objects, parameter/return aliases, row-scaled indexing/arithmetic, const pointees and slots, bounds/lifetime checks, and non-evaluating `sizeof` have focused tests; a warning-clean native fixture is registered. Direct double row-pointer function declarators are completed below; aggregate fields remain a separate investigation, while recursive pointer derivatives retain targeted rejection.

The direct `double` row-pointer **function** declarator slice is also complete: `int read(double (*rows)[2])` and `double (*advance(double (*rows)[2]))[2]` reuse the same row-width/const/lifetime metadata and interpreter-owned storage without any host pointer path. Focused RED/GREEN tests prove direct parameters and returns, named/unnamed prototypes, binary64 writes, unevaluated `sizeof`, width/qualification/bounds/expired-owner rejection; a strict C11 compiler-oracle fixture matches Cust. Named 2D-double row addresses `&values[i]` now reuse the same row-pointer identity as `values+i`, including const, width, owner, bounds, and non-evaluating `sizeof` checks. Direct aggregate-field 2D-double row addresses `&table.rows[i]` preserve row width and owner/path through the existing field-backed array pointer, including evaluated indexing and non-evaluating `sizeof`; arrow-backed `&owner->rows[i]` also offsets that typed field base instead of a scalar element pointer. Indexed aggregate-array `&tables[j].rows[i]` now retains the selected element's typed row base, index-once behavior, copy isolation, owner/const/width/bounds/lifetime checks and non-evaluating `sizeof`. For a compound literal, `&((struct Table){...}).rows[i]` now keeps the hidden aggregate alive for the row pointer’s block lifetime. Whole-array addresses and recursive pointer derivatives remain outside this support. The previously suspected middle-row indexing gap was checked: `(row - 1)[0][1]` and `row[-1][1]` both address the same live row and return the expected value, so no implementation gap remains there. Direct `struct View { double (*rows)[2]; };` fields now reuse the existing pointer-slot/`Array2DRow` representation with field-only row-width metadata rather than new storage enum variants. Initialization, by-value copy/call, direct reads/writes, slot assignment, const/width/bounds handling, and non-evaluating `sizeof` have focused coverage; the registered warning-free C11 fixture matches native execution. Embedded aggregate-element subscripts such as `views.items[0].rows[-1][1]` now reuse the existing pointer-slot/`Array2DRow` representation, including direct, arrow, root-element, and nested embedded-array routes; unions, pointer arrays, recursive derivatives, and whole-object byte access remain excluded. See [`references/cust-pointer-to-row-aggregate-fields-design.md`](../references/cust-pointer-to-row-aggregate-fields-design.md) for the representation and remaining acceptance phases; do not extend the guard without classifier/evaluator parity and explicit boundaries.

## Completed semantic slice: fixed 2D scalar element addresses

Fixed two-dimensional `int`, `double`, `char`, and `_Bool` objects now support
addresses of individual scalar elements, including `&values[row][column]` and
addresses selected through fixed 2D fields and direct, embedded-element, or
pointer-field row views. The parser reuses the existing checked row base plus
column addition, so no new pointer storage or host-address path is introduced.
Runtime indexes evaluate once, non-evaluating `sizeof` leaves indexes and
pointer operands untouched, and existing const, row/column bounds, owner/path,
and lifetime checks remain enforced. Whole-row addresses, recursive derivatives,
pointer arrays, and arbitrary multidimensional objects remain excluded. Existing
union-backed fixed 2D scalar fields retain their supported storage behavior.
See `references/cust-two-dimensional-scalar-element-addresses.md`.

## Completed semantic slice: typedef-derived row-pointer struct fields

Typedef aliases such as `typedef int (*Row)[2];` can now be used directly as
`struct View { Row rows; };`. The alias metadata lowers to the existing
pointer-slot/`Array2DRow` representation with `row_columns` width metadata; no
new storage variant or host pointer path is needed. Direct and embedded-element
access, copies/calls, slot assignment, alias and explicit slot/pointee
const behavior, width/bounds/lifetime checks, and non-evaluating `sizeof` are
covered by focused tests and a warning-free native C11 fixture covering `int`,
`double`, `char`, and `_Bool` element types. Union fields, row-pointer arrays,
explicit deeper derivatives, recursive derivatives, and whole-object byte access
through row-pointer fields remain excluded. See
`references/cust-pointer-to-row-typedef-aggregate-fields.md`.

## Completed semantic slice: typedef-derived row-pointer union fields

Single-field unions such as `union View { Row rows; };` now preserve the same
typedef-derived `Array2DPointer` metadata as struct fields while retaining the
union's shared-storage behavior. All four existing scalar row element types
(`int`, `double`, `char`, and `_Bool`) support initialization, direct, indexed,
arrow, embedded-array, copy, slot-assignment, const, bounds/lifetime, and
non-evaluating `sizeof` routes. A warning-free native C11 fixture matches Cust.
Actual union-backed `double *` conversions remain rejected; recognizing a
metadata-proven row pointer must not bypass that safety boundary. Row-pointer
arrays, explicit and recursive deeper derivatives, multi-field layout
transformation, and whole-object byte access through row-pointer fields remain
excluded. See `references/cust-pointer-to-row-typedef-aggregate-fields.md`.

## Completed semantic slice: 2D `char`/`_Bool` row-pointer aggregate fields

Direct struct fields `char (*rows)[C]` and `_Bool (*rows)[C]` now reuse the
existing pointer-slot/`Array2DRow` representation and preserve the parsed element
type. Initialization, copies/calls, direct and embedded-element access, slot
assignment, const slot/pointee separation, width/bounds/lifetime checks, and
non-evaluating `sizeof` have focused coverage plus a warning-free native C11
fixture. The new element types are struct-only; pointer arrays, typedef-derived
row fields, recursive derivatives, and whole-object byte access through row-pointer
fields remain excluded. See
[`references/cust-pointer-to-row-char-bool-aggregate-fields.md`](../references/cust-pointer-to-row-char-bool-aggregate-fields.md).

## Completed semantic slice: 2D `int` row-pointer aggregate fields

Direct `struct View { int (*rows)[C]; };` fields now reuse the existing
pointer-slot/`Array2DRow` representation alongside the completed `double` field
slice. Initialization, by-value copies/calls, direct and embedded-element
reads/writes, slot assignment, separate const slot/pointee behavior, row-width
and bounds checks, owner lifetime, and non-evaluating `sizeof` have focused
coverage plus a warning-free native C11 fixture. Unions, pointer arrays,
typedef-derived row fields, recursive derivatives, and whole-object byte access
through row-pointer fields remain excluded. See
[`references/cust-pointer-to-row-int-aggregate-fields.md`](../references/cust-pointer-to-row-int-aggregate-fields.md).

## Completed semantic slice: standalone 2D `_Bool` object bytes

Direct standalone fixed-size `_Bool values[R][C]` objects now support the bounded
`memcpy`, `memmove`, `memcmp`, `memset`, and `memchr` intrinsics over Cust's
deterministic one-byte cells. The implementation reuses the existing flat array
byte representation and direct-root `ArrayBase` conversion, preserving owner
lifetimes, const writes, bounds/overlap checks, non-evaluating `sizeof`, flat-root
cross-row arithmetic, and matching row-pointer result conversion. Explicit row
pointers, aggregate addresses, unions, literals, casts, and general
pointer-derived views remain excluded. A warning-free native C11 fixture and
focused safety/non-evaluation tests are registered; see
[`references/cust-bounded-memory-two-dimensional-bool-object-bytes.md`](../references/cust-bounded-memory-two-dimensional-bool-object-bytes.md).

## Outcomes, in dependency order (not version promises)

| Stage | Outcome | Exit gate |
| --- | --- | --- |
| 1. Semantic boundary inventory | Choose one consequential unsupported C program family, e.g. a currently excluded pointer/output-slot operation, `double` declarator/storage combination, or aggregate object-byte layout. Document why it matters and the minimum viable storage/type representation; do not treat every possible C form as one feature. | Reproducible before-state, narrow support/rejection contract, implementation-ready valid/invalid fixtures and portable oracle expectations where possible. If the representation is not safe/tractable, record the blocker and choose another family. |
| 2. Implement a complete vertical slice | Extend parser, type/classifier, evaluator and storage paths together for the selected family. Preserve existing pointer identity, bounds, const/lifetime, value-copy, evaluation-order, and unevaluated-expression rules. | Focused tests first fail for the intended reason and then pass; valid programs execute correctly, adjacent unsupported forms fail deliberately, and any admitted expression has evaluated/non-evaluated parity. Register native-oracle fixtures only where behavior is portable and warning-free. |
| 3. Conformance and release readiness | Exercise the selected slice through declarations, calls, aggregates, aliases, conditionals, and error paths that actually apply. Update public capability/limit claims after verification, not before. | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `docker compose run --rm test`, `docker compose run --rm cust`, and `git diff --check` pass or the precise unverified gate is reported. Only then consider a release/version change; no release is implied by this roadmap. |

Repeat these stages for the next highest-value family. Cross-cutting correctness or parser-depth regressions can preempt a feature when they block safe execution or testing. Additional library intrinsics and CLI polish are subordinate to semantic coverage unless a specific user-facing need or blocker makes them higher impact. Success is a documented and tested increase in the executable C subset (or closure of a demonstrated correctness defect), not a growing inventory of tests, diagnostics, tags, or status entries.

## Boundaries to keep visible

Existing narrow tracked `T **` output slots are not a general multi-level pointer model. Supported selected byte roots are not arbitrary memory access; pointer-containing aggregates, general union layouts, and whole two-dimensional `double` objects are not automatically admitted. Deterministic Cust sizes/layout intentionally differ from many native C ABIs. System headers, general variadics/function pointers, VLAs, `float`/`long double`, and host libc/stdio are outside current scope. Expanding any of these requires an explicit representation decision, adjacent rejection tests, and a viable verification oracle—not an unqualified promise to implement full C.
