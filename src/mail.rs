use laravel::mail::Mailable;

use crate::models::User;

/// The email verification message: `user.name` and the absolute `url` that confirms the address.
/// Rendered from `resources/views/mail/verify-email.html`.
#[derive(Mailable)]
#[mail(subject = "Verify your GitFerrum email address")]
pub struct VerifyEmail {
    #[mail(to)]
    pub user: User,
    pub url: String,
}

/// The password reset email: `user.name` and the absolute `url` the recipient opens to choose a
/// new password. Rendered from `resources/views/mail/password-reset.html`.
#[derive(Mailable)]
#[mail(subject = "Reset your GitFerrum password")]
pub struct PasswordReset {
    #[mail(to)]
    pub user: User,
    pub url: String,
}
