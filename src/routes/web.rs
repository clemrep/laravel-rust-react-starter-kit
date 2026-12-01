use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{
    email_verification, new_password, password_reset_link, registration, session, verified_email,
};
use crate::http::handlers::{dashboard, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registration::create);
        route.post("/register", registration::store);

        route.get("/login", session::create);
        route.post("/login", session::store);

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
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);
        });

    route.fallback(async || laravel::abort(404));
}
