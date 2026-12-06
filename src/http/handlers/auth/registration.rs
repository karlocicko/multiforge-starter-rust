use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::accounts::{User, registration};
use crate::http::handlers::admin::dashboard;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> laravel::Result<Page> {
    if !registration::is_open().await? {
        laravel::abort!(404);
    }

    Ok(inertia::render("auth/Register", ()))
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = registration::register_admin(&form.name, &form.email, &form.password).await?;

    auth.login(&user).await?;

    Ok(redirect!(dashboard::show))
}
