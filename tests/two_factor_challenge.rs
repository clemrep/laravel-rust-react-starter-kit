mod common;

use app::http::handlers::auth::{session, two_factor_challenge};
use app::http::handlers::dashboard;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_challenge_sends_visitors_without_a_pending_login_to_the_login_page(
    app: Application,
) -> laravel::Result<()> {
    app.get("/two-factor-challenge")
        .await
        .assert_redirect_to(route!(session::create)?);

    Ok(())
}

#[laravel::test]
async fn users_with_two_factor_must_pass_the_challenge_before_being_logged_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    login
        .assert_redirect_to(route!(two_factor_challenge::create)?)
        .assert_guest();

    app.get("/two-factor-challenge")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/two-factor-challenge");

    let code = common::current_code(&user);

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_code_keeps_the_user_logged_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_authenticator_code_only_works_once(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let code = common::current_code(&user);

    for expected_to_pass in [true, false] {
        let login = app
            .post("/login")
            .form([("email", user.email.as_str()), ("password", "password")])
            .await;

        let challenge = app
            .post("/two-factor-challenge")
            .with_cookies_from(&login)
            .form([("code", code.as_str())])
            .await;

        if expected_to_pass {
            challenge.assert_authenticated_as(&user);
        } else {
            challenge.assert_invalid(&["code"]).assert_guest();
        }
    }

    Ok(())
}

#[laravel::test]
async fn a_recovery_code_logs_the_user_in_and_cannot_be_reused(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory().with_two_factor() { password: "password" }).await?;
    let recovery_code = user.two_factor_recovery_codes.as_deref().unwrap()[0].clone();

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("recovery_code", recovery_code.as_str())])
        .await
        .assert_authenticated_as(&user);

    let codes = User::find_or_fail(user.id)
        .await?
        .two_factor_recovery_codes
        .as_deref()
        .cloned()
        .unwrap_or_default();

    assert_eq!(codes.len(), 8);
    assert!(!codes.contains(&recovery_code));

    Ok(())
}
