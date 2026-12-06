//! Input clean-up that must happen before validation, like PHP's `prepareForValidation`.

use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::Value;

use crate::blog::Redirect;

/// Normalizes `from_path` and `to_path` so uniqueness and "different" checks compare clean paths.
#[middleware]
pub async fn normalize_redirect_paths(mut request: Request, next: Next) -> Response {
    request.transform_input(|input| {
        for field in ["from_path", "to_path"] {
            if let Some(Value::String(path)) = input.get_mut(field)
                && !path.trim().is_empty()
            {
                *path = Redirect::normalize_path(path);
            }
        }
    });

    next.run(request).await
}

/// Turns a typed `slug` such as "Hello World" into `hello-world` before it's checked.
#[middleware]
pub async fn slugify_slug(mut request: Request, next: Next) -> Response {
    request.transform_input(|input| {
        if let Some(Value::String(slug)) = input.get_mut("slug")
            && !slug.trim().is_empty()
        {
            *slug = slug.as_str().ascii().slug();
        }
    });

    next.run(request).await
}
