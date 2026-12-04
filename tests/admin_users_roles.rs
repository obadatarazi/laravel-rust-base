//! Users, roles, and the permissions catalog: AromaCare-style admin CRUD plus filters, export,
//! and bulk delete. Protections for `SUPER_ADMIN`, protected roles, and the last super admin
//! are kept.

use app::models::Role;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}

#[laravel::test(app = admin_app)]
async fn users_can_be_created_updated_filtered_and_deleted(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let role = create!(Role {
        code: "EDITOR",
        name: "Editor",
    })
    .await?;

    let created = app
        .post("/api/admin/users")
        .acting_as(&admin)
        .json(json!({
            "name": "Jordan",
            "email": "jordan@example.com",
            "password": "password12345",
            "password_confirmation": "password12345",
            "roleIds": [role.id],
        }))
        .await
        .assert_created()
        .json();

    let user_id = created["data"]["id"].as_i64().unwrap();
    assert_eq!(created["data"]["roles"], json!(["EDITOR"]));

    app.put(format!("/api/admin/users/{user_id}"))
        .acting_as(&admin)
        .json(json!({ "name": "Jordan Lee", "active": true }))
        .await
        .assert_ok()
        .assert_json_path("data.name", "Jordan Lee");

    let listed = app
        .get(format!(
            "/api/admin/users?search=Jordan&role={}&sort=name&direction=asc",
            role.id
        ))
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(listed["pagination"]["totalItems"], 1);
    assert_eq!(listed["pagination"]["items"][0]["id"], user_id);

    app.delete(format!("/api/admin/users/{user_id}"))
        .acting_as(&admin)
        .await
        .assert_ok();

    app.get(format!("/api/admin/users/{user_id}"))
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn the_last_super_admin_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;

    app.delete(format!("/api/admin/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_json_path("error", "The last super admin cannot be removed.");

    app.post("/api/admin/users/bulk-delete")
        .acting_as(&admin)
        .json(json!({ "ids": [admin.id] }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn users_export_and_bulk_delete_work(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let extra = app::testing::admin_with(&["PERMISSION_SHOW_EXAMPLE"]).await?;

    let response = app.get("/api/admin/users/export?is_admin=true").acting_as(&admin).await;
    response
        .assert_ok()
        .assert_header_contains("content-disposition", "users-");
    assert!(response.text().contains("email"));
    assert!(response.text().contains(&extra.email));

    let result = app
        .post("/api/admin/users/bulk-delete")
        .acting_as(&admin)
        .json(json!({ "ids": [extra.id, 9_999_999] }))
        .await
        .assert_ok()
        .json();
    assert_eq!(result["data"]["deletedCount"], 1);
    assert_eq!(result["data"]["notFoundIds"], json!([9_999_999]));

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn roles_can_be_filtered_exported_and_refused_when_protected(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let role = create!(Role {
        code: "EDITOR",
        name: "Editor",
    })
    .await?;

    let listed = app
        .get("/api/admin/roles?code=editor&search=Edit")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(listed["pagination"]["totalItems"], 1);
    assert_eq!(listed["pagination"]["items"][0]["id"], role.id);

    let response = app.get("/api/admin/roles/export?code=EDITOR").acting_as(&admin).await;
    response
        .assert_ok()
        .assert_header_contains("content-disposition", "roles-");
    assert!(response.text().contains("EDITOR"));

    let super_role = admin.roles().get().await?.into_iter().next().unwrap();
    app.post("/api/admin/roles/bulk-delete")
        .acting_as(&admin)
        .json(json!({ "ids": [super_role.id] }))
        .await
        .assert_unprocessable();

    app.post("/api/admin/roles/bulk-delete")
        .acting_as(&admin)
        .json(json!({ "ids": [role.id, 9_999_999] }))
        .await
        .assert_ok()
        .assert_json_path("data.deletedCount", 1);

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn the_permissions_catalog_is_listed_and_grouped(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;

    let listed = app
        .get("/api/admin/permissions?search=USER&section=USER&sort=name&direction=asc&limit=5")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert!(listed["pagination"]["totalItems"].as_u64().unwrap() >= 1);
    assert_eq!(listed["pagination"]["items"][0]["section"], "USER");
    assert!(
        listed["pagination"]["items"][0]["name"]
            .as_str()
            .unwrap()
            .contains("USER")
    );

    let grouped = app
        .get("/api/admin/permissions/by-section")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    let sections = grouped["data"]["sections"].as_array().unwrap();
    let names: Vec<&str> = sections.iter().map(|s| s["section"].as_str().unwrap()).collect();
    assert_eq!(names, ["EXAMPLE", "ROLE", "USER", "PERMISSION_LIST"]);

    let options = app
        .get("/api/admin/options/permissions")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(options["data"]["list"], "/api/admin/permissions");
    assert!(
        options["data"]["filters"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["name"] == "section")
    );

    let no_list = app::testing::admin_with(&["PERMISSION_SHOW_ROLE"]).await?;
    app.get("/api/admin/permissions")
        .acting_as(&no_list)
        .await
        .assert_forbidden();

    let with_list = app::testing::admin_with(&["PERMISSION_LIST"]).await?;
    app.get("/api/admin/permissions")
        .acting_as(&with_list)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn options_catalogs_for_users_and_roles_include_export(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;

    let users = app
        .get("/api/admin/options/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(users["data"]["export"], "/api/admin/users/export");
    let names: Vec<&str> = users["data"]["filters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"role"));
    assert!(names.contains(&"is_admin"));

    let roles = app
        .get("/api/admin/options/roles")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(roles["data"]["export"], "/api/admin/roles/export");
    let names: Vec<&str> = roles["data"]["filters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"code"));

    Ok(())
}
