//! Public-disk file helpers, AromaCare's `UploadFileService` in a small form.
//!
//! Call these from a resource's create/update/delete (like `$keyFileMaps`). Validation
//! (`image`, size) belongs on the request field; this module only stores and deletes.

use laravel::http::UploadedFile;
use laravel::storage;

const PUBLIC: &str = "public";

/// Store an uploaded image on the `public` disk under `directory/` with a random name.
pub async fn store_public_image(file: UploadedFile, directory: &str) -> laravel::Result<String> {
    file.store(directory).disk(PUBLIC).await
}

/// Store a new image, then delete `old_path` when present.
pub async fn replace_public_image(
    file: UploadedFile,
    directory: &str,
    old_path: Option<&str>,
) -> laravel::Result<String> {
    let path = store_public_image(file, directory).await?;
    delete_public_path(old_path).await?;

    Ok(path)
}

/// Delete a path on the `public` disk. Missing paths succeed.
pub async fn delete_public_path(path: Option<&str>) -> laravel::Result<()> {
    if let Some(path) = path.filter(|path| !path.is_empty()) {
        storage::disk(PUBLIC)?.delete(path).await?;
    }

    Ok(())
}

/// Public URL path for a stored file (`/storage/...`), or `None` when there is no path.
pub fn public_url(path: Option<&str>) -> Option<String> {
    path.filter(|path| !path.is_empty())
        .map(|path| format!("/storage/{path}"))
}
