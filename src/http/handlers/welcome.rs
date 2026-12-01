use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("welcome", props! { laravelVersion => laravel::VERSION })
}
