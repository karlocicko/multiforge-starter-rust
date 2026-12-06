use laravel::inertia;
use serde::Serialize;

/// A one-time toast the frontend shows after the redirect (see `resources/js/app.tsx`).
#[derive(Serialize)]
struct Toast<'a> {
    r#type: &'a str,
    message: &'a str,
}

pub fn success(message: &str) -> laravel::Result<()> {
    inertia::flash(
        "toast",
        Toast {
            r#type: "success",
            message,
        },
    )
}

pub fn error(message: &str) -> laravel::Result<()> {
    inertia::flash(
        "toast",
        Toast {
            r#type: "error",
            message,
        },
    )
}
