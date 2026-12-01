use app::http::handlers::dashboard;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_page_renders(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/register");
}

#[laravel::test]
async fn new_users_are_logged_in_and_asked_to_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "Taylor@Example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({ "name": "Taylor Otwell", "email": "taylor@example.com", "email_verified_at": null }),
    )
    .await;

    mail.assert_queued_where::<VerificationEmail>(|email| email.has_to("taylor@example.com"));

    Ok(())
}

#[laravel::test]
async fn an_email_can_only_be_registered_once(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com" }).await?;

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "TAYLOR@example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_password_must_be_confirmed(app: Application) {
    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "taylor@example.com"),
            ("password", "password"),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_invalid(&["password"])
        .assert_guest();
}
