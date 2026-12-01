use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::auth::confirmed_password;

const CONFIRMED_AT: &str = "auth.password_confirmed_at";
const TIMEOUT_SECONDS: i64 = 3 * 60 * 60;

/// Asks the user to re-enter their password before sensitive pages, at most every three hours.
#[middleware]
pub async fn require_password(request: Request, next: Next) -> laravel::Result<Response> {
    let session = request.session()?;
    let confirmed_at: Option<i64> = session.get(CONFIRMED_AT);

    if confirmed_at.is_some_and(|at| now() - at < TIMEOUT_SECONDS) {
        return Ok(next.run(request).await);
    }

    if request.expects_json() {
        laravel::abort!(423, "Password confirmation required.");
    }

    let intended = if *request.method() == Method::GET {
        Some(request.full_url())
    } else {
        request.header("referer").map(str::to_owned)
    };

    // Redirect::intended reads the URL that Authenticate stores under this key...
    if let Some(intended) = intended {
        session.put("url.intended", intended);
    }

    Ok(redirect!(confirmed_password::create).into_response())
}

pub fn confirm(session: &Session) {
    session.put(CONFIRMED_AT, now());
}

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}
