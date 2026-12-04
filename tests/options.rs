//! Options API: filter catalogs, types, auth, locales, and drift against OpenAPI / ExampleFilter.

use std::collections::BTreeSet;

use app::http::docs::openapi;
use app::http::query_filter::{
    ExampleFilter, ExampleSort, FilterLocation, FilterSide, FilterTarget, FilterType, catalogs,
};
use laravel::testing::prelude::*;
use serde_json::Value;

fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}

fn names(value: &Value) -> BTreeSet<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap().to_owned())
        .collect()
}

fn filter_named<'a>(body: &'a Value, name: &str) -> &'a Value {
    body["data"]["filters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|field| field["name"] == name)
        .unwrap_or_else(|| panic!("missing filter {name}"))
}

#[laravel::test]
async fn website_options_list_every_public_filter_with_its_type(app: Application) {
    let body = app.get("/api/options/examples").await.assert_ok().json();

    assert_eq!(body["success"], true);
    assert_eq!(body["data"]["resource"], "examples");
    assert_eq!(body["data"]["list"], "/api/examples");
    assert!(body["data"]["export"].is_null());
    assert_eq!(body["data"]["options"], "/api/options/examples");

    assert_eq!(
        names(&body["data"]["filters"]),
        ExampleFilter::CATALOG
            .query_fields(FilterSide::Website)
            .map(|field| field.name.to_owned())
            .collect()
    );
    assert!(!names(&body["data"]["filters"]).contains("publish"));
    assert!(!names(&body["data"]["filters"]).contains("x-locale"));

    let locale = &body["data"]["locale"];
    assert_eq!(locale["name"], "x-locale");
    assert_eq!(locale["in"], "header");
    assert_eq!(locale["type"], "enum");
    assert_eq!(locale["required"], false);
    assert_eq!(locale["default"], "en");

    let page = filter_named(&body, "page");
    assert_eq!(page["type"], "integer");
    assert_eq!(page["in"], "query");
    assert_eq!(page["default"], 1);
    assert_eq!(page["minimum"], 1);
    assert_eq!(page["usedOn"], serde_json::json!(["list"]));

    let limit = filter_named(&body, "limit");
    assert_eq!(limit["type"], "integer");
    assert_eq!(limit["default"], 10);
    assert_eq!(limit["maximum"], 200);

    let sort = filter_named(&body, "sort");
    assert_eq!(sort["type"], "enum");
    assert_eq!(sort["default"], "id");
    let sort_values: Vec<&str> = sort["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value["value"].as_str().unwrap())
        .collect();
    assert_eq!(sort_values, ExampleSort::COLUMNS);

    let direction = filter_named(&body, "direction");
    assert_eq!(direction["type"], "enum");
    assert_eq!(direction["default"], "desc");

    let search = filter_named(&body, "search");
    assert_eq!(search["type"], "string");
    assert_eq!(search["maxLength"], 100);
    assert_eq!(
        search["searchColumns"],
        serde_json::json!(["title", "description", "translations"])
    );

    assert!(body["data"]["exampleQuery"].as_str().unwrap().contains("page=1"));
    assert!(
        body["data"]["exampleUrl"]
            .as_str()
            .unwrap()
            .starts_with("/api/examples?")
    );
}

#[laravel::test]
async fn options_index_lists_the_catalog_endpoints(app: Application) {
    let body = app.get("/api/options").await.assert_ok().json();
    let resources = body["data"]["resources"].as_array().unwrap();
    assert_eq!(resources[0]["resource"], "examples");
    assert_eq!(resources[0]["website"], "/api/options/examples");
    assert_eq!(resources[0]["admin"], "/api/admin/options/examples");
}

#[laravel::test]
async fn website_options_labels_follow_x_locale(app: Application) {
    let body = app
        .get("/api/options/examples")
        .header("x-locale", "ar")
        .await
        .assert_ok()
        .assert_header("content-language", "ar")
        .json();

    assert_eq!(filter_named(&body, "search")["label"], "بحث");
    assert_eq!(body["data"]["locale"]["label"], "اللغة");
    let notes = body["data"]["notes"].as_array().unwrap();
    let notes: Vec<&str> = notes.iter().map(|note| note.as_str().unwrap()).collect();
    assert!(
        notes
            .iter()
            .any(|note| note.contains("ترويسة") || note.contains("x-locale"))
    );
}

#[laravel::test(app = admin_app)]
async fn admin_options_requires_auth_and_includes_publish(app: Application) -> laravel::Result<()> {
    app.get("/api/admin/options/examples").await.assert_unauthorized();

    let no_permissions = app::testing::admin_with(&[]).await?;
    app.get("/api/admin/options/examples")
        .acting_as(&no_permissions)
        .await
        .assert_forbidden();

    let admin = app::testing::super_admin().await?;
    let body = app
        .get("/api/admin/options/examples")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();

    assert_eq!(body["data"]["list"], "/api/admin/examples");
    assert_eq!(body["data"]["export"], "/api/admin/examples/export");
    assert_eq!(body["data"]["options"], "/api/admin/options/examples");
    assert!(names(&body["data"]["filters"]).contains("publish"));

    let publish = filter_named(&body, "publish");
    assert_eq!(publish["type"], "boolean");
    assert_eq!(publish["in"], "query");
    assert_eq!(publish["usedOn"], serde_json::json!(["list", "export"]));
    let values = publish["values"].as_array().unwrap();
    assert_eq!(values[0]["value"], true);
    assert_eq!(values[1]["value"], false);

    Ok(())
}

#[laravel::test]
async fn kill_switch_closes_admin_options_when_disabled(app: Application) {
    app.get("/api/admin/options/examples").await.assert_forbidden();
}

#[test]
fn catalog_matches_the_filter_struct_and_openapi() {
    let catalog = ExampleFilter::CATALOG;
    let filter = ExampleFilter {
        search: None,
        publish: None,
        sort: None,
        direction: None,
        limit: None,
    };
    let struct_keys: BTreeSet<String> = serde_json::to_value(filter)
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();

    let catalog_query: BTreeSet<String> = catalog
        .fields
        .iter()
        .filter(|field| field.location == FilterLocation::Query && field.name != "page")
        .map(|field| field.name.to_owned())
        .collect();
    assert_eq!(catalog_query, struct_keys, "catalog query fields vs ExampleFilter");

    assert_eq!(catalog.field("sort").unwrap().values, Some(ExampleSort::COLUMNS));
    assert_eq!(
        catalog.field("search").unwrap().search_columns,
        Some(ExampleFilter::SEARCH_COLUMNS)
    );
    assert_eq!(catalog.field("publish").unwrap().typ, FilterType::Boolean);
    assert!(!catalog.field("publish").unwrap().on_website);

    let document = openapi::document();
    let resolve = |param: &Value| match param.get("$ref") {
        Some(reference) => document
            .pointer(reference.as_str().unwrap().trim_start_matches('#'))
            .unwrap()
            .clone(),
        None => param.clone(),
    };

    for (path, side, target) in [
        ("/api/examples", FilterSide::Website, FilterTarget::List),
        ("/api/admin/examples", FilterSide::Admin, FilterTarget::List),
        ("/api/admin/examples/export", FilterSide::Admin, FilterTarget::Export),
    ] {
        let params = document["paths"][path]["get"]["parameters"].as_array().unwrap();
        let documented: BTreeSet<String> = params
            .iter()
            .map(resolve)
            .filter(|param| param["in"] == "query")
            .map(|param| param["name"].as_str().unwrap().to_owned())
            .collect();
        let expected: BTreeSet<String> = catalog
            .fields_for(side, target)
            .filter(|field| field.location == FilterLocation::Query)
            .map(|field| field.name.to_owned())
            .collect();
        assert_eq!(documented, expected, "OpenAPI query params vs catalog for {path}");
    }

    assert!(
        !document.to_string().contains("\"head\""),
        "spec should not document HEAD operations"
    );
}

#[test]
fn every_catalog_matches_openapi_query_params() {
    let document = openapi::document();
    let resolve = |param: &Value| match param.get("$ref") {
        Some(reference) => document
            .pointer(reference.as_str().unwrap().trim_start_matches('#'))
            .unwrap()
            .clone(),
        None => param.clone(),
    };

    for catalog in catalogs() {
        let path = catalog.admin_list;
        if path.is_empty() {
            continue;
        }
        let params = document["paths"][path]["get"]["parameters"]
            .as_array()
            .unwrap_or_else(|| panic!("missing GET parameters for {path}"));
        let documented: BTreeSet<String> = params
            .iter()
            .map(resolve)
            .filter(|param| param["in"] == "query")
            .map(|param| param["name"].as_str().unwrap().to_owned())
            .collect();
        let expected: BTreeSet<String> = catalog
            .fields_for(FilterSide::Admin, FilterTarget::List)
            .filter(|field| field.location == FilterLocation::Query)
            .map(|field| field.name.to_owned())
            .collect();
        assert_eq!(documented, expected, "OpenAPI query params vs catalog for {path}");

        if let Some(export) = catalog.export {
            let params = document["paths"][export]["get"]["parameters"]
                .as_array()
                .unwrap_or_else(|| panic!("missing GET parameters for {export}"));
            let documented: BTreeSet<String> = params
                .iter()
                .map(resolve)
                .filter(|param| param["in"] == "query")
                .map(|param| param["name"].as_str().unwrap().to_owned())
                .collect();
            let expected: BTreeSet<String> = catalog
                .fields_for(FilterSide::Admin, FilterTarget::Export)
                .filter(|field| field.location == FilterLocation::Query)
                .map(|field| field.name.to_owned())
                .collect();
            assert_eq!(documented, expected, "OpenAPI query params vs catalog for {export}");
        }
    }
}
