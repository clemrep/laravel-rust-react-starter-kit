use app::http::handlers::settings::profile;
use app::models::User;
use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_profile_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/profile");

    Ok(())
}

#[laravel::test]
async fn a_new_email_must_be_verified_again(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", "Test@Example.com")])
        .await
        .assert_redirect_to(route!(profile::edit)?);

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.name, "Test User");
    assert_eq!(user.email, "test@example.com");
    assert!(!user.has_verified_email());

    mail.assert_queued_where::<VerificationEmail>(|email| email.has_to("test@example.com"));

    Ok(())
}

#[laravel::test]
async fn keeping_the_same_email_keeps_it_verified(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to(route!(profile::edit)?);

    assert!(User::find_or_fail(user.id).await?.has_verified_email());
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn an_email_taken_by_someone_else_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taken@example.com" }).await?;
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", "TAKEN@example.com")])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();

    assert!(User::find(user.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn deleting_the_account_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    assert!(User::find(user.id).await?.is_some());

    Ok(())
}
