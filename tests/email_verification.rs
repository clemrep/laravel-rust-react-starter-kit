use app::http::handlers::auth::email_verification;
use app::http::handlers::dashboard;
use app::models::User;
use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unverified_users_see_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/verify-email");

    Ok(())
}

#[laravel::test]
async fn verified_users_skip_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email_from_the_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = &emails[0].mailable().url;

    app.get(link)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    assert!(User::find_or_fail(user.id).await?.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn a_tampered_link_does_not_verify_the_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(format!("/email/verify/{}/wrong-hash", user.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(email_verification::show)?);

    assert!(!User::find_or_fail(user.id).await?.has_verified_email());

    Ok(())
}
