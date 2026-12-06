use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::http::handlers::settings::security;
use crate::http::middleware::password_confirmation;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn show() -> Page {
    inertia::render("auth/ConfirmPassword", ())
}

pub async fn store(session: Session, Valid(_form): Valid<ConfirmPassword>) -> laravel::Result<Redirect> {
    password_confirmation::confirm(&session);

    Ok(match password_confirmation::pull_destination(&session) {
        Some(url) => Redirect::to(url),
        None => redirect!(security::edit),
    })
}
