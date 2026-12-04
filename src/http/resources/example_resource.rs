use std::collections::BTreeMap;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::uploads;
use crate::constant::SerializedGroup;
use crate::http::api_base::ApiResource;
use crate::models::Example;

/// The admin view of an example, AromaCare's `app/Http/Resources/XResource`.
///
/// List rows carry what a table needs; Details adds the long fields and every translation
/// (`{ "ar": { "title", "description" } }`), whatever `x-locale` says: admins edit all languages.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExampleResource {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub publish: bool,
    pub image_path: Option<String>,
    pub image_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translations: Option<BTreeMap<String, ExampleTranslationResource>>,
    pub created_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
}

/// One language of an example.
#[derive(Debug, Serialize)]
pub struct ExampleTranslationResource {
    pub title: String,
    pub description: Option<String>,
}

impl ApiResource<Example> for ExampleResource {
    fn make(example: &Example, group: SerializedGroup) -> Self {
        let details = group.is_details();

        // Details always carries the map; handlers load `translations` first.
        let translations = details.then(|| {
            example
                .translations
                .try_loaded()
                .into_iter()
                .flatten()
                .map(|row| {
                    (
                        row.locale.clone(),
                        ExampleTranslationResource {
                            title: row.title.clone(),
                            description: row.description.clone(),
                        },
                    )
                })
                .collect()
        });

        Self {
            id: example.id,
            title: example.title.clone(),
            slug: example.slug.clone(),
            publish: example.publish,
            image_path: example.image_path.clone(),
            image_url: uploads::public_url(example.image_path.as_deref()),
            description: details.then(|| example.description.clone()),
            translations,
            created_at: example.created_at,
            updated_at: details.then_some(example.updated_at),
        }
    }
}
