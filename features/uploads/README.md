# uploads — Included

**AromaCare:** `UploadFileService` + `BaseService::$keyFileMaps` — upload files with a request,
store them, write paths to columns, delete old files on update/delete.

**Base:** the same idea as plain functions in `src/actions/uploads.rs`, demonstrated on
`examples`:

| Piece | Where |
| --- | --- |
| Store / replace / delete on the `public` disk | `src/actions/uploads.rs` |
| Optional cover image | `examples.image_path`, migration `2026_12_04_000001_*` |
| Request field | `StoreExampleRequest` / `UpdateExampleRequest` (`image`, `removeImage`) |
| Wired create/update/delete | `src/actions/examples.rs` |
| Response | admin `imagePath` + `imageUrl`; website `imageUrl` (`/storage/...`) |
| Size limit | `LimitUploads::megabytes(16)` on admin example store/update |

Validation (`image`, `max_kilobytes(2048)`) lives on the request. Files go under
`examples/` on the **`public`** disk (served at `/storage/{path}`). JSON clients can omit
`image`; multipart is required only when uploading a file. `removeImage: true` clears the
stored file without uploading a new one.

Laravel Cloud / S3: point the `public` disk (or default disk) at a bucket via env / dashboard;
the same `store(...).disk("public")` calls keep working.

**Not included:** image resizing, thumbnails, private-disk temporary URLs, a standalone
`/api/admin/uploads` resource (paths stay on the owning model).

**Remove:** drop `image` / `remove_image` from the example request, the `image_path` column /
resource fields, calls into `actions::uploads` from `examples`, then delete
`src/actions/uploads.rs` and its `mod` line. Or keep the helper and stop calling it from new
resources.
