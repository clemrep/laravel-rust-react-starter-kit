mod handle_inertia_requests;
pub mod password_confirmation;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use password_confirmation::require_password;

/// Shares the visitor's light, dark or system preference with the root view, so the first paint uses it.
#[middleware]
pub async fn handle_appearance(request: Request, next: Next) -> Response {
    let appearance = match request.cookie("appearance").as_deref() {
        Some("light") => "light",
        Some("dark") => "dark",
        _ => "system",
    };

    laravel::view::share("appearance", appearance);

    next.run(request).await
}
