use laravel::mail::Mailable;

/// Sent when an admin requests a password reset. The raw token is in `reset_url` only, never in
/// the API success body. With `MAIL_MAILER=log`, the rendered email (including the URL) is written
/// to the application log so you can finish the flow in development.
#[derive(Mailable)]
#[mail(subject = "Reset your admin password")]
pub struct AdminPasswordReset {
    pub name: String,
    pub reset_url: String,
    pub expires_minutes: u64,
}
