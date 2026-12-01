use app::http::handlers::auth::{confirmed_password, session};
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_confirm_password_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/confirm-password");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_confirm_a_password(app: Application) -> laravel::Result<()> {
    app.get("/user/confirm-password")
        .await
        .assert_redirect_to(route!(session::create)?);

    Ok(())
}

#[laravel::test]
async fn confirming_the_password_opens_the_page_the_user_asked_for(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let security = app.get("/settings/security").acting_as(&user).await;

    security.assert_redirect_to(route!(confirmed_password::create)?);

    let confirmation = app
        .post("/user/confirm-password")
        .acting_as(&user)
        .with_cookies_from(&security)
        .form([("password", "password")])
        .await;

    confirmation.assert_redirect_contains("/settings/security");

    app.get("/settings/security")
        .acting_as(&user)
        .with_cookies_from(&confirmation)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_not_confirmed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"])
        .assert_session_missing("auth.password_confirmed_at");

    Ok(())
}
