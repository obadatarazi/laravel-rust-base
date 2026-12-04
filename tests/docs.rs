//! The OpenAPI contract between the private `api_openapi` builder, the routes, and real responses.
//!
//! These tests fail when:
//! - a `/api` route in `laravel route:list` has no documented operation, or the reverse, or the
//!   methods differ (PUT/PATCH included; HEAD is answered by the app but omitted from the spec);
//! - an admin doc disagrees with the route's admin gate or permission middleware;
//! - documented query parameters differ from `ExampleFilter`, or bodies from the request structs;
//! - a documented schema or error body differs from what the app really returns;
//! - `docs/openapi.json` is stale (run `laravel openapi:generate`);
//! - a `$ref` points nowhere, or an operation repeats.

use std::collections::BTreeSet;
use std::process::Command;

use app::http::docs::builder::{Area, Group, Location, Method};
use app::http::docs::{errors, openapi, schemas};
use app::http::query_filter::{ExampleFilter, ExampleSort, FilterSide, FilterTarget};
use app::models::Example;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const MANIFEST_DIR: &str = env!("CARGO_MANIFEST_DIR");

fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}

fn keys(value: &Value) -> BTreeSet<String> {
    value
        .as_object()
        .unwrap_or_else(|| panic!("expected an object, got {value}"))
        .keys()
        .cloned()
        .collect()
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// The property names of a generated `components.schemas` entry.
fn component(name: &str) -> BTreeSet<String> {
    keys(&openapi::document()["components"]["schemas"][name]["properties"])
}

/// `laravel route:list --json` for the `/api` routes, run through the app's own binary.
fn api_routes() -> Vec<Value> {
    let output = Command::new(env!("CARGO_BIN_EXE_laravel-rust-base"))
        .args(["route:list", "--json", "--path=api"])
        .current_dir(MANIFEST_DIR)
        .output()
        .expect("route:list runs");

    assert!(
        output.status.success(),
        "route:list failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let routes: Vec<Value> = serde_json::from_slice(&output.stdout).expect("route:list --json is JSON");

    routes
        .into_iter()
        .filter(|route| route["uri"].as_str().unwrap().starts_with("/api"))
        .collect()
}

/// `{example:slug}` → `{example}`, the OpenAPI form.
fn openapi_path(uri: &str) -> String {
    let mut path = String::new();
    let mut in_param = false;
    let mut skipping = false;

    for character in uri.chars() {
        match character {
            '{' => in_param = true,
            '}' => (in_param, skipping) = (false, false),
            ':' if in_param => skipping = true,
            _ => {}
        }

        if !skipping {
            path.push(character);
        }
    }

    path
}

/// `(method, path)` for every method of every `/api` route, including HEAD from `route:list`.
fn routed() -> Vec<(Method, String, Value)> {
    api_routes()
        .into_iter()
        .flat_map(|route| {
            let path = openapi_path(route["uri"].as_str().unwrap());

            route["methods"]
                .as_array()
                .unwrap()
                .iter()
                .map(|method| {
                    let name = method.as_str().unwrap();
                    let method = Method::parse(name).unwrap_or_else(|| panic!("unknown method {name}"));
                    (method, path.clone(), route.clone())
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The parameter names an operation documents in one location.
fn param_names(path: &str, method: &str, location: &str) -> BTreeSet<String> {
    let document = openapi::document();

    document["paths"][path][method]["parameters"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|param| match param.get("$ref") {
            Some(reference) => document
                .pointer(reference.as_str().unwrap().trim_start_matches('#'))
                .unwrap()
                .clone(),
            None => param.clone(),
        })
        .filter(|param| param["in"] == location)
        .map(|param| param["name"].as_str().unwrap().to_owned())
        .collect()
}

/// `ExampleFilter`'s query keys. Adding a field to the struct breaks this literal on purpose.
fn filter_keys() -> BTreeSet<String> {
    let filter = ExampleFilter {
        search: None,
        publish: None,
        sort: None,
        direction: None,
        limit: None,
    };

    keys(&serde_json::to_value(filter).unwrap())
}

// Routes and methods.

#[test]
fn route_parameters_become_openapi_parameters() {
    assert_eq!(
        openapi_path("/api/examples/slug/{example:slug}"),
        "/api/examples/slug/{example}"
    );
    assert_eq!(openapi_path("/api/examples/{example}"), "/api/examples/{example}");
}

#[test]
fn spec_methods_match_route_list_exactly() {
    // The app answers HEAD on every GET; the spec omits HEAD on purpose (Swagger UI).
    let routed: BTreeSet<(Method, String)> = routed()
        .into_iter()
        .filter(|(method, _, _)| *method != Method::Head)
        .map(|(m, p, _)| (m, p))
        .collect();
    let documented: BTreeSet<(Method, String)> = openapi::api().routes().into_iter().collect();

    assert!(routed.len() >= 18, "route:list returned too few routes: {routed:?}");

    let undocumented: Vec<_> = routed.difference(&documented).collect();
    let unrouted: Vec<_> = documented.difference(&routed).collect();

    assert!(
        undocumented.is_empty(),
        "routes/methods with no docs; declare them in src/http/handlers/api/openapi: {undocumented:?}"
    );
    assert!(unrouted.is_empty(), "documented methods with no route: {unrouted:?}");
}

#[test]
fn the_document_has_one_operation_per_routed_method() {
    let document = openapi::document();

    for (method, path, _) in routed() {
        if method == Method::Head {
            assert!(
                document["paths"][&path].get("head").is_none(),
                "HEAD {path} should be omitted from the spec"
            );
            continue;
        }
        assert!(
            document["paths"][&path].get(method.as_str()).is_some(),
            "{} {path} missing from the document",
            method.as_str()
        );
    }
}

#[test]
fn the_spec_omits_head_even_though_get_answers_it() {
    let document = openapi::document();

    for (path, item) in document["paths"].as_object().unwrap() {
        assert!(
            item.get("head").is_none(),
            "{path} should not document HEAD in the spec (the app still answers it)"
        );
    }
}

#[test]
fn put_and_patch_document_the_same_update() {
    let item = &openapi::document()["paths"]["/api/admin/examples/{example}"];

    assert_eq!(item["put"]["requestBody"], item["patch"]["requestBody"]);
    assert_eq!(item["put"]["responses"], item["patch"]["responses"]);
    assert_eq!(item["put"]["operationId"], "admin.examples.update");
    assert_eq!(item["patch"]["operationId"], "admin.examples.update.patch");
}

#[test]
fn admin_docs_match_the_admin_middleware() {
    let routes = routed();

    for (method, id, operation) in openapi::api().operations() {
        let (_, _, route) = routes
            .iter()
            .find(|(m, p, _)| *m == method && *p == operation.path)
            .unwrap_or_else(|| panic!("no route for {id}"));

        let middleware = route["middleware"].to_string();

        assert_eq!(
            middleware.contains("ensure_admin_api_enabled"),
            operation.area == Area::Admin,
            "{id}: area vs ensure_admin_api_enabled"
        );
        assert_eq!(
            middleware.contains("ensure_permission"),
            operation.permission.is_some(),
            "{id}: permission vs ensure_permission"
        );
        assert_eq!(
            middleware.contains("AuthenticateVia<app::http::guards::AdminTokens>"),
            operation.authenticated,
            "{id}: documented security vs the bearer guard"
        );
        assert_eq!(
            middleware.contains("ensure_admin_user"),
            operation.authenticated,
            "{id}: documented security vs ensure_admin_user"
        );
    }

    let document = openapi::document();
    assert_eq!(
        document["components"]["securitySchemes"]["bearerAuth"]["scheme"],
        "bearer"
    );
}

#[test]
fn operations_are_unique() {
    let api = openapi::api();

    let routes = api.routes();
    let unique: BTreeSet<_> = routes.iter().collect();
    assert_eq!(unique.len(), routes.len(), "a method/path is documented twice");

    let ids: Vec<String> = api.operations().map(|(_, id, _)| id).collect();
    let unique: BTreeSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len(), "an operation id repeats");
}

#[test]
fn every_ref_resolves() {
    fn walk(value: &Value, spec: &Value) {
        match value {
            Value::Object(map) => {
                if let Some(Value::String(reference)) = map.get("$ref") {
                    assert!(
                        spec.pointer(reference.trim_start_matches('#')).is_some(),
                        "{reference} points nowhere"
                    );
                }
                map.values().for_each(|value| walk(value, spec));
            }
            Value::Array(items) => items.iter().for_each(|value| walk(value, spec)),
            _ => {}
        }
    }

    let spec = openapi::document();
    walk(&spec, &spec);
}

#[test]
fn the_committed_spec_is_up_to_date() {
    let committed = std::fs::read_to_string(format!("{MANIFEST_DIR}/docs/openapi.json")).unwrap_or_default();

    assert!(
        committed == openapi::to_pretty_json(),
        "docs/openapi.json is out of date; run `laravel openapi:generate`"
    );
}

// Requests.

#[test]
fn documented_query_parameters_match_the_filter() {
    let filter = filter_keys();
    let without = |name: &str| {
        filter
            .iter()
            .filter(|key| *key != name)
            .cloned()
            .collect::<BTreeSet<_>>()
    };

    let mut admin = filter.clone();
    admin.insert("page".into());
    assert_eq!(param_names("/api/admin/examples", "get", "query"), admin);

    // The website list always adds `publish = true`, so `publish` is not offered there.
    let mut website = without("publish");
    website.insert("page".into());
    assert_eq!(param_names("/api/examples", "get", "query"), website);

    // Export has no paging.
    assert_eq!(
        param_names("/api/admin/examples/export", "get", "query"),
        without("limit")
    );

    assert_eq!(param_names("/api/examples", "get", "header"), set(&["x-locale"]));
    assert_eq!(
        param_names("/api/admin/examples/{example}", "patch", "path"),
        set(&["example"])
    );
    assert_eq!(
        param_names("/api/examples/slug/{example}", "get", "path"),
        set(&["example"])
    );
}

#[test]
fn every_operation_documents_the_language_header_and_content_language() {
    let document = openapi::document();

    for (method, id, operation) in openapi::api().operations() {
        let method = method.as_str();
        assert_eq!(
            param_names(&operation.path, method, "header"),
            set(&["x-locale"]),
            "{id}: x-locale"
        );

        let responses = document["paths"][&operation.path][method]["responses"]
            .as_object()
            .unwrap();
        for (status, response) in responses {
            let response = match response.get("$ref") {
                Some(reference) => document
                    .pointer(reference.as_str().unwrap().trim_start_matches('#'))
                    .unwrap(),
                None => response,
            };
            if method != "head" || status.starts_with('2') {
                assert!(
                    response["headers"]["Content-Language"].is_object(),
                    "{id} {status}: Content-Language"
                );
            }
        }
    }

    let header = &document["components"]["parameters"]["x-locale"];
    assert_eq!(header["in"], "header");
    assert_eq!(header["schema"]["enum"], json!(app::i18n::Locale::CODES));
}

#[test]
fn documented_sort_columns_match_the_filter() {
    for column in ExampleSort::COLUMNS {
        assert!(
            serde_json::from_value::<ExampleSort>(Value::from(*column)).is_ok(),
            "sort column {column} is documented but ExampleSort rejects it"
        );
    }
}

#[test]
fn documented_query_parameters_match_the_options_catalog() {
    let catalog = ExampleFilter::CATALOG;
    let names = |side, target| {
        catalog
            .fields_for(side, target)
            .filter(|field| field.location == app::http::query_filter::FilterLocation::Query)
            .map(|field| field.name.to_owned())
            .collect::<BTreeSet<_>>()
    };

    assert_eq!(
        param_names("/api/examples", "get", "query"),
        names(FilterSide::Website, FilterTarget::List)
    );
    assert_eq!(
        param_names("/api/admin/examples", "get", "query"),
        names(FilterSide::Admin, FilterTarget::List)
    );
    assert_eq!(
        param_names("/api/admin/examples/export", "get", "query"),
        names(FilterSide::Admin, FilterTarget::Export)
    );
}

#[test]
fn bodies_are_documented_on_the_write_operations() {
    let document = openapi::document();
    let body = |path: &str, method: &str| document["paths"][path][method]["requestBody"]["content"].clone();

    assert_eq!(
        keys(&body("/api/admin/examples", "post")),
        set(&[
            "application/json",
            "application/x-www-form-urlencoded",
            "multipart/form-data",
        ])
    );
    assert_eq!(
        keys(&body("/api/admin/examples/{example}", "patch")),
        set(&[
            "application/json",
            "application/x-www-form-urlencoded",
            "multipart/form-data",
        ])
    );
    assert_eq!(
        keys(&body("/api/admin/examples/bulk-delete", "post")),
        set(&["application/json"])
    );

    let store = &document["components"]["schemas"]["StoreExampleRequest"];
    assert_eq!(store["required"], json!(["title"]));
    assert_eq!(
        keys(&store["properties"]),
        set(&["title", "description", "publish", "image", "translations"])
    );
    assert_eq!(store["properties"]["image"]["format"], "binary");

    let update = &document["components"]["schemas"]["UpdateExampleRequest"];
    assert_eq!(update["required"], json!([]));
    assert_eq!(
        keys(&update["properties"]),
        set(&[
            "title",
            "description",
            "publish",
            "image",
            "removeImage",
            "translations"
        ])
    );
}

#[laravel::test(app = admin_app)]
async fn documented_body_fields_are_the_ones_the_api_reads(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    // Store: the documented required fields are exactly the ones validation demands.
    let missing = app
        .post("/api/admin/examples")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .json();
    let required: BTreeSet<String> = schemas::STORE_EXAMPLE
        .fields
        .iter()
        .filter(|field| field.required)
        .map(|field| field.name.to_owned())
        .collect();
    assert_eq!(keys(&missing["errors"]), required);

    // Every documented store field is read.
    let created = app
        .post("/api/admin/examples")
        .acting_as(&admin)
        .json(json!({ "title": "Documented", "description": "Text", "publish": true }))
        .await
        .assert_status(201)
        .json();
    assert_eq!(created["data"]["description"], "Text");
    assert_eq!(created["data"]["publish"], true);

    // A form body works where documented.
    app.post("/api/admin/examples")
        .acting_as(&admin)
        .form(json!({ "title": "From a form" }))
        .await
        .assert_status(201);

    // Every documented update field is read, alone, through PUT and PATCH.
    let id = created["data"]["id"].as_i64().unwrap();
    let uri = format!("/api/admin/examples/{id}");

    app.put(&uri)
        .acting_as(&admin)
        .json(json!({ "title": "Put title" }))
        .await
        .assert_ok()
        .assert_json_path("data.title", "Put title");
    app.patch(&uri)
        .acting_as(&admin)
        .json(json!({ "publish": false }))
        .await
        .assert_ok()
        .assert_json_path("data.publish", false);
    app.patch(&uri)
        .acting_as(&admin)
        .json(json!({ "description": null }))
        .await
        .assert_ok()
        .assert_json_path("data.description", Value::Null);

    // Bulk delete reads `ids`.
    app.post("/api/admin/examples/bulk-delete")
        .acting_as(&admin)
        .json(json!({ "ids": [id] }))
        .await
        .assert_ok()
        .assert_json_path("data.deletedIds", json!([id]));

    Ok(())
}

// Responses.

#[test]
fn generated_schemas_follow_the_schema_docs() {
    for schema in [schemas::EXAMPLE, schemas::WEBSITE_EXAMPLE] {
        for group in [Group::List, Group::Details] {
            let documented: BTreeSet<String> = schema.fields(group).map(|f| f.name.to_owned()).collect();
            assert_eq!(component(&schema.component(group)), documented);
        }
    }

    assert_eq!(
        component("BulkDeleteResult"),
        set(&schemas::BULK_DELETE_RESULT.property_names())
    );
    assert_eq!(component("Ping"), set(&schemas::PING.property_names()));
    assert_eq!(component("Locales"), set(&schemas::LOCALES.property_names()));
    assert_eq!(component("AdminUser"), set(&schemas::ADMIN_USER.property_names()));
    assert_eq!(component("AdminToken"), set(&schemas::ADMIN_TOKEN.property_names()));
    assert_eq!(component("Logout"), set(&schemas::LOGOUT.property_names()));
    assert_eq!(component("OptionsIndex"), set(&schemas::OPTIONS_INDEX.property_names()));
    assert_eq!(
        component("FilterOptions"),
        set(&schemas::FILTER_OPTIONS.property_names())
    );

    let page = &openapi::document()["components"]["schemas"]["ExampleListPage"];
    assert_eq!(
        keys(&page["properties"]["pagination"]["properties"]),
        set(&schemas::PAGINATION.property_names())
    );
}

#[laravel::test(app = admin_app)]
async fn admin_json_matches_the_generated_schemas(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    let example = Example::factory().create().await?;

    let details = app
        .get(format!("/api/admin/examples/{}", example.id))
        .acting_as(&admin)
        .await
        .json();
    let list = app.get("/api/admin/examples").acting_as(&admin).await.json();

    assert_eq!(keys(&details), component("ExampleDetailsResponse"));
    assert_eq!(keys(&details["data"]), component("ExampleDetails"));
    assert_eq!(keys(&list), component("ExampleListPage"));
    assert_eq!(keys(&list["pagination"]["items"][0]), component("ExampleList"));

    let bulk = app
        .post("/api/admin/examples/bulk-delete")
        .acting_as(&admin)
        .json(json!({ "ids": [example.id, 999] }))
        .await
        .json();
    assert_eq!(keys(&bulk["data"]), component("BulkDeleteResult"));

    let login = app
        .post("/api/admin/auth/login")
        .json(json!({ "email": admin.email, "password": "password" }))
        .await
        .json();
    assert_eq!(keys(&login), component("AdminTokenResponse"));
    assert_eq!(keys(&login["data"]), component("AdminToken"));
    assert_eq!(keys(&login["data"]["user"]), component("AdminUser"));

    let token = login["data"]["token"].as_str().unwrap().to_owned();
    let me = app
        .get("/api/admin/auth/me")
        .header("authorization", format!("Bearer {token}"))
        .await
        .json();
    assert_eq!(keys(&me["data"]), component("AdminUser"));

    let logout = app
        .post("/api/admin/auth/logout")
        .header("authorization", format!("Bearer {token}"))
        .await
        .json();
    assert_eq!(keys(&logout["data"]), component("Logout"));

    let options = app.get("/api/admin/options/examples").acting_as(&admin).await.json();
    assert_eq!(keys(&options["data"]), component("FilterOptions"));

    Ok(())
}

#[laravel::test]
async fn website_json_matches_the_generated_schemas(app: Application) -> laravel::Result<()> {
    let example = Example::factory().create().await?;

    let details = app.get(format!("/api/examples/{}", example.id)).await.json();
    let list = app.get("/api/examples").await.json();
    let ping = app.get("/api/ping").await.json();

    assert_eq!(keys(&details["data"]), component("WebsiteExampleDetails"));
    assert_eq!(keys(&list["pagination"]["items"][0]), component("WebsiteExampleList"));
    assert_eq!(keys(&ping), component("PingResponse"));
    assert_eq!(keys(&ping["data"]), component("Ping"));

    let locales = app.get("/api/locales").await.json();
    assert_eq!(keys(&locales["data"]), component("Locales"));
    assert_eq!(
        keys(&locales["data"]["supported"][0]),
        set(&["code", "name", "direction"])
    );

    let options_index = app.get("/api/options").await.json();
    assert_eq!(keys(&options_index["data"]), component("OptionsIndex"));

    let options = app.get("/api/options/examples").await.json();
    assert_eq!(keys(&options["data"]), component("FilterOptions"));

    Ok(())
}

#[laravel::test]
async fn head_answers_like_get_without_a_body(app: Application) -> laravel::Result<()> {
    let example = Example::factory().create().await?;

    for uri in [
        "/api/ping".to_owned(),
        "/api/examples".to_owned(),
        format!("/api/examples/{}", example.id),
    ] {
        let response = app.request(laravel::http::Method::HEAD, &uri).await;
        response.assert_ok();
        assert!(response.text().is_empty(), "HEAD {uri} sent a body");
    }

    app.request(laravel::http::Method::HEAD, "/api/examples/999")
        .await
        .assert_not_found();

    Ok(())
}

// Errors: every documented example is the body the renderer really sends.

fn documented_error(key: &str) -> Value {
    errors::examples()
        .into_iter()
        .find(|error| error.key == key)
        .unwrap_or_else(|| panic!("no documented error {key}"))
        .example
}

#[laravel::test]
async fn documented_errors_match_the_renderer_without_admin(app: Application) {
    // The switch is off: one of the 403 bodies `AdminForbidden` describes.
    app.get("/api/admin/examples")
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "success": false, "error": "Forbidden" }));

    app.get("/api/examples/999")
        .await
        .assert_not_found()
        .assert_exact_json(documented_error("NotFound"));
    app.get("/api/nope")
        .await
        .assert_not_found()
        .assert_exact_json(documented_error("NotFound"));

    app.post("/api/ping")
        .await
        .assert_status(405)
        .assert_header("allow", "GET,HEAD")
        .assert_exact_json(documented_error("MethodNotAllowed"));
}

#[laravel::test(app = admin_app)]
async fn documented_errors_match_the_renderer_with_admin(app: Application) {
    let admin = app::testing::super_admin().await.unwrap();

    app.post("/api/admin/examples")
        .acting_as(&admin)
        .header("content-type", "application/json")
        .body("{bad")
        .await
        .assert_status(400)
        .assert_exact_json(documented_error("BadRequest"));

    let big = json!({ "title": "big", "description": "x".repeat(3 * 1024 * 1024) }).to_string();
    app.post("/api/admin/examples")
        .acting_as(&admin)
        .header("content-type", "application/json")
        .body(big)
        .await
        .assert_status(413)
        .assert_exact_json(documented_error("PayloadTooLarge"));

    app.post("/api/admin/examples")
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(documented_error("ValidationFailed"));

    app.get("/api/admin/examples/999")
        .acting_as(&admin)
        .await
        .assert_not_found()
        .assert_exact_json(documented_error("NotFound"));

    app.patch("/api/admin/examples")
        .acting_as(&admin)
        .await
        .assert_status(405)
        .assert_header("allow", "GET,HEAD,POST")
        .assert_exact_json(documented_error("MethodNotAllowed"));

    app.get("/api/admin/examples")
        .await
        .assert_unauthorized()
        .assert_exact_json(documented_error("Unauthenticated"));

    let no_permissions = app::testing::admin_with(&[]).await.unwrap();
    app.get("/api/admin/examples")
        .acting_as(&no_permissions)
        .await
        .assert_forbidden()
        .assert_exact_json(documented_error("AdminForbidden"));

    for attempt in 1..=6 {
        let response = app
            .post("/api/admin/auth/login")
            .json(json!({ "email": admin.email, "password": "wrong password" }))
            .await;

        match attempt {
            6 => response
                .assert_status(429)
                .assert_exact_json(documented_error("TooManyRequests")),
            _ => response
                .assert_unauthorized()
                .assert_exact_json(documented_error("InvalidCredentials")),
        };
    }
}

#[test]
fn every_operation_lists_the_errors_it_can_return() {
    let document = openapi::document();

    for (method, id, operation) in openapi::api().operations() {
        let responses = &document["paths"][&operation.path][method.as_str()]["responses"];
        let mut expected = BTreeSet::from(["500".to_owned()]);

        if operation.area == Area::Admin {
            expected.insert("403".into());
        }
        if operation.authenticated || id == errors::LOGIN_OPERATION {
            expected.insert("401".into());
        }
        if id == errors::LOGIN_OPERATION {
            expected.insert("429".into());
        }
        if operation.has_path_params() {
            expected.insert("404".into());
        }
        if operation.body.is_some() {
            expected.extend(["400".to_owned(), "413".to_owned(), "422".to_owned()]);
        }

        let errors: BTreeSet<String> = keys(responses)
            .into_iter()
            .filter(|status| !status.starts_with('2'))
            .collect();
        assert_eq!(errors, expected, "{id}");

        let params_in_path = operation.params.iter().filter(|p| p.location == Location::Path).count();
        assert_eq!(
            params_in_path,
            operation.path.matches('{').count(),
            "{id}: path parameters"
        );
    }
}

// Serving.

#[laravel::test]
async fn the_spec_and_the_ui_are_served(app: Application) {
    let served = app.get("/openapi.json").await.assert_ok().json();
    assert_eq!(served, openapi::document());

    app.get("/docs")
        .await
        .assert_ok()
        .assert_see("swagger-ui-bundle.js")
        .assert_see("swagger-init.js")
        .assert_see("swagger-docs.css")
        .assert_see("/api/options/examples")
        .assert_see("Parameters");

    for asset in [
        "public/vendor/swagger-ui/swagger-ui-bundle.js",
        "public/vendor/swagger-ui/swagger-ui.css",
        "public/js/swagger-init.js",
        "public/css/swagger-docs.css",
    ] {
        assert!(
            std::path::Path::new(MANIFEST_DIR).join(asset).is_file(),
            "{asset} missing"
        );
    }
}

#[laravel::test]
async fn the_generate_command_writes_and_checks_the_file(app: Application) {
    let path = std::env::temp_dir().join(format!("openapi-{}.json", std::process::id()));
    let path_text = path.display().to_string();

    std::fs::write(&path, "stale").unwrap();
    app.command_args(["openapi:generate", "--check", "--output", &path_text])
        .await
        .assert_failed();

    app.command_args(["openapi:generate", "--output", &path_text])
        .await
        .assert_successful();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), openapi::to_pretty_json());

    app.command_args(["openapi:generate", "--check", "--output", &path_text])
        .await
        .assert_successful();

    std::fs::remove_file(&path).ok();
}
