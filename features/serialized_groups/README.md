# serialized_groups — Included (List, Details)

**AromaCare:** `SerializedGroup` (`List`, `Details`, `Profile`) set on the request; resources use
`$this->when($group === Details, ...)`.

**Base:**
- `src/constant/serialized_group.rs`: `SerializedGroup { List, Details }`, `is_details()`.
- `src/http/api_base/resource.rs`: `trait ApiResource<M> { fn make(model, group) -> Self; fn collection(...) }`.
- Resources (`src/http/resources/...`) use `Option` + `skip_serializing_if` for group-only fields.
- Index → List; show/store/update/destroy → Details.

Example (admin): List has `id, title, slug, publish, createdAt`; Details adds `description,
updatedAt`. Website: List has `id, title, slug, createdAt, updatedAt`; Details has `id, title,
slug, description`.

`Profile` is not included; add a variant when you need it.
