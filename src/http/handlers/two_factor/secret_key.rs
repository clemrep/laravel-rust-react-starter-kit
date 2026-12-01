use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

pub async fn show(user: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let Some(secret) = &user.two_factor_secret else {
        laravel::abort!(404);
    };

    Ok(Json(json!({ "secretKey": secret.as_str() })))
}
