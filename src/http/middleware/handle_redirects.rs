use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::blog;

/// Sends `GET` and `HEAD` requests for a path with an admin-configured redirect to its new location.
///
/// Runs before routing, so a redirect also wins over a route that still matches the old path.
#[middleware]
pub async fn handle_redirects(request: Request, next: Next) -> laravel::Result<Response> {
    if ![Method::GET, Method::HEAD].contains(request.method()) {
        return Ok(next.run(request).await);
    }

    match blog::Redirect::for_path(request.uri().path()).await? {
        Some(redirect) => Ok(Redirect::to(&redirect.to_path)
            .status(redirect.status_code as u16)
            .into_response()),
        None => Ok(next.run(request).await),
    }
}
