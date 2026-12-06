use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::accounts::User;
use crate::http::toast;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn edit(user: Authenticated<User>) -> Page {
    inertia::render(
        "settings/Profile",
        props! { mustVerifyEmail => !user.has_verified_email() },
    )
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = form.email != user.email;
    let mut changes = user.update().name(&form.name).email(&form.email);

    if email_changed {
        changes = changes.email_verified_at(None::<Timestamp>);
    }

    changes.await?;

    toast::success("Profile updated.")?;

    Ok(redirect!(edit))
}
