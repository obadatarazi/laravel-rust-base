//! Example operations, AromaCare's `ExampleService extends BaseService`.

use laravel::db;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::actions;
use crate::factories::email::SendExampleCreatedEmailFactory;
use crate::http::api_base::BulkDeleteResult;
use crate::http::query_filter::{ExampleFilter, QueryFilter};
use crate::http::requests::admin::{ExampleTranslationInput, StoreExampleRequest, UpdateExampleRequest};
use crate::i18n::{self, Locale};
use crate::models::{Example, ExampleTranslation};

/// Directory on the `public` disk for example cover images.
pub const IMAGE_DIRECTORY: &str = "examples";

/// `BaseService::findAllPaginated`.
pub async fn find_all_paginated(filter: &ExampleFilter) -> laravel::Result<Paginator<Example>> {
    let page = filter.apply(Example::query()).paginate(filter.limit()).await?;

    Ok(page)
}

/// `BaseService::findAllPublished`: the website only ever lists published rows, in the
/// request's language (only that language's translation is loaded).
pub async fn find_all_published(filter: &ExampleFilter, locale: Locale) -> laravel::Result<Paginator<Example>> {
    let page = filter
        .apply(Example::query())
        .filter(Example::is_published())
        .with(Example::translations.query(move |rows| rows.filter(ExampleTranslation::locale.eq(locale.code()))))
        .paginate(filter.limit())
        .await?;

    Ok(page)
}

/// Loads the translation the website shows for `locale` (none for the default language).
pub async fn load_translation(example: &mut Example, locale: Locale) -> laravel::Result<()> {
    example
        .load(Example::translations.query(move |rows| rows.filter(ExampleTranslation::locale.eq(locale.code()))))
        .await?;

    Ok(())
}

/// Loads every translation, for the admin API.
pub async fn load_translations(example: &mut Example) -> laravel::Result<()> {
    example
        .load(Example::translations.query(|rows| rows.order_by(ExampleTranslation::locale.asc())))
        .await?;

    Ok(())
}

/// `ExampleService::create`: the slug is derived from the title, like AromaCare's services do.
/// The example and its translations are written in one transaction.
pub async fn create(mut input: StoreExampleRequest, notify: Option<&str>) -> laravel::Result<Example> {
    i18n::translation_locales("translations", input.translations.keys())?;

    let slug = input.title.slug();
    let image_path = match input.image.take() {
        Some(file) => Some(actions::uploads::store_public_image(file, IMAGE_DIRECTORY).await?),
        None => None,
    };

    let mut example = db::transaction(async |_| {
        let example = create!(Example {
            slug: slug.as_str(),
            image_path: image_path.clone(),
            ..&input
        })
        .await?;

        for (locale, translation) in &input.translations {
            save_translation(&example, locale, Some(translation)).await?;
        }

        Ok(example)
    })
    .await?;

    load_translations(&mut example).await?;

    if let Some(to) = notify {
        actions::email::send(SendExampleCreatedEmailFactory, to, example.clone()).await?;
    }

    Ok(example)
}

/// `ExampleService::update`. A translation sent replaces that language; `null` removes it.
pub async fn update(mut example: Example, mut input: UpdateExampleRequest) -> laravel::Result<Example> {
    i18n::translation_locales("translations", input.translations.keys())?;

    let slug = input.title.present().map(|title| title.slug());
    let old_image = example.image_path.clone();

    let next_image: Option<Option<String>> = if let Some(file) = input.image.take() {
        Some(Some(
            actions::uploads::replace_public_image(file, IMAGE_DIRECTORY, old_image.as_deref()).await?,
        ))
    } else if input.remove_image.present().copied().unwrap_or(false) {
        actions::uploads::delete_public_path(old_image.as_deref()).await?;
        Some(None)
    } else {
        None
    };

    db::transaction(async |_| {
        update!(example { ..&input }).await?;

        if let Some(slug) = &slug {
            update!(example { slug: slug.as_str() }).await?;
        }

        if let Some(image_path) = next_image {
            update!(example { image_path }).await?;
        }

        for (locale, translation) in &input.translations {
            save_translation(&example, locale, translation.as_ref()).await?;
        }

        Ok(())
    })
    .await?;

    load_translations(&mut example).await?;

    Ok(example)
}

/// Replaces (or with `None`, removes) one language of an example.
async fn save_translation(
    example: &Example,
    locale: &str,
    translation: Option<&ExampleTranslationInput>,
) -> laravel::Result<()> {
    example
        .translations()
        .filter(ExampleTranslation::locale.eq(locale))
        .delete()
        .await?;

    if let Some(translation) = translation {
        create!(example.translations() {
            locale,
            title: translation.title.as_str(),
            description: translation.description.clone(),
        })
        .await?;
    }

    Ok(())
}

/// `BaseService::delete`.
pub async fn delete(example: Example) -> laravel::Result<()> {
    let image_path = example.image_path.clone();
    example.delete().await?;
    actions::uploads::delete_public_path(image_path.as_deref()).await?;

    Ok(())
}

/// `BaseService::bulkDelete`: deletes what exists and reports the ids it could not find.
pub async fn bulk_delete(ids: &[i64]) -> laravel::Result<BulkDeleteResult> {
    let found = Example::find_many(ids.to_vec()).await?;
    let found_ids: Vec<i64> = found.iter().map(|example| example.id).collect();
    let image_paths: Vec<Option<String>> = found.iter().map(|example| example.image_path.clone()).collect();

    Example::destroy(found_ids.clone()).await?;

    for path in image_paths {
        actions::uploads::delete_public_path(path.as_deref()).await?;
    }

    Ok(BulkDeleteResult::new(ids, found_ids))
}

/// `BaseService::exportQuery`: the same filters as the list, without paging.
pub async fn export(filter: &ExampleFilter) -> laravel::Result<Vec<Example>> {
    let rows = filter.apply(Example::query()).get().await?;

    Ok(rows)
}
