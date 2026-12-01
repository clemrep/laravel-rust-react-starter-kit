mod common;

use app::http::handlers::auth::confirmed_password;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn managing_two_factor_requires_a_recent_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(confirmed_password::create)?);

    app.get("/user/two-factor-qr-code")
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_status(423);

    assert!(User::find_or_fail(user.id).await?.two_factor_secret.is_none());

    Ok(())
}

#[laravel::test]
async fn two_factor_is_only_enabled_once_the_user_confirms_a_code(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    assert!(user.two_factor_secret.is_some());
    assert!(!user.has_enabled_two_factor_authentication());

    app.get("/user/two-factor-qr-code")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .await
        .assert_ok()
        .assert_json_matches(|json| json.has("svg").has("url"));

    app.get("/user/two-factor-secret-key")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .await
        .assert_ok()
        .assert_json(json!({ "secretKey": user.two_factor_secret.as_deref().unwrap() }));

    let code = common::current_code(&user);

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .form([("code", code.as_str())])
        .await
        .assert_redirect()
        .assert_valid(&["code"]);

    assert!(
        User::find_or_fail(user.id)
            .await?
            .has_enabled_two_factor_authentication()
    );

    Ok(())
}

#[laravel::test]
async fn a_wrong_confirmation_code_leaves_two_factor_disabled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .await;

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .form([("code", "000000")])
        .await
        .assert_invalid_in("confirmTwoFactorAuthentication", &["code"]);

    assert!(
        !User::find_or_fail(user.id)
            .await?
            .has_enabled_two_factor_authentication()
    );

    Ok(())
}

#[laravel::test]
async fn users_can_regenerate_their_recovery_codes(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;
    let previous = user.two_factor_recovery_codes.as_deref().cloned().unwrap();

    app.post("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let codes = user.two_factor_recovery_codes.as_deref().cloned().unwrap();

    assert_eq!(codes.len(), 8);
    assert!(codes.iter().all(|code| !previous.contains(code)));

    app.get("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .await
        .assert_ok()
        .assert_json(json!(codes));

    Ok(())
}

#[laravel::test]
async fn users_can_disable_two_factor(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.delete("/user/two-factor-authentication")
        .acting_as(&user)
        .with_session(common::confirmed_password())
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;

    assert!(user.two_factor_secret.is_none());
    assert!(user.two_factor_recovery_codes.is_none());
    assert!(!user.has_enabled_two_factor_authentication());

    Ok(())
}
