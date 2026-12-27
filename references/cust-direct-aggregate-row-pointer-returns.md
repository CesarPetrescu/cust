# Direct aggregate row-pointer returns

## Scope

Cust accepts direct fixed two-dimensional aggregate row-pointer return
declarators such as:

```c
struct Pair (*get_row(void))[2];
union Number (*get_row(void))[2];
```

The direct object form is `struct Pair values[rows][columns]` (or the
corresponding union). The return expression may be the whole object, a selected
row expression already represented by the aggregate row-pointer machinery, or
a forwarded row pointer. Return evaluation preserves the named aggregate type,
column width, owner/path identity, and pointee constness. Prototypes, direct
subscripting, row arithmetic, dereference decay, and non-evaluating `sizeof`
reuse the existing bounded `StructArray2DRowElement` representation.

The slice deliberately excludes general pointer-to-array returns, aggregate
fields without their own supported row-pointer metadata, dimensions above two,
and deeper pointer derivatives. No host addresses or native ABI layout are
introduced.

## Implementation and safety

The function parser now records `AggregateRowPointerReturn` for a direct
`ReturnType::Struct` while retaining the ordinary scalar `Array2DPointer` path.
Metadata-only call classification includes `Subscript` as well as row addition
and subtraction. Pointer-value and pointee-const classifiers recognize
dereferenced aggregate row-return expressions, so writes through a returned
`const` row are rejected even when the backing object is mutable. Return
conversion still rejects incompatible aggregate types and row widths, and the
existing bounds and owner-lifetime checks remain authoritative.

## Verification

Focused regressions cover direct struct and union declarators, prototypes and
forwarding, non-evaluating `sizeof`, const-pointee writes, incompatible row
width, bounds, and expired owners. Registered warning-free C11 fixtures cover
struct forwarding and union direct return; native oracle results are 8 and 4
respectively. The canonical formatting, strict Clippy, full Cargo, compiler-
oracle, and Docker gates pass.
