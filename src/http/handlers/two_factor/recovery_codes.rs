use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;
use crate::support::two_factor;

pub async fn index(user: Authenticated<User>) -> Json<Vec<String>> {
    Json(user.two_factor_recovery_codes.as_deref().cloned().unwrap_or_default())
}

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if user.two_factor_secret.is_some() {
        update!(user {
            two_factor_recovery_codes: two_factor::generate_recovery_codes()
        })
        .await?;
    }

    Ok(Redirect::back())
}
