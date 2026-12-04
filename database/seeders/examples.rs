use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Example, ExampleTranslation};

/// `(title, slug, description, Arabic title, Arabic description)`.
const DEMO: [(&str, &str, &str, &str, &str); 2] = [
    (
        "Welcome to the base",
        "welcome-to-the-base",
        "A published example with an Arabic translation. Send `x-locale: ar` to read it in Arabic.",
        "مرحباً بك في المشروع الأساسي",
        "مثال منشور مع ترجمة عربية. أرسل `x-locale: ar` لقراءته بالعربية.",
    ),
    (
        "Copy this resource",
        "copy-this-resource",
        "Examples show the whole engine: filters, admin CRUD, CSV, OpenAPI and translations.",
        "انسخ هذا المورد",
        "الأمثلة تعرض المحرك كاملاً: الفلاتر، وإدارة البيانات، وتصدير CSV، وOpenAPI، والترجمات.",
    ),
];

/// Demo examples in English and Arabic, so `/api/examples` and Swagger's "Try it out" have data.
/// Safe to run again: rows are matched by title and their Arabic text is replaced.
///
/// `laravel db:seed examples`, or `laravel migrate:fresh --seed` (the default seeder calls it).
#[seeder(without_events)]
pub async fn examples() -> laravel::Result<()> {
    for (title, slug, description, title_ar, description_ar) in DEMO {
        let example = Example::first_or_create(
            Example::title.eq(title),
            create!(Example {
                slug,
                description,
                publish: true,
                ..
            }),
        )
        .await?;

        example
            .translations()
            .filter(ExampleTranslation::locale.eq("ar"))
            .delete()
            .await?;

        create!(example.translations() {
            locale: "ar",
            title: title_ar,
            description: description_ar,
        })
        .await?;
    }

    Ok(())
}
