# Features

One folder per feature. Each README says: what AromaCare does, what this base includes
(**Included**, **Stub**, or **Not included**), where the code is, and how to remove it.

| Feature | Status |
| --- | --- |
| [health](health/README.md) | Included |
| [auth](auth/README.md) | Included: admin bearer tokens with refresh rotation, password reset, 2FA, logout everywhere, change password, role/user APIs, `install` / `admin:create`. Not an audited product |
| [permissions](permissions/README.md) | Included, enforced: AromaCare permission names, roles, `SUPER_ADMIN` |
| [translations](translations/README.md) | Included: `x-locale` / `Accept-Language`, `en` + `ar`, translated errors, validation and example content |
| [uploads](uploads/README.md) | Included: `actions::uploads` on the `public` disk; demo on `examples.image` |
| [csv_export](csv_export/README.md) | Included |
| [email_factories](email_factories/README.md) | Included (sent in-request, not queued) |
| [query_filters](query_filters/README.md) | Included, plus the Options API (`GET /api/options/...`) that exposes filter types |
| [serialized_groups](serialized_groups/README.md) | Included (List, Details) |
| [admin_api](admin_api/README.md) | Included: bearer auth + permissions, plus an env kill switch (off by default) |
| [website_api](website_api/README.md) | Included |
| [error_format](error_format/README.md) | Included, with documented gaps |
| [openapi](openapi/README.md) | Included: Swagger UI at `/docs`, spec built from `src/http/handlers/api/openapi` |
