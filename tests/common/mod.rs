#![allow(dead_code)]

use serde_json::{Value, json};

/// A session in which the user confirmed their password a moment ago.
pub fn confirmed_password() -> Value {
    json!({ "auth": { "password_confirmed_at": laravel::now().timestamp().as_second() } })
}
