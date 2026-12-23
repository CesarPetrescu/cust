# Struct-array field owner metadata

- In struct-element pointer lookup, inspect `Value::Pointer` by reference and clone only its pointer payload. Cloning the whole `Value` deep-clones a `StructArray` on every element access and makes loops over `boxes[i].field` quadratic.
- Keep whole-struct/array pointer identity canonical: use the root `StructElement` identity with index `0` plus the array-relative byte offset. Use `ArrayPointerOwner::element_index` only to select the stored field; do not substitute it into the canonical identity.
- Store `ArrayPointerOwner` behind `Box` in pointer variants. Inline element/path metadata enlarged recursive interpreter frames enough to overflow the existing small-stack depth regression; boxing preserves provenance without weakening the depth limit.
- Verify with `struct_array_element_field_access_scales_linearly`, `whole_struct_review_canonicalizes_owned_fields_inside_struct_arrays`, and `union_provenance_review_analysis_has_a_deterministic_call_depth_limit`, followed by the canonical local/Docker gate.
