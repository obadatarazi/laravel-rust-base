use std::collections::BTreeMap;

use laravel::http::UploadedFile;
use laravel::validation::Sometimes;

use crate::models::Example;

// Messages are translation keys from `lang/<code>.json` (`validation.*`), so a 422 follows the
// request's `x-locale`. `|max=:max` passes the rule's value through; Laravel fills `:max` and
// `:values` itself. See `src/i18n/validation.rs`.

/// `POST /api/admin/examples`, AromaCare's `ExampleRequest` POST rules.
///
/// AromaCare switches rules on `$this->method()`. Rust gives each method its own struct instead,
/// so the compiler knows which fields are required.
///
/// `#[validate(anyone)]` is required by Laravel. Who may reach the route is decided by the
/// admin middleware in `src/routes/api.rs`, not here.
///
/// Send JSON without a file, or `multipart/form-data` when uploading `image`.
#[laravel::input(fills = Example)]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct StoreExampleRequest {
    #[validate(
        required.message("validation.required"),
        max_length(255).message("validation.max_length|max=:max"),
        unique(Example::title).message("validation.unique"),
    )]
    pub title: String,
    #[validate(max_length(5000).message("validation.max_length|max=:max"))]
    pub description: Option<String>,
    #[validate(invalid = "validation.boolean")]
    pub publish: Sometimes<bool>,
    /// Optional cover image on the `public` disk under `examples/`.
    #[fill(skip)]
    #[validate(
        image.message("validation.image"),
        max_kilobytes(2048).message("validation.max_kilobytes|max=:max"),
    )]
    pub image: Option<UploadedFile>,
    /// Other languages, AromaCare's `TranslationFormRequest`: `{ "ar": { "title": "..." } }`.
    /// The keys must be `crate::i18n::Locale::translatable()` codes (checked again in the action).
    #[fill(skip)]
    #[serde(default)]
    #[validate(
        invalid = "validation.object",
        allowed_keys("ar").message("validation.translation_locale|values=:values"),
    )]
    pub translations: BTreeMap<String, ExampleTranslationInput>,
}

/// `PUT|PATCH /api/admin/examples/{example}`, AromaCare's `ExampleRequest` PUT/PATCH rules:
/// every field optional, and a field left out keeps its value.
#[laravel::input(fills = Example)]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateExampleRequest {
    #[validate(
        required.message("validation.required"),
        max_length(255).message("validation.max_length|max=:max"),
        unique(Example::title, ignore = route("example")).message("validation.unique"),
    )]
    pub title: Sometimes<String>,
    #[validate(max_length(5000).message("validation.max_length|max=:max"))]
    pub description: Sometimes<Option<String>>,
    #[validate(invalid = "validation.boolean")]
    pub publish: Sometimes<bool>,
    #[fill(skip)]
    #[validate(
        image.message("validation.image"),
        max_kilobytes(2048).message("validation.max_kilobytes|max=:max"),
    )]
    pub image: Option<UploadedFile>,
    /// Clear the stored image without uploading a new one.
    #[fill(skip)]
    #[validate(invalid = "validation.boolean")]
    pub remove_image: Sometimes<bool>,
    /// Languages to change: a value replaces that language, `null` removes it, and languages
    /// left out are kept.
    #[fill(skip)]
    #[serde(default)]
    #[validate(
        invalid = "validation.object",
        allowed_keys("ar").message("validation.translation_locale|values=:values"),
    )]
    pub translations: BTreeMap<String, Option<ExampleTranslationInput>>,
}

/// One language of an example.
#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct ExampleTranslationInput {
    #[validate(
        required.message("validation.required"),
        max_length(255).message("validation.max_length|max=:max"),
    )]
    pub title: String,
    #[validate(max_length(5000).message("validation.max_length|max=:max"))]
    pub description: Option<String>,
}
