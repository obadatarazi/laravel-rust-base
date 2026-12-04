use laravel::mail::Mailable;

/// Builds one kind of email from the data it is about, AromaCare's `EmailFactoryInterface`.
///
/// Each factory lives in `src/factories/email/` and pairs with a mailable in `src/mail/`.
/// `actions::email::send` accepts any factory, so callers never construct mailables themselves.
pub trait EmailFactory {
    type Data;
    type Mail: Mailable;

    fn create_email(&self, data: Self::Data) -> Self::Mail;
}
