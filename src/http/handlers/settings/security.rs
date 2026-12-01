use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::auth::PASSWORD_RULES;
use crate::models::User;

pub async fn edit(user: Authenticated<User>) -> Page {
    inertia::render(
        "settings/security",
        props! {
            passwordRules => PASSWORD_RULES,
            canManageTwoFactor => true,
            twoFactorEnabled => user.has_enabled_two_factor_authentication(),
            requiresConfirmation => true,
        },
    )
}
