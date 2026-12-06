use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::auth::passwordConfirmation;

const CONFIRMED_AT: &str = "auth.password_confirmed_at";
const DESTINATION: &str = "auth.password_confirmation_destination";
const TIMEOUT_SECONDS: i64 = 3 * 60 * 60;

/// Sends users who haven't confirmed their password in the last three hours to the confirmation page first.
#[middleware]
pub async fn requirePassword(request: Request, next: Next) -> laravel::Result<Response> {
    let session = request.session()?;
    let confirmedAt: i64 = session.get(CONFIRMED_AT).unwrap_or_default();

    if laravel::now().timestamp().as_second() - confirmedAt < TIMEOUT_SECONDS {
        return Ok(next.run(request).await);
    }

    session.put(DESTINATION, request.uri().to_string());

    Ok(redirect!(passwordConfirmation::show).into_response())
}

pub fn confirm(session: &Session) {
    session.put(CONFIRMED_AT, laravel::now().timestamp().as_second());
}

pub fn pullDestination(session: &Session) -> Option<String> {
    session.pull(DESTINATION)
}
