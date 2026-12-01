use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;
use crate::support::two_factor;

pub async fn show(user: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let Some(secret) = &user.two_factor_secret else {
        return Ok(Json(json!([])));
    };

    let url = two_factor::otpauth_url(secret, &user.email)?;
    let svg = two_factor::qr_code_svg(&url)?;

    Ok(Json(json!({ "svg": svg, "url": url })))
}
