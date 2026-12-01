mod common;

use app::http::handlers::auth::confirmed_password;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_security_page_shows_the_two_factor_state(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/security")
        .equals("canManageTwoFactor", true)
        .equals("twoFactorEnabled", true)
        .equals("requiresConfirmation", true);

    Ok(())
}

#[laravel::test]
async fn the_security_page_requires_a_recent_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .with_session(json!({ "auth": { "password_confirmed_at": 0 } }))
        .await
        .assert_redirect_to(route!(confirmed_password::create)?);

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect()
        .assert_valid(&["current_password", "password"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn changing_the_password_requires_the_current_one(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_guest();

    Ok(())
}
