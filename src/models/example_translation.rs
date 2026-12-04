use laravel::model::model;
use laravel::time::Timestamp;

/// An example's title and description in one extra language, AromaCare's `XTranslation` model
/// (Astrotomic Translatable). `locale` is a code from `crate::i18n::Locale::translatable()`.
///
/// The default language is not stored here: it is the example's own `title` / `description`.
#[model]
pub struct ExampleTranslation {
    pub id: i64,
    pub example_id: i64,
    pub locale: String,
    pub title: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
