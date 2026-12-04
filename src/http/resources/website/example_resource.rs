use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::uploads;
use crate::constant::SerializedGroup;
use crate::http::api_base::ApiResource;
use crate::i18n::{self, Locale};
use crate::models::Example;

/// The public view of an example, AromaCare's `Resources/Website/XResource`.
///
/// `title` and `description` follow the request's language (`x-locale`): the translation when
/// there is one (load it with `actions::examples::load_translation`), else the default-language
/// columns. `locale` says which language `title` is in, so a client can see the fallback.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExampleResource {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub locale: Locale,
    pub image_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
}

impl ApiResource<Example> for ExampleResource {
    fn make(example: &Example, group: SerializedGroup) -> Self {
        let list = !group.is_details();
        let (title, description, locale) = example.localized(i18n::current());

        Self {
            id: example.id,
            title: title.to_owned(),
            slug: example.slug.clone(),
            locale,
            image_url: uploads::public_url(example.image_path.as_deref()),
            description: group.is_details().then(|| description.map(str::to_owned)),
            created_at: list.then_some(example.created_at),
            updated_at: list.then_some(example.updated_at),
        }
    }
}
