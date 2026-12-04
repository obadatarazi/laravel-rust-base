/// `POST /api/admin/auth/refresh`.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct RefreshRequest {
    #[validate(required.message("validation.required"))]
    pub refresh_token: String,
}
