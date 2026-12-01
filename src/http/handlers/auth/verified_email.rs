use laravel::auth::{EmailVerification, InvalidVerificationLink};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::http::handlers::auth::email_verification;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(verify_email)]
pub async fn show(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(redirect!(email_verification::show).with(
                "status",
                "That verification link has expired or is invalid. Please request a new one.",
            ));
        }

        return Err(error);
    }

    Ok(Redirect::intended(dashboard::show, ()).with("status", "Your email is verified."))
}
