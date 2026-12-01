use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;

use crate::http::handlers::auth::session;
use crate::http::handlers::dashboard;
use crate::models::User;

pub const PENDING_USER: &str = "login.id";
pub const PENDING_REMEMBER: &str = "login.remember";

#[laravel::input]
#[validate(anyone)]
pub struct TwoFactorChallenge {
    code: Option<String>,
    recovery_code: Option<String>,
}

pub async fn create(session: Session) -> Response {
    if !session.has(PENDING_USER) {
        return redirect!(session::create).into_response();
    }

    inertia::render("auth/two-factor-challenge", props! {}).into_response()
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<TwoFactorChallenge>,
) -> laravel::Result<Redirect> {
    let Some(mut user) = pending_user(&session).await? else {
        return Ok(redirect!(session::create));
    };

    let limit = Limit::per_minute(5);
    let key = format!("two-factor:{}", user.id);

    rate_limit::check(&key, limit).await??;

    if let Some(recovery_code) = form.recovery_code.filter(|code| !code.is_empty()) {
        if !user.consume_recovery_code(&recovery_code).await? {
            rate_limit::hit(&key, limit).await?;
            invalid!(recovery_code => "The provided two factor authentication recovery code was invalid.");
        }
    } else if !user
        .verify_two_factor_code(form.code.as_deref().unwrap_or_default())
        .await?
    {
        rate_limit::hit(&key, limit).await?;
        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    rate_limit::clear(&key).await?;

    let remember = session.pull::<bool>(PENDING_REMEMBER).unwrap_or(false);
    session.forget(PENDING_USER);

    auth.login(&user).remember(remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

async fn pending_user(session: &Session) -> laravel::Result<Option<User>> {
    let Some(id) = session.get::<i64>(PENDING_USER) else {
        return Ok(None);
    };

    User::find(id).await
}
