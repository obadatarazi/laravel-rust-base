use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn ping_answers_in_the_success_envelope(app: Application) {
    app.get("/api/ping").await.assert_ok().assert_json(json!({
        "success": true,
        "message": null,
        "data": { "status": "ok", "framework": "laravel-rust" },
    }));
}

#[laravel::test]
async fn unknown_api_routes_use_the_error_envelope(app: Application) {
    app.get("/api/nothing-here")
        .await
        .assert_not_found()
        .assert_exact_json(json!({ "success": false, "error": "Not Found" }));
}

#[laravel::test]
async fn the_health_route_is_up(app: Application) {
    app.get("/up").await.assert_ok();
}
