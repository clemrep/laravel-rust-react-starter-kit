use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::middleware::password_confirmation;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/confirm-password", props! {})
}

pub async fn store(session: Session, Valid(_): Valid<ConfirmPassword>) -> Redirect {
    password_confirmation::confirm(&session);

    Redirect::intended(dashboard::show, ())
}
