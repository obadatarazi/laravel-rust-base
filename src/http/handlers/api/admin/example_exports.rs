//! `GET /api/admin/examples/export`, AromaCare's `baseExport`: the list's filters, no paging.

use laravel::http::Download;
use laravel::prelude::*;

use crate::actions;
use crate::http::api_base::Csv;
use crate::http::query_filter::ExampleFilter;

pub async fn show(Query(filter): Query<ExampleFilter>) -> laravel::Result<Download> {
    let rows = actions::examples::export(&filter).await?;

    let mut csv = Csv::new([
        "id",
        "title",
        "slug",
        "description",
        "imagePath",
        "publish",
        "createdAt",
        "updatedAt",
    ]);

    for example in rows {
        csv.push([
            example.id.to_string(),
            example.title,
            example.slug,
            example.description.unwrap_or_default(),
            example.image_path.unwrap_or_default(),
            example.publish.to_string(),
            example.created_at.to_string(),
            example.updated_at.to_string(),
        ]);
    }

    Ok(csv.download("examples"))
}
