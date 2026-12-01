use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordUpdate {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<PasswordUpdate>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    inertia::flash("toast", json!({ "type": "success", "message": "Password updated." }))?;

    Ok(Redirect::back())
}
