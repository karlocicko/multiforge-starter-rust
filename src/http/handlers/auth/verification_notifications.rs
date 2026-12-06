use laravel::auth::{Authenticated, EmailVerification, MustVerifyEmail};
use laravel::prelude::*;

use crate::accounts::User;
use crate::http::handlers::admin::dashboard;

pub async fn store(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "verification-link-sent"))
}
