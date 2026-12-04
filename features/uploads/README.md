# uploads — Not included

**AromaCare:** `UploadFileService` + `BaseService::$keyFileMaps` — upload files with a request,
store them, write paths to columns, delete old files on update/delete.

**Base:** nothing.

**Why:** it needs choices (disk/S3, sizes, image processing, public URLs) that depend on the
product.

**When you need it:** read the crate's `filesystem.md` and the file sections of `requests.md` and `validation.md`. Put storage code in
`src/actions/uploads.rs` (stateless) and call it from the resource's `create`/`update`/`delete`
actions, the way `BaseService` did with `$keyFileMaps`.
