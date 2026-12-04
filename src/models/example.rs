use laravel::db::Condition;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::i18n::Locale;
use crate::models::ExampleTranslation;

/// The base project's example resource. Copy this file when you add a model.
///
/// `title` and `description` are in the default language (`Locale::DEFAULT`, English). Other
/// languages live in `translations` (`example_translations`). Read them with
/// [`Example::translation`] after loading the relationship.
#[model]
pub struct Example {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    /// Relative path on the `public` disk (`actions::uploads`), or none.
    pub image_path: Option<String>,
    #[default]
    pub publish: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub translations: HasMany<ExampleTranslation>,
}

impl Example {
    /// The loaded translation for `locale`, if any. `None` for the default language, when
    /// `translations` was not loaded, or when that language has no row.
    pub fn translation(&self, locale: Locale) -> Option<&ExampleTranslation> {
        self.translations
            .try_loaded()?
            .iter()
            .find(|translation| translation.locale == locale.code())
    }

    /// `(title, description, locale they are in)` for `locale`: the translation's values where
    /// it has them, else the base columns (AromaCare's property fallback).
    pub fn localized(&self, locale: Locale) -> (&str, Option<&str>, Locale) {
        match self.translation(locale) {
            Some(translation) => (
                &translation.title,
                translation.description.as_deref().or(self.description.as_deref()),
                locale,
            ),
            None => (&self.title, self.description.as_deref(), Locale::DEFAULT),
        }
    }

    pub fn is_published() -> Condition {
        Example::publish.eq(true)
    }
}

#[factory(Example)]
pub struct ExampleFactory;

impl ExampleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Example> {
        let title = fake.sentence();

        create!(Example {
            slug: title.slug(),
            title,
            description: fake.paragraph(),
            publish: true,
        })
    }

    pub fn draft(self) -> Self {
        self.state(|example, _| example.publish(false))
    }
}
