use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_appearance_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/appearance");

    Ok(())
}

#[laravel::test]
async fn the_saved_dark_mode_applies_before_the_page_loads(app: Application) {
    app.get("/")
        .cookie("appearance", "dark")
        .await
        .assert_ok()
        .assert_see_html(r#"<html lang="en" class="dark">"#);

    app.get("/").await.assert_ok().assert_dont_see_html(r#"class="dark""#);
}

#[laravel::test]
async fn the_sidebar_remembers_being_collapsed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .cookie("sidebar_state", "false")
        .await
        .assert_inertia()
        .equals("sidebarOpen", false);

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("sidebarOpen", true);

    Ok(())
}
