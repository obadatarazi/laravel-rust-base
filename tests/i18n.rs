//! Multi-language support end to end: `x-locale`, `Accept-Language`, translated errors and
//! validation, and translated example content. See `src/i18n` and `features/translations`.

use app::models::{Example, ExampleTranslation};
use laravel::model::create;
use laravel::testing::prelude::*;

fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}

async fn translated_example() -> laravel::Result<Example> {
    let example = create!(Example::factory() {
        title: "Hello World",
        slug: "hello-world",
        description: "English text",
    })
    .await?;

    create!(example.translations() {
        locale: "ar",
        title: "مرحبا بالعالم",
        description: "نص عربي",
    })
    .await?;

    Ok(example)
}

// Choosing the language.

#[laravel::test]
async fn x_locale_wins_then_accept_language_then_english(app: Application) {
    let current = |response: laravel::testing::TestResponse| response.json()["data"]["current"].clone();

    assert_eq!(current(app.get("/api/locales").await), "en");
    assert_eq!(current(app.get("/api/locales").header("x-locale", "ar").await), "ar");
    assert_eq!(
        current(app.get("/api/locales").header("X-Locale", " AR-sy ").await),
        "ar"
    );
    assert_eq!(
        current(
            app.get("/api/locales")
                .header("accept-language", "fr-FR,ar;q=0.8,en;q=0.5")
                .await
        ),
        "ar"
    );
    assert_eq!(
        current(
            app.get("/api/locales")
                .header("x-locale", "en")
                .header("accept-language", "ar")
                .await
        ),
        "en"
    );
    // Unsupported x-locale is ignored, like AromaCare's SetLocale.
    assert_eq!(
        current(
            app.get("/api/locales")
                .header("x-locale", "fr")
                .header("accept-language", "ar")
                .await
        ),
        "ar"
    );
    assert_eq!(current(app.get("/api/locales").header("x-locale", "fr").await), "en");
}

#[laravel::test]
async fn responses_say_which_language_they_use(app: Application) {
    app.get("/api/ping")
        .header("x-locale", "ar")
        .await
        .assert_ok()
        .assert_header("content-language", "ar");

    app.get("/api/ping").await.assert_header("content-language", "en");

    app.get("/api/locales")
        .header("x-locale", "ar")
        .await
        .assert_json_path("data.default", "en")
        .assert_json_path("data.fallback", "en")
        .assert_json_path("data.header", "x-locale")
        .assert_json_path(
            "data.supported.1",
            json!({ "code": "ar", "name": "العربية", "direction": "rtl" }),
        );
}

// Errors and validation.

#[laravel::test]
async fn errors_follow_the_language(app: Application) {
    app.get("/api/examples/999")
        .header("x-locale", "ar")
        .await
        .assert_not_found()
        .assert_header("content-language", "ar")
        .assert_exact_json(json!({ "success": false, "error": "العنصر غير موجود" }));

    // A URL that matches no route never runs the api middleware; the renderer reads the header.
    app.get("/api/nope")
        .header("accept-language", "ar")
        .await
        .assert_not_found()
        .assert_header("content-language", "ar")
        .assert_exact_json(json!({ "success": false, "error": "العنصر غير موجود" }));

    app.get("/api/admin/examples")
        .header("x-locale", "ar")
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "success": false, "error": "غير مصرح" }));

    app.post("/api/ping")
        .header("x-locale", "ar")
        .await
        .assert_status(405)
        .assert_exact_json(json!({ "success": false, "error": "الطريقة غير مسموح بها" }));

    // English stays exactly as before.
    app.get("/api/examples/999")
        .await
        .assert_exact_json(json!({ "success": false, "error": "Not Found" }));
}

#[laravel::test(app = admin_app)]
async fn validation_messages_follow_the_language(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    app.post("/api/admin/examples")
        .acting_as(&admin)
        .header("x-locale", "ar")
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_header("content-language", "ar")
        .assert_exact_json(json!({
            "success": false,
            "error": "حقل العنوان مطلوب.",
            "errors": { "title": ["حقل العنوان مطلوب."] },
        }));

    let too_long = "x".repeat(256);
    app.post("/api/admin/examples")
        .acting_as(&admin)
        .header("x-locale", "ar")
        .json(json!({ "title": too_long, "publish": "maybe" }))
        .await
        .assert_unprocessable()
        .assert_json(json!({
            "error": "يجب ألا يزيد حقل العنوان عن 255 حرفاً. (وخطأ واحد آخر)",
            "errors": {
                "title": ["يجب ألا يزيد حقل العنوان عن 255 حرفاً."],
                "publish": ["يجب أن تكون قيمة النشر صحيحة أو خاطئة."],
            },
        }));

    Example::factory().create().await?;
    let taken = Example::query().first().await?.unwrap().title;

    app.post("/api/admin/examples")
        .acting_as(&admin)
        .json(json!({ "title": taken }))
        .await
        .assert_unprocessable()
        .assert_json(json!({ "error": "The title has already been taken." }));

    app.post("/api/admin/examples")
        .acting_as(&admin)
        .header("x-locale", "ar")
        .json(json!({ "title": taken }))
        .await
        .assert_json(json!({ "error": "قيمة العنوان مستخدمة من قبل." }));

    Ok(())
}

// Translated content.

#[laravel::test]
async fn the_website_serves_the_requested_language(app: Application) -> laravel::Result<()> {
    let example = translated_example().await?;
    let uri = format!("/api/examples/{}", example.id);

    app.get(&uri)
        .header("x-locale", "ar")
        .await
        .assert_ok()
        .assert_json_path("data.title", "مرحبا بالعالم")
        .assert_json_path("data.description", "نص عربي")
        .assert_json_path("data.locale", "ar");

    app.get(&uri)
        .await
        .assert_json_path("data.title", "Hello World")
        .assert_json_path("data.locale", "en");

    app.get("/api/examples/slug/hello-world")
        .header("accept-language", "ar-SY,ar;q=0.9")
        .await
        .assert_json_path("data.title", "مرحبا بالعالم");

    app.get("/api/examples")
        .header("x-locale", "ar")
        .await
        .assert_json_path("pagination.items.0.title", "مرحبا بالعالم")
        .assert_json_path("pagination.items.0.locale", "ar");

    // Arabic stays readable in the JSON (not \u escapes).
    let text = app.get(&uri).header("x-locale", "ar").await.text();
    assert!(text.contains("مرحبا بالعالم"), "{text}");

    Ok(())
}

#[laravel::test]
async fn missing_translations_fall_back_to_the_default_language(app: Application) -> laravel::Result<()> {
    let untranslated = create!(Example::factory() { title: "Only English", description: "Base text" }).await?;
    let partial = create!(Example::factory() { title: "Partly", description: "Base description" }).await?;
    create!(partial.translations() { locale: "ar", title: "جزئياً" }).await?;

    app.get(format!("/api/examples/{}", untranslated.id))
        .header("x-locale", "ar")
        .await
        .assert_json_path("data.title", "Only English")
        .assert_json_path("data.locale", "en");

    // A translation without a description borrows the base description.
    app.get(format!("/api/examples/{}", partial.id))
        .header("x-locale", "ar")
        .await
        .assert_json_path("data.title", "جزئياً")
        .assert_json_path("data.description", "Base description");

    Ok(())
}

#[laravel::test]
async fn search_matches_translations(app: Application) -> laravel::Result<()> {
    translated_example().await?;
    create!(Example::factory() { title: "Something else" }).await?;

    app.get("/api/examples?search=بالعالم")
        .await
        .assert_json_path("pagination.totalItems", 1)
        .assert_json_path("pagination.items.0.title", "Hello World");

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn admins_write_every_language(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    let created = app
        .post("/api/admin/examples")
        .acting_as(&admin)
        .json(json!({
            "title": "Translated",
            "description": "English",
            "publish": true,
            "translations": { "ar": { "title": "مترجم", "description": "عربي" } },
        }))
        .await
        .assert_created()
        .assert_json_path(
            "data.translations",
            json!({ "ar": { "title": "مترجم", "description": "عربي" } }),
        )
        .json();

    let id = created["data"]["id"].as_i64().unwrap();
    let uri = format!("/api/admin/examples/{id}");

    // The admin API shows every language whatever x-locale says.
    app.get(&uri)
        .acting_as(&admin)
        .header("x-locale", "ar")
        .await
        .assert_json_path("data.title", "Translated")
        .assert_json_path("data.translations.ar.title", "مترجم");

    // A sent language replaces that language.
    app.patch(&uri)
        .acting_as(&admin)
        .json(json!({ "translations": { "ar": { "title": "معدّل" } } }))
        .await
        .assert_ok()
        .assert_json_path(
            "data.translations",
            json!({ "ar": { "title": "معدّل", "description": null } }),
        );

    // Languages left out are kept.
    app.patch(&uri)
        .acting_as(&admin)
        .json(json!({ "publish": false }))
        .await
        .assert_json_path("data.translations.ar.title", "معدّل");

    // null removes a language.
    app.patch(&uri)
        .acting_as(&admin)
        .json(json!({ "translations": { "ar": null } }))
        .await
        .assert_ok()
        .assert_json_path("data.translations", json!({}));

    app.assert_database_missing("example_translations", json!({ "example_id": id }))
        .await;

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn only_supported_extra_languages_are_accepted(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    for locale in ["en", "fr"] {
        app.post("/api/admin/examples")
            .acting_as(&admin)
            .header("x-locale", "ar")
            .json(json!({ "title": format!("Bad {locale}"), "translations": { locale: { "title": "x" } } }))
            .await
            .assert_unprocessable()
            .assert_json_path(
                "errors",
                json!({ "translations": ["حقل الترجمات يحتوي على لغة غير مدعومة. استخدم: ar."] }),
            );
    }

    app.post("/api/admin/examples")
        .acting_as(&admin)
        .json(json!({ "title": "Not a map", "translations": "nope" }))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.translations.0", "The translations field must be an object.");

    app.post("/api/admin/examples")
        .acting_as(&admin)
        .header("x-locale", "ar")
        .json(json!({ "title": "No ar title", "translations": { "ar": { "description": "x" } } }))
        .await
        .assert_unprocessable()
        .assert_json_path("errors", json!({ "translations.ar.title": ["حقل العنوان مطلوب."] }));

    assert_eq!(Example::query().count().await?, 0);

    // Every extra language the app supports is accepted (keeps `allowed_keys(..)` in sync).
    for locale in app::i18n::Locale::translatable() {
        app.post("/api/admin/examples").acting_as(&admin)
            .json(json!({ "title": format!("Good {}", locale.code()), "translations": { locale.code(): { "title": "x" } } }))
            .await
            .assert_created();
    }

    Ok(())
}

#[laravel::test]
async fn the_demo_seeder_is_bilingual_and_can_run_twice(app: Application) -> laravel::Result<()> {
    app::seeders::examples().await?;
    app::seeders::examples().await?;

    assert_eq!(Example::query().count().await?, 2);
    assert_eq!(ExampleTranslation::query().count().await?, 2);

    app.get("/api/examples/slug/welcome-to-the-base")
        .header("x-locale", "ar")
        .await
        .assert_ok()
        .assert_json_path("data.title", "مرحباً بك في المشروع الأساسي");

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn deleting_an_example_deletes_its_translations(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await.unwrap();

    let example = translated_example().await?;

    app.delete(format!("/api/admin/examples/{}", example.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.translations.ar.title", "مرحبا بالعالم");

    assert_eq!(ExampleTranslation::query().count().await?, 0);

    Ok(())
}
