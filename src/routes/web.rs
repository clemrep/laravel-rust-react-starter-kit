use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{
    confirmed_password, email_verification, new_password, password_reset_link, registration, session,
    two_factor_challenge, verified_email,
};
use crate::http::handlers::settings::{appearance, password, profile, security};
use crate::http::handlers::two_factor::{authentication, confirmation, qr_code, recovery_codes, secret_key};
use crate::http::handlers::{dashboard, welcome};
use crate::http::middleware::require_password;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registration::create);
        route.post("/register", registration::store);

        route.get("/login", session::create);
        route.post("/login", session::store);

        route.get("/two-factor-challenge", two_factor_challenge::create);
        route.post("/two-factor-challenge", two_factor_challenge::store);

        route.get("/forgot-password", password_reset_link::create);
        route
            .post("/forgot-password", password_reset_link::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset-link"));

        route.get("/reset-password/{token}", new_password::create);
        route.post("/reset-password", new_password::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", session::destroy);

        route.get("/email/verify", email_verification::show);
        route
            .post("/email/verification-notification", email_verification::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/email/verify/{id}/{hash}", verified_email::show)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/user/confirm-password", confirmed_password::create);
        route
            .post("/user/confirm-password", confirmed_password::store)
            .middleware(Throttle::per_minute(6).bucket("password-confirmation"));

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);

        route.middleware(require_password).group(|route| {
            route.post("/user/two-factor-authentication", authentication::store);
            route.delete("/user/two-factor-authentication", authentication::destroy);
            route.post("/user/confirmed-two-factor-authentication", confirmation::store);
            route.get("/user/two-factor-qr-code", qr_code::show);
            route.get("/user/two-factor-secret-key", secret_key::show);
            route.get("/user/two-factor-recovery-codes", recovery_codes::index);
            route.post("/user/two-factor-recovery-codes", recovery_codes::store);
        });
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            route.delete("/settings/profile", profile::destroy);
            route
                .get("/settings/security", security::edit)
                .middleware(require_password);
            route
                .put("/settings/password", password::update)
                .middleware(Throttle::per_minute(6).bucket("password-update"));
            route.get("/settings/appearance", appearance::edit);
        });

    route.fallback(async || laravel::abort(404));
}
