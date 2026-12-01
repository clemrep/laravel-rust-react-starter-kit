use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileUpdate {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileDeletion {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/profile", props! { mustVerifyEmail => true })
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<ProfileUpdate>,
) -> laravel::Result<Redirect> {
    if user.email == form.email {
        update!(user { name: &form.name }).await?;
    } else {
        update!(user {
            name: &form.name,
            email: &form.email,
            email_verified_at: None,
        })
        .await?;

        verification.send_link(&user).await?;
    }

    inertia::flash("toast", json!({ "type": "success", "message": "Profile updated." }))?;

    Ok(redirect!(edit))
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(_): Valid<ProfileDeletion>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;

    user.delete().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
