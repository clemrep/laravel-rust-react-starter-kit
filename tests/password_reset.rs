use app::http::handlers::auth::session;
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_forgot_password_page_renders(app: Application) {
    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/forgot-password");
}

#[laravel::test]
async fn users_can_request_a_reset_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect()
        .assert_session_has("status", "If that email has an account, we've sent it a reset link.");

    mail.assert_queued_where::<ResetPasswordEmail>(|email| email.has_to(&user.email));

    Ok(())
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_without_an_email(app: Application) {
    let mail = mail::fake();

    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect()
        .assert_session_has("status", "If that email has an account, we've sent it a reset link.");

    mail.assert_nothing_sent();
}

#[laravel::test]
async fn the_reset_page_receives_the_token_and_email(app: Application) {
    app.get("/reset-password/some-token?email=taylor%40example.com")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/reset-password")
        .equals("token", "some-token")
        .equals("email", "taylor@example.com");
}

#[laravel::test]
async fn users_can_reset_their_password_and_log_in_with_it(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to(route!(session::create)?);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_invalid_token_does_not_change_the_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reset-password")
        .form([
            ("token", "invalid-token"),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["email"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_guest();

    Ok(())
}
