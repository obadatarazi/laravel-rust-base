use crate::contracts::EmailFactory;
use crate::mail::AdminPasswordReset;

pub struct AdminPasswordResetEmail {
    pub name: String,
    pub reset_url: String,
    pub expires_minutes: u64,
}

pub struct SendAdminPasswordResetEmailFactory;

impl EmailFactory for SendAdminPasswordResetEmailFactory {
    type Data = AdminPasswordResetEmail;
    type Mail = AdminPasswordReset;

    fn create_email(&self, data: AdminPasswordResetEmail) -> AdminPasswordReset {
        AdminPasswordReset {
            name: data.name,
            reset_url: data.reset_url,
            expires_minutes: data.expires_minutes,
        }
    }
}
