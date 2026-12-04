# email_factories — Included (sent in-request)

**AromaCare:** `EmailFactoryInterface::createEmail($data): Mailable`, one factory per email in
`Factories/Email`, `EmailService` dispatches `SendEmailJob` to a queue.

**Base:**
- `src/contracts/email_factory.rs`: `trait EmailFactory { type Data; type Mail: Mailable; fn create_email(&self, data) -> Self::Mail }`.
- `src/factories/email/send_example_created_email_factory.rs`: `Example` → `ExampleCreated`.
- `src/mail/example_created.rs` + `resources/views/mail/example-created.html`: the mailable
  (`#[derive(Mailable)]`, subject `New example: {title}`).
- `src/actions/email.rs::send(factory, to, data)`: builds and sends with `laravel::mail`.
- Used by `actions::examples::create` when `ADMIN_NOTIFICATION_EMAIL` is set
  (`src/config/services.rs::Notifications`). Empty → no email.
- Test: `creating_an_example_emails_the_admin_when_configured` (`mail::fake()`).

**Differences:** sent during the request, not queued; a mail failure fails the request. To queue,
follow `mail.md` "Queueing mail" and run `laravel queue:work`.

Local mailer is whatever `MAIL_*` in `.env` says (scaffold default: log).
