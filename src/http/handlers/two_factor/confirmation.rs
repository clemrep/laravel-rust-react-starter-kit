use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

#[laravel::input]
#[validate(authenticated, form = "confirmTwoFactorAuthentication")]
pub struct TwoFactorConfirmation {
    #[validate(required)]
    code: String,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<TwoFactorConfirmation>,
) -> laravel::Result<Redirect> {
    if !user.verify_two_factor_code(&form.code).await? {
        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    update!(user {
        two_factor_confirmed_at: laravel::now()
    })
    .await?;

    Ok(Redirect::back())
}
