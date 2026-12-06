use laravel::db::seeder;
use laravel::model::create;

use crate::accounts::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Admin",
        slug: Some("admin".to_owned()),
        email: "admin@example.com",
    })
    .await?;

    Ok(())
}
