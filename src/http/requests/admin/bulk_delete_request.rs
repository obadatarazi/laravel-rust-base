/// `POST /api/admin/<resource>/bulk-delete`, AromaCare's `BulkDeleteRequest`.
///
/// Model agnostic: it only checks the ids' shape. The action reports ids it could not find.
#[laravel::input]
#[validate(anyone)]
pub struct BulkDeleteRequest {
    #[validate(required, bail, max_items(500), distinct, each(min_value(1)))]
    pub ids: Vec<i64>,
}
