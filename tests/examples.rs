use app::models::Example;
use laravel::http::client::Attachment;
use laravel::mail;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}

fn admin_app_with_notifications() -> Application {
    app::testing::configure()
        .with_envs([
            ("ADMIN_API_ENABLED", "true"),
            ("ADMIN_NOTIFICATION_EMAIL", "admin@example.com"),
        ])
        .create()
}

#[laravel::test]
async fn the_website_lists_only_published_examples(app: Application) -> laravel::Result<()> {
    create!(Example::factory() { title: "Visible" }).await?;
    Example::factory().draft().create().await?;

    app.get("/api/examples")
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "statusCode": 200,
            "pagination": { "page": 1, "limit": 10, "pages": 1, "totalItems": 1 },
        }))
        .assert_json_path("pagination.items.0.title", "Visible")
        .assert_json_missing_path("pagination.items.0.publish")
        .assert_json_missing_path("pagination.items.0.description");

    Ok(())
}

#[laravel::test]
async fn the_website_hides_drafts_and_finds_by_slug(app: Application) -> laravel::Result<()> {
    let draft = Example::factory().draft().create().await?;
    let published = create!(Example::factory() { title: "Hello World", slug: "hello-world" }).await?;

    app.get(format!("/api/examples/{}", draft.id)).await.assert_not_found();

    app.get("/api/examples/slug/hello-world")
        .await
        .assert_ok()
        .assert_json_path("data.id", published.id)
        .assert_json_path("data.title", "Hello World");

    Ok(())
}

#[laravel::test]
async fn the_limit_is_capped_at_200(app: Application) -> laravel::Result<()> {
    Example::factory().create().await?;

    app.get("/api/examples?limit=5000")
        .await
        .assert_ok()
        .assert_json_path("pagination.limit", 200);

    Ok(())
}

#[laravel::test]
async fn the_admin_api_is_closed_by_default(app: Application) {
    app.get("/api/admin/examples")
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "success": false, "error": "Forbidden" }));
}

#[laravel::test(app = admin_app)]
async fn admins_can_create_update_and_delete_examples(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    let response = app
        .post("/api/admin/examples")
        .acting_as(&admin)
        .json(json!({ "title": "First Example", "description": "Some text" }))
        .await;

    response.assert_created().assert_json(json!({
        "success": true,
        "data": { "title": "First Example", "slug": "first-example", "publish": false },
    }));

    let id = response.json()["data"]["id"].as_i64().unwrap();

    app.patch(format!("/api/admin/examples/{id}"))
        .acting_as(&admin)
        .json(json!({ "title": "Renamed", "publish": true }))
        .await
        .assert_ok()
        .assert_json_path("data.slug", "renamed")
        .assert_json_path("data.publish", true)
        .assert_json_path("data.description", "Some text");

    app.delete(format!("/api/admin/examples/{id}"))
        .acting_as(&admin)
        .await
        .assert_ok();

    app.assert_database_missing("examples", json!({ "id": id })).await;

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn invalid_input_uses_the_error_envelope(app: Application) {
    let admin = app::testing::super_admin().await.unwrap();

    app.post("/api/admin/examples")
        .acting_as(&admin)
        .json(json!({ "description": "No title" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["title"])
        .assert_json(json!({ "success": false, "error": "The title field is required." }));
}

#[laravel::test(app = admin_app)]
async fn admins_can_filter_sort_and_page(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    create!(Example::factory() { title: "Banana", slug: "banana" }).await?;
    create!(Example::factory() { title: "Apple", slug: "apple", publish: false }).await?;

    app.get("/api/admin/examples?sort=title&direction=asc")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("pagination.totalItems", 2)
        .assert_json_path("pagination.items.0.title", "Apple");

    app.get("/api/admin/examples?publish=false")
        .acting_as(&admin)
        .await
        .assert_json_path("pagination.totalItems", 1);

    app.get("/api/admin/examples?search=nan&sort=bogus")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("pagination.items.0.title", "Banana");

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn bulk_delete_reports_missing_ids(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    let example = Example::factory().create().await?;

    app.post("/api/admin/examples/bulk-delete")
        .acting_as(&admin)
        .json(json!({ "ids": [example.id, 999_999] }))
        .await
        .assert_ok()
        .assert_json(json!({
            "data": { "deletedCount": 1, "deletedIds": [example.id], "notFoundIds": [999_999] },
        }));

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn admins_can_export_examples_as_csv(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    create!(Example::factory() { title: "Exported, with comma" }).await?;

    let response = app.get("/api/admin/examples/export").acting_as(&admin).await;

    response
        .assert_ok()
        .assert_header_contains("content-disposition", "examples-");

    assert!(response.text().starts_with("id,title,slug"));
    assert!(response.text().contains("\"Exported, with comma\""));

    Ok(())
}

#[laravel::test(app = admin_app_with_notifications)]
async fn creating_an_example_emails_the_admin_when_configured(app: Application) {
    let admin = app::testing::super_admin().await.unwrap();

    let mail = mail::fake();

    app.post("/api/admin/examples")
        .acting_as(&admin)
        .json(json!({ "title": "Mail me" }))
        .await
        .assert_created();

    mail.assert_sent::<app::mail::ExampleCreated>();
}

#[laravel::test(app = admin_app)]
async fn admins_can_upload_replace_and_remove_example_images(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    let created = app
        .post("/api/admin/examples")
        .acting_as(&admin)
        .form([("title", "With Image"), ("publish", "true")])
        .attach("image", Attachment::fake_image("cover.png", 32, 32))
        .await;

    created.assert_created();

    let body = created.json();
    let id = body["data"]["id"].as_i64().unwrap();
    let path = body["data"]["imagePath"].as_str().unwrap().to_owned();
    let url = body["data"]["imageUrl"].as_str().unwrap().to_owned();

    assert!(path.starts_with("examples/"));
    assert_eq!(url, format!("/storage/{path}"));
    assert!(storage::disk("public")?.exists(&path).await?);

    app.get("/api/examples")
        .await
        .assert_ok()
        .assert_json_path("pagination.items.0.imageUrl", url.clone());

    let replaced = app
        .patch(format!("/api/admin/examples/{id}"))
        .acting_as(&admin)
        .form([("title", "With Image")])
        .attach("image", Attachment::fake_image("next.png", 24, 24))
        .await;

    replaced.assert_ok();
    let new_path = replaced.json()["data"]["imagePath"].as_str().unwrap().to_owned();
    assert_ne!(new_path, path);
    assert!(storage::disk("public")?.exists(&new_path).await?);
    assert!(!storage::disk("public")?.exists(&path).await?);

    app.patch(format!("/api/admin/examples/{id}"))
        .acting_as(&admin)
        .form([("removeImage", "true")])
        .await
        .assert_ok()
        .assert_json_path("data.imagePath", json!(null))
        .assert_json_path("data.imageUrl", json!(null));

    assert!(!storage::disk("public")?.exists(&new_path).await?);

    Ok(())
}
