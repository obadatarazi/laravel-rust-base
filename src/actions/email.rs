//! Sending email through a factory, AromaCare's `EmailService` + `SendEmailJob`.

use laravel::mail;

use crate::contracts::EmailFactory;

/// Build the email with `factory` and send it to `to`.
///
/// AromaCare queues every email through `SendEmailJob`. Here it is sent in the request; switch
/// `send` to `queue` once the mailable is queueable (see the mail guide's "Queueing mail").
pub async fn send<F: EmailFactory>(factory: F, to: &str, data: F::Data) -> laravel::Result<()> {
    mail::to(to).send(factory.create_email(data)).await?;

    Ok(())
}

/// Queue a mailable so the HTTP response does not wait on the mailer (mail.md, "Queueing mail").
/// Password reset uses this. `MAIL_MAILER=log` still writes the rendered email to the log.
pub async fn queue<F: EmailFactory>(
    factory: F,
    to: impl Into<laravel::mail::Address>,
    data: F::Data,
) -> laravel::Result<()> {
    mail::to(to).queue(factory.create_email(data)).await?;

    Ok(())
}
