//! Docs for the `examples` API: website (`../examples.rs`) and admin
//! (`../admin/{examples,example_exports,example_bulk_deletes}.rs`), routed in `src/routes/api.rs`.
//!
//! One `Resource` declaration expands into index/show (GET + HEAD), store (POST), update (PUT +
//! PATCH) and destroy (DELETE); the routes outside `resource!` are custom operations. Copy this
//! file for a new resource.

use api_openapi::{Action, Group, Kind, Operation, Param, PermissionDoc, Resource, Side, Success};

use crate::constant::{Ability, Permission, PermissionSection};
use crate::http::docs::parameters;
use crate::http::docs::permission;
use crate::http::docs::schemas::{
    BULK_DELETE, BULK_DELETE_RESULT, EXAMPLE, STORE_EXAMPLE, UPDATE_EXAMPLE, WEBSITE_EXAMPLE,
};
use crate::http::query_filter::{ExampleFilter, FilterSide, FilterTarget};

fn can(ability: Ability) -> Option<PermissionDoc> {
    Some(permission(Permission::new(PermissionSection::Example, ability)))
}

/// The same mapping as `middleware_for` in `src/routes/api.rs`.
fn admin_permission(action: Action) -> Option<PermissionDoc> {
    can(match action {
        Action::Index | Action::Show => Ability::Show,
        Action::Store => Ability::Create,
        Action::Update => Ability::Update,
        Action::Destroy => Ability::Delete,
    })
}

pub fn module() -> api_openapi::Module {
    let catalog = ExampleFilter::CATALOG;
    let website_query = parameters::query_params(catalog, FilterSide::Website, FilterTarget::List);
    let admin_query = parameters::query_params(catalog, FilterSide::Admin, FilterTarget::List);
    let export_query = parameters::query_params(catalog, FilterSide::Admin, FilterTarget::Export);

    Resource::new("examples", "example")
        .tag("Examples", "The example resource. Copy it for your own resources.")
        .key(Kind::Integer, "Example id.", "1")
        .side(
            Side::website("/api", &WEBSITE_EXAMPLE)
                .actions(&[Action::Index, Action::Show])
                .list_params(&website_query)
                .note(Action::Index, "Published examples only, in the `x-locale` language when translated. Query filters (page, limit, sort, direction, search) are listed under Parameters; their types come from `GET /api/options/examples`. `search` also matches translations. Example: `/api/examples?page=1&limit=10&sort=id&direction=desc&search=hello`.")
                .note(Action::Show, "Drafts answer 404. Title and description follow `x-locale`."),
        )
        .side(
            Side::admin("/api/admin", &EXAMPLE)
                .actions(&Action::ALL)
                .list_params(&admin_query)
                .store(&STORE_EXAMPLE)
                .update(&UPDATE_EXAMPLE)
                .permissions(admin_permission)
                .note(Action::Index, "Published and drafts. Default-language fields. Query filters (including `publish`) are under Parameters; types come from `GET /api/admin/options/examples`. `search` also matches translations. Example: `/api/admin/examples?page=1&limit=10&sort=id&direction=desc&search=hello&publish=true`.")
                .note(Action::Store, "Saves `translations` in the same transaction. Optional `image` (multipart) is stored on the `public` disk under `examples/`. Emails `ADMIN_NOTIFICATION_EMAIL` when it is set. Validation messages follow `x-locale`.")
                .note(Action::Update, "Optional `image` replaces the cover; `removeImage: true` clears it. Validation messages follow `x-locale`."),
        )
        .operation(
            Operation::get(
                "/api/examples/slug/{example}",
                "examples.showBySlug",
                Success::One {
                    status: 200,
                    description: "The example.",
                    schema: &WEBSITE_EXAMPLE,
                    group: Group::Details,
                },
            )
            .summary("Show one example by slug")
            .description("Same as the id route, looked up by slug (`{example:slug}`). Drafts answer 404. Title and description follow `x-locale`.")
            .params(&[Param::path("example", Kind::String, "Example slug.", "first-example")]),
        )
        .operation(
            Operation::post(
                "/api/admin/examples/bulk-delete",
                "admin.examples.bulkDelete",
                Success::One {
                    status: 200,
                    description: "What was deleted.",
                    schema: &BULK_DELETE_RESULT,
                    group: Group::Details,
                },
            )
            .summary("Delete many examples")
            .description("Deletes the ids that exist and reports the rest.")
            .body(&BULK_DELETE)
            .admin(can(Ability::Delete)),
        )
        .operation(
            Operation::get(
                "/api/admin/examples/export",
                "admin.examples.export",
                Success::File {
                    media_type: "text/csv",
                    description: "Every matching row. Columns: id, title, slug, description, publish, createdAt, updatedAt.",
                    disposition: "attachment; filename=\"examples-YYYYMMDD-HHMMSS.csv\" (UTC)",
                },
            )
            .summary("Export examples as CSV")
            .description("Same filters as the admin list (see Parameters, and `GET /api/admin/options/examples` for types), no paging. Example: `/api/admin/examples/export?sort=id&direction=desc&search=hello&publish=true`.")
            .params(&export_query)
            .admin(can(Ability::Show)),
        )
        .into_module()
}
