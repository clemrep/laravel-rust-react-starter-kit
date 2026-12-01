use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;
use crate::support::two_factor;

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if !user.has_enabled_two_factor_authentication() {
        update!(user {
            two_factor_secret: two_factor::generate_secret(),
            two_factor_recovery_codes: two_factor::generate_recovery_codes(),
            two_factor_confirmed_at: None::<Timestamp>,
        })
        .await?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_secret: None::<String>,
        two_factor_recovery_codes: None::<Vec<String>>,
        two_factor_confirmed_at: None::<Timestamp>,
    })
    .await?;

    Ok(Redirect::back())
}
