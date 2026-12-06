use laravel::console::{Console, command};
use laravel::model::create;
use laravel::validation::Validate;

use crate::accounts::User;

#[derive(Validate)]
struct NewAdmin {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, min_length(8))]
    password: String,
}

/// Create a verified admin user for the blog CMS.
#[command("make:admin")]
pub async fn make_admin(
    /// The admin's email address.
    email: String,
    /// The admin's name.
    #[arg(long, default_value = "Admin")]
    name: String,
    /// The admin's password (prompted for when omitted).
    #[arg(long)]
    password: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let password = match password {
        Some(password) => password,
        None => console.password("Password").required(true).await?,
    };

    let admin = NewAdmin {
        name,
        email: email.to_lowercase(),
        password,
    };
    admin.validate().await?;

    create!(User {
        slug: Some(User::unique_slug(&admin.name, None).await?),
        name: &admin.name,
        email: &admin.email,
        password: &admin.password,
        email_verified_at: laravel::now(),
    })
    .await?;

    console.success(format!("Admin user [{}] created successfully.", admin.email));

    Ok(())
}
