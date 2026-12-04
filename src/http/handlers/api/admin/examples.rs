//! `/api/admin/examples` resource, AromaCare's `AdminXController`.

use laravel::config::Section;
use laravel::prelude::*;

use crate::actions;
use crate::config::services::Notifications;
use crate::constant::SerializedGroup;
use crate::http::api_base::{self, ApiResource, ApiResponse, PaginatedResponse};
use crate::http::query_filter::ExampleFilter;
use crate::http::requests::admin::{StoreExampleRequest, UpdateExampleRequest};
use crate::http::resources::ExampleResource;
use crate::models::Example;

type One = Json<ApiResponse<ExampleResource>>;

pub async fn index(Query(filter): Query<ExampleFilter>) -> laravel::Result<Json<PaginatedResponse<ExampleResource>>> {
    let page = actions::examples::find_all_paginated(&filter).await?;

    Ok(api_base::paginated(page, SerializedGroup::List))
}

pub async fn store(
    notifications: Section<Notifications>,
    Valid(input): Valid<StoreExampleRequest>,
) -> laravel::Result<(StatusCode, One)> {
    let example = actions::examples::create(input, notifications.admin_email.as_deref()).await?;

    Ok(api_base::created(ExampleResource::make(
        &example,
        SerializedGroup::Details,
    )))
}

pub async fn show(mut example: Example) -> laravel::Result<One> {
    actions::examples::load_translations(&mut example).await?;

    Ok(api_base::ok(ExampleResource::make(&example, SerializedGroup::Details)))
}

pub async fn update(example: Example, Valid(input): Valid<UpdateExampleRequest>) -> laravel::Result<One> {
    let example = actions::examples::update(example, input).await?;

    Ok(api_base::ok(ExampleResource::make(&example, SerializedGroup::Details)))
}

/// Answers with the deleted record, as AromaCare's `baseDestroy` does.
pub async fn destroy(mut example: Example) -> laravel::Result<One> {
    actions::examples::load_translations(&mut example).await?;

    let resource = ExampleResource::make(&example, SerializedGroup::Details);

    actions::examples::delete(example).await?;

    Ok(api_base::ok(resource))
}
