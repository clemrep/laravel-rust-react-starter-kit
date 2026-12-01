#![allow(dead_code)]

use app::models::User;
use serde_json::{Value, json};
use totp_rs::{Builder, Secret};

/// The code the user's authenticator app shows right now.
pub fn current_code(user: &User) -> String {
    let secret = user
        .two_factor_secret
        .as_deref()
        .expect("the user has a two-factor secret");

    Builder::new()
        .with_secret(Secret::try_from_base32(secret).expect("a base32 secret"))
        .build()
        .expect("a valid TOTP")
        .generate_current()
        .to_string()
}

/// A session in which the user confirmed their password a moment ago.
pub fn confirmed_password() -> Value {
    json!({ "auth": { "password_confirmed_at": laravel::now().timestamp().as_second() } })
}
