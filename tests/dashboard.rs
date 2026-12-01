use app::http::handlers::auth::{email_verification, session};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    app.get("/dashboard").await.assert_redirect_to(route!(session::create)?);

    Ok(())
}

#[laravel::test]
async fn unverified_users_are_asked_to_verify_their_email_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(email_verification::show)?);

    Ok(())
}

#[laravel::test]
async fn verified_users_see_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("dashboard")
        .equals("auth.user.email", user.email.as_str());

    Ok(())
}
